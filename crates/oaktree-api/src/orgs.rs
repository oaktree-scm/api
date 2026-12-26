use crate::ApiError;
use crate::clock::Ttl;
use crate::operation::{Changes, Page};
use crate::permissions::Permissions;
use crate::tokens::IssuedToken;
use oaktree_core::RepoPath;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Member,
    Read,
    Triage,
    Write,
    Maintainer,
    Owner,
}

impl Role {
    pub const ALL: [Self; 6] =
        [Self::Member, Self::Read, Self::Triage, Self::Write, Self::Maintainer, Self::Owner];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Member => "member",
            Self::Read => "read",
            Self::Triage => "triage",
            Self::Write => "write",
            Self::Maintainer => "maintainer",
            Self::Owner => "owner",
        }
    }

    pub const fn permissions(self) -> Permissions {
        const MEMBER: Permissions = Permissions::READ_ORG;
        const READ: Permissions = MEMBER
            .union(Permissions::READ_REPO)
            .union(Permissions::READ_ARTIFACTS);
        const TRIAGE: Permissions = READ
            .union(Permissions::ISSUES)
            .union(Permissions::TRIAGE)
            .union(Permissions::UPLOAD)
            .union(Permissions::REVIEW);
        const WRITE: Permissions = TRIAGE
            .union(Permissions::WRITE_REPO)
            .union(Permissions::LAND)
            .union(Permissions::APPROVE)
            .union(Permissions::PIPELINES)
            .union(Permissions::EXPERIMENTS)
            .union(Permissions::WRITE_ARTIFACTS);
        const MAINTAINER: Permissions = WRITE
            .union(Permissions::ADMIN_REPO)
            .union(Permissions::SECRETS)
            .union(Permissions::RELEASES)
            .union(Permissions::DEPLOYMENTS)
            .union(Permissions::WEBHOOKS)
            .union(Permissions::READ_AUDIT);
        const OWNER: Permissions = MAINTAINER
            .union(Permissions::ADMIN_ORG)
            .union(Permissions::APPS);
        match self {
            Self::Member => MEMBER,
            Self::Read => READ,
            Self::Triage => TRIAGE,
            Self::Write => WRITE,
            Self::Maintainer => MAINTAINER,
            Self::Owner => OWNER,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AgentPolicy {
    pub max_depth: u8,
    #[serde(default)]
    pub allowed_models: Vec<String>,
    pub ceiling: Permissions,
    #[serde(default)]
    #[schemars(description = "An agent's approval counts; otherwise only a person's does")]
    pub approvals_count: bool,
    #[schemars(description = "An agent can't approve for the person it works for")]
    pub approvals_need_other_sponsor: bool,
    pub fenced_paths_need_person: bool,
}

impl Default for AgentPolicy {
    fn default() -> Self {
        Self {
            max_depth: 4,
            allowed_models: Vec::new(),
            ceiling: Role::Write
                .permissions()
                .union(Permissions::RELEASES)
                .union(Permissions::DEPLOYMENTS),
            approvals_count: false,
            approvals_need_other_sponsor: true,
            fenced_paths_need_person: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Org {
    pub id: String,
    pub slug: String,
    pub display_name: String,
    pub personal: bool,
    pub created_by: String,
    pub created_at_ns: i64,
    pub agent_policy: AgentPolicy,
    #[serde(default)]
    #[schemars(description = "Operations that one person can't do alone")]
    pub second_person: BTreeSet<String>,
    #[serde(default)]
    pub quota: Quota,
    #[serde(default)]
    pub closed: Option<Closed>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct Quota {
    pub most_repos: Option<usize>,
    pub most_bytes_per_repo: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Closed {
    pub at_ns: i64,
    pub reason: String,
}

impl Org {
    pub fn check_open(&self) -> Result<(), ApiError> {
        match &self.closed {
            None => Ok(()),
            Some(closed) => Err(ApiError::NotFound(format!(
                "organization {} is closed: {}",
                self.slug, closed.reason
            ))),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Member {
    pub account: String,
    pub role: Role,
    pub added_by: String,
    pub added_at_ns: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Invitation {
    pub org_id: String,
    pub org: String,
    pub account: String,
    pub role: Role,
    pub invited_by: String,
    pub invited_at_ns: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Team {
    pub slug: String,
    pub description: String,
    pub members: BTreeSet<String>,
    pub repos: BTreeMap<String, Role>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Fleet {
    pub slug: String,
    pub team: String,
    pub repo_ids: Option<BTreeSet<String>>,
    pub write_paths: Vec<RepoPath>,
    pub quarantined: bool,
    pub quarantine_reason: Option<String>,
    pub created_at_ns: i64,
}

operation! {
    "org.create" Post "/v1/orgs" "Create an organization that you own"
    struct CreateOrg {
        slug: String,
        #[serde(default)]
        display_name: Option<String>,
    }
    AccountScope ManageAccount => Org
}

operation! {
    "org.list" Get "/v1/orgs" "List the organizations you belong to"
    struct ListOrgs {
        #[serde(default)]
        after: Option<String>,
        #[serde(default)]
        limit: Option<u32>,
    }
    AccountScope UseAccount => Page<OrgMembership>
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct OrgMembership {
    pub org: Org,
    pub role: Role,
}

operation! {
    "org.get" Get "/v1/orgs/{org}" "Show an organization"
    struct GetOrg {}
    org ReadOrg => Org
}

operation! {
    "org.update" Patch "/v1/orgs/{org}" "Rename an organization or change its agent rules"
    struct UpdateOrg {
        #[serde(default)]
        #[schemars(description = "New name; the old one keeps forwarding here")]
        rename: Option<String>,
        #[serde(default)]
        display_name: Option<String>,
        #[serde(default)]
        agent_policy: Option<Changes<AgentPolicy>>,
        #[serde(default)]
        #[schemars(description = "Operations that need a second person, such as 'repo.set_policy'")]
        second_person: Option<BTreeSet<String>>,
    }
    org AdminOrg => Org
}

operation! {
    "member.list" Get "/v1/orgs/{org}/members" "List members"
    struct ListMembers {
        #[serde(default)]
        after: Option<String>,
        #[serde(default)]
        limit: Option<u32>,
    }
    org ReadOrg => Page<Member>
}

operation! {
    "member.set" Put "/v1/orgs/{org}/members/{account}"
    "Change a member's role, or invite an account that isn't a member yet"
    struct SetMember {
        account: String,
        role: Role,
    }
    org AdminOrg => MemberChange
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum MemberChange {
    Changed(Member),
    Invited(Invitation),
}

operation! {
    "member.remove" Delete "/v1/orgs/{org}/members/{account}"
    "Remove a member and their team memberships"
    struct RemoveMember { account: String }
    org AdminOrg => Member
}

operation! {
    "org.leave" Post "/v1/orgs/{org}/leave" "Leave an organization"
    struct LeaveOrg {}
    org ReadOrg => Member
}

operation! {
    "invitation.list" Get "/v1/invitations" "List your open invitations"
    struct ListInvitations {
        #[serde(default)]
        after: Option<String>,
        #[serde(default)]
        limit: Option<u32>,
    }
    AccountScope UseAccount => Page<Invitation>
}

operation! {
    "invitation.answer" Post "/v1/invitations/{from}"
    "Join an organization that invited you, or decline"
    struct AnswerInvitation {
        #[schemars(description = "The organization that invited you")]
        from: String,
        #[serde(default = "yes")]
        #[schemars(description = "'--accept false' declines")]
        accept: bool,
    }
    AccountScope ManageAccount => Option<Member>
}

fn yes() -> bool {
    true
}

operation! {
    "invitation.pending" Get "/v1/orgs/{org}/invitations"
    "List who was invited to an organization and has not answered"
    struct PendingInvitations {
        #[serde(default)]
        after: Option<String>,
        #[serde(default)]
        limit: Option<u32>,
    }
    org ReadOrg => Page<Invitation>
}

operation! {
    "invitation.withdraw" Delete "/v1/orgs/{org}/invitations/{account}" "Take an invitation back"
    struct WithdrawInvitation { account: String }
    org AdminOrg => ()
}

operation! {
    "team.set" Put "/v1/orgs/{org}/teams/{slug}"
    "Create or replace a team, its members, and its role on repositories"
    struct SetTeam {
        slug: String,
        #[serde(default)]
        description: String,
        members: BTreeSet<String>,
        #[serde(default)]
        #[schemars(description = "Role by repository name")]
        repos: BTreeMap<String, Role>,
    }
    org AdminOrg => Team
}

operation! {
    "team.list" Get "/v1/orgs/{org}/teams" "List teams"
    struct ListTeams {
        #[serde(default)]
        after: Option<String>,
        #[serde(default)]
        limit: Option<u32>,
    }
    org ReadOrg => Page<Team>
}

operation! {
    "team.delete" Delete "/v1/orgs/{org}/teams/{slug}" "Delete a team"
    struct DeleteTeam { slug: String }
    org AdminOrg => Team
}

operation! {
    "fleet.set" Put "/v1/orgs/{org}/fleets/{slug}"
    "Create or change an agent fleet that a team answers for"
    struct SetFleet {
        slug: String,
        team: String,
        #[serde(default)]
        #[schemars(description = "Repositories the fleet may use; leave out for all")]
        repos: Option<BTreeSet<String>>,
        #[serde(default)]
        write_paths: Vec<RepoPath>,
        #[serde(default)]
        #[schemars(description = "Stop every agent in the fleet, giving the reason")]
        quarantine: Option<String>,
    }
    org AdminOrg => Fleet
}

operation! {
    "fleet.list" Get "/v1/orgs/{org}/fleets" "List agent fleets"
    struct ListFleets {
        #[serde(default)]
        after: Option<String>,
        #[serde(default)]
        limit: Option<u32>,
    }
    org ReadOrg => Page<Fleet>
}

operation! {
    "fleet.token" Post "/v1/orgs/{org}/fleets/{slug}/tokens"
    "Create a token for a fleet's lead agent"
    struct CreateFleetToken {
        slug: String,
        agent: crate::tokens::AgentSpec,
        #[serde(default = "one_hour")]
        ttl_seconds: Ttl,
        #[serde(default)]
        bound_key: Option<oaktree_crypto::HybridPublicKey>,
    }
    org ReadOrg => IssuedToken, Secret
}

fn one_hour() -> Ttl {
    Ttl::hours(1)
}
