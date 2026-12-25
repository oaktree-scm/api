use crate::landing::LandReport;
use crate::operation::Page;
use oaktree_crypto::ObjectId;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::BTreeMap;

pub const MOST_LEADERS: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Better {
    Higher,
    Lower,
}

impl Better {
    pub fn compare(self, left: f64, right: f64) -> Ordering {
        match self {
            Self::Higher => left.total_cmp(&right),
            Self::Lower => right.total_cmp(&left),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Goal {
    pub name: String,
    pub better: Better,
    #[serde(default)]
    #[schemars(description = "Attempts worse than this don't count")]
    pub limit: Option<f64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, default)]
pub struct Budget {
    pub attempts: Option<u64>,
    pub tokens: Option<u64>,
    pub cpu_ms: Option<u64>,
    #[schemars(description = "Stop after this many attempts in a row without progress")]
    pub without_progress: Option<u64>,
    #[schemars(description = "Smallest relative gain that counts as progress, such as 0.01")]
    pub smallest_gain: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Outcome {
    Running,
    Stopped { reason: String },
    Won { attempt: u64, changes: Vec<ObjectId> },
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Leader {
    pub attempt: u64,
    pub by: String,
    pub idea: String,
    pub measured: BTreeMap<String, f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Experiment {
    pub number: u64,
    pub title: String,
    pub description: String,
    pub branch: String,
    pub goals: Vec<Goal>,
    pub budget: Budget,
    #[serde(flatten)]
    pub outcome: Outcome,
    pub attempts: u64,
    pub tokens: u64,
    pub cpu_ms: u64,
    pub since_progress: u64,
    pub best: BTreeMap<String, f64>,
    #[schemars(description = "Attempts that no other attempt beats on every goal")]
    pub leaders: Vec<Leader>,
    pub created_by: String,
    pub sponsor: String,
    pub created_at_ns: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Try {
    #[schemars(description = "What was tried and why it might help")]
    pub idea: String,
    #[serde(default)]
    #[schemars(description = "Uploaded change ids, oldest first; leave out if it went nowhere")]
    pub changes: Vec<ObjectId>,
    #[serde(default)]
    pub measured: BTreeMap<String, f64>,
    #[serde(default)]
    #[schemars(description = "Why it failed, in a few words others can recognize")]
    pub failure: Option<String>,
    #[serde(default)]
    pub tokens: u64,
    #[serde(default)]
    pub cpu_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Attempt {
    pub number: u64,
    #[serde(flatten)]
    pub tried: Try,
    pub by: String,
    pub counts: bool,
    pub at_ns: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct DeadEnd {
    pub failure: String,
    pub times: u64,
    pub example: String,
}

pub fn beats(goals: &[Goal], left: &BTreeMap<String, f64>, right: &BTreeMap<String, f64>) -> bool {
    let mut ahead = false;
    for goal in goals {
        let (Some(l), Some(r)) = (left.get(&goal.name), right.get(&goal.name)) else {
            return false;
        };
        match goal.better.compare(*l, *r) {
            Ordering::Less => return false,
            Ordering::Greater => ahead = true,
            Ordering::Equal => {}
        }
    }
    ahead
}

impl Experiment {
    pub fn counts(&self, tried: &Try) -> bool {
        tried.failure.is_none()
            && !tried.changes.is_empty()
            && self.goals.iter().all(|goal| {
                tried.measured.get(&goal.name).is_some_and(|value| {
                    goal.limit
                        .is_none_or(|limit| goal.better.compare(*value, limit) != Ordering::Less)
                })
            })
    }

    pub fn progress(&mut self, measured: &BTreeMap<String, f64>) -> bool {
        let mut progress = false;
        for goal in &self.goals {
            let Some(value) = measured.get(&goal.name) else {
                continue;
            };
            let better = match self.best.get(&goal.name) {
                None => true,
                Some(best) => {
                    let gain = (value - best).abs() / best.abs().max(f64::MIN_POSITIVE);
                    goal.better.compare(*value, *best) == Ordering::Greater
                        && gain >= self.budget.smallest_gain
                }
            };
            if better {
                self.best.insert(goal.name.clone(), *value);
                progress = true;
            }
        }
        progress
    }

    pub fn rank(&mut self, leader: Leader) {
        if self.leaders.iter().any(|held| beats(&self.goals, &held.measured, &leader.measured)) {
            return;
        }
        let goals = &self.goals;
        self.leaders.retain(|held| !beats(goals, &leader.measured, &held.measured));
        self.leaders.push(leader);
        self.leaders.sort_by(|a, b| {
            goals
                .iter()
                .map(|goal| {
                    let value = |one: &Leader| one.measured.get(&goal.name).copied();
                    match (value(a), value(b)) {
                        (Some(a), Some(b)) => goal.better.compare(b, a),
                        _ => Ordering::Equal,
                    }
                })
                .find(|order| order.is_ne())
                .unwrap_or_else(|| a.attempt.cmp(&b.attempt))
        });
        self.leaders.truncate(MOST_LEADERS);
    }

    pub fn take(&mut self, tried: &Try, number: u64, by: &str) -> bool {
        self.attempts += 1;
        self.tokens = self.tokens.saturating_add(tried.tokens);
        self.cpu_ms = self.cpu_ms.saturating_add(tried.cpu_ms);
        let counts = self.counts(tried);
        if counts && self.progress(&tried.measured) {
            self.since_progress = 0;
        } else {
            self.since_progress += 1;
        }
        if counts {
            self.rank(Leader {
                attempt: number,
                by: by.to_string(),
                idea: tried.idea.clone(),
                measured: tried.measured.clone(),
            });
        }
        let spent = |limit: Option<u64>, used: u64| limit.is_some_and(|limit| used >= limit);
        let reason = if spent(self.budget.attempts, self.attempts) {
            Some("all attempts were used")
        } else if spent(self.budget.tokens, self.tokens) {
            Some("the token budget was used up")
        } else if spent(self.budget.cpu_ms, self.cpu_ms) {
            Some("the processor budget was used up")
        } else if spent(self.budget.without_progress, self.since_progress) {
            Some("the last attempts made no progress")
        } else {
            None
        };
        if let Some(reason) = reason {
            self.outcome = Outcome::Stopped {
                reason: reason.to_string(),
            };
        }
        counts
    }
}

operation! {
    "experiment.start" Post "/v1/repos/{org}/{repo}/experiments"
    "Let many agents try different ideas against the same goals"
    struct StartExperiment {
        title: String,
        #[serde(default)]
        description: String,
        branch: String,
        #[schemars(description = "What to measure, most important first")]
        goals: Vec<Goal>,
        #[serde(default)]
        budget: Budget,
    }
    repo RunExperiments => Experiment
}

operation! {
    "experiment.submit" Post "/v1/repos/{org}/{repo}/experiments/{number}/attempts"
    "Report what you tried and what you measured, including dead ends"
    struct SubmitAttempts {
        number: u64,
        attempts: Vec<Try>,
    }
    repo RunExperiments => Briefing
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Briefing {
    pub experiment: Experiment,
    #[schemars(description = "What failed most often; don't try these again")]
    pub dead_ends: Vec<DeadEnd>,
}

operation! {
    "experiment.get" Get "/v1/repos/{org}/{repo}/experiments/{number}"
    "Show the best attempts so far and the dead ends to avoid"
    struct GetExperiment { number: u64 }
    repo ReadRepo => Briefing
}

operation! {
    "experiment.list" Get "/v1/repos/{org}/{repo}/experiments" "List experiments"
    struct ListExperiments {
        #[serde(default)]
        after: Option<String>,
        #[serde(default)]
        limit: Option<u32>,
    }
    repo ReadRepo => Page<Experiment>
}

operation! {
    "experiment.attempts" Get "/v1/repos/{org}/{repo}/experiments/{number}/attempts"
    "List everything that was tried"
    struct ListAttempts {
        number: u64,
        #[serde(default)]
        after: Option<String>,
        #[serde(default)]
        limit: Option<u32>,
    }
    repo ReadRepo => Page<Attempt>
}

operation! {
    "experiment.stop" Post "/v1/repos/{org}/{repo}/experiments/{number}/stop"
    "End an experiment"
    struct StopExperiment { number: u64 }
    repo RunExperiments => Experiment
}

operation! {
    "experiment.land" Post "/v1/repos/{org}/{repo}/experiments/{number}/land"
    "Land the winner, with the same checks as any other change"
    struct LandWinner {
        number: u64,
        #[serde(default)]
        #[schemars(description = "Which attempt; the leading one if left out")]
        attempt: Option<u64>,
    }
    repo Land => LandReport, ByItself
}
