use crate::ApiError;
use crate::permissions::Action;
use crate::scope::Scope;
use oaktree_storage::LARGEST_PAGE;
use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::{Deserialize, Deserializer, Serialize};
use serde::de::{DeserializeOwned, Error};
use serde_json::{Map, Value};
use std::borrow::Cow;
use std::marker::PhantomData;
use url::form_urlencoded::Serializer;

const DEFAULT_PAGE: usize = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Method {
    Get,
    Post,
    Put,
    Patch,
    Delete,
}

impl Method {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Patch => "PATCH",
            Self::Delete => "DELETE",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Commits {
    Together,
    ByItself,
    Secret,
}

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(char::from(byte));
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Spec {
    pub name: &'static str,
    pub method: Method,
    pub path: &'static str,
    pub summary: &'static str,
    pub commits: Commits,
}

impl Spec {
    pub fn address(&self, input: &mut Map<String, Value>) -> Result<String, ApiError> {
        let mut path = String::new();
        for segment in self.path.split('/').skip(1) {
            path.push('/');
            let Some(name) = segment.strip_prefix('{').and_then(|rest| rest.strip_suffix('}')) else {
                path.push_str(segment);
                continue;
            };
            let name = name.trim_start_matches('*');
            let value = input
                .remove(name)
                .filter(|value| !value.is_null())
                .ok_or_else(|| ApiError::Validation(format!("{name} is missing")))?;
            let text = match value {
                Value::String(text) => text,
                other => other.to_string(),
            };
            path.push_str(&escape(&text));
        }
        if self.reads() {
            let mut query = Serializer::new(String::new());
            for (name, value) in std::mem::take(input) {
                match value {
                    Value::Null => {}
                    Value::String(text) => drop(query.append_pair(&name, &text)),
                    other => drop(query.append_pair(&name, &other.to_string())),
                }
            }
            let query = query.finish();
            if !query.is_empty() {
                path = format!("{path}?{query}");
            }
        }
        Ok(path)
    }

    pub const fn reads(&self) -> bool {
        matches!(self.method, Method::Get)
    }

    pub fn path_parameters(&self) -> impl Iterator<Item = &'static str> {
        self.path.split('/').filter_map(|segment| {
            segment
                .strip_prefix("{*")
                .or_else(|| segment.strip_prefix('{'))
                .and_then(|rest| rest.strip_suffix('}'))
        })
    }
}

pub trait Operation:
    Clone + Serialize + DeserializeOwned + JsonSchema + Send + Sync + 'static
{
    type Action: Action;
    type Scope: Scope;
    type Output: Serialize + DeserializeOwned + Send;
    const SPEC: Spec;

    fn scope_name(&self) -> <Self::Scope as Scope>::Name<'_>;
}

pub const EVENTS: [&str; 69] = [
    "app.deleted",
    "app.set",
    "breakage.closed",
    "breakage.opened",
    "change.landed",
    "collaborator.changed",
    "deployment.changed",
    "deployment.wave",
    "environment.removed",
    "environment.set",
    "experiment.started",
    "experiment.stopped",
    "federation.removed",
    "federation.set",
    "fleet.changed",
    "image.deleted",
    "image.pushed",
    "installation.removed",
    "installation.set",
    "invitation.withdrawn",
    "issue.commented",
    "issue.opened",
    "issue.updated",
    "lease.released",
    "lease.taken",
    "member.changed",
    "member.invited",
    "member.left",
    "member.removed",
    "metric.worse",
    "org.recovered",
    "org.updated",
    "pipeline.invalid",
    "proposal.created",
    "proposal.done",
    "proposal.withdrawn",
    "queue.testing",
    "ref.changed",
    "release.published",
    "release.yanked",
    "repo.created",
    "repo.deleted",
    "repo.forked",
    "repo.imported",
    "repo.path_rules_changed",
    "repo.policy_changed",
    "repo.restored",
    "repo.transferred",
    "repo.updated",
    "review.commented",
    "review.opened",
    "review.queued",
    "review.unqueued",
    "review.updated",
    "review.verdict",
    "run.finished",
    "run.started",
    "runner.changed",
    "runner.removed",
    "secret.deleted",
    "secret.set",
    "service_account.removed",
    "sso.removed",
    "sso.set",
    "team.changed",
    "team.deleted",
    "webhook.removed",
    "webhook.set",
    "webhook.switched_off",
];

