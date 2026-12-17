//! 🧾️ Repository evidence required by the read-only registered spawn law.

use super::{ensure_open, registry::{matches_path, patterns, values}, Cancelled, Finding, Rule};
use serde_json::Value;
use std::collections::HashSet;

/// 🔎️ Read-only evidence supplied by the selected checkout and the native pin reader.
pub trait Evidence {
    fn exists(&self, path: &str) -> bool;
    fn pin(&mut self, rule: &Value) -> (bool, bool);
    fn source(&self, path: &str) -> Option<String>;
    fn funnel(&self, path: &str) -> Option<String> { self.source(path) }
    fn complete(&self) -> bool;
}

/// ⚖️ Checks registry entries and process-funnel markers in authored order.
pub fn problems<'a>(document: &'a Value, files: &HashSet<&str>, evidence: &mut impl Evidence, cancelled: &dyn Fn() -> bool) -> Result<Vec<Finding<'a>>, Cancelled> {
    ensure_open(cancelled)?;
    let mut findings = Vec::new();
    let mut found = |tool, path, detail| findings.push(Finding { rule: Rule::Registry, path, tool, detail });
    for tool in values(&document["tools"]) {
        ensure_open(cancelled)?;
        let id = tool["id"].as_str().unwrap_or_default();
        let adapter = tool["adapter"].as_str().unwrap_or_default();
        if !files.contains(adapter) && !evidence.exists(adapter) {
            found(id, adapter, "the adapter module does not exist".to_owned());
        }
        if let Some(installer) = tool["provision"]["installer"].as_str() {
            if !files.contains(installer) && !evidence.exists(installer) {
                found(id, installer, "the installer module does not exist".to_owned());
            }
        }
        let pin_rule = &tool["pin"];
        let needs_version = matches!(pin_rule["state"].as_str(), Some("pinned" | "constrained"));
        let needs_digests = pin_rule["digests"].is_object();
        if needs_version || needs_digests {
            let (version, digests) = evidence.pin(pin_rule);
            ensure_open(cancelled)?;
            if needs_version && !version {
                found(id, pin_rule["version"]["file"].as_str().unwrap_or_default(), "the pin file gives no version".to_owned());
            }
            if needs_digests && !digests {
                found(id, pin_rule["digests"]["file"].as_str().unwrap_or_default(), "the pin file gives no digests".to_owned());
            }
        }
        if pin_rule["state"] == "floating" && pin_rule.get("gap").is_none() {
            found(id, "", "a floating pin must state its gap".to_owned());
        }
        for pattern in patterns(&tool["adapterScope"]).chain(patterns(&tool["allowedCallers"])) {
            ensure_open(cancelled)?;
            if pattern.contains("**") {
                continue;
            }
            let mut matched = files.contains(pattern);
            if pattern.contains('*') && !matched {
                for file in files {
                    ensure_open(cancelled)?;
                    if matches_path(pattern, file) {
                        matched = true;
                        break;
                    }
                }
            }
            if !matched {
                found(id, pattern, "the glob matches no file".to_owned());
            }
        }
    }
    for funnel in values(&document["funnels"]) {
        ensure_open(cancelled)?;
        let path = funnel["path"].as_str().unwrap_or_default();
        let marker = funnel["marker"].as_str().unwrap_or_default();
        let source = evidence.funnel(path);
        ensure_open(cancelled)?;
        match source {
            None => found("funnels", path, "the process funnel does not exist".to_owned()),
            Some(text) if !text.contains(marker) => found("funnels", path, format!("the process funnel no longer routes registered tools through the registry ({marker} is missing)")),
            _ => {}
        }
    }
    Ok(findings)
}
