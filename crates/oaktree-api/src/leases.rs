use crate::clock::Ttl;
use crate::operation::Page;
use oaktree_core::RepoPath;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Lease {
    pub id: String,
    pub holder: String,
    pub sponsor: String,
    pub paths: Vec<RepoPath>,
    pub exclusive: bool,
    pub objective: String,
    pub taken_at_ns: i64,
    pub expires_at_ns: i64,
}

operation! {
    "lease.take" Post "/v1/repos/{org}/{repo}/leases"
    "Tell others you are working on some paths, or keep others from landing there"
    struct TakeLease {
        paths: Vec<RepoPath>,
        objective: String,
        #[serde(default)]
        exclusive: bool,
        #[serde(default = "one_hour")]
        ttl_seconds: Ttl,
    }
    repo WriteRepo => Lease
}

pub fn one_hour() -> Ttl {
    Ttl::hours(1)
}

operation! {
    "lease.renew" Post "/v1/repos/{org}/{repo}/leases/{id}" "Extend a lease you hold"
    struct RenewLease {
        id: String,
        #[serde(default = "one_hour")]
        ttl_seconds: Ttl,
    }
    repo WriteRepo => Lease
}

operation! {
    "lease.release" Delete "/v1/repos/{org}/{repo}/leases/{id}"
    "Give up a lease; its sponsor and administrators can end it too"
    struct ReleaseLease { id: String }
    repo WriteRepo => Lease
}

operation! {
    "lease.list" Get "/v1/repos/{org}/{repo}/leases" "See who is working where"
    struct ListLeases {
        #[serde(default)]
        after: Option<String>,
        #[serde(default)]
        limit: Option<u32>,
    }
    repo ReadRepo => Page<Lease>
}
