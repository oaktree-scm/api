use crate::operation::Page;
use oaktree_crypto::ObjectId;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LandingRecord {
    pub branch: String,
    pub head: ObjectId,
    pub parent: Option<ObjectId>,
    pub changes: Vec<ObjectId>,
    pub review: Option<u64>,
    pub by: String,
    pub at_ns: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SearchState {
    Confirming,
    Searching,
    Found,
    #[schemars(description = "The same pipeline passed on the same change the second time")]
    Flaky,
    GaveUp,
}

impl SearchState {
    pub fn is_over(self) -> bool {
        !matches!(self, Self::Confirming | Self::Searching)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Breakage {
    pub number: u64,
    pub pipeline: String,
    pub branch: String,
    #[schemars(description = "The newest change known to pass")]
    pub good: ObjectId,
    #[schemars(description = "The oldest change known to fail")]
    pub bad: ObjectId,
    pub state: SearchState,
    pub undo_it: bool,
    pub culprit: Option<LandingRecord>,
    pub undone_by: Option<ObjectId>,
    pub note: Option<String>,
    pub testing: Option<ObjectId>,
    pub runs: Vec<u64>,
    pub started_by: String,
    pub started_at_ns: i64,
}

operation! {
    "breakage.find" Post "/v1/repos/{org}/{repo}/breakages"
    "Find which landing broke a pipeline, by running it on the landings in between"
    struct FindBreakage {
        pipeline: String,
        #[schemars(description = "A landed change where it passed")]
        good: String,
        #[serde(default)]
        #[schemars(description = "A landed change where it fails; the branch's newest if left out")]
        bad: Option<String>,
        #[serde(default)]
        #[schemars(description = "The default branch if left out")]
        branch: Option<String>,
    }
    repo RunPipelines => Breakage
}

operation! {
    "breakage.get" Get "/v1/repos/{org}/{repo}/breakages/{number}"
    "Show a search for the landing that broke a pipeline"
    struct GetBreakage { number: u64 }
    repo ReadRepo => Breakage
}

operation! {
    "breakage.list" Get "/v1/repos/{org}/{repo}/breakages"
    "List searches for landings that broke a pipeline"
    struct ListBreakages {
        #[serde(default)]
        state: Option<SearchState>,
        #[serde(default)]
        after: Option<String>,
        #[serde(default)]
        limit: Option<u32>,
    }
    repo ReadRepo => Page<Breakage>
}
