pub mod pack;

use oaktree_core::RepoPath;
use oaktree_crypto::ObjectId;
use serde::{Deserialize, Serialize};

pub use pack::{PackReader, begin_pack, end_pack, write_frame, write_held};

pub const DRY_RUN: &str = "x-oak-dry-run";
pub const IDEMPOTENCY_KEY: &str = "x-oak-idempotency-key";
pub const PROOF: &str = "x-oak-dpop";
pub const PACK_TYPE: &str = "application/x-oak-pack";
pub const EVENTS_TYPE: &str = "application/x-ndjson";
pub const LARGEST_FETCH: usize = 4096;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Failure {
    pub kind: String,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retry_after_ms: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorBody {
    pub error: Failure,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WantedObject {
    pub id: ObjectId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<RepoPath>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FetchRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub change: Option<ObjectId>,
    pub objects: Vec<WantedObject>,
    #[serde(default)]
    pub with_contents: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub held: Vec<ObjectId>,
}

#[derive(Debug, thiserror::Error)]
pub enum ProtocolError {
    #[error("a pack ended too early")]
    CutOff,
    #[error("a pack is damaged: {0}")]
    Damaged(String),
    #[error("an object of {size} bytes is over the limit of {limit}")]
    TooLarge { size: usize, limit: usize },
}
