use crate::ApiError;
use crate::browse::FileDiff;
use crate::checks::Check;
use crate::identity::{AgentPassport, Subject};
use crate::landing::LandReport;
use crate::merge_queue::QueueEntry;
use crate::operation::Page;
use oaktree_core::{LandedChangeset, RepoPath};
use oaktree_crypto::{HybridSignature, ObjectId};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const VERDICT_DOMAIN: &[u8] = b"oaktree.review.verdict.v2";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ReviewState {
    Draft,
    Open,
    Landed,
    Closed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Iteration {
    pub changes: Vec<ObjectId>,
    pub added_at_ns: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Review {
    pub number: u64,
    pub title: String,
    pub description: String,
    pub author: String,
    pub sponsor: String,
    pub by_agent: bool,
    pub branch: String,
    pub state: ReviewState,
    pub iterations: Vec<Iteration>,
    pub reviewers: BTreeSet<String>,
    pub comments: u64,
    pub landed: Vec<LandedChangeset>,
    pub created_at_ns: i64,
    pub updated_at_ns: i64,
}

impl Review {
    pub fn latest(&self) -> Result<&Iteration, ApiError> {
        self.iterations
            .last()
            .ok_or_else(|| ApiError::Conflict("this review has no changes".to_string()))
    }

    pub fn head(&self) -> Result<ObjectId, ApiError> {
        self.latest()?
            .changes
            .last()
            .copied()
            .ok_or_else(|| ApiError::Conflict("this review has no changes".to_string()))
    }

    pub fn iteration(&self, number: usize) -> Result<&Iteration, ApiError> {
        number
            .checked_sub(1)
            .and_then(|index| self.iterations.get(index))
            .ok_or_else(|| ApiError::NotFound(format!("version {number} of this review")))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewComment {
    pub id: u64,
    pub author: String,
    pub body: String,
    pub path: Option<RepoPath>,
    pub line: Option<usize>,
    pub reply_to: Option<u64>,
    pub on_change: ObjectId,
    pub resolved_by: Option<String>,
    pub created_at_ns: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum VerdictKind {
    Approve,
    RequestChanges,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Verdict {
    pub reviewer: String,
    pub subject: Subject,
    pub agent: Option<AgentPassport>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via_installation: Option<String>,
    pub is_person: bool,
    pub kind: VerdictKind,
    pub head: ObjectId,
    pub branch: String,
    pub note: String,
    pub signature: Option<HybridSignature>,
    pub given_at_ns: i64,
}

pub fn verdict_signing_bytes(
    repo_id: &str,
    number: u64,
    branch: &str,
    head: &ObjectId,
    kind: VerdictKind,
) -> Vec<u8> {
    let mut out = Vec::with_capacity(96);
    for text in [repo_id, branch] {
        out.extend_from_slice(text.as_bytes());
        out.push(0);
    }
    out.extend_from_slice(&number.to_le_bytes());
    out.extend_from_slice(head.as_bytes());
    out.push(match kind {
        VerdictKind::Approve => 1,
        VerdictKind::RequestChanges => 2,
    });
    out
}

operation! {
    "review.create" Post "/v1/repos/{org}/{repo}/reviews" "Ask for a review of uploaded changes"
    struct CreateReview {
        title: String,
        #[serde(default)]
        description: String,
        branch: String,
        #[schemars(description = "Change ids, oldest first")]
        changes: Vec<ObjectId>,
        #[serde(default)]
        reviewers: BTreeSet<String>,
        #[serde(default)]
        draft: bool,
        #[serde(default)]
        #[schemars(description = "Open it even if one of your reviews has some of these changes")]
        separate: bool,
    }
    repo Review => Review
}

operation! {
    "review.update" Patch "/v1/repos/{org}/{repo}/reviews/{number}"
    "Upload a new version of a review, edit it, close it or reopen it"
    struct UpdateReview {
        number: u64,
        #[serde(default)]
        #[schemars(description = "The new version's change ids, oldest first")]
        changes: Option<Vec<ObjectId>>,
        #[serde(default)]
        title: Option<String>,
        #[serde(default)]
        description: Option<String>,
        #[serde(default)]
        branch: Option<String>,
        #[serde(default)]
        reviewers: Option<BTreeSet<String>>,
        #[serde(default)]
        state: Option<ReviewState>,
    }
    repo Review => Review
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeighedVerdict {
    #[serde(flatten)]
    pub verdict: Verdict,
    pub does_not_count: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewDetail {
    pub review: Review,
    pub verdicts: Vec<WeighedVerdict>,
    pub checks: Vec<Check>,
    pub open_comments: usize,
    pub queue: Option<QueueEntry>,
}

operation! {
    "review.get" Get "/v1/repos/{org}/{repo}/reviews/{number}"
    "Show a review with its verdicts and checks"
    struct GetReview { number: u64 }
    repo ReadRepo => ReviewDetail
}

operation! {
    "review.list" Get "/v1/repos/{org}/{repo}/reviews" "List reviews"
    struct ListReviews {
        #[serde(default)]
        state: Option<ReviewState>,
        #[serde(default)]
        author: Option<String>,
        #[serde(default)]
        reviewer: Option<String>,
        #[serde(default)]
        after: Option<String>,
        #[serde(default)]
        limit: Option<u32>,
    }
    repo ReadRepo => Page<Review>
}

operation! {
    "review.diff" Get "/v1/repos/{org}/{repo}/reviews/{number}/diff"
    "Show what a review changes, or what changed between two of its versions"
    struct DiffReview {
        number: u64,
        #[serde(default)]
        #[schemars(description = "Compare with this earlier version instead of the base")]
        from_version: Option<usize>,
        #[serde(default)]
        #[schemars(description = "The version to show; the latest if left out")]
        to_version: Option<usize>,
    }
    repo ReadRepo => Vec<FileDiff>
}

operation! {
    "review.comment" Post "/v1/repos/{org}/{repo}/reviews/{number}/comments"
    "Comment on a review, a file or a line"
    struct CommentOnReview {
        number: u64,
        body: String,
        #[serde(default)]
        path: Option<RepoPath>,
        #[serde(default)]
        line: Option<usize>,
        #[serde(default)]
        reply_to: Option<u64>,
    }
    repo Review => ReviewComment
}

operation! {
    "review.resolve_comment" Patch "/v1/repos/{org}/{repo}/reviews/{number}/comments/{id}"
    "Mark a comment as resolved or open again"
    struct ResolveComment {
        number: u64,
        id: u64,
        #[serde(default = "yes")]
        resolved: bool,
    }
    repo Review => ReviewComment
}

fn yes() -> bool {
    true
}

operation! {
    "review.list_comments" Get "/v1/repos/{org}/{repo}/reviews/{number}/comments"
    "Read the comments on a review"
    struct ListReviewComments {
        number: u64,
        #[serde(default)]
        after: Option<String>,
        #[serde(default)]
        limit: Option<u32>,
    }
    repo ReadRepo => Page<ReviewComment>
}

operation! {
    "review.verdict" Post "/v1/repos/{org}/{repo}/reviews/{number}/verdict"
    "Approve a review or ask for changes"
    struct GiveVerdict {
        number: u64,
        verdict: VerdictKind,
        #[schemars(description = "The newest change you looked at")]
        head: ObjectId,
        #[serde(default)]
        note: String,
        #[serde(default)]
        signature: Option<HybridSignature>,
    }
    repo Approve => WeighedVerdict
}

operation! {
    "review.land" Post "/v1/repos/{org}/{repo}/reviews/{number}/land"
    "Land an approved review"
    struct LandReview { number: u64 }
    repo Land => LandReport, ByItself
}
