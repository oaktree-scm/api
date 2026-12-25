use crate::operation::{Operation, PublicOperation, Spec};
use crate::permissions::Action;
use crate::scope::Scope;
use schemars::Schema;
use serde_json::Value;
use std::sync::LazyLock;

#[macro_export]
macro_rules! every_operation {
    ($each:ident) => {
        $each! {
            anyone accounts::Register,
            anyone accounts::Recover,
            anyone accounts::SignIn,
            anyone accounts::StartDevice,
            anyone accounts::FinishDevice,
            signed_in accounts::ShowAccount,
            signed_in accounts::GetAccount,
            signed_in accounts::ListAccounts,
            signed_in accounts::UpdateAccount,
            signed_in accounts::AdministerAccount,
            signed_in accounts::InviteAccount,
            signed_in accounts::SignOutEverywhere,
            signed_in accounts::AddKey,
            signed_in accounts::RemoveKey,
            signed_in accounts::ApproveDevice,
            signed_in accounts::CreateToken,
            signed_in accounts::AskForProofKey,
            signed_in accounts::ListTokens,
            signed_in accounts::RevokeToken,
            signed_in accounts::CreateServiceAccount,
            signed_in accounts::RemoveServiceAccount,
            signed_in closing::ExportAccount,
            signed_in closing::DeleteAccount,
            signed_in closing::DeleteOrg,
            signed_in closing::ShowUsage,
            signed_in closing::AdministerOrg,
            signed_in orgs::CreateOrg,
            signed_in orgs::ListOrgs,
            signed_in orgs::GetOrg,
            signed_in orgs::UpdateOrg,
            signed_in orgs::LeaveOrg,
            signed_in orgs::ListMembers,
            signed_in orgs::SetMember,
            signed_in orgs::RemoveMember,
            signed_in orgs::ListInvitations,
            signed_in orgs::AnswerInvitation,
            signed_in orgs::PendingInvitations,
            signed_in orgs::WithdrawInvitation,
            signed_in orgs::SetTeam,
            signed_in orgs::ListTeams,
            signed_in orgs::DeleteTeam,
            signed_in orgs::SetFleet,
            signed_in orgs::ListFleets,
            signed_in orgs::CreateFleetToken,
            signed_in repos::CreateRepo,
            signed_in repos::ListRepos,
            signed_in repos::SearchRepos,
            signed_in repos::GetRepo,
            signed_in repos::UpdateRepo,
            signed_in repos::SetPolicy,
            signed_in repos::SetPathRules,
            signed_in repos::SetCollaborator,
            signed_in repos::TransferRepo,
            signed_in repos::DeleteRepo,
            signed_in repos::RestoreRepo,
            signed_in repos::ForkRepo,
            signed_in refs::ListRefs,
            signed_in refs::ResolveRevision,
            signed_in refs::SetRef,
            signed_in refs::RefHistory,
            signed_in browse::GetChange,
            signed_in browse::DiffRevisions,
            signed_in browse::ListTree,
            signed_in browse::ReadFile,
            signed_in browse::ShowLog,
            signed_in browse::BlameFile,
            signed_in browse::SearchCode,
            signed_in browse::FindFiles,
            signed_in landing::LandChanges,
            signed_in landing::ListContributions,
            signed_in reviews::CreateReview,
            signed_in reviews::UpdateReview,
            signed_in reviews::GetReview,
            signed_in reviews::ListReviews,
            signed_in reviews::DiffReview,
            signed_in reviews::CommentOnReview,
            signed_in reviews::ResolveComment,
            signed_in reviews::ListReviewComments,
            signed_in reviews::GiveVerdict,
            signed_in reviews::LandReview,
            signed_in merge_queue::QueueReview,
            signed_in merge_queue::UnqueueReview,
            signed_in merge_queue::ShowQueue,
            signed_in issues::CreateIssue,
            signed_in issues::GetIssue,
            signed_in issues::ListIssues,
            signed_in issues::UpdateIssue,
            signed_in issues::CommentOnIssue,
            signed_in issues::EditIssueComment,
            signed_in issues::ListIssueComments,
            signed_in issues::SetCampaign,
            signed_in issues::ListCampaigns,
            signed_in leases::TakeLease,
            signed_in leases::RenewLease,
            signed_in leases::ReleaseLease,
            signed_in leases::ListLeases,
            signed_in edits::CommitFiles,
            signed_in edits::RevertChange,
            signed_in edits::PickChange,
            signed_in edits::MergeChange,
            signed_in edits::RebaseChanges,
            signed_in pipelines::ShowPipelines,
            signed_in pipelines::StartRun,
            signed_in pipelines::ListRuns,
            signed_in pipelines::GetRun,
            signed_in pipelines::CancelRun,
            signed_in pipelines::RetryRun,
            signed_in pipelines::ApproveRun,
            signed_in pipelines::ReadJobLog,
            signed_in pipelines::ListJobStats,
            signed_in breakages::FindBreakage,
            signed_in breakages::GetBreakage,
            signed_in breakages::ListBreakages,
            signed_in runners::SetRunner,
            signed_in runners::ListRunners,
            signed_in runners::RemoveRunner,
            signed_in runners::SetHostedRunner,
            signed_in runners::ListHostedRunners,
            signed_in runners::RemoveHostedRunner,
            anyone runners::SignInRunner,
            signed_in runners::LeaseJob,
            signed_in runners::RenewJobLease,
            signed_in runners::GiveBackJob,
            signed_in runners::WriteLog,
            signed_in runners::FinishJob,
            signed_in runners::IssueJobIdentity,
            signed_in secrets::SetSecret,
            signed_in secrets::ListSecrets,
            signed_in secrets::DeleteSecret,
            signed_in secrets::SetOrgSecret,
            signed_in secrets::ListOrgSecrets,
            signed_in secrets::DeleteOrgSecret,
            signed_in secrets::CallWithSecret,
            anyone webhooks::CheckDelivery,
            signed_in webhooks::SetWebhook,
            signed_in webhooks::ListWebhooks,
            signed_in webhooks::RemoveWebhook,
            signed_in webhooks::ListDeliveries,
            signed_in webhooks::ReplayDelivery,
            signed_in webhooks::SetOrgWebhook,
            signed_in webhooks::ListOrgWebhooks,
            signed_in webhooks::RemoveOrgWebhook,
            signed_in webhooks::ListOrgDeliveries,
            signed_in webhooks::ReplayOrgDelivery,
            signed_in deployments::SetEnvironment,
            signed_in deployments::ListEnvironments,
            signed_in deployments::RemoveEnvironment,
            signed_in deployments::StartDeployment,
            signed_in deployments::ApproveDeployment,
            signed_in deployments::ReportWave,
            signed_in deployments::ReportMetrics,
            signed_in deployments::RollBack,
            signed_in deployments::StopDeployment,
            signed_in deployments::GetDeployment,
            signed_in deployments::ListDeployments,
            signed_in proposals::CreateProposal,
            signed_in proposals::ApproveProposal,
            signed_in proposals::WithdrawProposal,
            signed_in proposals::ListProposals,
            signed_in provenance::GetProvenance,
            signed_in releases::WriteNotes,
            signed_in releases::CreateRelease,
            signed_in releases::UpdateRelease,
            signed_in releases::AddAsset,
            signed_in releases::RemoveAsset,
            signed_in releases::PublishRelease,
            signed_in releases::YankRelease,
            signed_in releases::GetRelease,
            signed_in releases::ListReleases,
            signed_in releases::DeleteRelease,
            signed_in images::ListImages,
            signed_in images::ListImageManifests,
            signed_in images::DeleteImage,
            signed_in experiments::StartExperiment,
            signed_in experiments::SubmitAttempts,
            signed_in experiments::GetExperiment,
            signed_in experiments::ListExperiments,
            signed_in experiments::ListAttempts,
            signed_in experiments::StopExperiment,
            signed_in experiments::LandWinner,
            signed_in explain::ExplainRun,
            signed_in history::ShowHistory,
            signed_in metrics::RecordMetric,
            signed_in metrics::ListMetrics,
            signed_in apps::SetApp,
            signed_in apps::ListApps,
            signed_in apps::DeleteApp,
            signed_in apps::SetInstallation,
            signed_in apps::ListInstallations,
            signed_in apps::RemoveInstallation,
            anyone apps::SignInApp,
            signed_in apps::ActForMe,
            signed_in federation::SetFederation,
            signed_in federation::ListFederation,
            signed_in federation::RemoveFederation,
            anyone federation::SignInWorkload,
            signed_in sso::SetSso,
            signed_in sso::GetSso,
            signed_in sso::RemoveSso,
            anyone sso::StartSso,
            anyone sso::FinishSso,
            anyone sso::ConfirmSso,
            signed_in admin::RepoAudit,
            signed_in admin::VerifyRepoAudit,
            signed_in admin::OrgAudit,
            signed_in admin::VerifyOrgAudit,
            signed_in admin::PlatformAudit,
            signed_in admin::VerifyPlatformAudit,
            signed_in admin::ListKeySets,
            signed_in admin::RotateKeys,
            signed_in admin::TrustServer,
            signed_in admin::DistrustServer,
            signed_in admin::ListTrustedServers,
            signed_in admin::RecoverOrg,
            anyone admin::ShowServer,
        }
    };
}

