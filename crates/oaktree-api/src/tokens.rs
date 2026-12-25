use crate::ApiError;
use crate::identity::{AgentPassport, Narrowing, Subject};
use crate::permissions::Permissions;
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use oaktree_core::ContributorRole;
use oaktree_crypto::HybridPublicKey;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const TOKEN_PREFIX: &str = "oak1_";
const LARGEST_TOKEN: usize = 65_536;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct IssuedToken {
    pub token: String,
    pub token_id: String,
    pub actor: String,
    pub expires_at_ns: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct TokenRecord {
    pub token_id: String,
    pub actor: String,
    pub permissions: Permissions,
    pub ancestors: Vec<String>,
    pub issued_at_ns: i64,
    pub expires_at_ns: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct AgentSpec {
    pub name: String,
    #[serde(default = "implementer")]
    pub role: ContributorRole,
    #[serde(default = "one_more_level")]
    pub max_depth: u8,
    pub model_id: Option<String>,
    pub harness_id: Option<String>,
    pub signing_key: Option<HybridPublicKey>,
}

fn implementer() -> ContributorRole {
    ContributorRole::ImplementerAgent
}

fn one_more_level() -> u8 {
    1
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenClaims {
    pub token_id: String,
    pub subject: Subject,
    pub actor: String,
    pub agent: Option<AgentPassport>,
    pub limits: Narrowing,
    pub via_installation: Option<String>,
    #[serde(with = "oaktree_crypto::encoding::key_id::optional")]
    pub bound_key_id: Option<[u8; 16]>,
    pub issued_at_ns: i64,
    pub expires_at_ns: i64,
    pub ancestors: Vec<String>,
    pub epochs: BTreeMap<String, u64>,
}

pub fn split_token(wire: &str) -> Option<(&str, &str)> {
    wire.strip_prefix(TOKEN_PREFIX)
        .filter(|rest| rest.len() <= LARGEST_TOKEN)
        .and_then(|rest| rest.split_once('.'))
}

#[derive(Deserialize)]
struct Unchecked {
    claims: TokenClaims,
}

impl TokenClaims {
    pub fn read(wire: &str) -> Result<Self, ApiError> {
        split_token(wire)
            .and_then(|(_, body)| URL_SAFE_NO_PAD.decode(body).ok())
            .and_then(|raw| serde_json::from_slice::<Unchecked>(&raw).ok())
            .map(|token| token.claims)
            .ok_or_else(|| ApiError::Validation("the access token is malformed".to_string()))
    }
}
