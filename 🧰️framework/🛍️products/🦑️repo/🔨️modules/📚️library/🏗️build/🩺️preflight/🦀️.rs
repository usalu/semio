//! 🩺️ Evaluates authored preflight policy against read-only facts from the admitted repository invocation.

use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::LazyLock;

const POLICY: &str = include_str!("🔣️policy.json");
const SCHEMA: &str = include_str!("🧬️schema/🔣️.json");
static TEXTS: LazyLock<Value> = LazyLock::new(|| {
    let raw = include_str!("📖️texts/🔣️.json");
    validator("DiagnosticTexts").validate_json(raw).expect("closed preflight diagnostic texts");
    serde_json::from_str(raw).expect("preflight diagnostic texts")
});

#[path = "💽️physical/🦀️.rs"]
pub mod physical;

#[path = "../🌡️host-capacity/💽️disk/kernel.rs"]
pub mod disk_admission;

#[path = "📡️worker/🦀️.rs"]
pub mod worker;

#[path = "🔁️graph-laws/🔂️cycles/🦀️.rs"]
mod cycles;

#[path = "🔁️graph-laws/🪜️preparation/🦀️.rs"]
mod preparation;

#[path = "🔁️graph-laws/📤️outputs/🦀️.rs"]
mod outputs;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Platform {
    architectures: Vec<String>,
    minimum_available_bytes: u64,
    tools: Vec<String>,
    exchange: bool,
}

#[derive(Deserialize)]
pub struct Policy { platforms: BTreeMap<String, Platform> }

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Facts {
    pub platform: String,
    pub architecture: String,
    pub available_bytes: u64,
    pub tools: Vec<String>,
    pub exchange: Exchange,
    pub case_sensitive: Case,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Exchange { Supported, Unsupported, Unprobed }

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Case { Yes, No, Unprobed, FoldSafe }

#[derive(Serialize)]
pub struct Diagnostic { pub en: String, pub de: String }

/// 🧭️ Checks the command's operands after global options have been extracted.
pub fn accepts_arguments(args: &[String]) -> bool {
    args.first().is_some_and(|command| command == "preflight")
        && args[1..].iter().all(|word| !word.is_empty() && !word.starts_with('-'))
}

/// 🚦️ Selects invalid preflight operands while leaving unrelated or incomplete launcher input untouched.
pub fn rejects_launcher_arguments(args: &[String], operation_index: impl Fn(&[String]) -> Option<usize>) -> Option<bool> {
    let mut tail = args;
    let mut at = operation_index(tail)?;
    if tail[at] == "build" { tail = &tail[at+1..];at = operation_index(tail)?; }
    if tail[at] != "preflight" { return None; }
    let mut filtered = vec!["preflight".to_owned()];
    let mut words = tail[at+1..].iter();
    while let Some(word) = words.next() {
        let (flag, value) = word.split_once('=').map_or((word.as_str(),None),|(name,value)|(name,Some(value)));
        if matches!(flag,"--language"|"--workers"|"--graph-policy"|"--tool") {
            if value.is_none() { words.next()?; }
        } else {
            filtered.push(word.clone());
        }
    }
    Some(!accepts_arguments(&filtered))
}

/// ⌨️ Reports invalid preflight operands without entering a resource scope.
pub fn arguments_diagnostic() -> Diagnostic { message("arguments", &[]) }

fn validator(definition: &str) -> OwnedJsonSchemaValidator {
    let mut schema: Value = serde_json::from_str(SCHEMA).expect("closed preflight schema");
    schema["$ref"] = format!("#/definitions/{definition}").into();
    OwnedJsonSchemaValidator::compile(&schema.to_string()).expect("authored preflight definition")
}

/// 📇️ Returns the checked-in policy only after the first-party validator admits its closed shape.
pub fn policy() -> &'static Policy {
    static VALUE: LazyLock<Policy> = LazyLock::new(|| {
        validator("Policy").validate_json(POLICY).expect("closed build preflight policy");
        serde_json::from_str(POLICY).expect("typed build preflight policy")
    });
    &VALUE
}

impl Policy {
    /// 🌍️ Returns the authored requirements for the actual process platform.
    pub fn platform(&self, name: &str) -> Option<&Platform> { self.platforms.get(name) }
}

impl Platform {
    /// 🔀️ Indicates whether this platform must observe exchange and case capability.
    pub fn requires_exchange(&self) -> bool { self.exchange }

    /// 🛠️ Returns the tools to observe in the execution environment held by the caller.
    pub fn tools(&self) -> &[String] { &self.tools }
}

/// 📥️ Decodes a closed publication before using it as diagnostic data.
pub fn read_facts(raw: &str) -> Result<Facts, String> {
    static VALIDATOR: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| validator("Facts"));
    VALIDATOR.validate_json(raw).map_err(|error| error.to_string())?;
    serde_json::from_str(raw).map_err(|error| error.to_string())
}

fn message(kind: &str, values: &[(&str, &str)]) -> Diagnostic {
    let render = |language| values.iter().fold(TEXTS[kind][language].as_str().expect("bilingual preflight text").to_owned(),
        |text, (key, value)| text.replace(&format!("{{{key}}}"), value));
    Diagnostic { en: render("en"), de: render("de") }
}

/// ⚖️ Lists physical refusals before tool custody and all refusals after tool custody.
pub fn diagnostics(required: &Platform, facts: &Facts, include_tools: bool) -> Vec<Diagnostic> {
    let mut result = Vec::new();
    if !required.architectures.contains(&facts.architecture) {
        result.push(message("architecture", &[("actual", &facts.architecture), ("expected", &required.architectures.join(", "))]));
    }
    if facts.available_bytes < required.minimum_available_bytes {
        result.push(message("capacity", &[("actual", &facts.available_bytes.to_string()), ("expected", &required.minimum_available_bytes.to_string())]));
    }
    if required.exchange {
        if facts.exchange != Exchange::Supported { result.push(message("exchange", &[])); }
        if facts.case_sensitive != Case::Yes && !(facts.platform == "win32" && facts.case_sensitive == Case::FoldSafe) {
            result.push(message("case", &[]));
        }
    }
    if include_tools {
        for tool in &required.tools {
            if !facts.tools.contains(tool) { result.push(message("tool", &[("tool",tool)])); }
        }
    }
    result
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
