use oaktree_crypto::ObjectId;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct QueueEntry {
    pub review: u64,
    pub branch: String,
    pub changes: Vec<ObjectId>,
    pub added_by: String,
    pub added_at_ns: i64,
    #[schemars(description = "Why it left the queue without landing")]
    pub removed_because: Option<String>,
}

operation! {
    "review.queue" Post "/v1/repos/{org}/{repo}/reviews/{number}/queue"
    "Put a review in its branch's merge queue, to land once it passes together with those before it"
    struct QueueReview { number: u64 }
    repo Land => QueueEntry, ByItself
}

operation! {
    "review.unqueue" Delete "/v1/repos/{org}/{repo}/reviews/{number}/queue"
    "Take a review out of the merge queue"
    struct UnqueueReview { number: u64 }
    repo Review => QueueEntry
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct TestedBatch {
    pub number: u64,
    pub reviews: Vec<u64>,
    #[schemars(description = "What the branch will be if this passes")]
    pub change: ObjectId,
    pub runs: Vec<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct QueueReport {
    pub branch: String,
    pub testing: Option<TestedBatch>,
    #[schemars(description = "Reviews still to be tested, in order")]
    pub waiting: Vec<QueueEntry>,
}

operation! {
    "review.show_queue" Get "/v1/repos/{org}/{repo}/queue"
    "Show a branch's merge queue"
    struct ShowQueue {
        #[serde(default)]
        #[schemars(description = "The default branch if left out")]
        branch: Option<String>,
    }
    repo ReadRepo => QueueReport
}
