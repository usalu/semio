//! 🪪️ Bounded worker disk, replica access, mapping and descriptive host observations.

use semio_framework_filesystem_workspace::Workspace;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::io;
use std::path::Path;
use std::sync::mpsc::Sender;
use std::time::{Instant, UNIX_EPOCH};

use super::super::{readiness::limit, store::{origin_names, read_parallel}};

#[path = "../../../../../🧺️fleet-collect/🪟️status/🦀️.rs"]
mod collection;

/// 📏️ The caller's admitted policy for reading worker status records.
pub struct Policy {
    pub maximum_bytes: u64,
    pub mapping_fresh_seconds: u64,
    pub deadline: Instant,
}

impl Policy {
    fn record(&self, root: &Workspace, origin: &str, file: &str) -> Option<(Value, f64)> {
        let (bytes, modified) = self.bounded_bytes(root, origin, file, self.maximum_bytes)?;
        Some((serde_json::from_slice(&bytes).ok()?, modified))
    }

    fn bounded_bytes(&self, root: &Workspace, origin: &str, file: &str, maximum: u64) -> Option<(Vec<u8>, f64)> {
        let path = format!("v1/origins/{origin}/{file}");
        let mut bytes = Vec::new();
        let modified = root.observe_modified_bytes(&path, maximum, &|| Instant::now() >= self.deadline, &mut |part| bytes.extend_from_slice(part)).ok()??;
        let modified = modified.duration_since(UNIX_EPOCH).ok()?.as_secs_f64() * 1000.0;
        Some((bytes, modified))
    }
}

fn seconds(delta_ms: f64) -> u64 { (delta_ms / 1000.0).floor() as u64 }
fn count(value: &Value) -> u64 { value.as_f64().unwrap_or_default() as u64 }

fn rows(value: &Value) -> impl Iterator<Item = &Value> { value.as_array().into_iter().flatten().filter(|row| row.is_object() || row.is_array()) }

fn descriptive_text(value: Option<&Value>) -> String {
    match value {
        None => "undefined".into(),
        Some(Value::String(text)) => text.clone(),
        Some(Value::Object(_)) => "[object Object]".into(),
        Some(Value::Array(rows)) => rows.iter().map(|row| if row.is_null() {String::new()} else {descriptive_text(Some(row))}).collect::<Vec<_>>().join(","),
        Some(value) => value.to_string(),
    }
}

fn disk(value: &Value, now: u64) -> Option<Value> {
    let volume = &value["volume"];
    let at = value["atMs"].as_f64()?;
    let free = volume["freeBytes"].as_f64()? as u64;
    let total = volume["totalBytes"].as_f64()? as u64;
    let (mut images, mut tickets, mut largest) = (0u64, 0u64, None::<(String,u64)>);
    for partition in rows(&value["partitions"]) {
        let name = descriptive_text(partition.get("name"));
        let size = count(&partition["allocatedBytes"]);
        for entry in rows(&partition["top"]) {
            let path = descriptive_text(entry.get("path"));
            let bytes = count(&entry["allocatedBytes"]);
            if path.starts_with("fixed.") { images = images.saturating_add(bytes); }
            else if name.starts_with("root/") && matches!(path.rsplit('/').next(), Some("🗑️generated" | "🗑generated")) {
                tickets = tickets.saturating_add(bytes);
            }
        }
        if largest.as_ref().is_none_or(|(_, previous)| size > *previous) { largest = Some((name,size)); }
    }
    Some(json!({
        "ageSeconds": seconds(now as f64 - at), "freeBytes": free, "totalBytes": total,
        "imagesBytes": images, "ticketOutputBytes": tickets,
        "largest": largest.map(|(name, bytes)| json!({"name":name,"bytes":bytes}))
    }))
}

fn access(value: &Value, origin: &str) -> Option<Value> {
    let state = value["state"].as_str()?;
    (value["version"].as_f64() == Some(1.0) && value["originId"] == origin
        && matches!(state,"denied"|"waiting-for-consent")).then(|| json!(state))
}

