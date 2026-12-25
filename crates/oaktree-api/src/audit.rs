use oaktree_crypto::ObjectId;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AuditRecord {
    pub timestamp_ns: i64,
    pub actor: String,
    pub sponsor: String,
    pub token_id: String,
    pub action: String,
    pub allowed: bool,
    pub detail: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct AuditEntry {
    pub seq: u64,
    #[serde(flatten)]
    pub record: AuditRecord,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct AuditVerification {
    pub sealed_entries: u64,
    pub unsealed_entries: u64,
    pub seals: u64,
    pub digest: ObjectId,
}
