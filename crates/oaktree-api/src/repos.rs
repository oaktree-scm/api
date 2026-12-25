use crate::ApiError;
use crate::operation::{Changes, Page};
use crate::orgs::Role;
use crate::pipeline_spec::check_patterns;
use crate::pipeline_spec::matches_any;
use oaktree_core::RepoPath;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const MOST_TOGETHER: usize = 256;

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Visibility {
    Public,
    Internal,
    #[default]
    Private,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PathRule {
    pub path: RepoPath,
    #[serde(default)]
    #[schemars(description = "Only these accounts, 'team:<name>' and 'pipelines' may read here")]
    pub readers: Option<Vec<String>>,
    #[serde(default)]
    #[schemars(description = "Only these accounts and 'team:<name>' may change files here")]
    pub writers: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PathApproval {
    pub path: RepoPath,
    #[schemars(description = "Accounts and 'team:<name>' whose approval counts")]
    pub approvers: Vec<String>,
    pub needed: usize,
    #[serde(default)]
    pub person_required: bool,
    #[serde(default)]
    #[schemars(description = "Skip this rule when only comments or blank lines change")]
    pub skip_comment_only: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, default)]
pub struct RepoPolicy {
    #[schemars(description = "Branches that only change by landing; the default branch always is")]
    pub protected_branches: Vec<String>,
    #[schemars(description = "Pipelines that must pass")]
    pub required_checks: Vec<String>,
    #[schemars(description = "Wait for the checks before landing, instead of testing after")]
    pub checks_before_landing: bool,
    #[schemars(description = "Test reviews together, in order, before they reach a protected branch")]
    pub merge_queue: bool,
    #[schemars(description = "How many reviews the merge queue tests at once")]
    pub queue_batch: usize,
    #[schemars(
        description = "Find and undo the landing that broke a protected branch, in your name"
    )]
    pub revert_broken: bool,
    #[schemars(description = "How many people have to approve a change")]
    pub approvals_needed: usize,
    #[schemars(description = "Every comment has to be resolved before landing")]
    pub resolve_comments_first: bool,
    #[schemars(description = "Someone else has to approve, not an agent of the author")]
    pub independent_reviewer: bool,
    #[schemars(description = "Only take changes that are signed")]
    pub signed_changes: bool,
    #[schemars(description = "Only take approvals that are signed")]
    pub signed_approvals: bool,
    #[schemars(description = "Keep both sides when two changes add lines at the same place")]
    pub automerge_additions: bool,
    #[schemars(description = "Critical paths: never merged automatically, need a person's approval")]
    pub fenced_paths: Vec<RepoPath>,
    #[schemars(description = "Who has to approve changes under a path")]
    pub path_approvals: Vec<PathApproval>,
    #[schemars(description = "Run pipelines on outside changes without a member approving first")]
    pub run_outside_changes: bool,
    #[schemars(description = "Paths that may hold made-up keys, such as test data")]
    pub example_secrets: Vec<RepoPath>,
}

