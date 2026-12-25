use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Problem {
    pub path: Option<String>,
    pub line: Option<u32>,
    pub code: Option<String>,
    pub message: String,
    #[schemars(description = "How close it is to what this change touched")]
    pub near: Near,
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Near {
    ChangedLines,
    ChangedFile,
    Elsewhere,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Explanation {
    pub job: String,
    pub reason: Option<String>,
    pub problems: Vec<Problem>,
    #[schemars(description = "Problems that landed code already had")]
    pub already_there: usize,
    #[schemars(description = "Further new problems that are not listed")]
    pub not_listed: usize,
    #[schemars(description = "This job has failed and then passed on the same files before")]
    pub flaky: bool,
    #[schemars(description = "The end of the log, when no problem could be recognized")]
    pub last_lines: Vec<String>,
}

operation! {
    "run.explain" Get "/v1/repos/{org}/{repo}/runs/{number}/explanation"
    "Show what is newly broken in a failed run, closest to the change first"
    struct ExplainRun { number: u64 }
    repo ReadRepo => Vec<Explanation>
}
