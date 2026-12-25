use crate::operation::Page;
use oaktree_crypto::ObjectId;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum IssueState {
    Open,
    Closed,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Issue {
    pub number: u64,
    pub title: String,
    pub body: String,
    pub author: String,
    pub state: IssueState,
    pub labels: BTreeSet<String>,
    pub assignees: BTreeSet<String>,
    pub milestone: Option<String>,
    pub closed_by: Option<String>,
    #[schemars(description = "Changes that said they fix it")]
    pub fixed_by: Vec<ObjectId>,
    pub comments: u64,
    pub created_at_ns: i64,
    pub updated_at_ns: i64,
    pub closed_at_ns: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Comment {
    pub id: u64,
    pub author: String,
    pub body: String,
    pub created_at_ns: i64,
    pub edited_at_ns: Option<i64>,
}

operation! {
    "issue.create" Post "/v1/repos/{org}/{repo}/issues" "Open an issue"
    struct CreateIssue {
        title: String,
        #[serde(default)]
        body: String,
        #[serde(default)]
        labels: BTreeSet<String>,
        #[serde(default)]
        assignees: BTreeSet<String>,
        #[serde(default)]
        milestone: Option<String>,
    }
    repo WriteIssues => Issue
}

operation! {
    "issue.get" Get "/v1/repos/{org}/{repo}/issues/{number}" "Show an issue"
    struct GetIssue { number: u64 }
    repo ReadRepo => Issue
}

operation! {
    "issue.list" Get "/v1/repos/{org}/{repo}/issues" "List issues"
    struct ListIssues {
        #[serde(default)]
        state: Option<IssueState>,
        #[serde(default)]
        label: Option<String>,
        #[serde(default)]
        assignee: Option<String>,
        #[serde(default)]
        after: Option<String>,
        #[serde(default)]
        limit: Option<u32>,
    }
    repo ReadRepo => Page<Issue>
}

operation! {
    "issue.update" Patch "/v1/repos/{org}/{repo}/issues/{number}"
    "Edit, close or reopen an issue"
    struct UpdateIssue {
        number: u64,
        #[serde(default)]
        title: Option<String>,
        #[serde(default)]
        body: Option<String>,
        #[serde(default)]
        state: Option<IssueState>,
        #[serde(default)]
        labels: Option<BTreeSet<String>>,
        #[serde(default)]
        assignees: Option<BTreeSet<String>>,
        #[serde(default)]
        #[schemars(description = "An empty text clears it")]
        milestone: Option<String>,
    }
    repo WriteIssues => Issue
}

operation! {
    "issue.comment" Post "/v1/repos/{org}/{repo}/issues/{number}/comments" "Comment on an issue"
    struct CommentOnIssue {
        number: u64,
        body: String,
    }
    repo WriteIssues => Comment
}

operation! {
    "issue.edit_comment" Patch "/v1/repos/{org}/{repo}/issues/{number}/comments/{id}"
    "Edit one of your comments"
    struct EditIssueComment {
        number: u64,
        id: u64,
        body: String,
    }
    repo WriteIssues => Comment
}

operation! {
    "issue.list_comments" Get "/v1/repos/{org}/{repo}/issues/{number}/comments"
    "Read the comments on an issue"
    struct ListIssueComments {
        number: u64,
        #[serde(default)]
        after: Option<String>,
        #[serde(default)]
        limit: Option<u32>,
    }
    repo ReadRepo => Page<Comment>
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Campaign {
    pub number: u64,
    pub title: String,
    pub objective: String,
    pub coordinator: String,
    pub issues: BTreeSet<u64>,
    pub reviews: BTreeSet<u64>,
    pub created_at_ns: i64,
}

operation! {
    "campaign.set" Put "/v1/repos/{org}/{repo}/campaigns"
    "Group the issues and reviews of a larger effort"
    struct SetCampaign {
        #[serde(default)]
        #[schemars(description = "Leave out to start a new campaign")]
        number: Option<u64>,
        title: String,
        #[serde(default)]
        objective: String,
        #[serde(default)]
        issues: BTreeSet<u64>,
        #[serde(default)]
        reviews: BTreeSet<u64>,
    }
    repo WriteIssues => Campaign
}

operation! {
    "campaign.list" Get "/v1/repos/{org}/{repo}/campaigns" "List campaigns"
    struct ListCampaigns {
        #[serde(default)]
        after: Option<String>,
        #[serde(default)]
        limit: Option<u32>,
    }
    repo ReadRepo => Page<Campaign>
}
