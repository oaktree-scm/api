use crate::ApiError;
use crate::clock::Ttl;
use crate::operation::Page;
use crate::pipeline_spec::check_patterns;
use oaktree_crypto::ObjectId;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub const LONGEST_PREVIEW: Ttl = Ttl::days(90);

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Goals {
    #[schemars(description = "Share of failed requests, from 0 to 1")]
    pub max_error_rate: f64,
    pub max_p99_ms: f64,
    #[schemars(description = "How many requests to see before judging")]
    pub min_samples: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    #[serde(default)]
    #[schemars(description = "Pipeline in oak.toml that deploys; without one, something outside \
                             listens for 'deployment.wave' events and reports back")]
    pub pipeline: Option<String>,
    #[serde(default)]
    #[schemars(description = "Only changes that landed on these branches")]
    pub branches: Vec<String>,
    #[serde(default)]
    #[schemars(description = "Pipelines that must have passed on the change")]
    pub checks: Vec<String>,
    #[serde(default)]
    #[schemars(description = "People other than the one who starts it that must agree")]
    pub approvals_needed: usize,
    #[serde(default = "everything_at_once")]
    #[schemars(description = "Percentages to go through, such as 1,10,50,100")]
    pub waves: Vec<u8>,
    #[serde(default)]
    #[schemars(description = "Roll back when reported numbers are worse than these")]
    pub goals: Option<Goals>,
    #[serde(default)]
    #[schemars(description = "Remove deployments after this long; makes this a preview \
                             environment, where several can run side by side")]
    pub lifetime_seconds: Option<Ttl>,
    #[serde(default)]
    pub allow_agents: bool,
}

