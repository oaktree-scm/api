use crate::experiments::Better;
use crate::operation::Page;
use oaktree_crypto::ObjectId;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Measurement {
    pub name: String,
    pub change: ObjectId,
    pub better: Better,
    pub unit: String,
    pub median: f64,
    pub samples: usize,
    #[schemars(description = "Whether the change is on the default branch")]
    pub landed: bool,
    #[schemars(description = "Typical value before; none until there are enough to compare")]
    pub usual: Option<f64>,
    #[schemars(description = "Whether this is clearly worse than usual")]
    pub worse: bool,
    pub recorded_by: String,
    pub recorded_at_ns: i64,
}

operation! {
    "metric.record" Post "/v1/repos/{org}/{repo}/metrics"
    "Record a measurement of a change, such as a benchmark, and compare it with earlier ones"
    struct RecordMetric {
        name: String,
        change: ObjectId,
        better: Better,
        samples: Vec<f64>,
        #[serde(default)]
        unit: String,
    }
    repo WriteArtifacts => Measurement
}

operation! {
    "metric.list" Get "/v1/repos/{org}/{repo}/metrics" "See how a measurement developed"
    struct ListMetrics {
        #[serde(default)]
        #[schemars(description = "One metric; all of them if left out")]
        name: Option<String>,
        #[serde(default)]
        after: Option<String>,
        #[serde(default)]
        limit: Option<u32>,
    }
    repo ReadRepo => Page<Measurement>
}
