use crate::accounts::AccountView;
use crate::orgs::{Invitation, Org, OrgMembership};
use crate::tokens::TokenRecord;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

operation! {
    "org.delete" Delete "/v1/orgs/{org}"
    "Delete an organization that has no repositories; its name is free again after 30 days"
    struct DeleteOrg {
        #[schemars(description = "The organization's name again, to be sure")]
        confirm: String,
    }
    org AdminOrg => Org
}

operation! {
    "org.administer" Patch "/v1/admin/orgs/{org}"
    "Close an organization to everyone, open it again, or change how much it may keep"
    struct AdministerOrg {
        org: String,
        #[serde(default)]
        #[schemars(description = "Close it, for this reason; its members are told")]
        suspend: Option<String>,
        #[serde(default)]
        #[schemars(description = "Open it again")]
        resume: bool,
        #[serde(default)]
        #[schemars(description = "Most repositories it may have")]
        most_repos: Option<usize>,
        #[serde(default)]
        #[schemars(description = "Most bytes each of its repositories may keep")]
        most_bytes_per_repo: Option<u64>,
    }
    PlatformScope AdminPlatform => Org
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct OrgUsage {
    pub repos: usize,
    pub most_repos: usize,
    pub bytes: u64,
    pub most_bytes_per_repo: u64,
    #[schemars(description = "The largest repositories, with the bytes uploaded to each")]
    pub largest: Vec<RepoUsage>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct RepoUsage {
    pub repo: String,
    pub bytes: u64,
}

operation! {
    "org.usage" Get "/v1/orgs/{org}/usage" "Show how much an organization keeps and may keep"
    struct ShowUsage {}
    org AdminOrg => OrgUsage
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct AccountExport {
    pub account: AccountView,
    pub organizations: Vec<OrgMembership>,
    pub invitations: Vec<Invitation>,
    pub tokens: Vec<TokenRecord>,
    #[schemars(description = "Repositories of your own organization; 'oak export' saves each")]
    pub repositories: Vec<String>,
}

operation! {
    "account.export" Get "/v1/account/export" "Get everything this server keeps about you"
    struct ExportAccount {}
    AccountScope ManageAccount => AccountExport
}

operation! {
    "account.delete" Delete "/v1/account"
    "Delete your account; changes, reviews and comments you wrote keep your account name"
    struct DeleteAccount {
        #[schemars(description = "Your account name again, to be sure")]
        confirm: String,
    }
    AccountScope ManageAccount => AccountView
}
