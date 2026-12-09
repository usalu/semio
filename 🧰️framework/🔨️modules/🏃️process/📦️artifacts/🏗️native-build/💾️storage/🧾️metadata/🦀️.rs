//! 🧾️ Flushes a physical directory after its enclosing native port has admitted the backing: the whole ancestry from the directory up to the backing root must be physical directories on one device, and it must be unchanged before and after the flush.
//! @see ../🔌️port/🦀️.rs

use std::fs::{File, Metadata};
use std::path::{Component, Path, PathBuf};

const MAXIMUM_ANCESTORS: usize = 64;

#[cfg(unix)]
fn identity(meta: &Metadata) -> (u64, u64) { use std::os::unix::fs::MetadataExt; (meta.dev(), meta.ino()) }

#[cfg(windows)]
fn identity(meta: &Metadata) -> (u64, u64) { use std::os::windows::fs::MetadataExt; (0, meta.creation_time()) }

fn canonical(path: &Path) -> bool { path.is_absolute() && path.components().all(|part| !matches!(part, Component::ParentDir | Component::CurDir)) }

fn custody(root: &Path, directory: &Path, check: &dyn Fn() -> Result<(), String>) -> Result<Vec<(PathBuf, (u64, u64))>, String> {
    let mut rows = Vec::new();
    let mut path = directory.to_path_buf();
    loop {
        check()?;
        let meta = std::fs::symlink_metadata(&path).map_err(|error| error.to_string())?;
        if !meta.is_dir() || meta.file_type().is_symlink() || rows.len() >= MAXIMUM_ANCESTORS { return Err("Physical Native metadata ancestry required".to_owned()); }
        rows.push((path.clone(), identity(&meta)));
        if path == root { break; }
        match path.parent() { Some(parent) if parent != path => path = parent.to_path_buf(), _ => return Err("Native metadata ancestry escaped image".to_owned()) }
    }
    #[cfg(unix)]
    { let device = rows.last().map(|row| row.1 .0); if rows.iter().any(|row| Some(row.1 .0) != device) { return Err("Native metadata crosses filesystem".to_owned()); } }
    Ok(rows)
}

fn verify(rows: &[(PathBuf, (u64, u64))], check: &dyn Fn() -> Result<(), String>) -> Result<(), String> {
    for (path, before) in rows {
        check()?;
        let meta = std::fs::symlink_metadata(path).map_err(|error| error.to_string())?;
        if !meta.is_dir() || meta.file_type().is_symlink() || identity(&meta) != *before { return Err("Native metadata ancestry changed".to_owned()); }
    }
    Ok(())
}

fn open(directory: &Path) -> std::io::Result<File> {
    #[cfg(windows)]
    { use std::os::windows::fs::OpenOptionsExt; std::fs::OpenOptions::new().write(true).custom_flags(0x0200_0000).open(directory) }
    #[cfg(not(windows))]
    { File::open(directory) }
}

/// 💾️ Flushes a physical directory of a backing; `check` is the caller's cancellation and deadline.
pub fn sync_directory(root: &Path, directory: &Path, check: &dyn Fn() -> Result<(), String>) -> Result<(), String> {
    check()?;
    if !canonical(root) || !canonical(directory) { return Err("Canonical Native metadata paths required".to_owned()); }
    if !directory.starts_with(root) { return Err("Native metadata directory escapes backing".to_owned()); }
    let rows = custody(root, directory, check)?;
    let before = std::fs::symlink_metadata(directory).map_err(|error| error.to_string())?;
    check()?;
    let handle = open(directory).map_err(|error| error.to_string())?;
    check()?;
    let meta = handle.metadata().map_err(|error| error.to_string())?;
    if !meta.is_dir() || identity(&meta) != identity(&before) { return Err("Exact Native metadata descriptor required".to_owned()); }
    handle.sync_all().map_err(|error| error.to_string())?;
    check()?;
    verify(&rows, check)?;
    check()?;
    verify(&rows, check)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
