use oaktree_core::RepoPath;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const MOST_OBSERVED: usize = 200_000;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Observed {
    #[schemars(description = "Every path the job looked for, including ones that did not exist")]
    pub files: BTreeSet<RepoPath>,
    #[schemars(description = "Every directory the job listed; an empty string is the top")]
    pub directories: BTreeSet<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct JobPlace {
    pub run: u64,
    pub job: String,
}
