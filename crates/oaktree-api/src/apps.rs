use crate::ApiError;
use crate::accounts::KeyProof;
use crate::clock::Ttl;
use crate::operation::Page;
use crate::permissions::Permissions;
use crate::tokens::IssuedToken;
use oaktree_core::RepoPath;
use oaktree_crypto::HybridKeypair;
use oaktree_crypto::HybridPublicKey;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

operation! {
    "app.set" Put "/v1/orgs/{org}/apps"
    "Create or change an app that other organizations can install"
    struct SetApp {
        #[serde(default)]
        #[schemars(description = "The app to change; leave out to create one")]
        id: Option<String>,
        display_name: String,
        #[schemars(description = "Keys the app proves itself with; removing one ends its tokens")]
        public_keys: Vec<HybridPublicKey>,
        #[schemars(description = "The most an installation can allow it")]
        permissions: Permissions,
    }
    org ManageApps => App
}

operation! {
    "app.list" Get "/v1/orgs/{org}/apps" "List the apps an organization owns"
    struct ListApps {
        #[serde(default)]
        after: Option<String>,
        #[serde(default)]
        limit: Option<u32>,
    }
    org ManageApps => Page<App>
}

operation! {
    "app.delete" Delete "/v1/orgs/{org}/apps/{id}" "Delete an app and end all its tokens"
    struct DeleteApp { id: String }
    org ManageApps => ()
}

operation! {
    "installation.set" Put "/v1/orgs/{org}/installations"
    "Install an app, or change what an installed app may do"
    struct SetInstallation {
        app: String,
        permissions: Permissions,
        #[serde(default)]
        #[schemars(description = "Repositories it may use; leave out for all")]
        repos: Option<BTreeSet<String>>,
        #[serde(default)]
        #[schemars(description = "Paths it may change; any if left out")]
        write_paths: Vec<RepoPath>,
        #[serde(default)]
        suspended: bool,
    }
    org AdminOrg => Installation
}

operation! {
    "installation.list" Get "/v1/orgs/{org}/installations" "List installed apps"
    struct ListInstallations {}
    org ReadOrg => Vec<Installation>
}

operation! {
    "installation.remove" Delete "/v1/orgs/{org}/installations/{id}"
    "Uninstall an app and end its tokens here"
    struct RemoveInstallation { id: String }
    org AdminOrg => ()
}

fn one_hour() -> Ttl {
    Ttl::hours(1)
}

public_operation! {
    "app.sign_in" Post "/v1/app-tokens"
    "Get a token for an installed app, using proof made with the app's key"
    struct SignInApp {
        proof: KeyProof,
        #[serde(default)]
        #[schemars(description = "Only this repository of the organization")]
        repo: Option<String>,
        #[serde(default = "one_hour")]
        ttl_seconds: Ttl,
    }
    => IssuedToken
}

operation! {
    "app.act_for_me" Post "/v1/app-tokens/on-behalf"
    "Let an installed app act for you, limited to what both of you may do"
    struct ActForMe {
        proof: KeyProof,
        #[serde(default)]
        repo: Option<String>,
        #[serde(default = "one_hour")]
        ttl_seconds: Ttl,
    }
    TokenScope UseToken => IssuedToken, Secret
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct App {
    pub id: String,
    pub owner_org_id: String,
    pub display_name: String,
    pub public_keys: Vec<HybridPublicKey>,
    pub requested_permissions: Permissions,
    pub created_at_ns: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Installation {
    pub id: String,
    pub app_id: String,
    pub org_id: String,
    pub repo_ids: Option<Vec<String>>,
    pub write_paths: Vec<RepoPath>,
    pub permissions: Permissions,
    pub suspended: bool,
    pub created_at_ns: i64,
}

impl Installation {
    pub fn covers_repo(&self, repo_id: &str) -> bool {
        self.repo_ids
            .as_ref()
            .is_none_or(|ids| ids.iter().any(|id| id == repo_id))
    }
}

pub const APP_DOMAIN: &[u8] = b"oaktree.app.installation.v2";

pub fn prove_installation(
    app_key: &HybridKeypair,
    installation_id: &str,
    now_ns: i64,
) -> Result<KeyProof, ApiError> {
    KeyProof::sign(APP_DOMAIN, installation_id, app_key, now_ns)
}
