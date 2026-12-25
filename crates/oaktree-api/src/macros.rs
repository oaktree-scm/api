macro_rules! operation {
    ($name:literal $method:ident $path:literal $summary:literal
        $(#[$meta:meta])*
        struct $op:ident { $($(#[$field_meta:meta])* $field:ident : $ty:ty),* $(,)? }
        repo $action:ident => $output:ty $(, $commits:ident)?
    ) => {
        #[derive(Debug, Clone, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
        #[serde(deny_unknown_fields)]
        $(#[$meta])*
        pub struct $op {
            pub org: String,
            pub repo: String,
            $($(#[$field_meta])* pub $field: $ty),*
        }
        impl $crate::operation::Operation for $op {
            type Action = $crate::permissions::$action;
            type Scope = $crate::scope::RepoRef;
            type Output = $output;
            const SPEC: $crate::operation::Spec =
                operation_spec!($name $method $path $summary $($commits)?);
            fn scope_name(&self) -> $crate::scope::RepoName<'_> {
                $crate::scope::RepoName { org: &self.org, repo: &self.repo }
            }
        }
    };
    ($name:literal $method:ident $path:literal $summary:literal
        $(#[$meta:meta])*
        struct $op:ident { $($(#[$field_meta:meta])* $field:ident : $ty:ty),* $(,)? }
        org $action:ident => $output:ty $(, $commits:ident)?
    ) => {
        #[derive(Debug, Clone, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
        #[serde(deny_unknown_fields)]
        $(#[$meta])*
        pub struct $op {
            pub org: String,
            $($(#[$field_meta])* pub $field: $ty),*
        }
        impl $crate::operation::Operation for $op {
            type Action = $crate::permissions::$action;
            type Scope = $crate::scope::OrgRef;
            type Output = $output;
            const SPEC: $crate::operation::Spec =
                operation_spec!($name $method $path $summary $($commits)?);
            fn scope_name(&self) -> $crate::scope::OrgName<'_> {
                $crate::scope::OrgName(&self.org)
            }
        }
    };
    ($name:literal $method:ident $path:literal $summary:literal
        $(#[$meta:meta])*
        struct $op:ident { $($(#[$field_meta:meta])* $field:ident : $ty:ty),* $(,)? }
        $scope:ident $action:ident => $output:ty $(, $commits:ident)?
    ) => {
        #[derive(Debug, Clone, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
        #[serde(deny_unknown_fields)]
        $(#[$meta])*
        pub struct $op {
            $($(#[$field_meta])* pub $field: $ty),*
        }
        impl $crate::operation::Operation for $op {
            type Action = $crate::permissions::$action;
            type Scope = $crate::scope::$scope;
            type Output = $output;
            const SPEC: $crate::operation::Spec =
                operation_spec!($name $method $path $summary $($commits)?);
            fn scope_name(&self) {}
        }
    };
}

macro_rules! operation_spec {
    ($name:literal $method:ident $path:literal $summary:literal) => {
        operation_spec!($name $method $path $summary Together)
    };
    ($name:literal $method:ident $path:literal $summary:literal $commits:ident) => {
        $crate::operation::Spec {
            name: $name,
            method: $crate::operation::Method::$method,
            path: $path,
            summary: $summary,
            commits: $crate::operation::Commits::$commits,
        }
    };
}

macro_rules! public_operation {
    ($name:literal $method:ident $path:literal $summary:literal
        struct $op:ident { $($(#[$field_meta:meta])* $field:ident : $ty:ty),* $(,)? }
        => $output:ty
    ) => {
        #[derive(Debug, Clone, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
        #[serde(deny_unknown_fields)]
        pub struct $op {
            $($(#[$field_meta])* pub $field: $ty),*
        }
        impl $crate::operation::PublicOperation for $op {
            type Output = $output;
            const SPEC: $crate::operation::Spec =
                operation_spec!($name $method $path $summary Secret);
        }
    };
}
