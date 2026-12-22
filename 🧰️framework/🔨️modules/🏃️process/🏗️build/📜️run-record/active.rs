//! 🪪️ Tracks open run ownership without walking settled run directories on startup.

use super::{number, policy, text};
use serde_json::{json, Value};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

pub(super) fn roster(runs: &Path) -> PathBuf { runs.join(text(&policy()["activeDirectory"])) }

fn location(directory: &Path) -> io::Result<(PathBuf, &str)> {
    let name = directory.file_name().and_then(std::ffi::OsStr::to_str).ok_or(io::ErrorKind::InvalidInput)?;
    let parent = directory.parent().ok_or(io::ErrorKind::InvalidInput)?;
    Ok((roster(parent), name))
}

#[cfg(not(windows))]
fn open_new(folder: &Path, name: &str) -> io::Result<File> {
    match super::create_run_directory(folder) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists && fs::symlink_metadata(folder).is_ok_and(|meta| meta.is_dir()) => {}
        Err(error) => return Err(error),
    }
    super::open_output(&folder.join(name), true)
}

#[cfg(windows)]
fn open_new(folder: &Path, name: &str) -> io::Result<File> {
    let owner = match super::private_windows::Directory::create_at(folder) {
        Ok(owner) => owner,
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => super::private_windows::Directory::open(folder)?,
        Err(error) => return Err(error),
    };
    owner.file(name)
}

/// 🧷️ Records owner identity before the public running record is published.
pub(super) fn track(directory: &Path, pid: u64, started: u64) -> io::Result<()> {
    let (folder, name) = location(directory)?;
    let mut file = open_new(&folder, name)?;
    let result = writeln!(file, "{}", json!({"version":policy()["version"],"pid":pid,"startedAtMs":started}));
    drop(file);
    if result.is_err() { forget(directory); }
    result
}

pub(super) fn forget(directory: &Path) {
    let Ok((folder, name)) = location(directory) else { return };
    #[cfg(not(windows))]
    if fs::symlink_metadata(&folder).is_ok_and(|entry| entry.is_dir()) {
        let _ = fs::remove_file(folder.join(name));
    }
    #[cfg(windows)]
    if let Ok(owned) = super::private_windows::Directory::open(&folder) { let _ = owned.remove(name); }
}

fn read(directory: &Path) -> Option<(u64, u64)> {
    let (folder, name) = location(directory).ok()?;
    #[cfg(not(windows))]
    let file = {
        let path = folder.join(name);
        if !fs::symlink_metadata(&folder).ok()?.is_dir() || !fs::symlink_metadata(&path).ok()?.is_file() { return None; }
        File::open(path).ok()?
    };
    #[cfg(windows)]
    let file = super::private_windows::Directory::open(&folder).ok()?.open_read(name).ok()?;
    let limit = number(&policy()["maximumActiveClaimBytes"]);
    let mut bytes = Vec::new();
    file.take(limit.saturating_add(1)).read_to_end(&mut bytes).ok()?;
    if bytes.len() as u64 > limit { return None; }
    let record: Value = serde_json::from_slice(&bytes).ok()?;
    if record.as_object()?.len() != 3 || record["version"] != policy()["version"] { return None; }
    Some((record["pid"].as_u64().filter(|pid| *pid > 0)?, record["startedAtMs"].as_u64()?))
}

/// 🧹️ Retires an interrupted registration only when its unpublished record and its owner are absent.
pub(super) fn retire_unpublished(directory: &Path, seen: &dyn Fn(u64) -> super::Seen, boot: u64) {
    let record = directory.join(text(&policy()["recordFile"]));
    if fs::symlink_metadata(record).is_err_and(|error| error.kind() == io::ErrorKind::NotFound) {
        if let Some((pid, started)) = read(directory) {
            if super::owner_gone(pid, started, seen, boot).is_some() { forget(directory); }
        }
    }
}
