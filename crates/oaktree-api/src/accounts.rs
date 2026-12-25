use crate::ApiError;
use crate::clock::Ttl;
use crate::identity::{Narrowing, random_id};
use crate::operation::Page;
use crate::orgs::Role;
use crate::permissions::Permissions;
use crate::tokens::{AgentSpec, IssuedToken};
use oaktree_core::RepoPath;
use oaktree_crypto::{
    HashDomain, HybridKemPublicKey, HybridKeypair, HybridPublicKey, HybridSignature, SealedEnvelope,
    hash_chunks,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub const SESSION: Ttl = Ttl::hours(1);

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct KeyView {
    pub key_id: String,
    pub label: String,
    pub permissions: Permissions,
    pub write_paths: Vec<RepoPath>,
    pub org_id: Option<String>,
    pub repo_id: Option<String>,
    pub added_at_ns: i64,
    pub expires_at_ns: Option<i64>,
    pub removed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct AccountView {
    pub id: String,
    pub display_name: String,
    #[serde(flatten)]
    pub kind: AccountKind,
    pub platform_admin: bool,
    pub disabled: bool,
    pub created_at_ns: i64,
    pub keys: Vec<KeyView>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Profile {
    pub id: String,
    pub display_name: String,
    #[serde(flatten)]
    pub kind: AccountKind,
    pub signing_keys: Vec<HybridPublicKey>,
}

impl From<&AccountKey> for KeyView {
    fn from(key: &AccountKey) -> Self {
        Self {
            key_id: key.public_key.key_id_hex(),
            label: key.label.clone(),
            permissions: key.limits.permissions,
            write_paths: key.limits.write_paths.clone(),
            org_id: key.limits.org_id.clone(),
            repo_id: key.limits.repo_id.clone(),
            added_at_ns: key.added_at_ns,
            expires_at_ns: key.expires_at_ns,
            removed: key.removed_at_ns.is_some(),
        }
    }
}

impl From<Account> for AccountView {
    fn from(account: Account) -> Self {
        Self {
            keys: account.keys.iter().map(KeyView::from).collect(),
            id: account.id,
            display_name: account.display_name,
            kind: account.kind,
            platform_admin: account.platform_admin,
            disabled: account.disabled,
            created_at_ns: account.created_at_ns,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Limits {
    #[serde(default)]
    #[schemars(description = "Only this organization")]
    pub org: Option<String>,
    #[serde(default)]
    #[schemars(description = "Only this repository of that organization")]
    pub repo: Option<String>,
    #[serde(default)]
    #[schemars(description = "Only these permissions")]
    pub permissions: Option<Permissions>,
    #[serde(default)]
    #[schemars(description = "Changes only under these paths")]
    pub write_paths: Vec<RepoPath>,
}

operation! {
    "account.show" Get "/v1/account" "Show who you are signed in as and what this token may do"
    struct ShowAccount {}
    TokenScope UseToken => WhoAmI
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct WhoAmI {
    pub actor: String,
    pub sponsor: String,
    pub is_person: bool,
    pub permissions: Permissions,
    pub write_paths: Vec<RepoPath>,
    pub expires_at_ns: i64,
    pub account: Option<AccountView>,
}

operation! {
    "account.get" Get "/v1/accounts/{account}" "Show someone's public profile and signing keys"
    struct GetAccount { account: String }
    AccountScope UseAccount => Profile
}

operation! {
    "account.list" Get "/v1/accounts" "List every account"
    struct ListAccounts {
        #[serde(default)]
        after: Option<String>,
        #[serde(default)]
        limit: Option<u32>,
    }
    PlatformScope AdminPlatform => Page<AccountView>
}

operation! {
    "account.update" Patch "/v1/account" "Change your display name"
    struct UpdateAccount { display_name: String }
    AccountScope ManageAccount => AccountView
}

operation! {
    "account.administer" Patch "/v1/accounts/{account}"
    "Enable or disable an account, or change its platform administrator status"
    struct AdministerAccount {
        account: String,
        #[serde(default)]
        disabled: Option<bool>,
        #[serde(default)]
        platform_admin: Option<bool>,
    }
    PlatformScope AdminPlatform => AccountView
}

operation! {
    "key.add" Post "/v1/account/keys" "Add a key you can sign in and sign changes with"
    struct AddKey {
        public_key: HybridPublicKey,
        label: String,
        #[serde(default)]
        limits: Limits,
        #[serde(default)]
        ttl_seconds: Option<Ttl>,
    }
    AccountScope ManageAccount => KeyView
}

operation! {
    "key.remove" Delete "/v1/account/keys/{key_id}"
    "Remove a key and end every session that used it"
    struct RemoveKey { key_id: String }
    AccountScope ManageAccount => KeyView
}

operation! {
    "device.approve" Post "/v1/account/devices"
    "Approve a sign-in that another machine started, using the code it shows"
    struct ApproveDevice {
        user_code: String,
        #[serde(default)]
        limits: Limits,
    }
    AccountScope ManageAccount => ApprovedDevice
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ApprovedDevice {
    pub label: String,
    pub key_id: String,
    pub permissions: Permissions,
}

operation! {
    "token.create" Post "/v1/tokens"
    "Create a narrower token from yours, for example to give to an agent"
    struct CreateToken {
        #[serde(default)]
        #[schemars(description = "Give the token to a new agent that acts under your name")]
        agent: Option<AgentSpec>,
        #[serde(default)]
        limits: Limits,
        #[serde(default = "session")]
        ttl_seconds: Ttl,
        #[serde(default)]
        #[schemars(description = "Only usable together with this key")]
        bound_key: Option<HybridPublicKey>,
        #[serde(default)]
        #[schemars(
            description = "Usable without any key, as container tools need; keep it like a password"
        )]
        loose: bool,
    }
    TokenScope UseToken => IssuedToken, Secret
}

pub fn session() -> Ttl {
    SESSION
}

operation! {
    "token.proof_key" Post "/v1/tokens/proof-key"
    "Get a key that proves requests made with this token quickly, sealed so that only you can open it"
    struct AskForProofKey {
        public_key: HybridPublicKey,
        seal_to: HybridKemPublicKey,
        signature: HybridSignature,
    }
    TokenScope UseToken => SealedEnvelope, ByItself
}

operation! {
    "token.list" Get "/v1/tokens" "List tokens that act under your name"
    struct ListTokens {
        #[serde(default)]
        after: Option<String>,
        #[serde(default)]
        limit: Option<u32>,
    }
    TokenScope UseToken => Page<crate::tokens::TokenRecord>
}

operation! {
    "token.revoke" Delete "/v1/tokens/{token_id}"
    "Revoke one of your tokens and everything created from it"
    struct RevokeToken { token_id: String }
    TokenScope UseToken => crate::tokens::TokenRecord
}

operation! {
    "account.sign_out" Post "/v1/account/sign-out"
    "End every session and revoke every token of your account"
    struct SignOutEverywhere {}
    AccountScope ManageAccount => u64
}

operation! {
    "service_account.create" Post "/v1/orgs/{org}/service-accounts"
    "Create an account for automation that belongs to an organization"
    struct CreateServiceAccount {
        name: String,
        public_key: HybridPublicKey,
        role: Role,
        #[serde(default)]
        display_name: Option<String>,
        #[serde(default)]
        #[schemars(description = "Only one repository, or only some paths")]
        limits: Limits,
    }
    org AdminOrg => AccountView
}

operation! {
    "service_account.remove" Delete "/v1/orgs/{org}/service-accounts/{account}"
    "Stop an account for automation, now and for good"
    struct RemoveServiceAccount {
        #[schemars(description = "Its whole name, such as 'svc.acme.deploy'")]
        account: String,
    }
    org AdminOrg => AccountView
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct IssuedCode {
    pub code: String,
    pub expires_at_ns: i64,
}

operation! {
    "account.invite" Post "/v1/accounts/codes"
    "Create a one-time code to open an account, or to recover one that lost its keys"
    struct InviteAccount {
        #[serde(default)]
        recovers: Option<String>,
        #[serde(default = "three_days")]
        ttl_seconds: Ttl,
    }
    PlatformScope AdminPlatform => IssuedCode, Secret
}

pub fn three_days() -> Ttl {
    Ttl::days(3)
}

public_operation! {
    "account.register" Post "/v1/register"
    "Open an account with your public key"
    struct Register {
        account: String,
        public_key: HybridPublicKey,
        #[serde(default)]
        display_name: Option<String>,
        #[serde(default)]
        #[schemars(description = "Needed unless this installation has open sign-up")]
        code: Option<String>,
    }
    => AccountView
}

public_operation! {
    "account.recover" Post "/v1/recover"
    "Replace all keys of an account using a recovery code"
    struct Recover {
        code: String,
        public_key: HybridPublicKey,
    }
    => AccountView
}

public_operation! {
    "session.create" Post "/v1/sessions"
    "Sign in with a registered key"
    struct SignIn {
        proof: KeyProof,
        #[serde(default)]
        limits: Limits,
        #[serde(default = "session")]
        ttl_seconds: Ttl,
    }
    => IssuedToken
}

public_operation! {
    "device.start" Post "/v1/devices"
    "Start signing in a new machine; someone signed in approves the code it returns"
    struct StartDevice {
        public_key: HybridPublicKey,
        label: String,
        #[serde(default = "Permissions::everyday")]
        permissions: Permissions,
    }
    => DeviceLoginStarted
}

public_operation! {
    "device.finish" Post "/v1/devices/finish"
    "Ask whether the sign-in was approved; returns the account name once it was"
    struct FinishDevice { device_code: String }
    => Option<String>
}

pub const SIGN_IN_DOMAIN: &[u8] = b"oaktree.sign_in.v1";
pub const MOST_KEYS_PER_ACCOUNT: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AccountKind {
    Person,
    Service { org_id: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountKey {
    pub public_key: HybridPublicKey,
    pub label: String,
    pub limits: Narrowing,
    pub added_at_ns: i64,
    pub expires_at_ns: Option<i64>,
    pub removed_at_ns: Option<i64>,
}

impl AccountKey {
    pub fn is_usable(&self, now_ns: i64) -> bool {
        self.removed_at_ns.is_none() && self.expires_at_ns.is_none_or(|at| now_ns <= at)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    pub id: String,
    pub display_name: String,
    #[serde(flatten)]
    pub kind: AccountKind,
    pub keys: Vec<AccountKey>,
    pub platform_admin: bool,
    pub disabled: bool,
    pub created_at_ns: i64,
    #[serde(default)]
    pub managed_by: Option<String>,
}

impl Account {
    pub fn is_person(&self) -> bool {
        self.kind == AccountKind::Person
    }

    pub fn key(&self, key_id: &[u8; 16]) -> Option<&AccountKey> {
        self.keys.iter().find(|k| k.public_key.key_id == *key_id)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct KeyProof {
    pub subject: String,
    pub timestamp_ns: i64,
    pub nonce: String,
    pub signature: HybridSignature,
}

pub fn proof_message(subject: &str, timestamp_ns: i64, nonce: &str) -> Vec<u8> {
    hash_chunks(
        HashDomain::Token,
        &[
            &(subject.len() as u64).to_le_bytes(),
            subject.as_bytes(),
            &timestamp_ns.to_le_bytes(),
            nonce.as_bytes(),
        ],
    )
    .as_bytes()
    .to_vec()
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct DeviceLoginStarted {
    pub device_code: String,
    pub user_code: String,
    pub expires_at_ns: i64,
    pub poll_every_seconds: u32,
}

impl KeyProof {
    pub fn sign(
        purpose: &[u8],
        subject: &str,
        key: &HybridKeypair,
        now_ns: i64,
    ) -> Result<Self, ApiError> {
        let nonce = random_id()?;
        let message = proof_message(subject, now_ns, &nonce);
        Ok(Self {
            subject: subject.to_string(),
            timestamp_ns: now_ns,
            nonce,
            signature: key.sign(purpose, &message),
        })
    }

    pub fn sign_in(account: &str, key: &HybridKeypair, now_ns: i64) -> Result<Self, ApiError> {
        Self::sign(SIGN_IN_DOMAIN, account, key, now_ns)
    }
}