pub fn everything_at_once() -> Vec<u8> {
    vec![100]
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Environment {
    pub name: String,
    #[serde(flatten)]
    pub rules: Rules,
}

impl Rules {
    pub fn check(&self) -> Result<(), ApiError> {
        let refuse = |reason: &str| Err(ApiError::Validation(reason.to_string()));
        check_patterns(&self.branches)?;
        if !self.waves.is_sorted_by(|a, b| a < b) || self.waves.last() != Some(&100) {
            return refuse("waves must go up and end at 100");
        }
        if self.waves.first() == Some(&0) {
            return refuse("a wave must reach at least 1 percent");
        }
        if let Some(goals) = &self.goals {
            let sensible = (0.0..=1.0).contains(&goals.max_error_rate)
                && goals.max_p99_ms.is_finite()
                && goals.max_p99_ms > 0.0
                && goals.min_samples > 0;
            if !sensible {
                return refuse(
                    "goals need an error rate from 0 to 1, a time above 0 and at least 1 sample",
                );
            }
        }
        if self.lifetime_seconds.is_some_and(|ttl| ttl > LONGEST_PREVIEW) {
            return refuse("a preview can stay for at most 90 days");
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Progress {
    WaitingForApproval,
    Rolling,
    #[schemars(description = "The wave is out; waiting for enough numbers to judge it")]
    Watching,
    Live,
    Failed {
        reason: String,
    },
    RolledBack {
        reason: String,
        by: u64,
    },
    Superseded {
        by: u64,
    },
    Removing,
    Removed,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Observations {
    pub samples: u64,
    pub error_rate: f64,
    pub p99_ms: f64,
}

impl Observations {
    pub fn add(&mut self, other: &Self) {
        let total = self.samples.saturating_add(other.samples);
        let share = other.samples as f64 / total as f64;
        self.error_rate += (other.error_rate - self.error_rate) * share;
        self.p99_ms += (other.p99_ms - self.p99_ms) * share;
        self.samples = total;
    }

    pub fn judge(&self, goals: &Goals) -> Option<Result<(), String>> {
        if self.samples < goals.min_samples {
            return None;
        }
        Some(if self.error_rate > goals.max_error_rate {
            Err(format!(
                "{:.2}% of requests failed; the limit is {:.2}%",
                self.error_rate * 100.0,
                goals.max_error_rate * 100.0
            ))
        } else if self.p99_ms > goals.max_p99_ms {
            Err(format!(
                "slow requests took {:.0} ms; the limit is {:.0} ms",
                self.p99_ms, goals.max_p99_ms
            ))
        } else {
            Ok(())
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Agreement {
    pub by: String,
    pub sponsor: String,
    pub at_ns: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Deployment {
    pub number: u64,
    pub environment: String,
    pub slot: String,
    pub change: ObjectId,
    pub tree: ObjectId,
    pub branch: String,
    #[serde(flatten)]
    pub progress: Progress,
    pub percent: u8,
    #[schemars(description = "The run that carries out the current wave")]
    pub run: Option<u64>,
    #[schemars(description = "The deployment this one rolls back to")]
    pub restores: Option<u64>,
    pub started_by: String,
    pub sponsor: String,
    pub agreed: Vec<Agreement>,
    pub observed: Observations,
    pub went_live_at_ns: Option<i64>,
    pub expires_at_ns: Option<i64>,
    pub created_at_ns: i64,
    pub updated_at_ns: i64,
}

operation! {
    "environment.set" Put "/v1/repos/{org}/{repo}/environments/{name}"
    "Create or change a place to deploy to"
    struct SetEnvironment {
        name: String,
        rules: Rules,
    }
    repo AdminRepo => Environment
}

operation! {
    "environment.list" Get "/v1/repos/{org}/{repo}/environments" "List places to deploy to"
    struct ListEnvironments {
        #[serde(default)]
        after: Option<String>,
        #[serde(default)]
        limit: Option<u32>,
    }
    repo ReadRepo => Page<Environment>
}

operation! {
    "environment.remove" Delete "/v1/repos/{org}/{repo}/environments/{name}"
    "Remove a place to deploy to; its history stays"
    struct RemoveEnvironment { name: String }
    repo AdminRepo => ()
}

operation! {
    "deployment.start" Post "/v1/repos/{org}/{repo}/deployments" "Deploy a change"
    struct StartDeployment {
        environment: String,
        #[serde(default)]
        #[schemars(description = "A branch, tag or change; the default branch if left out")]
        revision: Option<String>,
        #[serde(default)]
        #[schemars(description = "Name of the copy to replace, in a preview environment")]
        slot: Option<String>,
    }
    repo ManageDeployments => Deployment
}

operation! {
    "deployment.approve" Post "/v1/repos/{org}/{repo}/deployments/{number}/approve"
    "Agree to a deployment someone else started"
    struct ApproveDeployment { number: u64 }
    repo ManageDeployments => Deployment
}

operation! {
    "deployment.report" Post "/v1/repos/{org}/{repo}/deployments/{number}/report"
    "Say how a wave went; for environments without a pipeline"
    struct ReportWave {
        number: u64,
        #[schemars(description = "The wave this is about; 0 when it was removed")]
        percent: u8,
        #[serde(default)]
        #[schemars(description = "What went wrong; leave out if it worked")]
        problem: Option<String>,
    }
    repo ManageDeployments => Deployment
}

operation! {
    "deployment.report_metrics" Post "/v1/repos/{org}/{repo}/deployments/{number}/metrics"
    "Report how requests are doing, so a bad deployment is rolled back by itself"
    struct ReportMetrics {
        number: u64,
        samples: u64,
        error_rate: f64,
        p99_ms: f64,
    }
    repo ManageDeployments => Deployment
}

operation! {
    "deployment.roll_back" Post "/v1/repos/{org}/{repo}/deployments/{number}/roll-back"
    "Go back to a deployment that was live before"
    struct RollBack {
        #[schemars(description = "The deployment to go back to")]
        number: u64,
    }
    repo ManageDeployments => Deployment
}

operation! {
    "deployment.stop" Post "/v1/repos/{org}/{repo}/deployments/{number}/stop"
    "Stop a deployment that is under way, or take a preview down"
    struct StopDeployment { number: u64 }
    repo ManageDeployments => Deployment
}

operation! {
    "deployment.get" Get "/v1/repos/{org}/{repo}/deployments/{number}" "Show a deployment"
    struct GetDeployment { number: u64 }
    repo ReadRepo => Deployment
}

operation! {
    "deployment.list" Get "/v1/repos/{org}/{repo}/deployments" "List deployments"
    struct ListDeployments {
        #[serde(default)]
        environment: Option<String>,
        #[serde(default)]
        change: Option<ObjectId>,
        #[serde(default)]
        #[schemars(description = "Only what is live now")]
        live: bool,
        #[serde(default)]
        after: Option<String>,
        #[serde(default)]
        limit: Option<u32>,
    }
    repo ReadRepo => Page<Deployment>
}
