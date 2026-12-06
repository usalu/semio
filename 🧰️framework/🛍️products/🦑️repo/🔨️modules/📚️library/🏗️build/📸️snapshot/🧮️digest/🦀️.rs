//! 🧮️ Computes the canonical digest of a sealed source cut.

use semio_framework_hash::{hex_lower, Sha256};
use serde::Deserialize;
use std::ffi::OsStr;
use std::io;
use std::sync::LazyLock;

static SCHEMA: LazyLock<serde_json::Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("snapshot digest protocol"));

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request { version: u8, cut: String }

fn run(cancelled: &dyn Fn() -> bool) -> Result<(), i32> {
    let protocol = &SCHEMA["definitions"]["Protocol"]["const"];
    let request: Request = serde_json::from_slice(&super::super::snapshot_request_bytes(protocol["maximumRequestBytes"].as_u64().unwrap(),protocol["maximumMilliseconds"].as_u64().unwrap(),cancelled)?).map_err(|_| 2)?;
    if Some(u64::from(request.version)) != SCHEMA["definitions"]["Request"]["properties"]["version"]["const"].as_u64() { return Err(2); }
    let bytes = super::physical_cut(&request.cut).map_err(|status| if status == 75 { 75 } else { 65 })?;
    let mut entries = super::closed_cut(&bytes).map_err(|_| 65)?.entries.0;
    entries.sort_unstable_by(|a, b| a.path.cmp(&b.path));
    let mut digest = Sha256::new();
    let mut previous = None;
    for row in &entries {
        let name = &row.path;
        if cancelled() { return Err(130); }
        if previous == Some(name) { return Err(65); }
        previous = Some(name);
        let value = row.hash.as_ref().ok_or(65)?;
        digest.update(name.as_bytes());
        digest.update(b"\0");
        digest.update(value.as_bytes());
        if row.identity.split(':').nth(3) == Some("x") {
            digest.update(SCHEMA["definitions"]["Protocol"]["const"]["executableMark"].as_str().unwrap().as_bytes());
        }
        digest.update(b"\n");
    }
    let result = serde_json::json!({"version":1,"digest":format!("sha256:{}",hex_lower(&digest.finalize())),"files":entries.len()});
    serde_json::to_writer(io::stdout().lock(), &result).map_err(|_| 1)
}

pub(super) fn try_run(argument: &OsStr, cancelled: &dyn Fn() -> bool) -> Option<i32> {
    if argument != SCHEMA["definitions"]["Protocol"]["const"]["argument"].as_str().unwrap() { return None; }
    Some(run(cancelled).err().unwrap_or(0))
}
