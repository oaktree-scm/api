use oaktree_crypto::HybridPublicKey;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct TrustedServer {
    pub name: String,
    pub public_key: HybridPublicKey,
}
