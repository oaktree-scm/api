use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct OrgRef {
    pub id: String,
    pub slug: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct RepoRef {
    pub id: String,
    pub name: String,
    pub org: OrgRef,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrgName<'a>(pub &'a str);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RepoName<'a> {
    pub org: &'a str,
    pub repo: &'a str,
}

impl RepoRef {
    pub fn full_name(&self) -> String {
        format!("{}/{}", self.org.slug, self.name)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccountScope;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TokenScope;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlatformScope;

pub trait Scope: Sized + Clone + Send + Sync + 'static {
    type Name<'a>: Copy;
    const CONFINED: bool = true;
    const OPEN_TO_ANYONE: bool = false;
    const KIND: &'static str;

    fn describe(name: Self::Name<'_>) -> String;

    fn org_id(&self) -> Option<&str> {
        None
    }

    fn repo_id(&self) -> Option<&str> {
        None
    }

    fn audit_owner(&self) -> &str {
        self.repo_id().or(self.org_id()).unwrap_or("platform")
    }
}

impl Scope for RepoRef {
    type Name<'a> = RepoName<'a>;
    const OPEN_TO_ANYONE: bool = true;
    const KIND: &'static str = "repository";

    fn describe(name: RepoName<'_>) -> String {
        format!("repository {}/{}", name.org, name.repo)
    }

    fn org_id(&self) -> Option<&str> {
        Some(&self.org.id)
    }

    fn repo_id(&self) -> Option<&str> {
        Some(&self.id)
    }
}

impl Scope for OrgRef {
    type Name<'a> = OrgName<'a>;
    const KIND: &'static str = "organization";

    fn describe(name: OrgName<'_>) -> String {
        format!("organization {}", name.0)
    }

    fn org_id(&self) -> Option<&str> {
        Some(&self.id)
    }
}

impl Scope for TokenScope {
    type Name<'a> = ();
    const CONFINED: bool = false;
    const KIND: &'static str = "token";

    fn describe((): ()) -> String {
        "this token".to_string()
    }
}

impl Scope for AccountScope {
    type Name<'a> = ();
    const KIND: &'static str = "account";

    fn describe((): ()) -> String {
        "your account".to_string()
    }
}

impl Scope for PlatformScope {
    type Name<'a> = ();
    const KIND: &'static str = "installation";

    fn describe((): ()) -> String {
        "the whole installation".to_string()
    }
}
