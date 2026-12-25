use crate::clock::Ttl;
use crate::permissions::Permissions;
use crate::tokens::IssuedToken;
use oaktree_core::RepoPath;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const LONGEST_TOKEN: Ttl = Ttl::hours(1);

operation! {
    "federation.set" Put "/v1/orgs/{org}/federation"
    "Trust workloads that another system vouches for, without giving them a password"
    struct SetFederation {
        #[serde(default)]
        #[schemars(description = "The rule to change; leave out to add one")]
        id: Option<String>,
        #[schemars(description = "Address of the OpenID Connect issuer")]
        issuer: String,
        audience: String,
        #[schemars(description = "Who is trusted, such as 'repo:acme/app:*'")]
        subject: String,
        #[serde(default)]
        required_claims: BTreeMap<String, String>,
        #[serde(default)]
        repo: Option<String>,
        permissions: Permissions,
        #[serde(default)]
        write_paths: Vec<RepoPath>,
    }
    org AdminOrg => FederationPolicy
}

operation! {
    "federation.list" Get "/v1/orgs/{org}/federation" "List trusted outside workloads"
    struct ListFederation {}
    org AdminOrg => Vec<FederationPolicy>
}

operation! {
    "federation.remove" Delete "/v1/orgs/{org}/federation/{id}"
    "Stop trusting an outside workload"
    struct RemoveFederation { id: String }
    org AdminOrg => ()
}

pub fn one_hour() -> Ttl {
    LONGEST_TOKEN
}

public_operation! {
    "federation.sign_in" Post "/v1/workload-tokens"
    "Exchange an identity token from another system for a token here"
    struct SignInWorkload {
        #[schemars(description = "Id of the rule that trusts this workload")]
        rule: String,
        identity_token: String,
        #[serde(default = "one_hour")]
        ttl_seconds: Ttl,
    }
    => IssuedToken
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct FederationPolicy {
    pub id: String,
    pub org_id: String,
    pub issuer: String,
    pub audience: String,
    pub subject_pattern: String,
    #[serde(default)]
    pub required_claims: BTreeMap<String, String>,
    pub repo_id: Option<String>,
    pub permissions: Permissions,
    #[serde(default)]
    pub write_paths: Vec<RepoPath>,
    pub longest_token: Ttl,
}
