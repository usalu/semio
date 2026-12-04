//! 🗂️ Validates the live launcher registry against the pinned execution authority.

use crate::repo_cli::script_runtime::namespace;
use semio_framework_schema_validator::{OwnedJsonSchemaValidator, SchemaError, ValidationDiagnostic};
use serde_json::Value;
use std::path::Path;
use std::sync::OnceLock;

pub(super) const RAW: &str = include_str!("🔣️.json");
const SCHEMA: &str = include_str!("🧬️schema/🔣️.json");
const MAXIMUM_BYTES: u64 = 1 << 20;
const AUTHORITY: &[&str] = &["languages", "language", "restart", "routing", "selected"];

#[derive(Debug, PartialEq, Eq)]
enum Problem {
    Unreadable,
    Malformed(String),
    Contract(i64),
    Incomplete,
    Selected(String),
    Runtime(String),
    Distribution(String),
    Entry(String),
    Message(String),
}

impl Problem {
    fn report(self, path: &Path) -> String {
        let path_text = path.to_string_lossy();
        let text = |en: &str, de: &str, subject: &str| [en, de].map(|message| {
            crate::repo_cli::language::expand(message, &[("path", &path_text), ("subject", subject)])
        }).join("\n");
        match self {
            Self::Unreadable => text("The runtime registry {path} cannot be read.", "Die Laufzeitregistratur {path} ist nicht lesbar.", ""),
            Self::Malformed(field) => text("The runtime registry {path} is malformed (field: {subject}).", "Die Laufzeitregistratur {path} ist fehlerhaft aufgebaut (Feld: {subject}).", &field),
            Self::Contract(found) => {
                let install = path.parent().and_then(Path::parent).unwrap_or(path).join("📥️install");
                let command = if cfg!(windows) { format!("powershell -NoProfile -ExecutionPolicy Bypass -File \"{}\"", install.join("🔵️.ps1").display()) }
                    else { format!("bash \"{}\"", install.join("🐚️.sh").display()) };
                format!("The runtime registry declares contract {found}, this launcher implements contract 1. Rebuild and reinstall the launcher with: {command}\nDie Laufzeitregistratur deklariert Vertrag {found}, dieser Launcher setzt Vertrag 1 um. Baue den Launcher neu und installiere ihn mit: {command}")
            }
            Self::Incomplete => text("The runtime registry {path} lacks languages, a language protocol, routing, a cache layout or implementation entries.", "Der Laufzeitregistratur {path} fehlen Sprachen, ein Sprachprotokoll, die Routenwahl, das Cache-Layout oder Implementierungs-Einstiege.", ""),
            Self::Selected(name) => text("The runtime registry {path} selects the undeclared runtime {subject}.", "Die Laufzeitregistratur {path} wählt die nicht deklarierte Laufzeit {subject}.", &name),
            Self::Runtime(name) => text("The runtime registry {path} declares an incomplete runtime: {subject}.", "Die Laufzeitregistratur {path} deklariert eine unvollständige Laufzeit: {subject}.", &name),
            Self::Distribution(name) => text("The runtime registry {path} declares an invalid distribution: {subject}.", "Die Laufzeitregistratur {path} deklariert eine ungültige Distribution: {subject}.", &name),
            Self::Entry(name) => text("The runtime registry {path}: the implementation entry {subject} names an undeclared runtime or no script.", "Laufzeitregistratur {path}: Der Implementierungs-Einstieg {subject} nennt eine nicht deklarierte Laufzeit oder kein Skript.", &name),
            Self::Message(name) => text("The runtime registry {path}: the text {subject} is missing, lacks a language, or its placeholders differ between languages.", "Laufzeitregistratur {path}: Der Text {subject} fehlt, es fehlt eine Sprache, oder die Platzhalter unterscheiden sich zwischen den Sprachen.", &name),
        }
    }
}

fn plain_field(field: &str) -> String {
    if field.is_empty() || field.chars().count() > 80 || field.chars().any(char::is_control) { "-".into() } else { field.into() }
}

