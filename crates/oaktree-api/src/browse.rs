use crate::operation::Page;
use oaktree_core::{Changeset, DiffHunk, FileMode, RepoPath};
use oaktree_crypto::ObjectId;
use oaktree_derive::{BlameArtifact, CodeSearchHit, Copied};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileStatus {
    Added,
    Modified,
    Deleted,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileDiff {
    pub path: RepoPath,
    pub status: FileStatus,
    pub old_blob: Option<ObjectId>,
    pub new_blob: Option<ObjectId>,
    pub old_mode: Option<FileMode>,
    pub new_mode: Option<FileMode>,
    pub binary_or_large: bool,
    #[serde(default)]
    pub copied: Option<Copied>,
    pub hunks: Vec<DiffHunk>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangeDetail {
    pub id: ObjectId,
    pub tree: ObjectId,
    pub change: Changeset,
}

operation! {
    "change.get" Get "/v1/repos/{org}/{repo}/changes/{revision}" "Show one change"
    struct GetChange { revision: String }
    repo ReadRepo => ChangeDetail
}

operation! {
    "change.diff" Get "/v1/repos/{org}/{repo}/diff" "Compare two revisions"
    struct DiffRevisions {
        #[serde(default)]
        #[schemars(description = "Where to start; the parent of 'to' if left out")]
        from: Option<String>,
        to: String,
        #[serde(default)]
        paths: Vec<RepoPath>,
    }
    repo ReadRepo => Vec<FileDiff>
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TreeItem {
    Directory { name: String, tree: ObjectId },
    File { name: String, blob: ObjectId, mode: FileMode, size: u64 },
}

operation! {
    "tree.list" Get "/v1/repos/{org}/{repo}/tree" "List a directory at a revision"
    struct ListTree {
        revision: String,
        #[serde(default)]
        path: Option<RepoPath>,
    }
    repo ReadRepo => Vec<TreeItem>
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileContent {
    pub blob: ObjectId,
    pub mode: FileMode,
    pub size: u64,
    pub text: Option<String>,
    pub base64: Option<String>,
}

operation! {
    "file.read" Get "/v1/repos/{org}/{repo}/file" "Read a file at a revision"
    struct ReadFile {
        revision: String,
        path: RepoPath,
    }
    repo ReadRepo => FileContent
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntry {
    pub id: ObjectId,
    pub parents: Vec<ObjectId>,
    pub author: String,
    pub message: String,
    pub timestamp_ns: i64,
    pub files: usize,
}

operation! {
    "change.log" Get "/v1/repos/{org}/{repo}/log"
    "List changes, newest first, for the repository or one path"
    struct ShowLog {
        revision: String,
        #[serde(default)]
        path: Option<RepoPath>,
        #[serde(default)]
        #[schemars(description = "Continue with the file this path was copied or moved from")]
        follow: bool,
        #[serde(default)]
        #[schemars(description = "Continue from the 'next' of the previous page")]
        after: Option<String>,
        #[serde(default)]
        limit: Option<u32>,
    }
    repo ReadRepo => Page<LogEntry>
}

operation! {
    "file.blame" Get "/v1/repos/{org}/{repo}/blame" "Show who last changed each line of a file"
    struct BlameFile {
        revision: String,
        path: RepoPath,
    }
    repo ReadRepo => BlameArtifact
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FoundFile {
    pub path: RepoPath,
    pub blob: ObjectId,
    pub size: u64,
}

operation! {
    "file.find" Get "/v1/repos/{org}/{repo}/files" "Find files by their path at a revision"
    struct FindFiles {
        #[schemars(description = "Part of a path in any case, or a pattern such as 'src/**/*.rs'")]
        query: String,
        #[serde(default = "default_branch")]
        revision: String,
        #[serde(default)]
        limit: Option<u32>,
    }
    repo ReadRepo => Vec<FoundFile>
}

operation! {
    "code.search" Get "/v1/repos/{org}/{repo}/search" "Search file contents at a revision"
    struct SearchCode {
        query: String,
        #[serde(default = "default_branch")]
        revision: String,
        #[serde(default)]
        path: Option<RepoPath>,
        #[serde(default)]
        limit: Option<u32>,
    }
    repo ReadRepo => Vec<CodeSearchHit>
}

pub fn default_branch() -> String {
    "main".to_string()
}
