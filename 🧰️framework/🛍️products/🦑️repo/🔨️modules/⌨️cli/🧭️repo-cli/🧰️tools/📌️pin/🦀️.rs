//! 📌️ Resolves tool version and distribution pins from their declared sources.

use super::{array, text, Value};
use serde_json::{json, Map};
use std::path::Path;
#[cfg(test)]
use std::fs;

pub(super) fn scalar(value: &Value) -> Option<String> {
    match value {
        Value::String(value) => Some(value.clone()),
        Value::Number(value) => Some(value.to_string()),
        Value::Bool(value) => Some(value.to_string()),
        _ => None,
    }
}

pub(super) fn matches(row: &Value, wanted: &Value) -> bool {
    wanted.as_object().is_none_or(|fields| fields.iter().all(|(key, value)| row.get(key) == Some(value)))
}

fn version(value: &Value) -> Option<String> {
    if value.is_boolean() { return None; }
    scalar(value).or_else(|| ["major", "minor", "patch"].into_iter().map(|key| scalar(value.get(key)?))
        .collect::<Option<Vec<_>>>().map(|parts| parts.join(".")))
}

fn toml(source: &str, table: &str, key: &str) -> Option<String> {
    let mut current = "";
    for line in source.lines().map(str::trim) {
        if let Some(header) = line.strip_prefix('[').and_then(|line| line.strip_suffix(']')) {
            current = header.trim();
            continue;
        }
        if current == table {
            if let Some((_, value)) = line.split_once('=').filter(|(name, _)| name.trim() == key) {
                let value = value.trim();
                if let Some(quote @ ('\'' | '"')) = value.chars().next() {
                    return value[1..].split_once(quote).map(|(value, _)| value.into());
                }
            }
        }
    }
    None
}

#[derive(Default)]
pub(super) struct Sources(std::collections::BTreeMap<String, Option<Document>>);

struct Document {
    text: String,
    json: std::cell::OnceCell<Option<Value>>,
}

impl Document {
    fn json(&self) -> Option<&Value> {
        self.json.get_or_init(|| serde_json::from_str(&self.text).ok()).as_ref()
    }
}

fn read_pin(root: &Path, file: &str, limit: u64) -> Option<String> {
    if !file.split('/').all(|part| !part.is_empty() && !matches!(part, "." | "..") && !part.contains(['\\', ':', '\0'])) {
        return None;
    }
    let base = root.canonicalize().ok()?;
    let path = base.join(file).canonicalize().ok()?;
    if !path.starts_with(&base) { return None; }
    let bytes = crate::repo_cli::script_runtime::namespace::bounded_file(&path, limit)?;
    String::from_utf8(bytes).ok()
}

impl Sources {
    fn document(&mut self, root: &Path, rule: &Value) -> Option<&Document> {
        let file = rule["file"].as_str()?;
        self.0.entry(file.to_owned()).or_insert_with(|| {
            let text = read_pin(root, file, 16 << 20)?;
            Some(Document { text, json: Default::default() })
        }).as_ref()
    }
}

fn source(rule: &Value, root: &Path, sources: &mut Sources) -> Option<String> {
    let source = sources.document(root, rule)?;
    match text(&rule["format"]) {
        "text" => source.text.lines().next().map(str::trim).filter(|line| !line.is_empty()).map(str::to_owned),
        "toml" => toml(&source.text, text(&rule["table"]), text(&rule["key"])),
        format => {
            let document = source.json()?;
            let value = document.pointer(text(&rule["pointer"]))?;
            if format == "json" { return version(value); }
            let row = array(value).iter().find(|row| matches(row, &rule["where"]))?;
            version(&row[text(&rule["field"])])
        }
    }
}

pub(super) fn bounded_version(root:&Path,rule:&Value)->Option<String>{
    let file=rule["file"].as_str()?;
    let text=read_pin(root,file,65536)?;
    let mut sources=Sources::default();
    sources.0.insert(file.to_owned(),Some(Document{text,json:Default::default()}));
    source(rule,root,&mut sources)
}

fn digests(rule: &Value, root: &Path, sources: &mut Sources) -> Vec<Value> {
    let Some(document) = sources.document(root, rule).and_then(Document::json) else { return Vec::new() };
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

pub(super) fn read(rule: &Value, root: &Path, sources: &mut Sources) -> Value {
    json!({"state":rule["state"], "version":source(&rule["version"], root, sources), "minimum":source(&rule["minimum"], root, sources), "digests":digests(&rule["digests"], root, sources)})
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
