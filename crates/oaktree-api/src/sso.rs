use crate::clock::Ttl;
use crate::orgs::Role;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Connection {
    pub issuer: String,
    pub client_id: String,
    #[schemars(description = "Role that new people get")]
    pub role: Role,
    #[schemars(description = "How long a machine stays signed in")]
    pub session_seconds: Ttl,
    #[schemars(description = "Email domains that may sign in; any if empty")]
    pub domains: Vec<String>,
    #[schemars(description = "Accept addresses the provider doesn't say it verified")]
    pub trust_email: bool,
}

operation! {
    "sso.set" Put "/v1/orgs/{org}/sso"
    "Let people sign in through your company's identity provider"
    struct SetSso {
        #[schemars(description = "Address of the OpenID Connect provider")]
        issuer: String,
        client_id: String,
        #[serde(default)]
        #[schemars(description = "Leave out to keep the one already stored")]
        client_secret: Option<String>,
        #[serde(default = "read_role")]
        role: Role,
        #[serde(default = "one_day")]
        session_seconds: Ttl,
        #[serde(default)]
        domains: Vec<String>,
        #[serde(default)]
        #[schemars(description = "Accept addresses the provider doesn't say it verified")]
        trust_email: bool,
    }
    org AdminOrg => Connection, Secret
}

pub fn read_role() -> Role {
    Role::Read
}

pub fn one_day() -> Ttl {
    Ttl::hours(24)
}

operation! {
    "sso.get" Get "/v1/orgs/{org}/sso" "Show how people sign in through your company"
    struct GetSso {}
    org AdminOrg => Option<Connection>
}

operation! {
    "sso.remove" Delete "/v1/orgs/{org}/sso"
    "Turn company sign-in off; accounts it opened can no longer sign in"
    struct RemoveSso {}
    org AdminOrg => ()
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SignInPage {
    #[schemars(description = "Open this in a browser")]
    pub url: String,
    pub expires_at_ns: i64,
}

public_operation! {
    "sso.start" Post "/v1/sso/start"
    "Get the address where a person signs in, to approve a machine that shows a code"
    struct StartSso {
        org: String,
        user_code: String,
    }
    => SignInPage
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct AskToConfirm {
    pub account: String,
    pub label: String,
    #[schemars(description = "The person must see this same code on the machine")]
    pub user_code: String,
    pub confirm: String,
}

public_operation! {
    "sso.finish" Post "/v1/sso/finish"
    "Hand over what the identity provider sent back"
    struct FinishSso {
        state: String,
        code: String,
    }
    => AskToConfirm
}

public_operation! {
    "sso.confirm" Post "/v1/sso/confirm"
    "Approve the machine, after the person checked that it shows the same code"
    struct ConfirmSso { confirm: String }
    => ()
}
