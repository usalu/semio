//! 📂️ The identity of the underlying mount directory of a native image: exact directory observations that carry no image, path, port or retirement authority; the mode the detached guard leaves on it (the held mode without its withdrawn write bits); the binding of a published identity to the current backing device namespace, which a reboot renumbers; and the refusal of any write below a bare mount point.
//! @see 🧬️schema/🔣️.json
//! @see 🧪️tests/🔣️.json

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("mount schema"));

/// 📂️ Exact underlying directory observation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Directory { pub dev: String, pub ino: String, pub mode: u32 }

fn decimal(text: &str, allow_zero: bool) -> bool { !text.is_empty() && text.len() <= 20 && text.bytes().all(|byte| byte.is_ascii_digit()) && (text == "0" && allow_zero || !text.starts_with('0')) }

/// 🧬️ Validates copied finite directory DATA against the sole cross-platform receipt schema.
pub fn read(value: &Value) -> Result<Directory, String> {
    let row: Directory = serde_json::from_value(value.clone()).map_err(|_| "Closed underlying mount directory identity required".to_owned())?;
    if !decimal(&row.dev, true) || !decimal(&row.ino, false) { return Err("Closed underlying mount directory identity required".to_owned()); }
    Ok(row)
}

#[cfg(unix)]
fn identity(path: &Path) -> Result<Directory, String> {
    use std::os::unix::fs::MetadataExt;
    let meta = std::fs::symlink_metadata(path).map_err(|error| error.to_string())?;
    if !meta.is_dir() || meta.file_type().is_symlink() { return Err("Actual underlying mount directory required".to_owned()); }
    Ok(Directory { dev: meta.dev().to_string(), ino: meta.ino().to_string(), mode: meta.mode() })
}

#[cfg(not(unix))]
fn identity(path: &Path) -> Result<Directory, String> {
    let meta = std::fs::symlink_metadata(path).map_err(|error| error.to_string())?;
    if !meta.is_dir() || meta.file_type().is_symlink() { return Err("Actual underlying mount directory required".to_owned()); }
    Ok(Directory { dev: "0".to_owned(), ino: "1".to_owned(), mode: 0o40755 })
}

/// 🔎️ Observes a real no-link directory before activation; only the actual creator retains its claim.
pub fn observe(path: &Path) -> Result<Directory, String> {
    if path.to_str().is_none_or(|text| text.chars().count() > 256) || !path.is_absolute() || path.components().any(|part| matches!(part, std::path::Component::ParentDir | std::path::Component::CurDir)) { return Err("Canonical bounded underlying mount directory required".to_owned()); }
    identity(path)
}

/// 🔐️ The mode the detached guard leaves on an underlying mount directory: the held mode without its write bits, so a writer below a detached mount point fails loudly while type and read bits stay exact.
pub fn guarded_mode(mode: u64) -> Result<u32, String> {
    if mode > 4_294_967_295 { return Err("Closed underlying mount directory mode required".to_owned()); }
    let withdrawn = SCHEMA["definitions"]["DetachedGuardProtocol"]["const"]["withdrawnModeBits"].as_u64().unwrap_or_default() as u32;
    Ok(mode as u32 & !withdrawn)
}

/// ⚖️ Admits the held mode or its guarded form, never a wider, other-typed or otherwise changed mode.
pub fn mode_admitted(held: u32, actual: u32) -> bool { actual == held || guarded_mode(u64::from(held)).is_ok_and(|guarded| guarded == actual) }

/// 🔏️ Refuses changed or replaced original directories after actual kernel detachment; the detached guard's withdrawn write bits are no change.
pub fn require(path: &Path, expected: &Directory) -> Result<(), String> {
    let held = read(&serde_json::to_value(expected).map_err(|error| error.to_string())?)?;
    let actual = observe(path)?;
    if actual.dev != held.dev || actual.ino != held.ino || !mode_admitted(held.mode, actual.mode) { return Err("Original underlying mount directory changed".to_owned()); }
    Ok(())
}

