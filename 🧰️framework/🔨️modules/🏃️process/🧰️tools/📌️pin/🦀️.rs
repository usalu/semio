//! 📌️ Resolves tool version and distribution pins from their declared sources.

use super::{rows as array, Value};
fn text(value: &Value) -> &str { value.as_str().unwrap_or_default() }
use serde_json::{json, Map};
use semio_framework_filesystem_workspace::ObservedDirectory;
use std::path::{Path, PathBuf};
#[cfg(test)]
use std::fs;

/// 🔤 Returns the declared scalar as command text.
pub fn scalar(value: &Value) -> Option<String> {
    match value {
        Value::String(value) => Some(value.clone()),
        Value::Number(value) => Some(value.to_string()),
        Value::Bool(value) => Some(value.to_string()),
        _ => None,
    }
}

/// 🔎 Selects rows matching all declared fields.
pub fn matches(row: &Value, wanted: &Value) -> bool {
    wanted.as_object().is_none_or(|fields| fields.iter().all(|(key, value)| row.get(key) == Some(value)))
}

fn version(value: &Value) -> Option<String> {
    if value.is_boolean() { return None; }
    scalar(value).or_else(|| ["major", "minor", "patch"].into_iter().map(|key| scalar(value.get(key)?))
        .collect::<Option<Vec<_>>>().map(|parts| parts.join(".")))
}

/// 📌 Retains the physical checkout and one revision of each declared pin document.
pub struct Sources {
    workspace: Option<(PathBuf, ObservedDirectory)>,
    maximum: u64,
    documents: std::collections::BTreeMap<String, Option<Document>>,
}

struct Document {
    text: String,
    json: std::cell::OnceCell<Option<Value>>,
}

impl Document {
    fn json(&self) -> Option<&Value> {
        self.json.get_or_init(|| serde_json::from_str(&self.text).ok()).as_ref()
    }
}

impl Sources {
    /// 🗂️ Opens one checkout for the complete inventory.
    pub fn new(root: &Path) -> Self {
        let workspace = root.canonicalize().ok().and_then(|path| {
            let workspace = ObservedDirectory::open(&path).ok()?;
            Some((path, workspace))
        });
        Self { workspace, maximum: 16 << 20, documents: Default::default() }
    }

    fn read_pin(&self, file: &str) -> Option<String> {
        semio_framework_filesystem_workspace::validate_relative(file).ok()?;
        let (root, workspace) = self.workspace.as_ref()?;
        let observe = |relative: &str| {
            let mut bytes = Vec::new();
            workspace.observe_bytes(relative, self.maximum, &|| false, &mut |part| bytes.extend_from_slice(part)).ok()?;
            String::from_utf8(bytes).ok()
        };
        if let Some(document) = observe(file) { return Some(document); }
        let target = root.join(file).canonicalize().ok()?;
        let relative = target.strip_prefix(root).ok()?;
        if relative == Path::new(file) { return None; }
        let current = ObservedDirectory::open(root).ok()?;
        if current.identity().ok()? != workspace.identity().ok()? { return None; }
        let relative = relative.iter().map(|part| part.to_str()).collect::<Option<Vec<_>>>()?.join("/");
        observe(&relative)
    }

    fn document(&mut self, rule: &Value) -> Option<&Document> {
        let file = rule["file"].as_str()?;
        if !self.documents.contains_key(file) {
            let document = self.read_pin(file).map(|text| Document { text, json: Default::default() });
            self.documents.insert(file.to_owned(), document);
        }
        self.documents.get(file)?.as_ref()
    }
}

fn source(rule: &Value, sources: &mut Sources) -> Option<String> {
    let source = sources.document(rule)?;
    match text(&rule["format"]) {
        "text" => source.text.lines().next().map(str::trim).filter(|line| !line.is_empty()).map(str::to_owned),
        "toml" => semio_framework_toml_syntax::string_field(&source.text, text(&rule["table"]), text(&rule["key"])),
        format => {
            let document = source.json()?;
            let value = document.pointer(text(&rule["pointer"]))?;
            if format == "json" { return version(value); }
            let row = array(value).iter().find(|row| matches(row, &rule["where"]))?;
            version(&row[text(&rule["field"])])
        }
    }
}

/// 🔐 Reads a version from a document of at most 64 KiB.
pub fn bounded_version(root: &Path, rule: &Value) -> Option<String> {
    let mut sources = Sources { maximum: 65536, ..Sources::new(root) };
    source(rule, &mut sources)
}

fn digests(rule: &Value, sources: &mut Sources) -> Vec<Value> {
    let Some(document) = sources.document(rule).and_then(Document::json) else { return Vec::new() };
    let Some(rows) = document.pointer(text(&rule["pointer"])) else { return Vec::new() };
    array(rows).iter().filter(|row| matches(row, &rule["where"])).map(|row| {
        let member = |key| row.get(text(&rule[key])).and_then(scalar).unwrap_or_else(|| "undefined".into());
        let (platform, architecture) = if rule["host"].is_string() {
            let host = member("host");
            host.split_once('-').map_or_else(|| (host.clone(), "any".into()), |(platform, architecture)| (platform.into(), architecture.into()))
        } else { (member("platform"), member("architecture")) };
        let bytes = row.get(text(&rule["bytes"])).filter(|value| value.is_number());
        let extras: Map<_, _> = array(&rule["extras"]).iter().map(text).filter_map(|key| row.get(key).map(|value| (key.to_owned(), value.clone()))).collect();
        json!({"platform":platform, "architecture":architecture, "sha256":member("sha256"), "name":member("name"), "bytes":bytes, "extras":extras})
    }).collect()
}

/// 📌 Resolves the authored version, minimum and distribution digests.
pub fn read(rule: &Value, sources: &mut Sources) -> Value {
    json!({"state":rule["state"], "version":source(&rule["version"], sources), "minimum":source(&rule["minimum"], sources), "digests":digests(&rule["digests"], sources)})
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
