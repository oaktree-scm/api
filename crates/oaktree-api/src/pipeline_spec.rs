use crate::ApiError;
use crate::clock::Ttl;
use crate::directory::{check_shown_name, validate_slug};
use oaktree_core::RepoPath;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const PROJECT_FILE: &str = "oak.toml";
pub const MOST_JOBS: usize = 256;
pub const LONGEST_JOB: Ttl = Ttl::hours(24);

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Trigger {
    Review,
    Land,
    Queue,
    Manual,
    Deploy,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, default)]
pub struct ProjectFile {
    pub pipelines: BTreeMap<String, Pipeline>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Pipeline {
    #[serde(default = "usual_triggers")]
    pub on: BTreeSet<Trigger>,
    #[serde(default)]
    #[schemars(description = "Only for these target branches; patterns such as 'release/*' work")]
    pub branches: Vec<String>,
    #[serde(default)]
    #[schemars(description = "Only when something under these paths changed")]
    pub paths: Vec<RepoPath>,
    pub jobs: BTreeMap<String, JobSpec>,
}

pub fn usual_triggers() -> BTreeSet<Trigger> {
    BTreeSet::from([Trigger::Review, Trigger::Land, Trigger::Queue])
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct JobSpec {
    #[schemars(description = "Shell commands, run in order until one fails")]
    pub run: Vec<String>,
    #[serde(default)]
    pub needs: BTreeSet<String>,
    #[serde(default)]
    #[schemars(description = "Name of a file system image the runner offers")]
    pub image: Option<String>,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    #[serde(default)]
    pub secrets: BTreeSet<String>,
    #[serde(default)]
    #[schemars(description = "Hosts the job may connect to; none by default")]
    pub hosts: BTreeSet<String>,
    #[serde(default)]
    #[schemars(description = "Labels a runner must have")]
    pub labels: BTreeSet<String>,
    #[serde(default = "two_cpus")]
    pub cpus: u16,
    #[serde(default = "two_gigabytes")]
    pub memory_mb: u32,
    #[serde(default = "half_an_hour")]
    pub timeout_seconds: Ttl,
    #[serde(default)]
    #[schemars(description = "Files and directories to keep after the job")]
    pub outputs: Vec<RepoPath>,
    #[serde(default)]
    pub retries: u8,
    #[serde(default)]
    #[schemars(description = "Always run, even if an identical run already passed")]
    pub always_run: bool,
}

pub fn two_cpus() -> u16 {
    2
}

pub fn two_gigabytes() -> u32 {
    2048
}

pub fn half_an_hour() -> Ttl {
    Ttl::minutes(30)
}

impl JobSpec {
    pub fn is_repeatable(&self) -> bool {
        !self.always_run && self.hosts.is_empty() && self.secrets.is_empty()
    }
}

impl Pipeline {
    pub fn wants(&self, trigger: Trigger, branch: &str) -> bool {
        let named = trigger == Trigger::Manual || trigger == Trigger::Deploy;
        named || (self.on.contains(&trigger) && matches_any(&self.branches, branch))
    }

    pub fn check(&self, name: &str) -> Result<(), ApiError> {
        validate_slug(name)?;
        let refuse = |job: &str, reason: String| {
            ApiError::Validation(format!("{PROJECT_FILE}: pipeline '{name}', job '{job}': {reason}"))
        };
        if self.jobs.is_empty() || self.jobs.len() > MOST_JOBS {
            return Err(ApiError::Validation(format!(
                "{PROJECT_FILE}: pipeline '{name}' needs 1 to {MOST_JOBS} jobs"
            )));
        }
        check_patterns(&self.branches)?;
        for (job, spec) in &self.jobs {
            validate_slug(job)?;
            if spec.run.iter().all(|line| line.trim().is_empty()) {
                return Err(refuse(job, "it runs nothing".to_string()));
            }
            if spec.cpus == 0 || spec.memory_mb < 64 {
                return Err(refuse(job, "it needs at least 1 cpu and 64 MB".to_string()));
            }
            if spec.timeout_seconds > LONGEST_JOB {
                return Err(refuse(job, "it may run for at most 24 hours".to_string()));
            }
            if let Some(missing) = spec.needs.iter().find(|need| !self.jobs.contains_key(*need)) {
                return Err(refuse(job, format!("it needs '{missing}', which does not exist")));
            }
            for host in &spec.hosts {
                HostRule::parse(host).map_err(|error| refuse(job, error.to_string()))?;
            }
            let reserved = |key: &&String| key.starts_with("OAK_") || key.contains(['=', '\0']);
            if let Some(key) = spec.env.keys().chain(&spec.secrets).find(reserved) {
                return Err(refuse(job, format!("'{key}' can't be used as a variable name")));
            }
        }
        let mut done: BTreeSet<&String> = BTreeSet::new();
        while done.len() < self.jobs.len() {
            let before = done.len();
            for (job, spec) in &self.jobs {
                if spec.needs.iter().all(|need| done.contains(need)) {
                    done.insert(job);
                }
            }
            if done.len() == before {
                return Err(ApiError::Validation(format!(
                    "{PROJECT_FILE}: the jobs of pipeline '{name}' wait for each other in a circle"
                )));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostRule {
    pub name: String,
    pub below: bool,
    pub port: Option<u16>,
}

impl HostRule {
    pub fn parse(text: &str) -> Result<Self, ApiError> {
        let refuse = || {
            ApiError::Validation(format!(
                "'{text}' is not a host; write 'example.com', '*.example.com' or 'example.com:8443'"
            ))
        };
        let (host, port) = match text.rsplit_once(':') {
            Some((host, port)) if !text.ends_with(']') => {
                (host, Some(port.parse::<u16>().map_err(|_| refuse())?))
            }
            _ => (text, None),
        };
        let below = host.strip_prefix("*.");
        let name = below.unwrap_or(host).to_ascii_lowercase();
        let fine = !name.is_empty()
            && !name.starts_with(['.', '-'])
            && name.bytes().all(|b| b.is_ascii_alphanumeric() || b"-._[]:".contains(&b));
        if !fine {
            return Err(refuse());
        }
        Ok(Self {
            name,
            below: below.is_some(),
            port,
        })
    }

    pub fn covers(&self, host: &str, port: u16) -> bool {
        let host = host.trim_end_matches('.').to_ascii_lowercase();
        let named = if self.below {
            host.strip_suffix(&self.name).is_some_and(|rest| rest.len() > 1 && rest.ends_with('.'))
        } else {
            host == self.name
        };
        named && self.port.map_or(port == 443 || port == 80, |own| own == port)
    }
}

pub fn check_patterns(patterns: &[String]) -> Result<(), ApiError> {
    for pattern in patterns {
        check_shown_name(pattern)?;
        globset::Glob::new(pattern).map_err(|e| {
            ApiError::Validation(format!("'{pattern}' is not a branch pattern: {e}"))
        })?;
    }
    Ok(())
}

pub fn matches_any(patterns: &[String], ref_name: &str) -> bool {
    let short = ref_name.strip_prefix("heads/").unwrap_or(ref_name);
    patterns.is_empty()
        || patterns.iter().any(|pattern| {
            globset::Glob::new(pattern).is_ok_and(|glob| {
                let glob = glob.compile_matcher();
                glob.is_match(short) || glob.is_match(ref_name)
            })
        })
}

impl ProjectFile {
    pub fn parse(text: &str) -> Result<Self, ApiError> {
        let file: Self = toml::from_str(text)
            .map_err(|e| ApiError::Validation(format!("{PROJECT_FILE}: {e}")))?;
        for (name, pipeline) in &file.pipelines {
            pipeline.check(name)?;
        }
        Ok(file)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_host_rule_covers_only_what_it_names() -> Result<(), ApiError> {
        let exact = HostRule::parse("Example.com")?;
        assert!(exact.covers("example.com.", 443) && exact.covers("example.com", 80));
        assert!(!exact.covers("example.com", 22) && !exact.covers("a.example.com", 443));
        let below = HostRule::parse("*.example.com:8443")?;
        assert!(below.covers("a.b.example.com", 8443));
        for (host, port) in [("example.com", 8443), ("a.example.com", 443), ("badexample.com", 8443)] {
            assert!(!below.covers(host, port), "{host}:{port}");
        }
        assert!(HostRule::parse("[::1]:80")?.covers("[::1]", 80));
        for bad in ["", "*", "*.", "a b", "https://example.com", "example.com:http"] {
            assert!(HostRule::parse(bad).is_err(), "{bad}");
        }
        Ok(())
    }

    #[test]
    fn a_pipeline_file_is_read_and_checked() -> Result<(), ApiError> {
        let file = ProjectFile::parse(
            "[pipelines.test.jobs.unit]\nrun = ['cargo test']\n\
             [pipelines.test.jobs.pack]\nrun = ['cargo build']\nneeds = ['unit']\n",
        )?;
        let test = &file.pipelines["test"];
        assert!(test.wants(Trigger::Review, "heads/main"));
        assert!(test.jobs["pack"].is_repeatable());
        for bad in [
            "[pipelines.t.jobs.a]\nrun = ['x']\nneeds = ['b']\n[pipelines.t.jobs.b]\nrun = ['x']\nneeds = ['a']",
            "[pipelines.t.jobs.a]\nrun = ['x']\nneeds = ['zzz']",
            "[pipelines.t.jobs.a]\nrun = ['x']\nretry = 3",
            "[pipelines.t.jobs.a]\nrun = ['x']\nenv = { OAK_TOKEN = 'x' }",
            "[pipelines.t.jobs.a]\nrun = []",
        ] {
            assert!(ProjectFile::parse(bad).is_err(), "{bad}");
        }
        Ok(())
    }
}
