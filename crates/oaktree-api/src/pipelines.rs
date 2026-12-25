use crate::checks::CheckState;
use crate::job_cache::JobPlace;
use crate::operation::Page;
use crate::pipeline_spec::{JobSpec, ProjectFile, Trigger};
use crate::runners::JobReport;
use oaktree_crypto::{HybridSignature, ObjectId};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Purpose {
    Check,
    Review {
        number: u64,
    },
    Queue {
        batch: u64,
    },
    Breakage {
        number: u64,
    },
    Deployment {
        number: u64,
        environment: String,
        percent: u8,
        remove: bool,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PipelineRun {
    pub number: u64,
    pub pipeline: String,
    pub change: ObjectId,
    pub tree: ObjectId,
    pub trigger: Trigger,
    pub branch: String,
    #[schemars(description = "Whether the change was already on the branch")]
    pub landed: bool,
    pub purpose: Purpose,
    pub trusted: bool,
    pub needs_approval: bool,
    pub state: CheckState,
    pub jobs: BTreeMap<String, CheckState>,
    pub started_by: String,
    pub created_at_ns: i64,
    pub finished_at_ns: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct JobLease {
    pub id: String,
    pub runner: String,
    pub runner_name: String,
    pub hosted: bool,
    pub expires_at_ns: i64,
    pub deadline_ns: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct JobResult {
    pub report: JobReport,
    #[serde(default)]
    #[schemars(description = "Digest of the list of files it read, which the signature covers")]
    pub observed: Option<ObjectId>,
    pub runner: String,
    pub lease: String,
    pub signature: HybridSignature,
    pub finished_at_ns: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Job {
    pub run: u64,
    pub name: String,
    pub pipeline: String,
    pub change: ObjectId,
    pub tree: ObjectId,
    pub trusted: bool,
    pub spec: JobSpec,
    pub state: CheckState,
    pub reason: Option<String>,
    pub attempt: u32,
    pub retries_since: u32,
    pub lease: Option<JobLease>,
    pub queued_as: Option<String>,
    pub result: Option<JobResult>,
    pub reused_from: Option<JobPlace>,
    pub log_parts: u32,
    #[serde(default)]
    #[schemars(description = "Someone asked to really run it again, not to reuse a result")]
    pub again: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct LogPart {
    pub part: u32,
    pub blob: ObjectId,
    pub bytes: usize,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct JobStats {
    pub passed: u64,
    pub failed: u64,
    #[schemars(description = "How often it failed and then passed on the very same files")]
    pub flaked: u64,
    pub typical_ms: u64,
    pub highest_memory_mb: u32,
}

operation! {
    "pipeline.show" Get "/v1/repos/{org}/{repo}/pipelines"
    "Show the pipelines defined in oak.toml at a revision"
    struct ShowPipelines {
        #[serde(default)]
        revision: Option<String>,
    }
    repo ReadRepo => ProjectFile
}

operation! {
    "run.start" Post "/v1/repos/{org}/{repo}/runs" "Run pipelines on a change"
    struct StartRun {
        #[serde(default)]
        #[schemars(description = "A branch, tag or change; the default branch if left out")]
        revision: Option<String>,
        #[serde(default)]
        #[schemars(description = "Which pipelines; all of them if left out")]
        pipelines: BTreeSet<String>,
        #[serde(default)]
        #[schemars(description = "Vouch for an outside change, so its jobs may use secrets")]
        trust: bool,
    }
    repo RunPipelines => Vec<PipelineRun>
}

operation! {
    "run.list" Get "/v1/repos/{org}/{repo}/runs" "List pipeline runs"
    struct ListRuns {
        #[serde(default)]
        change: Option<ObjectId>,
        #[serde(default)]
        pipeline: Option<String>,
        #[serde(default)]
        state: Option<CheckState>,
        #[serde(default)]
        after: Option<String>,
        #[serde(default)]
        limit: Option<u32>,
    }
    repo ReadRepo => Page<PipelineRun>
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct RunDetail {
    #[serde(flatten)]
    pub run: PipelineRun,
    pub details: Vec<Job>,
}

operation! {
    "run.get" Get "/v1/repos/{org}/{repo}/runs/{number}" "Show a run and its jobs"
    struct GetRun { number: u64 }
    repo ReadRepo => RunDetail
}

operation! {
    "run.cancel" Post "/v1/repos/{org}/{repo}/runs/{number}/cancel" "Stop a run"
    struct CancelRun { number: u64 }
    repo RunPipelines => PipelineRun
}

operation! {
    "run.retry" Post "/v1/repos/{org}/{repo}/runs/{number}/retry"
    "Run a finished run again on the same change"
    struct RetryRun {
        number: u64,
        #[serde(default)]
        #[schemars(description = "Run every job again, not only the ones that did not pass")]
        all: bool,
    }
    repo RunPipelines => PipelineRun
}

operation! {
    "run.approve" Post "/v1/repos/{org}/{repo}/runs/{number}/approve"
    "Let a run of an outside change start; it still gets no secrets"
    struct ApproveRun { number: u64 }
    repo RunPipelines => PipelineRun
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct LogText {
    pub state: CheckState,
    pub attempt: u32,
    pub text: String,
    pub next: u32,
    pub complete: bool,
}

operation! {
    "job.log" Get "/v1/repos/{org}/{repo}/runs/{number}/jobs/{job}/log"
    "Read what a job printed"
    struct ReadJobLog {
        number: u64,
        job: String,
        #[serde(default)]
        #[schemars(description = "The latest attempt if left out")]
        attempt: Option<u32>,
        #[serde(default)]
        #[schemars(description = "Continue from the 'next' value of the previous answer")]
        from: u32,
    }
    repo ReadRepo => LogText
}

operation! {
    "job.stats" Get "/v1/repos/{org}/{repo}/job-stats"
    "See how often jobs fail, how long they take, and which ones are flaky"
    struct ListJobStats {
        #[serde(default)]
        after: Option<String>,
        #[serde(default)]
        limit: Option<u32>,
    }
    repo ReadRepo => BTreeMap<String, JobStats>
}
