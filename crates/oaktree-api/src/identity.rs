use crate::ApiError;
use crate::permissions::Permissions;
use oaktree_core::{ContributorRole, RepoPath};
use oaktree_crypto::{HybridPublicKey, fill_random};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Subject {
    Account { id: String },
    Fleet { org_id: String, slug: String },
    Installation { id: String },
    Federated { policy_id: String, name: String },
    Runner { id: String },
    Job(JobIdentity),
    Anonymous { peer: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct JobIdentity {
    pub repo_id: String,
    pub run: u64,
    pub job: String,
    pub trusted: bool,
}

impl JobIdentity {
    pub fn key(&self) -> String {
        format!("job:{}/{}/{}", self.repo_id, self.run, self.job)
    }
}

impl Subject {
    pub fn key(&self) -> String {
        match self {
            Self::Account { id } => format!("account:{id}"),
            Self::Fleet { org_id, slug } => format!("fleet:{org_id}/{slug}"),
            Self::Installation { id } => format!("installation:{id}"),
            Self::Federated { policy_id, .. } => format!("federation:{policy_id}"),
            Self::Runner { id } => format!("runner:{id}"),
            Self::Job(job) => job.key(),
            Self::Anonymous { peer } => format!("anonymous:{peer}"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AgentPassport {
    pub parent: String,
    pub depth: u8,
    pub max_depth: u8,
    pub role: ContributorRole,
    pub model_id: Option<String>,
    pub harness_id: Option<String>,
    pub signing_key: Option<HybridPublicKey>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Narrowing {
    #[serde(default)]
    pub org_id: Option<String>,
    #[serde(default)]
    pub repo_id: Option<String>,
    #[serde(default)]
    pub permissions: Permissions,
    #[serde(default)]
    pub write_paths: Vec<RepoPath>,
}

pub fn random_id() -> Result<String, ApiError> {
    let mut raw = [0u8; 16];
    fill_random(&mut raw)?;
    Ok(hex::encode(raw))
}

impl Narrowing {
    pub fn unrestricted(permissions: Permissions) -> Self {
        Self {
            permissions,
            ..Self::default()
        }
    }
}
