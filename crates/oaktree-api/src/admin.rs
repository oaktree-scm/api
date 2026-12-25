use crate::archive::TrustedServer;
use crate::audit::{AuditEntry, AuditVerification};
use crate::operation::Page;
use crate::orgs::Member;
use oaktree_crypto::{HybridPublicKey, JwkSet};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct KeySetView {
    pub id: u64,
    pub created_at_ns: i64,
    pub distrusted: bool,
    pub signer: HybridPublicKey,
}

operation! {
    "keys.list" Get "/v1/admin/keys" "List this server's own keys"
    struct ListKeySets {}
    PlatformScope AdminPlatform => Vec<KeySetView>
}

operation! {
    "keys.rotate" Post "/v1/admin/keys"
    "Start using new server keys; every server picks them up within seconds"
    struct RotateKeys {
        #[serde(default)]
        #[schemars(description = "The old keys leaked: reject everything they signed")]
        distrust_older: bool,
    }
    PlatformScope AdminPlatform => u64
}

operation! {
    "server.trust" Put "/v1/admin/trusted-servers"
    "Accept repository archives made by another server"
    struct TrustServer {
        name: String,
        public_key: HybridPublicKey,
    }
    PlatformScope AdminPlatform => TrustedServer
}

operation! {
    "server.distrust" Delete "/v1/admin/trusted-servers/{key_id}"
    "Stop accepting archives made by another server"
    struct DistrustServer { key_id: String }
    PlatformScope AdminPlatform => ()
}

operation! {
    "server.trusted" Get "/v1/admin/trusted-servers" "List the servers whose archives are accepted"
    struct ListTrustedServers {}
    PlatformScope AdminPlatform => Vec<TrustedServer>
}

operation! {
    "org.recover" Post "/v1/admin/orgs/{org}/owner"
    "Give an organization that lost all its owners a new one"
    struct RecoverOrg {
        org: String,
        account: String,
        #[schemars(description = "Recorded where the organization's owners can see it")]
        reason: String,
    }
    PlatformScope AdminPlatform => Member
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ServerInfo {
    pub version: String,
    pub public_url: String,
    pub open_sign_up: bool,
    #[schemars(description = "Keys that sign changes, releases and archives made here")]
    pub signing_keys: Vec<HybridPublicKey>,
    #[schemars(description = "Keys that sign identity tokens for jobs")]
    pub token_keys: JwkSet,
}

public_operation! {
    "server.info" Get "/v1/server" "Show this server's version and public keys"
    struct ShowServer {}
    => ServerInfo
}

macro_rules! audit_operations {
    ($list:literal $verify:literal $path:literal $verify_path:literal
     $list_op:ident $verify_op:ident $scope:ident $action:ident) => {
        operation! {
            $list Get $path "See who did what, oldest first"
            struct $list_op {
                #[serde(default)]
                after: Option<String>,
                #[serde(default)]
                limit: Option<u32>,
            }
            $scope $action => Page<AuditEntry>
        }

        operation! {
            $verify Get $verify_path "Check that nobody changed or removed audit entries"
            struct $verify_op {}
            $scope $action => AuditVerification
        }
    };
}

audit_operations! {
    "audit.repo" "audit.verify_repo"
    "/v1/repos/{org}/{repo}/audit" "/v1/repos/{org}/{repo}/audit/verification"
    RepoAudit VerifyRepoAudit repo ReadAudit
}

audit_operations! {
    "audit.org" "audit.verify_org"
    "/v1/orgs/{org}/audit" "/v1/orgs/{org}/audit/verification"
    OrgAudit VerifyOrgAudit org ReadAudit
}

audit_operations! {
    "audit.platform" "audit.verify_platform"
    "/v1/admin/audit" "/v1/admin/audit/verification"
    PlatformAudit VerifyPlatformAudit PlatformScope AdminPlatform
}