pub struct Described {
    pub spec: Spec,
    pub permission: Option<String>,
    pub scope: &'static str,
    pub schema: fn() -> Schema,
}

impl Described {
    pub fn signed_in<O: Operation>() -> Self {
        Self {
            spec: O::SPEC,
            permission: Some(<O::Action as Action>::NEEDS.to_string()),
            scope: <O::Scope as Scope>::KIND,
            schema: || schemars::schema_for!(O),
        }
    }

    pub fn anyone<O: PublicOperation>() -> Self {
        Self {
            spec: O::SPEC,
            permission: None,
            scope: "none",
            schema: || schemars::schema_for!(O),
        }
    }

    pub fn input_schema(&self) -> Value {
        (self.schema)().to_value()
    }
}

macro_rules! describe {
    ($($who:ident $module:ident :: $operation:ident),+ $(,)?) => {
        vec![$(Described::$who::<crate::$module::$operation>()),+]
    };
}

static ENTRIES: LazyLock<Vec<Described>> = LazyLock::new(|| {
    let mut entries = crate::every_operation!(describe);
    entries.sort_by_key(|entry| entry.spec.name);
    entries
});

pub fn entries() -> &'static [Described] {
    &ENTRIES
}

pub fn find(name: &str) -> Option<&'static Described> {
    ENTRIES
        .binary_search_by_key(&name, |entry| entry.spec.name)
        .ok()
        .map(|index| &ENTRIES[index])
}