fn structure(error: SchemaError, value: &Value) -> Problem {
    let Some(diagnostic) = ValidationDiagnostic::from_error(&error) else { return Problem::Malformed("-".into()); };
    let path = &diagnostic.instance_path;
    if let Some(field) = diagnostic.reason.strip_prefix("additional property `").and_then(|part| part.split_once('`')) {
        return Problem::Malformed(plain_field(field.0));
    }
    if let Some(message) = path.strip_prefix("$.messages.").and_then(|part| part.split(['.', '[']).next()) {
        return Problem::Message(plain_field(message));
    }
    if let Some(entry) = path.strip_prefix("$.implementation.entries.").and_then(|part| part.split(['.', '[']).next()) {
        return Problem::Entry(plain_field(entry));
    }
    if let Some(tail) = path.strip_prefix("$.runtimes.") {
        let (runtime, rest) = tail.split_once('.').unwrap_or((tail, ""));
        if let Some((index, _)) = rest.strip_prefix("distributions[").and_then(|rest| rest.split_once(']')) {
            if let Ok(index) = index.parse::<usize>() {
                let archive = value["runtimes"][runtime]["distributions"][index]["archive"].as_str().unwrap_or_default();
                return Problem::Distribution(format!("{}/{}", plain_field(runtime), plain_field(archive)));
            }
        }
        return Problem::Runtime(plain_field(runtime));
    }
    if diagnostic.reason.starts_with("missing required property")
        && (path == "$" || ["$.language", "$.restart", "$.routing", "$.cache", "$.implementation", "$.implementation.version"].contains(&path.as_str())) {
        return Problem::Incomplete;
    }
    Problem::Malformed("-".into())
}

fn placeholders(text: &str) -> Vec<&str> {
    let mut names: Vec<_> = text.split('{').skip(1).filter_map(|part| {
        let (name, _) = part.split_once('}')?;
        (!name.is_empty() && name.bytes().all(|byte| byte.is_ascii_alphabetic())).then_some(name)
    }).collect();
    names.sort_unstable();
    names
}

fn segment(name: &str) -> bool {
    !name.is_empty() && !matches!(name, "." | "..") && !name.ends_with(['.', ' '])
}

fn safe_relative(value: &Value) -> bool {
    value.as_str().is_some_and(|path| namespace::relative_name(path) && path.split('/').all(segment))
}

fn semantic(value: &Value, pinned: &Value) -> Result<(), Problem> {
    let selected = value["selected"].as_str().unwrap_or_default();
    let runtimes = value["runtimes"].as_object().ok_or(Problem::Incomplete)?;
    if !runtimes.contains_key(selected) { return Err(Problem::Selected(plain_field(selected))); }
    let entries = value["implementation"]["entries"].as_object().ok_or(Problem::Incomplete)?;
    if ![&value["language"]["protocol"], &value["restart"]["policy"], &value["routing"]["catalogue"], &value["implementation"]["version"]["file"]]
        .into_iter().all(safe_relative)
        || ["toolsPartition", "user"].into_iter().any(|name| {
            value["cache"][name].as_array().is_none_or(|parts| parts.iter().any(|part| !segment(part.as_str().unwrap_or_default())))
        }) {
        return Err(Problem::Incomplete);
    }
    for (name, runtime) in runtimes {
        if ["unix", "windows"].into_iter().any(|target| !segment(runtime["executable"][target].as_str().unwrap_or_default()))
            || !safe_relative(&runtime["download"]["member"]) {
            return Err(Problem::Runtime(name.clone()));
        }
    }
    for (name, entry) in entries {
        let runtime = entry["runtime"].as_str().unwrap_or(selected);
        if !runtimes.contains_key(runtime) || !safe_relative(&entry["script"]) { return Err(Problem::Entry(name.clone())); }
    }
    let languages = value["languages"].as_array().ok_or(Problem::Incomplete)?;
    let messages = pinned["messages"].as_object().expect("pinned registry messages");
    for (message, original) in messages {
        let expected = placeholders(original["en"].as_str().unwrap_or_default());
        if languages.iter().any(|language| {
            value["messages"][message][language.as_str().unwrap_or_default()].as_str().is_none_or(|text| placeholders(text) != expected)
        }) {
            return Err(Problem::Message(message.clone()));
        }
    }
    Ok(())
}