impl Default for RepoPolicy {
    fn default() -> Self {
        Self {
            protected_branches: Vec::new(),
            required_checks: Vec::new(),
            checks_before_landing: false,
            merge_queue: false,
            queue_batch: 16,
            revert_broken: false,
            approvals_needed: 0,
            resolve_comments_first: true,
            independent_reviewer: false,
            signed_changes: true,
            signed_approvals: false,
            automerge_additions: false,
            fenced_paths: Vec::new(),
            path_approvals: Vec::new(),
            run_outside_changes: false,
            example_secrets: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ForkPoint {
    pub repo_id: String,
    pub revision: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Repo {
    pub id: String,
    pub org_id: String,
    pub name: String,
    pub description: String,
    pub visibility: Visibility,
    pub default_branch: String,
    pub created_by: String,
    pub created_at_ns: i64,
    pub archived: bool,
    pub deleted_at_ns: Option<i64>,
    pub fork: Option<ForkPoint>,
    pub collaborators: BTreeMap<String, Role>,
    pub path_rules: Vec<PathRule>,
    pub policy: RepoPolicy,
}

impl Repo {
    pub fn is_protected(&self, ref_name: &str) -> bool {
        ref_name.strip_prefix("heads/").is_some_and(|branch| {
            let patterns = &self.policy.protected_branches;
            branch == self.default_branch
                || (!patterns.is_empty() && matches_any(patterns, ref_name))
        })
    }

    pub fn has_hidden_paths(&self) -> bool {
        self.path_rules.iter().any(|rule| rule.readers.is_some())
    }
}

pub fn main_branch() -> String {
    "main".to_string()
}

operation! {
    "repo.create" Post "/v1/orgs/{org}/repos" "Create a repository"
    struct CreateRepo {
        name: String,
        #[serde(default)]
        description: String,
        #[serde(default)]
        visibility: Visibility,
        #[serde(default = "main_branch")]
        default_branch: String,
    }
    org AdminRepo => Repo
}

operation! {
    "repo.list" Get "/v1/orgs/{org}/repos" "List an organization's repositories that you can read"
    struct ListRepos {
        org: String,
        #[serde(default)]
        after: Option<String>,
        #[serde(default)]
        limit: Option<u32>,
        #[serde(default)]
        #[schemars(description = "Show deleted repositories that can still be restored")]
        deleted: bool,
    }
    TokenScope UseToken => Page<Repo>
}

operation! {
    "repo.get" Get "/v1/repos/{org}/{repo}" "Show a repository and its rules"
    struct GetRepo {}
    repo ReadRepo => Repo
}

operation! {
    "repo.update" Patch "/v1/repos/{org}/{repo}"
    "Rename or archive a repository, or change its description, visibility or default branch"
    struct UpdateRepo {
        #[serde(default)]
        #[schemars(description = "New name; the old one keeps forwarding here")]
        rename: Option<String>,
        #[serde(default)]
        description: Option<String>,
        #[serde(default)]
        visibility: Option<Visibility>,
        #[serde(default)]
        default_branch: Option<String>,
        #[serde(default)]
        archived: Option<bool>,
    }
    repo AdminRepo => Repo
}

operation! {
    "repo.set_policy" Patch "/v1/repos/{org}/{repo}/policy"
    "Change the rules for landing: approvals, required checks, protected branches, merge queue"
    struct SetPolicy { policy: Changes<RepoPolicy> }
    repo AdminRepo => Repo
}

operation! {
    "repo.set_path_rules" Put "/v1/repos/{org}/{repo}/path-rules"
    "Limit who can read or change parts of a repository"
    struct SetPathRules { rules: Vec<PathRule> }
    repo AdminRepo => Repo
}

operation! {
    "collaborator.set" Put "/v1/repos/{org}/{repo}/collaborators/{account}"
    "Give an account a role on one repository, or remove it by leaving out the role"
    struct SetCollaborator {
        account: String,
        #[serde(default)]
        role: Option<Role>,
    }
    repo AdminRepo => Repo
}

operation! {
    "repo.transfer" Post "/v1/repos/{org}/{repo}/transfer"
    "Move a repository to another organization you administer"
    struct TransferRepo { to_org: String }
    repo AdminRepo => Repo
}

operation! {
    "repo.delete" Delete "/v1/repos/{org}/{repo}"
    "Delete a repository; it can be restored for 30 days"
    struct DeleteRepo {}
    repo AdminRepo => Repo
}

operation! {
    "repo.restore" Post "/v1/orgs/{org}/deleted-repos/{repo_id}"
    "Restore a deleted repository"
    struct RestoreRepo {
        repo_id: String,
        #[serde(default)]
        #[schemars(description = "Restore under another name")]
        name: Option<String>,
    }
    org AdminRepo => Repo
}

operation! {
    "repo.fork" Post "/v1/orgs/{org}/forks"
    "Make your own copy of a repository; nothing is duplicated on disk"
    struct ForkRepo {
        from_org: String,
        from_repo: String,
        #[serde(default)]
        name: Option<String>,
    }
    org AdminRepo => Repo
}

operation! {
    "repo.search" Get "/v1/repos" "Find public repositories by name"
    struct SearchRepos {
        #[serde(default)]
        name: String,
        #[serde(default)]
        after: Option<String>,
        #[serde(default)]
        limit: Option<u32>,
    }
    TokenScope UseToken => Page<Repo>
}

impl RepoPolicy {
    pub fn check(&self) -> Result<(), ApiError> {
        check_patterns(&self.protected_branches)?;
        if !(1..=MOST_TOGETHER).contains(&self.queue_batch) {
            return Err(ApiError::Validation(format!(
                "queue_batch must be from 1 to {MOST_TOGETHER}"
            )));
        }
        match self.path_approvals.iter().find(|rule| rule.needed == 0) {
            Some(rule) => Err(ApiError::Validation(format!(
                "the approval rule for '{}' needs at least one approval",
                rule.path
            ))),
            None => Ok(()),
        }
    }
}
