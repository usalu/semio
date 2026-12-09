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

/// 👀️ Reads the health file; `None` when it is missing, torn or invalid.
pub fn read(paths: &Paths) -> Option<Value> {
    let text = fs::read_to_string(&paths.health).ok()?;
    resilience("Health").validate_json(&text).ok()?;
    serde_json::from_str(&text).ok()
}
