use crate::ApiError;
use crate::tokens::TokenClaims;
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use oaktree_crypto::{
    CryptoError, HashDomain, HybridKemKeypair, HybridKemPublicKey, HybridKeypair, HybridPublicKey,
    HybridSignature, ObjectId, SealedEnvelope, fill_random, hash_chunks, hash_domain,
    keyed_mac_chunks,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use zeroize::ZeroizeOnDrop;

pub const DPOP_SIGN_DOMAIN: &[u8] = b"oaktree.auth.dpop.v1";
pub const PROOF_KEY_DOMAIN: &[u8] = b"oaktree.auth.proof_key.v1";
pub const QUICK_PREFIX: &str = "k1.";
const QUICK_BYTES: usize = 56;
const LARGEST_HEADER: usize = 65_536;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DpopProof {
    pub http_method: String,
    pub uri_path: String,
    pub timestamp_ns: i64,
    pub nonce: [u8; 16],
    pub token_wire_digest: ObjectId,
    pub public_key: HybridPublicKey,
    pub signature: HybridSignature,
}

fn malformed() -> ApiError {
    ApiError::Validation("the request proof is malformed".to_string())
}

impl DpopProof {
    pub fn create(
        signer: &HybridKeypair,
        http_method: &str,
        uri_path: &str,
        token_wire: &str,
        timestamp_ns: i64,
    ) -> Result<Self, ApiError> {
        let mut nonce = [0u8; 16];
        fill_random(&mut nonce)?;
        let method_upper = http_method.to_ascii_uppercase();
        let token_wire_digest = hash_domain(HashDomain::Token, token_wire.as_bytes());
        let transcript = dpop_transcript(
            &method_upper,
            uri_path,
            timestamp_ns,
            &nonce,
            &token_wire_digest,
        );
        let signature = signer.sign(DPOP_SIGN_DOMAIN, &transcript);
        Ok(Self {
            http_method: method_upper,
            uri_path: uri_path.to_string(),
            timestamp_ns,
            nonce,
            token_wire_digest,
            public_key: signer.public_key(),
            signature,
        })
    }

    pub fn encode_header(&self) -> Result<String, ApiError> {
        let raw = serde_json::to_vec(self)?;
        Ok(URL_SAFE_NO_PAD.encode(raw))
    }

    pub fn decode_header(header_val: &str) -> Result<Self, ApiError> {
        if header_val.len() > LARGEST_HEADER {
            return Err(malformed());
        }
        let raw = URL_SAFE_NO_PAD
            .decode(header_val.trim())
            .map_err(|_| malformed())?;
        serde_json::from_slice(&raw).map_err(|_| malformed())
    }
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, ZeroizeOnDrop)]
#[serde(transparent)]
pub struct ProofKey(#[serde(with = "oaktree_crypto::encoding")] [u8; 32]);

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ProofKeyRequest {
    pub public_key: HybridPublicKey,
    pub seal_to: HybridKemPublicKey,
    pub signature: HybridSignature,
}

fn asking(token_id: &str, seal_to: &HybridKemPublicKey) -> Vec<u8> {
    let parts = [token_id.as_bytes(), &seal_to.x25519_pub, &seal_to.ml_kem_768_ek];
    hash_chunks(HashDomain::Token, &parts).as_bytes().to_vec()
}

impl ProofKeyRequest {
    pub fn sign(
        signer: &HybridKeypair,
        token_wire: &str,
        seal_to: &HybridKemPublicKey,
    ) -> Result<Self, ApiError> {
        let claims = TokenClaims::read(token_wire)?;
        let message = asking(&claims.token_id, seal_to);
        Ok(Self {
            public_key: signer.public_key(),
            seal_to: seal_to.clone(),
            signature: signer.sign(PROOF_KEY_DOMAIN, &message),
        })
    }

    pub fn check(&self, token_id: &str) -> Result<(), CryptoError> {
        let message = asking(token_id, &self.seal_to);
        self.public_key.verify(PROOF_KEY_DOMAIN, &message, &self.signature)
    }
}

impl ProofKey {
    pub fn new(key: [u8; 32]) -> Self {
        Self(key)
    }

    pub fn mac(&self, transcript: &[u8]) -> [u8; 32] {
        keyed_mac_chunks(&self.0, &[transcript])
    }

    pub fn seal(
        &self,
        token_id: &str,
        seal_to: &HybridKemPublicKey,
    ) -> Result<SealedEnvelope, CryptoError> {
        seal_to.seal(token_id.as_bytes(), &self.0)
    }

    pub fn open(
        token_wire: &str,
        ours: &HybridKemKeypair,
        sealed: &SealedEnvelope,
    ) -> Result<Self, ApiError> {
        let claims = TokenClaims::read(token_wire)?;
        let key = ours.open(claims.token_id.as_bytes(), sealed)?;
        Ok(Self(key.try_into().map_err(|_| CryptoError::InvalidSecretKey)?))
    }

    pub fn prove(
        &self,
        http_method: &str,
        uri_path: &str,
        token_wire: &str,
        timestamp_ns: i64,
    ) -> Result<String, ApiError> {
        let mut nonce = [0u8; 16];
        fill_random(&mut nonce)?;
        let digest = hash_domain(HashDomain::Token, token_wire.as_bytes());
        let method = http_method.to_ascii_uppercase();
        let transcript = dpop_transcript(&method, uri_path, timestamp_ns, &nonce, &digest);
        let raw = [
            timestamp_ns.to_le_bytes().as_slice(),
            &nonce,
            &self.mac(&transcript),
        ]
        .concat();
        Ok(format!("{QUICK_PREFIX}{}", URL_SAFE_NO_PAD.encode(raw)))
    }
}

pub struct QuickProof {
    pub timestamp_ns: i64,
    pub nonce: [u8; 16],
    pub mac: [u8; 32],
}

impl QuickProof {
    pub fn read(text: &str) -> Option<Self> {
        let raw: [u8; QUICK_BYTES] = URL_SAFE_NO_PAD.decode(text).ok()?.try_into().ok()?;
        let (timestamp, rest) = raw.split_first_chunk::<8>()?;
        let (nonce, mac) = rest.split_first_chunk::<16>()?;
        Some(Self {
            timestamp_ns: i64::from_le_bytes(*timestamp),
            nonce: *nonce,
            mac: mac.try_into().ok()?,
        })
    }
}

pub fn dpop_transcript(
    method: &str,
    uri_path: &str,
    timestamp_ns: i64,
    nonce: &[u8; 16],
    tok_digest: &ObjectId,
) -> Vec<u8> {
    let ts_bytes = timestamp_ns.to_le_bytes();
    let digest = hash_chunks(
        HashDomain::Token,
        &[
            method.as_bytes(),
            uri_path.as_bytes(),
            &ts_bytes,
            nonce.as_slice(),
            tok_digest.as_bytes().as_slice(),
        ],
    );
    digest.as_bytes().to_vec()
}
