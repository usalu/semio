//! 🚧️ The typed faults of one replica: a journal that cannot be read, a line set aside, a blob that is missing or corrupt, a path that cannot be applied. One bad record never freezes the replica; it becomes a bilingual finding with the origin, the byte or the event and the reason, published with the health of the daemon.
//! @see ../🧬️schema/🔣️.json `Policy`

use serde_json::{json, Value};
use std::{collections::BTreeMap, sync::LazyLock};

static MESSAGES: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(include_str!("📖️texts/🔣️.json")).expect("fault texts")["messages"].clone());
static FINDING_TEXT_MAXIMUM: LazyLock<usize> = LazyLock::new(|| serde_json::from_str::<Value>(include_str!("../../🛡️resilience/🧬️schema/🔣️.json")).expect("resilience schema")["definitions"]["Finding"]["properties"]["en"]["maxLength"].as_u64().expect("finding text maximum") as usize);

/// 📏️ The most characters any text of a finding holds (`Finding` of the resilience schema); every producer cuts to it, so a long path or reason never makes a report invalid.
pub fn finding_text_maximum() -> usize { *FINDING_TEXT_MAXIMUM }

/// 🚧️ One open fault.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fault { pub kind: &'static str, pub origin: String, pub path: Option<String>, pub segment: Option<String>, pub byte: Option<u64>, pub event: Option<String>, pub reason: String, pub since_ms: u64, pub last_ms: u64, pub count: u64 }

/// 📒️ The open faults of a replica by key.
#[derive(Default)]
pub struct Faults { rows: BTreeMap<String, Fault> }

fn key(kind: &str, origin: &str, path: Option<&str>, byte: Option<u64>) -> String { format!("{kind}\u{1}{origin}\u{1}{}\u{1}{}", path.unwrap_or(""), byte.map_or_else(String::new, |byte| byte.to_string())) }

impl Faults {
    /// 🚧️ Notes a fault again or for the first time; the reason of the latest note stays.
    pub fn note(&mut self, mut fault: Fault, now: u64) -> &Fault {
        let id = key(fault.kind, &fault.origin, fault.path.as_deref(), fault.byte);
        let row = self.rows.entry(id).or_insert_with(|| { fault.since_ms = now; fault.count = 0; fault.clone() });
        row.count += 1;
        row.last_ms = now;
        row.reason = fault.reason;
        row.segment = fault.segment;
        row.event = fault.event;
        row
    }

    /// 🫱️ Closes the findings of a path whose local file was kept, all but the one that says it holds work no journal has: that one stays until the file is applied or a confirmation orders the resync.
    pub fn resolve_path_kept(&mut self, path: &str) { if !self.rows.is_empty() { self.rows.retain(|_, fault| fault.path.as_deref() != Some(path) || fault.kind == "unpublished-kept"); } }

    /// ✅️ A path applied or left the queue: its faults end.
    pub fn resolve_path(&mut self, path: &str) { if !self.rows.is_empty() { self.rows.retain(|_, fault| fault.path.as_deref() != Some(path)); } }

    /// ✅️ An origin was read again: its read faults end.
    /// 🚪️ The origin attests the floor again (or none is known): its `publish-held` finding is resolved.
    /// 🚷️ The origin is no longer retired: its `retired-put-refused` finding is resolved.
    pub fn resolve_retired_puts(&mut self, origin: &str) { if !self.rows.is_empty() { self.rows.retain(|_, fault| !(fault.origin == origin && (fault.kind == "retired-put-refused" || fault.kind == "probation-put-refused"))); } }

    /// 🔎️ Whether a finding of this kind is open.
    pub fn has_kind(&self, kind: &str) -> bool { self.rows.values().any(|fault| fault.kind == kind) }

    /// ✅️ A finding of one kind ends for every origin and path (the refold that raised it is done).
    pub fn resolve_kind(&mut self, kind: &str) { if !self.rows.is_empty() { self.rows.retain(|_, fault| fault.kind != kind); } }

    pub fn resolve_publish_held(&mut self, origin: &str) { if !self.rows.is_empty() { self.rows.retain(|_, fault| !(fault.origin == origin && fault.kind == "publish-held")); } }

    pub fn resolve_reads(&mut self, origin: &str) { if !self.rows.is_empty() { self.rows.retain(|_, fault| !(fault.origin == origin && matches!(fault.kind, "read-failed" | "newer-code"))); } }

    /// 🔎️ The open faults.
    pub fn open(&self) -> impl Iterator<Item = &Fault> { self.rows.values() }

    /// 🩺️ The bilingual findings, at most `limit`; a line set aside stays listed until the operator replays it.
    pub fn findings(&self, limit: usize) -> Vec<Value> { self.rows.values().take(limit).map(finding).collect() }
}

/// 🩺️ The finding of one fault.
pub fn finding(fault: &Fault) -> Value {
    let say = |language: &str| {
        let after = (fault.last_ms.saturating_sub(fault.since_ms) / 1000).to_string();
        let byte = fault.byte.map_or_else(|| "?".into(), |byte| byte.to_string());
        let values = [("origin", fault.origin.as_str()), ("segment", fault.segment.as_deref().unwrap_or("?")), ("byte", byte.as_str()), ("reason", fault.reason.as_str()), ("event", fault.event.as_deref().unwrap_or("?")), ("path", fault.path.as_deref().unwrap_or("?")), ("after", after.as_str())];
        let key = format!("fault.{}", fault.kind);
        semio_framework_runtime_language::render_bounded(MESSAGES[key.as_str()][language].as_str(), &key, &values, finding_text_maximum())
    };
    let bounded = |text: &str| semio_framework_runtime_language::clipped(text, finding_text_maximum());
    let mut value = json!({"version": 1, "kind": fault.kind, "origin": fault.origin, "reason": bounded(&fault.reason), "count": fault.count, "sinceMs": fault.since_ms, "lastMs": fault.last_ms, "sample": [], "en": say("en"), "de": say("de")});
    for (key, found) in [("path", fault.path.as_deref().map(|path| Value::from(bounded(path)))), ("segment", fault.segment.as_deref().map(|segment| Value::from(bounded(segment)))), ("byte", fault.byte.map(Value::from)), ("event", fault.event.as_deref().map(|event| Value::from(bounded(event))))] { if let Some(found) = found { value[key] = found; } }
    value
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