fn accepted_types<'a>(schema: &'a Value, field: &'a Value, found: &mut Vec<&'a str>) {
    if let Some(reference) = field.get("$ref").and_then(Value::as_str)
        && let Some(name) = reference.strip_prefix("#/$defs/")
        && let Some(target) = schema.pointer("/$defs").and_then(|defs| defs.get(name))
    {
        accepted_types(schema, target, found);
    }
    match field.get("type") {
        Some(Value::String(one)) => found.push(one),
        Some(Value::Array(many)) => found.extend(many.iter().filter_map(Value::as_str)),
        _ => {}
    }
    for combined in ["anyOf", "oneOf", "allOf"] {
        for option in field.get(combined).and_then(Value::as_array).into_iter().flatten() {
            accepted_types(schema, option, found);
        }
    }
    if field.get("enum").is_some() && found.is_empty() {
        found.push("string");
    }
}

pub fn add_text_argument(
    schema: &Value,
    into: &mut Map<String, Value>,
    name: &str,
    text: &str,
) -> Result<(), ApiError> {
    let refuse = |reason: String| ApiError::Validation(format!("{name}: {reason}"));
    let field = schema
        .pointer("/properties")
        .and_then(|properties| properties.get(name))
        .ok_or_else(|| refuse("there is no such option".to_string()))?;
    let mut types = Vec::new();
    accepted_types(schema, field, &mut types);
    if types.contains(&"array") {
        let items = if text.trim() == "none" {
            Vec::new()
        } else if text.trim_start().starts_with('[') {
            serde_json::from_str(text).map_err(|e| refuse(e.to_string()))?
        } else {
            text.split(',')
                .map(str::trim)
                .filter(|part| !part.is_empty())
                .map(|part| Value::String(part.to_string()))
                .collect()
        };
        let held = into
            .entry(name)
            .or_insert_with(|| Value::Array(Vec::new()));
        if let (Value::Array(held), items) = (held, items) {
            let items: Vec<Value> = items;
            held.extend(items);
        }
        return Ok(());
    }
    let value = if types.contains(&"string") {
        Value::String(text.to_string())
    } else {
        serde_json::from_str(text)
            .map_err(|_| refuse(format!("expected {}, not '{text}'", types.join(" or "))))?
    };
    if into.insert(name.to_string(), value).is_some() {
        return Err(refuse("given more than once".to_string()));
    }
    Ok(())
}

#[derive(Debug, Clone, Serialize)]
#[serde(transparent)]
pub struct Changes<T> {
    fields: Map<String, Value>,
    #[serde(skip)]
    of: PhantomData<T>,
}

impl<T: Serialize + DeserializeOwned> Changes<T> {
    pub fn apply(&self, to: &T) -> Result<T, serde_json::Error> {
        let mut whole = serde_json::to_value(to)?;
        if let Value::Object(whole) = &mut whole {
            whole.extend(self.fields.clone());
        }
        serde_json::from_value(whole)
    }
}

impl<'de, T: Default + Serialize + DeserializeOwned> Deserialize<'de> for Changes<T> {
    fn deserialize<D: Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        let changes = Self {
            fields: Map::deserialize(input)?,
            of: PhantomData,
        };
        changes.apply(&T::default()).map_err(D::Error::custom)?;
        Ok(changes)
    }
}

impl<T: JsonSchema> JsonSchema for Changes<T> {
    fn schema_name() -> Cow<'static, str> {
        format!("ChangesTo{}", T::schema_name()).into()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let mut schema = T::json_schema(generator);
        schema.remove("required");
        schema.remove("default");
        if let Some(Value::Object(fields)) = schema.get_mut("properties") {
            for field in fields.values_mut().filter_map(Value::as_object_mut) {
                field.remove("default");
            }
        }
        schema.insert("description".to_string(), "What you leave out stays as it is".into());
        schema
    }
}

const LARGEST_INPUT: usize = 1 << 20;
const LARGE_INPUTS: [&str; 4] =
    ["change.commit", "change.land", "runner.finish", "runner.write_log"];

impl Spec {
    pub fn largest_input(&self) -> usize {
        if LARGE_INPUTS.contains(&self.name) { usize::MAX } else { LARGEST_INPUT }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub next: Option<String>,
}

impl<T> Page<T> {
    pub fn size(limit: Option<u32>) -> usize {
        limit.map_or(DEFAULT_PAGE, |n| (n as usize).clamp(1, LARGEST_PAGE))
    }

    pub fn from_keyed(mut found: Vec<(String, T)>, size: usize) -> Self {
        let more = found.len() > size;
        found.truncate(size);
        let next = more
            .then(|| found.last().map(|(key, _)| key.clone()))
            .flatten();
        Self {
            items: found.into_iter().map(|(_, item)| item).collect(),
            next,
        }
    }

    pub fn map<U>(self, change: impl FnMut(T) -> U) -> Page<U> {
        Page {
            items: self.items.into_iter().map(change).collect(),
            next: self.next,
        }
    }
}

pub trait PublicOperation:
    Clone + Serialize + DeserializeOwned + JsonSchema + Send + Sync + 'static
{
    type Output: Serialize + Send;
    const SPEC: Spec;
}
