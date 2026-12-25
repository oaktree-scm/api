use crate::permissions::Permissions;
use oaktree_core::ContributorRole;
use oaktree_crypto::HybridPublicKey;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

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

pub fn implementer() -> ContributorRole {
    ContributorRole::ImplementerAgent
}

pub fn one_more_level() -> u8 {
    1
}
