use crate::landing::LandReport;
use oaktree_core::RepoPath;
use oaktree_crypto::ObjectId;
use oaktree_merge::PathConflict;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum EditReport {
    Created {
        changes: Vec<ObjectId>,
        landing: Option<Box<LandReport>>,
    },
    Conflicted {
        conflicts: Vec<PathConflict>,
    },
    NothingToDo,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "do", rename_all = "snake_case", deny_unknown_fields)]
pub enum FileEdit {
    Write {
        path: RepoPath,
        content: String,
        #[serde(default)]
        #[schemars(description = "Set when the content is base64 instead of plain text")]
        base64: bool,
        #[serde(default)]
        executable: Option<bool>,
    },
    Replace {
        path: RepoPath,
        #[schemars(description = "Text that appears exactly once in the file")]
        old: String,
        new: String,
    },
    Move {
        from: RepoPath,
        to: RepoPath,
    },
    Copy {
        from: RepoPath,
        to: RepoPath,
    },
    Delete {
        path: RepoPath,
    },
}

operation! {
    "change.commit" Post "/v1/repos/{org}/{repo}/commits"
    "Make a change without a working copy; land it or put it in a review"
    struct CommitFiles {
        message: String,
        edits: Vec<FileEdit>,
        #[serde(default)]
        #[schemars(description = "The default branch if left out")]
        branch: Option<String>,
        #[serde(default)]
        #[schemars(description = "Build on this change instead of the branch's newest one")]
        base: Option<ObjectId>,
        #[serde(default)]
        #[schemars(description = "Land it right away")]
        land: bool,
    }
    repo WriteRepo => EditReport, ByItself
}

operation! {
    "change.revert" Post "/v1/repos/{org}/{repo}/reverts"
    "Undo an earlier change on a branch with a new change"
    struct RevertChange {
        change: String,
        #[serde(default)]
        branch: Option<String>,
        #[serde(default)]
        message: Option<String>,
        #[serde(default)]
        land: bool,
    }
    repo WriteRepo => EditReport, ByItself
}

operation! {
    "change.pick" Post "/v1/repos/{org}/{repo}/picks"
    "Apply an existing change to another branch"
    struct PickChange {
        change: String,
        branch: String,
        #[serde(default)]
        land: bool,
    }
    repo WriteRepo => EditReport, ByItself
}

operation! {
    "change.merge" Post "/v1/repos/{org}/{repo}/merges" "Merge one branch or change into a branch"
    struct MergeChange {
        from: String,
        into: String,
        #[serde(default)]
        message: Option<String>,
        #[serde(default)]
        land: bool,
    }
    repo WriteRepo => EditReport, ByItself
}

operation! {
    "change.rebase" Post "/v1/repos/{org}/{repo}/rebases"
    "Rebuild uploaded changes on top of a branch, keeping their authors"
    struct RebaseChanges {
        #[schemars(description = "Change ids, oldest first")]
        changes: Vec<ObjectId>,
        #[serde(default)]
        onto: Option<String>,
    }
    repo WriteRepo => EditReport, ByItself
}
