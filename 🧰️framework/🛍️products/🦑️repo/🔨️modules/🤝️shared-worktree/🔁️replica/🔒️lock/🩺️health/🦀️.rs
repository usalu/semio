//! 🩺️ The health record `.cache/f/health.json` (schema `Health` of the resilience module): written through tmp + rename after validation, read back only when valid.
//! @see ../../../🛡️resilience/🧬️schema/🔣️.json `Health`

use super::{resilience, Paths};
use serde_json::Value;
use std::{fs, io};

/// ✍️ Validates and replaces the health file; advisory, so there is no fsync.
pub fn write(paths: &Paths, health: &Value) -> io::Result<()> {
    let text = health.to_string();
    resilience("Health").validate_json(&text).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, format!("{error:?}")))?;
    fs::create_dir_all(&paths.directory)?;
    let temporary = paths.health.with_extension(format!("json.{}.tmp", std::process::id()));
    fs::write(&temporary, text)?;
    fs::rename(&temporary, &paths.health).inspect_err(|_| { let _ = fs::remove_file(&temporary); })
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
    resilience("Health").validate_json(&text).ok()?;
    serde_json::from_str(&text).ok()
}
