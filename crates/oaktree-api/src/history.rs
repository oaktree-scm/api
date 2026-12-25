use oaktree_core::RepoPath;
use oaktree_crypto::ObjectId;
use oaktree_merge::LandedChangeset;
use oaktree_storage::Position;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct History {
    pub head: ObjectId,
    pub tree: ObjectId,
    pub changes: Vec<Position>,
    pub older: Vec<ObjectId>,
    pub hidden: Vec<RepoPath>,
    pub landed: Vec<LandedChangeset>,
}

operation! {
    "change.history" Get "/v1/repos/{org}/{repo}/history"
    "List the changes behind a revision that you don't have yet"
    struct ShowHistory {
        revision: String,
        #[serde(default)]
        #[schemars(description = "Newest changes you already have; also tells which of them landed on this branch")]
        have: Vec<ObjectId>,
        #[serde(default)]
        limit: Option<u32>,
    }
    repo ReadRepo => History
}
