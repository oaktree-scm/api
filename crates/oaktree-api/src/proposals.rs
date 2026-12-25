use crate::operation::Page;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum ProposalState {
    Open,
    Done { approved_by: String, at_ns: i64 },
    Withdrawn { by: String },
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Proposal {
    pub number: u64,
    pub operation: String,
    pub input: Map<String, Value>,
    pub reason: String,
    pub proposed_by: String,
    pub sponsor: String,
    #[serde(flatten)]
    pub state: ProposalState,
    pub created_at_ns: i64,
    pub expires_at_ns: i64,
}

operation! {
    "proposal.create" Post "/v1/orgs/{org}/proposals"
    "Ask a second person to carry out something that needs two people"
    struct CreateProposal {
        #[schemars(description = "Such as 'repo.set_policy'")]
        operation: String,
        #[schemars(description = "What that operation is given")]
        input: Map<String, Value>,
        reason: String,
    }
    org ReadOrg => Proposal
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Carried {
    pub proposal: Proposal,
    pub result: Value,
}

operation! {
    "proposal.approve" Post "/v1/orgs/{org}/proposals/{number}/approve"
    "Agree to a proposal and carry it out; you need the permission for it yourself"
    struct ApproveProposal { number: u64 }
    org ReadOrg => Carried
}

operation! {
    "proposal.withdraw" Delete "/v1/orgs/{org}/proposals/{number}"
    "Close a proposal without carrying it out"
    struct WithdrawProposal { number: u64 }
    org ReadOrg => Proposal
}

operation! {
    "proposal.list" Get "/v1/orgs/{org}/proposals" "List proposals waiting for a second person"
    struct ListProposals {
        #[serde(default)]
        #[schemars(description = "Also show the ones that are done, withdrawn or too old")]
        all: bool,
        #[serde(default)]
        after: Option<String>,
        #[serde(default)]
        limit: Option<u32>,
    }
    org ReadOrg => Page<Proposal>
}