fn mapping(value: &Value, now: u64, modified: f64, fresh_seconds: u64) -> Option<Value> {
    let age = seconds(now as f64 - modified);
    if age > fresh_seconds { return None; }
    let owners = &value["sources"]["owners"];
    let queue = &owners["presence"]["mappingQueue"];
    if !(queue.is_object() || queue.is_array()) { return None; }
    let waits = queue["waiting"].as_array().map(Vec::as_slice).unwrap_or_default();
    let mut longest = (0.0, "grant");
    for wait in waits {
        if wait.is_null() { return None; }
        if let Some(duration) = wait["waitedMilliseconds"].as_f64().filter(|duration| *duration > longest.0) {
            longest = (duration, wait["step"].as_str()?);
        }
    }
    if !matches!(longest.1, "slot" | "grant") { return None; }
    let head = &queue["head"];
    let shared = &queue["granted"]["shared"];
    let optional = |value: &Value| value.as_number().cloned();
    let holder_kind = head["holderKind"].as_str().filter(|kind| matches!(*kind, "shared" | "exclusive"));
    let holder_command = head["holderCommand"].as_str().map(|value| String::from_utf16_lossy(&value.encode_utf16().take(120).collect::<Vec<_>>()));
    let elapsed = |value: &Value| seconds(value.as_f64().unwrap_or_default());
    Some(json!({
        "taken":optional(&owners["taken"]), "waiting":waits.len(), "step":(!waits.is_empty()).then_some(longest.1),
        "longestWaitedSeconds":seconds(longest.0), "holderKind":holder_kind, "holderPid":optional(&head["holderPid"]),
        "holderCommand":holder_command, "holderSeconds":optional(&head["holderSeconds"]), "queued":optional(&head["queued"]),
        "sharedGrants":count(&shared["count"]), "sharedWaitedSeconds":elapsed(&shared["waitedMilliseconds"]),
        "sharedLongestSeconds":elapsed(&shared["maximumMilliseconds"]),
        "exclusiveHeldSeconds":elapsed(&queue["exclusiveHeld"]["waitedMilliseconds"]), "ageSeconds":age,
    }))
}

fn is_address_origin(name: &str) -> bool {
    name.len() <= 64 && name.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && name.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

fn label(value: &Value) -> Option<String> {
    let label = value["hostLabel"].as_str()?;
    (label.len() <= 63 && label.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric)
        && label.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')).then(|| label.into())
}

fn label_base(label: &str) -> &str {
    label.rsplit_once('-').filter(|(_, suffix)| !suffix.is_empty() && suffix.bytes().all(|byte| byte.is_ascii_digit())).map_or(label, |(base, _)| base)
}

fn host_name(labels: &BTreeMap<String, String>, origin: &str) -> Value {
    let Some(label) = labels.get(origin) else { return json!({"state":"unknown","label":null,"others":[]}); };
    if let Some(claimed) = label.strip_prefix("semio-").filter(|other| is_address_origin(other) && *other != origin) {
        return json!({"state":"named-as","label":label,"others":[claimed]});
    }
    let base = label_base(label);
    let others: Vec<_> = labels.iter().filter(|(other, label)| *other != origin && label_base(label) == base).map(|(name, _)| name).collect();
    json!({"state":if others.is_empty() {"ok"} else {"duplicate"},"label":label,"others":others})
}

pub(super) fn project(root: &Path, base: &Path, names: Vec<String>, now: u64, policy: Policy, output: &Sender<Value>) -> io::Result<bool> {
    if names.is_empty() { return Ok(true); }
    let workspace = Workspace::new(root).map_err(io::Error::other)?;
    let policy = std::sync::Arc::new(policy);
    let report = policy.clone();
    let observed = workspace.clone();
    for frame in read_parallel(names.clone(), limit("parallelism"), move |origin| {
        let mut details = Map::new();
        let policy = &report;
        if let Some(value) = policy.record(&observed, origin, "partitions.json").and_then(|(value, _)|disk(&value, now)) {
            details.insert("disk".into(),value);
        }
        if let Some(value) = policy.record(&observed, origin, "access.json").and_then(|(value, _)|access(&value,origin)) {
            details.insert("access".into(),value);
        }
        if let Some(value) = policy.record(&observed, origin, "slice-memory.json").and_then(|(value, modified)|mapping(&value,now,modified,policy.mapping_fresh_seconds)) {
            details.insert("mapping".into(),value);
        }
        if let Some(value) = collection::observe(now, &|| Instant::now() >= policy.deadline, |name, maximum| policy.bounded_bytes(&observed,origin,name,maximum).map(|(bytes,_)|bytes)) {
            details.insert("collect".into(),value);
        }
        (!details.is_empty()).then(|| json!({"type":"enrichment","origin":origin,"details":details}))
    }).into_iter().flatten() {
        if output.send(frame).is_err() { return Ok(false); }
    }
    let (known, listed) = origin_names(base, limit("maximumEntries"), is_address_origin)?;
    if !listed || known.len() > limit("maximumOrigins") { return Ok(false); }
    let deadline = policy.deadline;
    let labels: BTreeMap<_,_> = read_parallel(known,limit("parallelism"),move |origin| {
        policy.record(&workspace,origin,"addresses.json").and_then(|(record,_)|label(&record)).map(|label|(origin.clone(), label))
    }).into_iter().flatten().collect();
    if Instant::now() >= deadline { return Ok(false); }
    for origin in names {
        if output.send(json!({"type":"enrichment","origin":origin,"details":{"hostName":host_name(&labels,&origin)}})).is_err() {
            return Ok(false);
        }
    }
    Ok(true)
}
