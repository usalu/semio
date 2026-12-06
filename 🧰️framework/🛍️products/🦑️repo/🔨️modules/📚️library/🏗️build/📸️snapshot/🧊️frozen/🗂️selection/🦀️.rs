//! 🗂️ Selects the command's admitted paths and writable files from one closed manifest.

use serde::Deserialize;
use std::collections::{BTreeMap, HashSet};
use std::ffi::OsStr;
use std::io::{self, Write};
use std::sync::LazyLock;

static SCHEMA: LazyLock<serde_json::Value> = LazyLock::new(|| serde_json::from_str(include_str!("🔣️.json")).expect("source selection protocol"));

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request { version: u8, cut: String, paths: Vec<String>, #[serde(rename = "ownNames")] own_names: Vec<String> }

fn select(cancelled: &dyn Fn() -> bool) -> Result<(), i32> {
    let rules = &SCHEMA["definitions"];
    let protocol = &rules["Protocol"]["const"];
    let maximum = protocol["maximumRequestBytes"].as_u64().unwrap();
    let request: Request = serde_json::from_slice(&super::super::snapshot_request_bytes(maximum,protocol["maximumMilliseconds"].as_u64().unwrap(),cancelled)?).map_err(|_| 2)?;
    let limit = rules["Paths"]["maxItems"].as_u64().unwrap() as usize;
    let length = rules["Path"]["maxLength"].as_u64().unwrap() as usize;
    if request.version != 1 || request.paths.len() > limit || request.own_names.len() > limit ||
        request.paths.iter().chain(&request.own_names).any(|s| s.is_empty() || s.chars().count() > length) { return Err(2); }
    let raw = super::physical_cut(&request.cut).map_err(|code| if code == 75 { 75 } else { 65 })?;
    let cut = super::closed_cut(&raw).map_err(|_| 65)?;
    let wanted: HashSet<_> = request.paths.iter().map(String::as_str).collect();
    let names: HashSet<_> = request.own_names.iter().map(String::as_str).collect();
    let mut hashes = BTreeMap::new();
    let mut lockfiles = BTreeMap::new();
    let mut owned = Vec::new();
    for row in &cut.entries.0 {
        if cancelled() { return Err(130); }
        let path = row.path.as_ref();
        let base = path.rsplit('/').next().unwrap_or(path);
        if names.contains(base) { owned.push(path); }
        if super::LOCKS.iter().any(|name| name == base) { lockfiles.insert(path, row.hash.as_deref()); }
        if wanted.contains(path) { hashes.insert(path, row.hash.as_deref()); }
    }
    if owned.len() > limit { return Err(75); }
    owned.sort_unstable();
    let result = serde_json::json!({"version":1,"files":cut.entries.0.len(),"hashes":hashes,"lockfiles":lockfiles,"owned":owned});
    let bytes = serde_json::to_vec(&result).map_err(|_| 1)?;
    if bytes.len() as u64 > protocol["maximumReplyBytes"].as_u64().unwrap() { return Err(75); }
    io::stdout().lock().write_all(&bytes).map_err(|_| 1)
}

pub(super) fn try_run(argument: &OsStr, cancelled: &dyn Fn() -> bool) -> Option<i32> {
    if argument != SCHEMA["definitions"]["Protocol"]["const"]["argument"].as_str().unwrap() { return None; }
    Some(select(cancelled).err().unwrap_or(0))
}
