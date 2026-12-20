//! 📜️ Authored build catalogue and MCP exposure policy.

use super::{BTreeMap, Deserialize, Value};
use crate::ToolAnnotations;

#[derive(Clone, Debug, Deserialize)]
pub(super) struct Catalogue {
    pub version: u32,
    pub flags: Vec<Flag>,
    pub operations: Vec<Operation>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Flag {
    pub name: String,
    pub value: String,
    #[serde(default)]
    pub value_name: String,
    #[serde(default)]
    pub operations: Vec<String>,
    pub description: Text,
}

#[derive(Debug, Deserialize)]
pub(super) struct Backends {
    pub backends: Vec<Backend>,
}

#[derive(Debug, Deserialize)]
pub(super) struct Backend {
    pub id: String,
}

#[derive(Clone, Debug, Deserialize)]
pub(super) struct Operation {
    pub remote: Option<super::fleet::Remote>,
    pub name: String,
    pub synopsis: String,
    pub summary: Text,
    #[serde(default)]
    pub implementations: BTreeMap<String, String>,
    #[serde(default)]
    pub flags: Vec<String>,
    #[serde(default)]
    pub subcommands: Vec<Subcommand>,
    #[serde(default, rename = "nativeHandlers")]
    pub native_handlers: Vec<String>,
}

impl Operation {
    pub fn native_owned(&self) -> bool { !self.native_handlers.is_empty() }
}

#[derive(Clone, Debug, Deserialize)]
pub(super) struct Subcommand {
    pub remote: Option<super::fleet::Remote>,
    pub name: String,
    pub synopsis: String,
    pub summary: Text,
    pub flags: Option<Vec<String>>,
}

#[derive(Clone, Debug, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Text {
    pub en: String,
    pub de: String,
}

impl Text {
    pub fn bilingual(&self) -> String { format!("EN: {}\nDE: {}", self.en, self.de) }

    pub fn complete(&self) -> bool { !self.en.is_empty() && !self.de.is_empty() }
}

/// 🗺️ Shared build-surface policy, consumed by discovery and execution.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BuildPolicy {
    #[serde(rename = "$schema")]
    _schema: String,
    pub version: u32,
    #[serde(rename = "catalogue")]
    _catalogue: String,
    #[serde(rename = "buildPolicy")]
    _build_policy: String,
    #[serde(rename = "backends")]
    _backends: String,
    pub identity: BuildIdentity,
    pub priority: BuildPriority,
    pub globals: Vec<BuildGlobal>,
    pub strip: Vec<String>,
    pub set: BTreeMap<String, String>,
    pub limits: BuildLimits,
    pub environment: BTreeMap<String, BuildEnvironment>,
    pub(super) fleet: Option<super::fleet::Policy>,
    pub(super) omitted_flags: Vec<Omitted>,
    pub(super) flag_types: BTreeMap<String, FlagType>,
    pub(super) kinds: BTreeMap<String, Kind>,
    pub(super) tools: Vec<ToolSpec>,
    pub(super) excluded: Vec<Excluded>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuildIdentity {
    pub argument: String,
    pub pattern: String,
    pub environment: BuildAgentEnvironment,
    pub(super) description: Text,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuildAgentEnvironment {
    pub session: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuildPriority {
    pub variable: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuildGlobal {
    pub flag: String,
    pub input: String,
    pub environment: String,
    pub(super) description: Text,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuildEnvironment {
    pub variable: String,
    #[serde(rename = "enum")]
    pub values: Vec<String>,
    pub(super) description: Text,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BuildLimits {
    pub concurrent: usize,
    pub cancel_grace_ms: u64,
    pub progress_interval_ms: u64,
    pub heartbeat_ms: u64,
    pub capture_bytes: usize,
    pub stdout_bytes: usize,
    pub stderr_bytes: usize,
    pub data_bytes: usize,
    pub text_bytes: usize,
    pub max_arguments: usize,
    pub max_argument_bytes: usize,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Omitted {
    pub flag: String,
    #[serde(rename = "reason")]
    _reason: Text,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct FlagType {
    #[serde(rename = "type")]
    pub kind: String,
    pub minimum: Option<i64>,
    pub maximum: Option<i64>,
    #[serde(default)]
    pub items: Vec<String>,
    #[serde(default)]
    pub closed: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Kind {
    pub annotations: ToolAnnotations,
    pub task_support: String,
    pub note: Text,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct ToolSpec {
    pub operation: String,
    #[serde(default)]
    pub subcommand: String,
    pub name: Option<String>,
    pub kind: String,
    pub summary: Option<Text>,
    pub flags: Option<Vec<String>>,
    #[serde(default)]
    pub required: Vec<String>,
    #[serde(default)]
    pub any_of: Vec<Vec<String>>,
    pub exclusive_flags: Option<Vec<String>>,
    #[serde(default)]
    pub bind: BTreeMap<String, Value>,
    #[serde(default)]
    pub defaults: BTreeMap<String, Value>,
    #[serde(default)]
    pub positional: Vec<Positional>,
    #[serde(default)]
    pub environment: Vec<String>,
    #[serde(default)]
    pub priority: String,
    pub annotations: Option<ToolAnnotations>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Positional {
    pub name: String,
    pub description: Text,
    #[serde(default)]
    pub pattern: String,
    #[serde(default)]
    pub suffix: String,
    #[serde(rename = "enum", default)]
    pub enumeration: Vec<String>,
    #[serde(default)]
    pub optional: bool,
    #[serde(default)]
    pub argv: bool,
    #[serde(rename = "allowEmpty", default)]
    pub allow_empty: bool,
}

#[derive(Clone, Debug, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Excluded {
    pub operation: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub subcommand: String,
    pub reason: Text,
}
