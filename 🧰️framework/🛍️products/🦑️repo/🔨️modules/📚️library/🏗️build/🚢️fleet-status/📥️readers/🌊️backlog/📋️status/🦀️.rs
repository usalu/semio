//! 📋️ The local status record of the replica backlog (`.cache/f/replica-status.json`, schema `ReplicaStatusRecord`): the facts of the last reading with a freshness stamp, written by the replica daemon (`source` daemon) or, when the record was missing or stale, by the reader that had to walk the store (`source` reader). A fresh record is read instead of the store.
//! @see ../../../🧬️schema/🔣️.json `ReplicaStatusRecord`

use semio_framework_io_ordered_json::Json;
use semio_framework_repo_fleet_status::text::SCHEMA;
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::{json, Value};
use std::{fs, io::Read, path::{Path, PathBuf}, sync::LazyLock};

/// 🚫️ Why a record could not serve a reading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Miss { Missing, Stale, Damaged }

impl Miss {
    /// 🏷️ The `reason` the next record carries, as the schema names it.
    pub fn reason(self) -> &'static str { match self { Miss::Missing => "missing", Miss::Stale => "stale", Miss::Damaged => "damaged" } }
}

static RECORD: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
    let schema = json!({"$ref": "#/definitions/ReplicaStatusRecord", "definitions": {"ReplicaStatusRecord": SCHEMA["definitions"]["ReplicaStatusRecord"]}});
    OwnedJsonSchemaValidator::compile(&schema.to_string()).expect("replica status record schema")
});

fn policy(key: &str) -> u64 { SCHEMA["definitions"]["NativeBacklogReadPolicy"]["const"][key].as_u64().expect("native backlog limit") }

/// 📍️ The record next to the observation cache of the backlog reader.
pub fn file(cache: &Path) -> PathBuf { cache.with_file_name("replica-status.json") }

/// 🆔️ The origin this machine writes the record for: the one `machine.json` names, else `local`.
pub fn origin(cache: &Path) -> String {
    fs::read_to_string(cache.with_file_name("machine.json")).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok()).and_then(|value| value["originId"].as_str().map(str::to_owned)).filter(|name| !name.is_empty() && name.len() <= 40).unwrap_or_else(|| "local".to_owned())
}

/// 📖️ The facts a fresh, valid record holds, or why it cannot serve this reading.
pub fn load(file: &Path, now: u64) -> Result<Json, Miss> {
    let mut text = String::new();
    match fs::File::open(file) {
        Ok(input) => { input.take(policy("maximumStatusBytes") + 1).read_to_string(&mut text).map_err(|_| Miss::Damaged)?; }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Err(Miss::Missing),
        Err(_) => return Err(Miss::Damaged),
    }
    if text.len() as u64 > policy("maximumStatusBytes") || RECORD.validate_json(&text).is_err() { return Err(Miss::Damaged); }
    let record = Json::parse(&text).ok_or(Miss::Damaged)?;
    let field = |name: &str| record.entries().iter().find(|(key, _)| key == name).map(|(_, value)| value);
    let wall = serde_json::from_str::<Value>(&text).ok().and_then(|value| value["wallMs"].as_u64()).ok_or(Miss::Damaged)?;
    if now.saturating_sub(wall) > policy("statusFreshMilliseconds") { return Err(Miss::Stale); }
    let backlog = field("backlog").ok_or(Miss::Damaged)?;
    let empty = |name: &str| backlog.entries().iter().find(|(key, _)| key == name).is_none_or(|(_, value)| matches!(value, Json::Arr(rows) if rows.is_empty()));
    Ok(if empty("over") && empty("toolOutput") { Json::obj() } else { Json::obj().with("backlog", backlog.clone()) })
}

/// 💾️ Publishes the facts of a reading atomically; a failure to write never fails the reading.
pub fn publish(file: &Path, origin: &str, now: u64, miss: Miss, facts: &Json) {
    let backlog = facts.entries().iter().find(|(key, _)| key == "backlog").map_or_else(|| Json::obj().with("over", Json::Arr(Vec::new())).with("toolOutput", Json::Arr(Vec::new())), |(_, value)| value.clone());
    let text = Json::obj().with("version", Json::Int(1)).with("source", Json::str("reader")).with("origin", Json::str(origin)).with("wallMs", Json::Int(now as i64)).with("reason", Json::str(miss.reason())).with("backlog", backlog).pretty();
    if RECORD.validate_json(&text).is_err() { return; }
    let temporary = file.with_extension(format!("{}.tmp", std::process::id()));
    if file.parent().is_some_and(|parent| fs::create_dir_all(parent).is_ok()) && fs::write(&temporary, text).is_ok() && fs::rename(&temporary, file).is_err() { let _ = fs::remove_file(&temporary); }
}

#[cfg(test)]
#[path = "../🧪️tests/📋️status/🦀️.rs"]
mod tests;
