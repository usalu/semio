//! 🩺️ The health record `.cache/f/health.json` (schema `Health` of the resilience module): written through tmp + rename after validation, read back only when valid.
//! @see ../../../🛡️resilience/🧬️schema/🔣️.json `Health`

use super::{resilience, Paths};
use serde_json::Value;
use std::{fs, io};

static HEALTH: std::sync::LazyLock<semio_framework_schema_validator::OwnedJsonSchemaValidator> = std::sync::LazyLock::new(|| resilience("Health"));
static FINDING: std::sync::LazyLock<semio_framework_schema_validator::OwnedJsonSchemaValidator> = std::sync::LazyLock::new(|| resilience("Finding"));
static MAXIMUM_FINDINGS: std::sync::LazyLock<usize> = std::sync::LazyLock::new(|| serde_json::from_str::<Value>(super::RESILIENCE_SCHEMA).expect("resilience schema")["definitions"]["Health"]["properties"]["findings"]["maxItems"].as_u64().expect("finding list maximum") as usize);
static WRITES: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// 🧺️ `health` without the findings that break `Finding`, at most as many of the others as `Health` lists, and one sentence per dropped one (twin of `siftFindingsV1`).
pub fn sift(health: &Value) -> (Value, Vec<String>) {
    let (mut record, mut kept, mut dropped) = (health.clone(), Vec::new(), Vec::new());
    for (index, finding) in health["findings"].as_array().into_iter().flatten().enumerate() {
        match FINDING.validate_json(&finding.to_string()) {
            Ok(_) => kept.push(finding.clone()),
            Err(error) => dropped.push(format!("findings[{index}] {} {}: {error:?}", finding["kind"].as_str().unwrap_or("?"), finding["origin"].as_str().unwrap_or("?"))),
        }
    }
    kept.truncate(*MAXIMUM_FINDINGS);
    if let Some(fields) = record.as_object_mut() {
        if kept.is_empty() { fields.remove("findings"); } else { fields.insert("findings".to_owned(), Value::Array(kept)); }
    }
    (record, dropped)
}

fn publish(paths: &Paths, health: &Value) -> io::Result<Vec<String>> {
    let (mut record, dropped) = sift(health);
    HEALTH.validate_json(&record.to_string()).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, format!("{error:?}")))?;
    if let Some(last) = read(paths).filter(|last| last["pid"] == record["pid"] && last["wallMs"].as_u64() > record["wallMs"].as_u64()) { record["wallMs"] = last["wallMs"].clone(); }
    let text = record.to_string();
    fs::create_dir_all(&paths.directory)?;
    let temporary = paths.health.with_extension(format!("json.{}.tmp", std::process::id()));
    fs::write(&temporary, text)?;
    fs::rename(&temporary, &paths.health).inspect_err(|_| { let _ = fs::remove_file(&temporary); })?;
    Ok(dropped)
}

/// ✍️ Serializes and validates health publications, preserving newer records of the same daemon; answers the findings it had to drop.
pub fn write(paths: &Paths, health: &Value) -> io::Result<Vec<String>> {
    let _guard = WRITES.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    publish(paths, health)
}

/// 💓️ Renews the latest record of the expected daemon without replacing a concurrent main-loop update.
pub fn renew(paths: &Paths, pid: u64, wall: u64, phase: &str, minimum_ms: u64) -> io::Result<bool> {
    let _guard = WRITES.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let Some(last) = read(paths).filter(|record| record["pid"].as_u64() == Some(pid)) else { return Ok(false) };
    let Some(next) = pulse(&last, wall, phase, minimum_ms) else { return Ok(false) };
    publish(paths, &next)?;
    Ok(true)
}

/// 💓️ The heartbeat of its own timer (twin of `healthPulseV1`): the record to write while a long turn runs, `wallMs` renewed and `sweep` saying `verifying` since the first pulse; `None` while `last` is younger than `minimum_ms`.
pub fn pulse(last: &Value, wall: u64, phase: &str, minimum_ms: u64) -> Option<Value> {
    let before = last["wallMs"].as_u64()?;
    if wall.saturating_sub(before) < minimum_ms { return None; }
    let since = last["sweep"]["sinceMs"].as_u64().unwrap_or(before);
    let mut next = last.clone();
    next["wallMs"] = Value::from(wall);
    next["sweep"] = serde_json::json!({"state": "verifying", "phase": phase, "sinceMs": since});
    Some(next)
}

/// 👀️ Reads the health file; `None` when it is missing, torn or invalid.
pub fn read(paths: &Paths) -> Option<Value> {
    let text = fs::read_to_string(&paths.health).ok()?;
    HEALTH.validate_json(&text).ok()?;
    serde_json::from_str(&text).ok()
}