fn same_except(left: &Value, right: &Value, released: &[&str]) -> bool {
    left.as_object().zip(right.as_object()).is_some_and(|(left, right)| {
        left.len() == right.len() && left.iter().all(|(key, value)| {
            right.get(key).is_some_and(|prior| released.contains(&key.as_str()) || prior == value)
        })
    })
}

fn native_release(runtime: &Value, pinned: &Value) -> bool {
    if !same_except(runtime, pinned, &["version", "distributions", "launch", "probe", "download"])
        || !same_except(&runtime["download"], &pinned["download"], &["base", "maximumExtractedBytes"])
    {
        return false;
    }
    let Some(rows) = runtime["distributions"].as_array() else { return false };
    let original = pinned["distributions"].as_array().expect("pinned runtime distributions");
    rows.iter().all(|row| {
        let matching = original.iter().any(|prior| same_except(row, prior, &["bytes", "sha256"]));
        matching && original.iter().filter(|prior| prior["sha256"] == row["sha256"]).all(|prior| {
            row == prior && runtime["version"] == pinned["version"]
        })
    })
}

fn inspect(bytes: &[u8]) -> Result<(Value, bool), Problem> {
    let parse_pinned = || serde_json::from_str(RAW).expect("pinned launcher registry");
    if bytes == RAW.as_bytes() { return Ok((parse_pinned(), true)); }
    let raw = std::str::from_utf8(bytes).map_err(|_| Problem::Malformed("-".into()))?;
    let value: Value = serde_json::from_str(raw).map_err(|_| Problem::Malformed("-".into()))?;
    if !(value.is_object() || value.is_null()) { return Err(Problem::Malformed("-".into())); }
    let contract = if value["contract"].is_null() { 0 } else { value["contract"].as_i64().ok_or_else(|| Problem::Malformed("-".into()))? };
    if contract != 1 { return Err(Problem::Contract(contract)); }
    static VALIDATOR: OnceLock<OwnedJsonSchemaValidator> = OnceLock::new();
    VALIDATOR.get_or_init(|| OwnedJsonSchemaValidator::compile(SCHEMA).expect("launcher registry schema"))
        .validate_json(raw).map_err(|error| structure(error, &value))?;
    static PINNED: OnceLock<Value> = OnceLock::new();
    let pinned = PINNED.get_or_init(parse_pinned);
    semantic(&value, pinned)?;
    let runtimes = value["runtimes"].as_object().expect("validated runtime map");
    let original = pinned["runtimes"].as_object().expect("pinned runtime map");
    let supported = AUTHORITY.iter().all(|field| value[*field] == pinned[*field])
        && runtimes.len() == original.len()
        && runtimes.iter().all(|(id, runtime)| original.get(id).is_some_and(|prior| native_release(runtime, prior)));
    Ok((value, supported))
}

pub(super) struct Loaded {
    pub(super) document: Value,
    pub(super) supported: bool,
    bytes: Vec<u8>,
}

impl Loaded {
    pub(super) fn handoff(&self, root: &Path) -> Option<std::ffi::OsString> {
        let root = root.canonicalize().ok()?;
        #[cfg(windows)]
        let root = namespace::windows_spelling(&root)?;
        let envelope = serde_json::json!({"root": root.to_str()?, "sha256": semio_framework_hash::sha256_hex(&self.bytes)});
        Some(format!("--semio-repo-registry-handoff={envelope}").into())
    }
}

pub(in crate::repo_cli) fn validated(path: &Path) -> Result<Value, String> {
    load(path).map(|registry| registry.document)
}

pub(super) fn load(path: &Path) -> Result<Loaded, String> {
    let bytes = namespace::bounded_file(path, MAXIMUM_BYTES).ok_or_else(|| Problem::Unreadable.report(path))?;
    let (document, supported) = inspect(&bytes).map_err(|problem| problem.report(path))?;
    Ok(Loaded { document, supported, bytes })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
