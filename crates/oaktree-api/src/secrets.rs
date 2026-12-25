use crate::operation::Page;
use oaktree_crypto::SealedEnvelope;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SecretInfo {
    pub name: String,
    pub environment: Option<String>,
    pub branches: Vec<String>,
    pub repo_ids: Option<BTreeSet<String>>,
    pub hosts: BTreeSet<String>,
    pub set_by: String,
    pub set_at_ns: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SealedSecret {
    pub name: String,
    pub envelope: SealedEnvelope,
}

pub fn job_secret_context(repo_id: &str, lease: &str, name: &str) -> Vec<u8> {
    format!("oaktree.job.secret.v1:{repo_id}:{lease}:{name}").into_bytes()
}

operation! {
    "secret.set" Put "/v1/repos/{org}/{repo}/secrets/{name}"
    "Store a secret for jobs; its value can never be read back"
    struct SetSecret {
        name: String,
        value: String,
        #[serde(default)]
        #[schemars(description = "Only for deployments to this environment")]
        environment: Option<String>,
        #[serde(default)]
        #[schemars(description = "Only for changes that landed on these branches")]
        branches: Vec<String>,
        #[serde(default)]
        #[schemars(description = "Hosts that 'secret call' may send it to")]
        hosts: BTreeSet<String>,
    }
    repo ManageSecrets => SecretInfo, Secret
}

operation! {
    "secret.list" Get "/v1/repos/{org}/{repo}/secrets" "List secret names and who may use them"
    struct ListSecrets {
        #[serde(default)]
        after: Option<String>,
        #[serde(default)]
        limit: Option<u32>,
    }
    repo ManageSecrets => Page<SecretInfo>
}

operation! {
    "secret.delete" Delete "/v1/repos/{org}/{repo}/secrets/{name}" "Delete a secret"
    struct DeleteSecret { name: String }
    repo ManageSecrets => ()
}

operation! {
    "org_secret.set" Put "/v1/orgs/{org}/secrets/{name}"
    "Store a secret for several repositories of an organization"
    struct SetOrgSecret {
        name: String,
        value: String,
        #[serde(default)]
        #[schemars(description = "Repositories that may use it; leave out for all")]
        repos: Option<BTreeSet<String>>,
        #[serde(default)]
        environment: Option<String>,
        #[serde(default)]
        branches: Vec<String>,
        #[serde(default)]
        hosts: BTreeSet<String>,
    }
    org AdminOrg => SecretInfo, Secret
}

operation! {
    "org_secret.list" Get "/v1/orgs/{org}/secrets" "List an organization's secrets"
    struct ListOrgSecrets {
        #[serde(default)]
        after: Option<String>,
        #[serde(default)]
        limit: Option<u32>,
    }
    org AdminOrg => Page<SecretInfo>
}

operation! {
    "org_secret.delete" Delete "/v1/orgs/{org}/secrets/{name}" "Delete an organization's secret"
    struct DeleteOrgSecret { name: String }
    org AdminOrg => ()
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct CallResult {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

operation! {
    "secret.call" Post "/v1/repos/{org}/{repo}/secrets/{name}/call"
    "Call an approved web address with a secret, without ever seeing the secret"
    struct CallWithSecret {
        name: String,
        url: String,
        #[serde(default = "get")]
        method: String,
        #[serde(default = "authorization")]
        #[schemars(description = "The header that carries the secret")]
        header: String,
        #[serde(default = "bearer")]
        #[schemars(description = "Text put before the secret in that header")]
        prefix: String,
        #[serde(default)]
        headers: BTreeMap<String, String>,
        #[serde(default)]
        body: String,
    }
    repo WriteRepo => CallResult, ByItself
}

pub fn get() -> String {
    "GET".to_string()
}

pub fn authorization() -> String {
    "authorization".to_string()
}

pub fn bearer() -> String {
    "Bearer ".to_string()
}
