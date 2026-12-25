use crate::operation::Page;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Webhook {
    pub id: u64,
    pub url: String,
    #[schemars(description = "Kinds of events to send; patterns such as 'review.*' work")]
    pub events: Vec<String>,
    pub active: bool,
    #[schemars(description = "Why it was switched off, if the server did that")]
    pub reason: Option<String>,
    pub created_by: String,
    pub created_at_ns: i64,
    #[schemars(description = "The last event it has looked at")]
    pub seen: u64,
    pub failing_since_ns: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DeliveryState {
    Waiting,
    Delivered,
    GivenUp,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Delivery {
    pub webhook: u64,
    pub event: u64,
    pub kind: String,
    pub body: String,
    pub state: DeliveryState,
    pub attempts: u32,
    pub next_attempt_at_ns: Option<i64>,
    pub last_status: Option<u16>,
    pub last_reply: Option<String>,
    pub created_at_ns: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Checked {
    #[schemars(description = "Whether this server sent exactly this")]
    pub is_genuine: bool,
    #[schemars(description = "Refuse what is older than a few minutes; it may be a repeat")]
    pub seconds_ago: i64,
}

public_operation! {
    "webhook.check" Post "/v1/webhooks/check"
    "Ask whether this server sent a delivery that you received"
    struct CheckDelivery {
        #[schemars(description = "The header oak-delivery")]
        delivery: String,
        #[schemars(description = "The header oak-timestamp")]
        timestamp: String,
        #[schemars(description = "The header oak-signature")]
        signature: String,
        #[schemars(description = "The body, exactly as it came")]
        body: String,
    }
    => Checked
}

pub fn yes() -> bool {
    true
}

macro_rules! webhook_operations {
    ($kind:ident $action:ident $base:literal $one:literal $sent:literal $again:literal
        $set:ident $list:ident $remove:ident $deliveries:ident $replay:ident
        $set_name:literal $list_name:literal $remove_name:literal
        $deliveries_name:literal $replay_name:literal) => {
        operation! {
            $set_name Put $base
            "Send events to a web address, signed by this server"
            struct $set {
                #[serde(default)]
                #[schemars(description = "The webhook to change; leave out to add one")]
                id: Option<u64>,
                url: String,
                #[schemars(description = "Such as 'change.landed', 'review.*' or '*'")]
                events: Vec<String>,
                #[serde(default = "yes")]
                active: bool,
            }
            $kind $action => Webhook
        }

        operation! {
            $list_name Get $base "List webhooks"
            struct $list {
                #[serde(default)]
                after: Option<String>,
                #[serde(default)]
                limit: Option<u32>,
            }
            $kind $action => Page<Webhook>
        }

        operation! {
            $remove_name Delete $one "Remove a webhook"
            struct $remove { id: u64 }
            $kind $action => ()
        }

        operation! {
            $deliveries_name Get $sent
            "See what a webhook sent and what came back"
            struct $deliveries {
                id: u64,
                #[serde(default)]
                state: Option<DeliveryState>,
                #[serde(default)]
                after: Option<String>,
                #[serde(default)]
                limit: Option<u32>,
            }
            $kind $action => Page<Delivery>
        }

        operation! {
            $replay_name Post $again
            "Send an event to a webhook again"
            struct $replay { id: u64, event: u64 }
            $kind $action => Delivery
        }
    };
}

webhook_operations! {
    repo ManageWebhooks "/v1/repos/{org}/{repo}/webhooks"
    "/v1/repos/{org}/{repo}/webhooks/{id}"
    "/v1/repos/{org}/{repo}/webhooks/{id}/deliveries"
    "/v1/repos/{org}/{repo}/webhooks/{id}/deliveries/{event}/replay"
    SetWebhook ListWebhooks RemoveWebhook ListDeliveries ReplayDelivery
    "webhook.set" "webhook.list" "webhook.remove" "webhook.deliveries" "webhook.replay"
}

webhook_operations! {
    org AdminOrg "/v1/orgs/{org}/webhooks"
    "/v1/orgs/{org}/webhooks/{id}"
    "/v1/orgs/{org}/webhooks/{id}/deliveries"
    "/v1/orgs/{org}/webhooks/{id}/deliveries/{event}/replay"
    SetOrgWebhook ListOrgWebhooks RemoveOrgWebhook ListOrgDeliveries ReplayOrgDelivery
    "org_webhook.set" "org_webhook.list" "org_webhook.remove" "org_webhook.deliveries"
    "org_webhook.replay"
}
