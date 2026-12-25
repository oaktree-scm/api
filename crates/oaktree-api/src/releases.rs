use crate::operation::Page;
use crate::provenance::SignedStatement;
use oaktree_core::RepoPath;
use oaktree_crypto::{ContentDigests, HybridSignature, ObjectId};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Asset {
    pub blob: ObjectId,
    pub size: u64,
    pub digests: ContentDigests,
    pub content_type: String,
    pub added_by: String,
    pub added_at_ns: i64,
    #[schemars(description = "The run and job that built it, if a trusted one did")]
    pub provenance: Option<SignedStatement>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Manifest {
    pub repo_id: String,
    pub repo: String,
    pub tag: String,
    pub change: ObjectId,
    pub prerelease: bool,
    pub published_by: String,
    pub published_at_ns: i64,
    pub assets: BTreeMap<String, ManifestAsset>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ManifestAsset {
    pub size: u64,
    #[serde(flatten)]
    pub digests: ContentDigests,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Yank {
    pub repo_id: String,
    pub tag: String,
    pub change: ObjectId,
    pub reason: String,
    pub advisory: Option<String>,
    pub replacement: Option<String>,
    pub by: String,
    pub at_ns: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Signed<T> {
    #[serde(flatten)]
    pub content: T,
    pub signature: HybridSignature,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Release {
    pub tag: String,
    pub title: String,
    pub notes: String,
    pub change: ObjectId,
    pub prerelease: bool,
    pub assets: BTreeMap<String, Asset>,
    pub created_by: String,
    pub created_at_ns: i64,
    pub updated_at_ns: i64,
    #[schemars(description = "Signed list of files; present once published")]
    pub published: Option<Signed<Manifest>>,
    #[schemars(description = "Signed notice that nobody should use this any more")]
    pub yanked: Option<Signed<Yank>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Section {
    Features,
    Fixes,
    Performance,
    Other,
}

impl Section {
    pub fn of(summary: &str) -> Self {
        let first = summary
            .split(|c: char| !c.is_ascii_alphabetic())
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        match first.as_str() {
            "feat" | "feature" | "add" | "adds" => Self::Features,
            "fix" | "fixes" | "bug" | "bugfix" | "security" => Self::Fixes,
            "perf" | "performance" => Self::Performance,
            _ => Self::Other,
        }
    }

    pub const fn title(self) -> &'static str {
        match self {
            Self::Features => "Features",
            Self::Fixes => "Fixes",
            Self::Performance => "Performance",
            Self::Other => "Other changes",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct NoteEntry {
    pub change: ObjectId,
    pub summary: String,
    pub author: String,
    pub review: Option<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Contributor {
    pub changes: usize,
    pub sponsor: Option<String>,
    pub models: BTreeSet<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Notes {
    pub since: Option<String>,
    pub path: Option<RepoPath>,
    pub sections: BTreeMap<Section, Vec<NoteEntry>>,
    pub closed_issues: BTreeSet<u64>,
    pub contributors: BTreeMap<String, Contributor>,
    #[schemars(description = "Whether there were more changes than are listed")]
    pub shortened: bool,
    pub text: String,
}

operation! {
    "release.notes" Get "/v1/repos/{org}/{repo}/release-notes"
    "List what changed between two versions, grouped, with the people and agents involved"
    struct WriteNotes {
        revision: String,
        #[serde(default)]
        #[schemars(description = "Tag to compare with; the release before it if left out")]
        since: Option<String>,
        #[serde(default)]
        #[schemars(description = "Only changes under this path")]
        path: Option<RepoPath>,
    }
    repo ReadRepo => Notes
}

operation! {
    "release.create" Post "/v1/repos/{org}/{repo}/releases"
    "Start a draft release; nothing is public until it is published"
    struct CreateRelease {
        #[schemars(description = "Such as 'v1.2.0', or 'tools/cli/v1.2.0' for one part of a repository")]
        tag: String,
        #[serde(default)]
        #[schemars(description = "A branch, tag or change; the default branch if left out")]
        revision: Option<String>,
        #[serde(default)]
        title: Option<String>,
        #[serde(default)]
        #[schemars(description = "Written from the changes if left out")]
        notes: Option<String>,
        #[serde(default)]
        prerelease: bool,
    }
    repo ManageReleases => Release
}

operation! {
    "release.update" Patch "/v1/repos/{org}/{repo}/releases/{tag}"
    "Edit a release's title or notes"
    struct UpdateRelease {
        tag: String,
        #[serde(default)]
        title: Option<String>,
        #[serde(default)]
        notes: Option<String>,
        #[serde(default)]
        #[schemars(description = "Only while it is a draft")]
        prerelease: Option<bool>,
    }
    repo ManageReleases => Release
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(untagged, deny_unknown_fields)]
pub enum AssetSource {
    Uploaded { blob: ObjectId },
    Built { run: u64, job: String, path: RepoPath },
}

operation! {
    "release.add_asset" Put "/v1/repos/{org}/{repo}/release-assets/{name}"
    "Add a file to a draft release: one you uploaded, or one a job built"
    struct AddAsset {
        name: String,
        tag: String,
        from: AssetSource,
        #[serde(default = "plain_bytes")]
        content_type: String,
    }
    repo ManageReleases => Asset
}

pub fn plain_bytes() -> String {
    "application/octet-stream".to_string()
}

operation! {
    "release.remove_asset" Delete "/v1/repos/{org}/{repo}/release-assets/{name}"
    "Take a file out of a draft release"
    struct RemoveAsset {
        name: String,
        tag: String,
    }
    repo ManageReleases => ()
}

operation! {
    "release.publish" Post "/v1/repos/{org}/{repo}/releases/{tag}/publish"
    "Publish a draft: tags the change for good and signs the list of files"
    struct PublishRelease { tag: String }
    repo ManageReleases => Release
}

operation! {
    "release.yank" Post "/v1/repos/{org}/{repo}/releases/{tag}/yank"
    "Warn everyone not to use a published release; its files stay available"
    struct YankRelease {
        tag: String,
        reason: String,
        #[serde(default)]
        #[schemars(description = "Id of a security advisory")]
        advisory: Option<String>,
        #[serde(default)]
        #[schemars(description = "Tag of the release to use instead")]
        replacement: Option<String>,
    }
    repo ManageReleases => Release
}

operation! {
    "release.get" Get "/v1/repos/{org}/{repo}/releases/{tag}"
    "Show a release; 'latest' is the newest one that isn't a prerelease or withdrawn"
    struct GetRelease { tag: String }
    repo ReadRepo => Release
}

operation! {
    "release.list" Get "/v1/repos/{org}/{repo}/releases" "List releases"
    struct ListReleases {
        #[serde(default)]
        after: Option<String>,
        #[serde(default)]
        limit: Option<u32>,
    }
    repo ReadRepo => Page<Release>
}

operation! {
    "release.delete" Delete "/v1/repos/{org}/{repo}/releases/{tag}" "Throw a draft release away"
    struct DeleteRelease { tag: String }
    repo ManageReleases => ()
}
