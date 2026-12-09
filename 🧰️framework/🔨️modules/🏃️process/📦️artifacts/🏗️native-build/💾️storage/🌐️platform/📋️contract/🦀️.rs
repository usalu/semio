//! 🌐️ The platform contract of native storage images: the image root `<directory>/m`, the reserved platform service entries, the fixed allocation envelope, a bounded physical directory inventory, and the path admissions that keep every application path inside its enforcing boundary and every child image a host-level sibling of its parent. The protocol constants are the `ImageProtocol` of the storage schema.
//! @see ../../🧬️schema/🔣️.json
//! @see ../../📍️sibling/🦀️.rs

use semio_framework_native_storage_sibling as sibling;
use serde_json::Value;
use std::path::{Component, Path, PathBuf};
use std::sync::LazyLock;

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../🧬️schema/🔣️.json")).expect("storage schema"));

fn protocol() -> &'static Value { &SCHEMA["definitions"]["ImageProtocol"]["const"] }

fn number(key: &str) -> u64 { protocol()[key].as_u64().unwrap_or_default() }

/// 📂️ The name of the mounted root directory of an image.
pub fn mount_directory() -> &'static str { protocol()["mountDirectory"].as_str().unwrap_or("m") }

/// 🧮️ The allocation unit of a fixed image in bytes.
pub fn unit_bytes() -> u64 { number("unitBytes") }

/// 🧮️ The smallest filesystem of a fixed image in bytes.
pub fn minimum_filesystem_bytes() -> u64 { number("minimumFilesystemBytes") }

/// 🏠️ The mounted root of an image directory.
pub fn image_root(directory: &Path) -> PathBuf { directory.join(mount_directory()) }

/// 🛂️ Whether a name is a reserved platform service entry; such entries are never application data.
pub fn service_entry(name: &str) -> bool { protocol()["reservedApplicationEntries"].as_array().is_some_and(|rows| rows.iter().any(|row| row.as_str().is_some_and(|row| row.eq_ignore_ascii_case(name)))) }

/// 📐️ Admits a fixed image allocation envelope: in range, a whole number of units, and at least one unit of headroom.
pub fn require_envelope(filesystem_bytes: u64, maximum_physical_bytes: u64) -> Result<(), String> {
    let (unit, maximum) = (unit_bytes(), 9_007_199_254_740_991u64);
    if filesystem_bytes < minimum_filesystem_bytes() || filesystem_bytes > maximum || maximum_physical_bytes > maximum || maximum_physical_bytes < 34_603_008 || filesystem_bytes % unit != 0 || maximum_physical_bytes < filesystem_bytes + unit { return Err("Invalid fixed image allocation envelope".to_owned()); }
    Ok(())
}

/// 📚️ Lists the names of one physical directory up to a bound; a symlink, a change during the read or more entries than the bound is refused.
pub fn directory_names(path: &Path, maximum: usize) -> Result<Vec<String>, String> {
    let bound = protocol()["maximumDirectoryInventoryEntries"].as_u64().unwrap_or_default() as usize;
    let before = std::fs::symlink_metadata(path).map_err(|error| error.to_string())?;
    if maximum > bound || !before.is_dir() || before.file_type().is_symlink() { return Err("Bounded physical Native directory required".to_owned()); }
    let mut names = Vec::new();
    for entry in std::fs::read_dir(path).map_err(|error| error.to_string())? {
        if names.len() >= maximum { return Err("Native directory inventory exceeds its owned bound".to_owned()); }
        names.push(entry.map_err(|error| error.to_string())?.file_name().to_string_lossy().into_owned());
    }
    let after = std::fs::symlink_metadata(path).map_err(|error| error.to_string())?;
    if after.file_type().is_symlink() || !same_entry(&before, &after) { return Err("Native directory inventory changed".to_owned()); }
    Ok(names)
}

#[cfg(unix)]
fn same_entry(left: &std::fs::Metadata, right: &std::fs::Metadata) -> bool { use std::os::unix::fs::MetadataExt; left.dev() == right.dev() && left.ino() == right.ino() }

#[cfg(not(unix))]
fn same_entry(left: &std::fs::Metadata, right: &std::fs::Metadata) -> bool { left.file_type() == right.file_type() }

#[cfg(unix)]
fn device(meta: &std::fs::Metadata) -> u64 { std::os::unix::fs::MetadataExt::dev(meta) }

#[cfg(not(unix))]
fn device(_: &std::fs::Metadata) -> u64 { 0 }

/// 🧭️ Admits an application path only inside its enforcing boundary: no escape, no symlink, no reserved service entry, no filesystem crossing except a shard mount point (`shard_mount` decides) of a mounted root; the path itself need not exist.
pub fn require_path(root: &Path, path: &Path, shard_mount: &dyn Fn(&Path, &Path) -> bool) -> Result<PathBuf, String> {
    if !path.is_absolute() || path.components().any(|part| matches!(part, Component::ParentDir | Component::CurDir)) { return Err("Materialized path required".to_owned()); }
    let suffix = path.strip_prefix(root).map_err(|_| "Native storage path escapes enforcing boundary".to_owned())?;
    let owner = std::fs::symlink_metadata(root).map_err(|error| error.to_string())?;
    if !owner.is_dir() || owner.file_type().is_symlink() { return Err("Native storage root identity changed".to_owned()); }
    let parts: Vec<_> = suffix.components().collect();
    if parts.first().is_some_and(|part| service_entry(&part.as_os_str().to_string_lossy())) { return Err("Native application path enters reserved platform service domain".to_owned()); }
    let (mut current, mut dev) = (root.to_path_buf(), device(&owner));
    for (index, part) in parts.iter().enumerate() {
        current.push(part);
        let status = match std::fs::symlink_metadata(&current) { Ok(status) => status, Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue, Err(error) => return Err(error.to_string()) };
        if status.file_type().is_symlink() { return Err("Native storage symlink escapes enforcing boundary".to_owned()); }
        if device(&status) != dev {
            if !status.is_dir() || root.file_name().is_none_or(|name| name != mount_directory()) || !root.parent().is_some_and(|parent| shard_mount(parent, &current)) { return Err("Native storage path crosses filesystem boundary".to_owned()); }
            dev = device(&status);
        }
        if index + 1 < parts.len() && !status.is_dir() { return Err("Native storage ancestor must be an original directory".to_owned()); }
    }
    Ok(path.to_path_buf())
}

/// 📍️ Admits a child image directory only as the host-level sibling `<parent directory>-<hash>` of its parent image and refuses every directory below the parent root; returns the hash.
pub fn require_child_path(parent_root: &Path, directory: &Path) -> Result<String, String> {
    if !directory.is_absolute() || directory.components().any(|part| matches!(part, Component::ParentDir | Component::CurDir)) { return Err("Materialized path required".to_owned()); }
    sibling::require(&sibling::parent_directory(parent_root)?, directory)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
