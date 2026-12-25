use crate::operation::Page;
use oaktree_crypto::ObjectId;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct RefInfo {
    pub name: String,
    pub target: ObjectId,
    pub protected: bool,
}

operation! {
    "ref.list" Get "/v1/repos/{org}/{repo}/refs" "List branches and tags"
    struct ListRefs {
        #[serde(default)]
        #[schemars(description = "'heads/' for branches, 'tags/' for tags")]
        prefix: String,
        #[serde(default)]
        after: Option<String>,
        #[serde(default)]
        limit: Option<u32>,
    }
    repo ReadRepo => Page<RefInfo>
}

operation! {
    "ref.get" Get "/v1/repos/{org}/{repo}/resolve"
    "Find the change that a branch, tag or id points to"
    struct ResolveRevision { revision: String }
    repo ReadRepo => ObjectId
}

operation! {
    "ref.set" Put "/v1/repos/{org}/{repo}/refs/{*name}"
    "Create, move or delete a branch or tag without landing anything new"
    struct SetRef {
        #[schemars(description = "'heads/<branch>' or 'tags/<tag>'")]
        name: String,
        #[serde(default)]
        #[schemars(description = "The branch, tag or change to point to; leave out to delete")]
        target: Option<String>,
        #[serde(default)]
        #[schemars(description = "What it points to now; leave out if it doesn't exist yet")]
        expected: Option<ObjectId>,
        #[serde(default)]
        #[schemars(description = "Move or delete a protected branch or tag; administrators only")]
        force: bool,
    }
    repo WriteRepo => Option<RefInfo>
}

operation! {
    "ref.history" Get "/v1/repos/{org}/{repo}/ref-history" "List every change made to branches and tags"
    struct RefHistory {
        #[serde(default)]
        after: u64,
        #[serde(default)]
        limit: Option<u32>,
    }
    repo ReadRepo => Vec<oaktree_storage::RefOpLogEntry>
}
