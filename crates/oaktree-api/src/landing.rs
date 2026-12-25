use crate::operation::Page;
use oaktree_crypto::ObjectId;
use oaktree_merge::{LandReceipt, LandedChangeset, PathConflict};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum LandReport {
    Landed {
        receipt: LandReceipt,
    },
    AlreadyLanded {
        changes: Vec<LandedChangeset>,
    },
    Ready {
        onto: Option<ObjectId>,
        needs_rebase: bool,
        files_changed: usize,
        changes: usize,
    },
    Conflicted {
        tip: Option<ObjectId>,
        conflicts: Vec<PathConflict>,
        reason: Option<String>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Contribution {
    pub change: ObjectId,
    pub actor: String,
    pub sponsor: String,
    pub model: Option<String>,
    pub landed_by: String,
    pub branch: String,
    pub files: usize,
    pub message: String,
    pub landed_at_ns: i64,
}

operation! {
    "change.land" Post "/v1/repos/{org}/{repo}/landings"
    "Land uploaded changes on a branch, rebasing them if needed"
    struct LandChanges {
        branch: String,
        #[schemars(description = "Change ids, oldest first")]
        changes: Vec<ObjectId>,
    }
    repo Land => LandReport, ByItself
}

operation! {
    "contribution.list" Get "/v1/repos/{org}/{repo}/contributions"
    "See what a person or agent has landed"
    struct ListContributions {
        #[schemars(description = "An account, or an agent and everything it started")]
        actor: String,
        #[serde(default)]
        after: Option<String>,
        #[serde(default)]
        limit: Option<u32>,
    }
    repo ReadRepo => Page<Contribution>
}
