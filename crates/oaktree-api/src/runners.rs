use crate::ApiError;
use crate::accounts::KeyProof;
use crate::checks::CheckState;
use crate::job_cache::Observed;
use crate::operation::Page;
use crate::pipelines::{Job, LogPart};
use crate::secrets::SealedSecret;
use crate::tokens::IssuedToken;
use oaktree_core::RepoPath;
use oaktree_crypto::{
    HashDomain, HybridKemPublicKey, HybridPublicKey, HybridSignature, ObjectId, hash_domain,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const RUNNER_SIGN_IN: &[u8] = b"oaktree.runner.sign-in.v1";

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Runner {
    pub id: String,
    pub name: String,
    #[schemars(description = "The organization it belongs to; none for the shared pool")]
    pub org_id: Option<String>,
    pub public_key: HybridPublicKey,
    pub labels: BTreeSet<String>,
    #[schemars(description = "Whether it isolates jobs well enough for code from strangers")]
    pub accepts_untrusted: bool,
    pub paused: bool,
    pub added_by: String,
    pub added_at_ns: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct OutputFile {
    pub path: RepoPath,
    pub blob: ObjectId,
    pub size: u64,
    #[serde(default)]
    pub executable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct JobReport {
    pub exit_code: i32,
    #[serde(default)]
    #[schemars(description = "Why the job could not finish, such as running out of time")]
    pub failure: Option<String>,
    pub duration_ms: u64,
    #[serde(default)]
    pub cpu_ms: u64,
    #[serde(default)]
    pub highest_memory_mb: u32,
    #[serde(default)]
    pub outputs: Vec<OutputFile>,
    #[serde(default)]
    pub observed: Option<Observed>,
}

impl JobReport {
    pub fn without_observed(&self) -> Result<(Self, Option<ObjectId>), ApiError> {
        let digest = |observed: &Observed| -> Result<ObjectId, ApiError> {
            Ok(hash_domain(HashDomain::ActionCache, &serde_json::to_vec(observed)?))
        };
        let short = Self {
            exit_code: self.exit_code,
            failure: self.failure.clone(),
            outputs: self.outputs.clone(),
            observed: None,
            ..*self
        };
        Ok((short, self.observed.as_ref().map(digest).transpose()?))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct LeasedJob {
    pub org: String,
    pub repo: String,
    pub repo_id: String,
    pub job: Job,
    pub lease: String,
    pub expires_at_ns: i64,
    pub token: IssuedToken,
    pub env: BTreeMap<String, String>,
    pub secrets: Vec<SealedSecret>,
    #[schemars(description = "Files kept by the jobs this one needs")]
    pub inputs: Vec<OutputFile>,
}

public_operation! {
    "runner.sign_in" Post "/v1/runner/sessions" "Start a runner's session with its key"
    struct SignInRunner { proof: KeyProof }
    => IssuedToken
}

operation! {
    "runner.lease" Post "/v1/runner/leases" "Take the next job this runner can do"
    struct LeaseJob {
        cpus: u16,
        memory_mb: u32,
        #[serde(default)]
        #[schemars(description = "Whether it can give each job a virtual machine of its own")]
        isolates: bool,
        #[schemars(description = "A fresh key that only this lease uses, to seal secrets to")]
        seal_to: HybridKemPublicKey,
    }
    TokenScope WorkAsRunner => Option<LeasedJob>, Secret
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LeasePlace {
    pub repo_id: String,
    pub run: u64,
    pub job: String,
    pub lease: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LeaseAnswer {
    #[schemars(description = "False when the job was cancelled or given to another runner")]
    pub keep_going: bool,
    pub expires_at_ns: i64,
}

operation! {
    "runner.renew" Post "/v1/runner/leases/renew" "Keep a job while it is still running"
    struct RenewJobLease { place: LeasePlace }
    TokenScope WorkAsRunner => LeaseAnswer
}

operation! {
    "runner.write_log" Post "/v1/runner/leases/log" "Add what a job printed to its log"
    struct WriteLog {
        place: LeasePlace,
        #[schemars(description = "Counts up from 0, so a repeated request changes nothing")]
        part: u32,
        text: String,
    }
    TokenScope WorkAsRunner => LogPart
}

operation! {
    "runner.finish" Post "/v1/runner/leases/finish" "Report how a job ended, signed by the runner"
    struct FinishJob {
        place: LeasePlace,
        report: JobReport,
        signature: HybridSignature,
    }
    TokenScope WorkAsRunner => CheckState
}

operation! {
    "runner.give_back" Post "/v1/runner/leases/give-back"
    "Give a job back that this runner could not do, so another one can try"
    struct GiveBackJob {
        place: LeasePlace,
        reason: String,
    }
    TokenScope WorkAsRunner => CheckState
}

operation! {
    "job.identity" Post "/v1/repos/{org}/{repo}/identity-tokens"
    "Get a signed identity token for a running job, for other services to check"
    struct IssueJobIdentity { audience: String }
    repo ReadRepo => String, Secret
}

macro_rules! runner_operations {
    ($set:ident $set_name:literal, $list:ident $list_name:literal, $remove:ident $remove_name:literal,
     $path:literal, $one:literal, $scope:ident $action:ident, $whose:literal) => {
        operation! {
            $set_name Put $one $whose
            struct $set {
                name: String,
                public_key: HybridPublicKey,
                #[serde(default)]
                labels: BTreeSet<String>,
                #[serde(default)]
                #[schemars(description = "Whether it isolates jobs well enough for code from strangers")]
                accepts_untrusted: bool,
                #[serde(default)]
                paused: bool,
            }
            $scope $action => Runner
        }

        operation! {
            $list_name Get $path "List runners"
            struct $list {
                #[serde(default)]
                after: Option<String>,
                #[serde(default)]
                limit: Option<u32>,
            }
            $scope $action => Page<Runner>
        }

        operation! {
            $remove_name Delete $one "Remove a runner; its jobs go back to the queue"
            struct $remove { name: String }
            $scope $action => ()
        }
    };
}

runner_operations! {
    SetRunner "runner.set", ListRunners "runner.list", RemoveRunner "runner.remove",
    "/v1/orgs/{org}/runners", "/v1/orgs/{org}/runners/{name}", org AdminOrg,
    "Add or change a machine that runs your organization's jobs"
}

runner_operations! {
    SetHostedRunner "hosted_runner.set", ListHostedRunners "hosted_runner.list",
    RemoveHostedRunner "hosted_runner.remove",
    "/v1/runners", "/v1/runners/{name}", PlatformScope AdminPlatform,
    "Add or change a machine that runs jobs for everyone"
}

pub const MOST_OUTPUTS: usize = 10_000;
pub const JOB_RECEIPT: &[u8] = b"oaktree.job.receipt.v1";

#[derive(Debug, Clone, Serialize)]
pub struct JobReceipt<'a> {
    pub repo_id: &'a str,
    pub run: u64,
    pub job: &'a str,
    pub attempt: u32,
    pub lease: &'a str,
    pub change: ObjectId,
    pub tree: ObjectId,
    pub report: &'a JobReport,
}

impl JobReceipt<'_> {
    pub fn signing_bytes(&self) -> Result<Vec<u8>, ApiError> {
        let (report, observed) = self.report.without_observed()?;
        let short = JobReceipt {
            report: &report,
            ..*self
        };
        Ok(serde_json::to_vec(&(short, observed))?)
    }
}