/// 🛑️ Read-only preflight refuses unknown entries before a private creator may remove any owned file.
pub fn require_empty(path: &Path, expected: &Directory, check: &dyn Fn() -> Result<(), String>) -> Result<(), String> {
    check()?;
    require(path, expected)?;
    check()?;
    let mut entries = std::fs::read_dir(path).map_err(|error| error.to_string())?;
    check()?;
    let maximum = SCHEMA["definitions"]["TeardownProtocol"]["const"]["maximumEntries"].as_u64().unwrap_or_default();
    if entries.next().is_some() || maximum != 0 { return Err("Unknown entry in original underlying mount directory".to_owned()); }
    require(path, expected)?;
    check()
}

/// 🪢️ Binds publication DATA to the current anchored backing namespace without transferring ownership.
pub fn bind_published(published: &Directory, published_backing_device: &str, current_backing_device: &str) -> Result<Directory, String> {
    if !decimal(published_backing_device, true) || !decimal(current_backing_device, true) { return Err("Closed published Native directory binding required".to_owned()); }
    if published.dev != published_backing_device { return Err("Original published backing device namespace required".to_owned()); }
    read(&serde_json::json!({"dev": current_backing_device, "ino": published.ino, "mode": published.mode}))
}

/// 🧭️ Captures fresh bounded no-link backing ancestry as observations; the returned check refuses any ancestor that changed.
pub fn capture_ancestry(directory: &Path) -> Result<impl Fn() -> Result<(), String>, String> {
    let maximum = SCHEMA["definitions"]["LiveAncestryProtocol"]["const"]["maximumEntries"].as_u64().unwrap_or(64) as usize;
    let mut held: Vec<(PathBuf, Directory)> = Vec::new();
    for path in directory.ancestors() {
        if held.len() >= maximum { return Err("storage.bounded-live-native-backing-ancestry-required".to_owned()); }
        held.push((path.to_path_buf(), observe(path)?));
    }
    Ok(move || held.iter().try_for_each(|(path, identity)| require(path, identity)))
}

/// 🧲️ Whether an image is mounted at the path: a directory whose device differs from its parent's. A missing or other-typed path is not a mount.
pub fn mounted(path: &Path) -> bool {
    let (Ok(row), Some(parent)) = (std::fs::symlink_metadata(path), path.parent()) else { return false };
    let Ok(above) = std::fs::symlink_metadata(parent) else { return false };
    row.is_dir() && !row.file_type().is_symlink() && device(&row) != device(&above)
}

#[cfg(unix)]
fn device(meta: &std::fs::Metadata) -> u64 { std::os::unix::fs::MetadataExt::dev(meta) }

#[cfg(not(unix))]
fn device(_: &std::fs::Metadata) -> u64 { 0 }

/// 🚧️ Refuses an attach over a bare mount point that holds entries (the mount would hide them and they would keep their host blocks); names up to eight. A mounted or missing path passes.
pub fn require_bare(path: &Path) -> Result<(), String> {
    if mounted(path) { return Ok(()); }
    let Ok(rows) = std::fs::read_dir(path) else { return Ok(()) };
    let names: Vec<String> = rows.filter_map(|row| row.ok().map(|row| row.file_name().to_string_lossy().into_owned())).collect();
    if names.is_empty() { Ok(()) } else { Err(format!("storage.mount-point-holds-stray-entries: {} holds {} entries: {}", path.display(), names.len(), names.iter().take(8).cloned().collect::<Vec<_>>().join(", "))) }
}

/// 🛑️ Refuses a write below a path declared as an image mount point while no image is mounted there.
pub fn require_mounted(path: &Path) -> Result<(), String> { if mounted(path) { Ok(()) } else { Err(format!("storage.image-not-mounted-writer-refused: {}", path.display())) } }

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
