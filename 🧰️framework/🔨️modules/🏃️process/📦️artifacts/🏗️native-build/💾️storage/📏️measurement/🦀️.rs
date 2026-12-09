//! 📏️ Captures the immutable physical size of an owned artifact tree and the conservative bounded copy admission of its publication, under caller-held custody: nothing is followed, no payload is read, and a tree that changes while it is measured is refused.
//! @see 🧬️schema/🔣️.json
//! @see 🧪️tests/🧫️fixtures/🔣️.json

use std::path::{Path, PathBuf};

/// ⏱️ Entries walked between two progress publications; cancellation is still checked at every entry.
pub const PROGRESS_INTERVAL: usize = 256;
const QUANTUM: u64 = 65_536;

/// 📏️ The measured tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Measurement { pub logical_bytes: u64, pub allocated_bytes: u64, pub files: u64, pub directories: u64, pub reservation_bytes: u64 }

/// 🎚️ The capacity the measurement is admitted against.
#[derive(Debug, Clone, Copy)]
pub struct Options { pub maximum_bytes: u64, pub receipt_bytes: u64, pub copies: u64 }

fn round(bytes: u64) -> u64 { bytes.div_ceil(QUANTUM) * QUANTUM }

fn add(left: u64, right: u64) -> Result<u64, String> { left.checked_add(right).ok_or_else(|| "Artifact measurement capacity overflow".to_owned()) }

#[cfg(unix)]
fn identity(meta: &std::fs::Metadata) -> String {
    use std::os::unix::fs::MetadataExt;
    format!("{}:{}:{}:{}:{}:{}:{}:{}", meta.dev(), meta.ino(), meta.mode(), meta.nlink(), meta.size(), meta.blocks(), meta.mtime_nsec() + meta.mtime() * 1_000_000_000, meta.ctime_nsec() + meta.ctime() * 1_000_000_000)
}

#[cfg(not(unix))]
fn identity(meta: &std::fs::Metadata) -> String { format!("{}:{:?}", meta.len(), meta.modified().ok()) }

#[cfg(unix)]
fn allocated(meta: &std::fs::Metadata) -> u64 { std::os::unix::fs::MetadataExt::blocks(meta) * 512 }

#[cfg(not(unix))]
fn allocated(meta: &std::fs::Metadata) -> u64 { meta.len().div_ceil(4096) * 4096 }

#[cfg(unix)]
fn links(meta: &std::fs::Metadata) -> u64 { std::os::unix::fs::MetadataExt::nlink(meta) }

#[cfg(not(unix))]
fn links(_: &std::fs::Metadata) -> u64 { 1 }

struct Walk<'a> { options: Options, copy_bytes: u64, logical: u64, allocated: u64, files: u64, directories: u64, visited: usize, observations: Vec<(PathBuf, String)>, progress: &'a mut dyn FnMut(), cancelled: &'a dyn Fn() -> bool }

impl Walk<'_> {
    fn admit(&self) -> Result<(), String> {
        if add(self.copy_bytes, round(self.options.receipt_bytes) + QUANTUM * 2)?.saturating_mul(self.options.copies) > self.options.maximum_bytes { return Err("Artifact publication capacity exceeded before copy".to_owned()); }
        Ok(())
    }

    fn check(&self) -> Result<(), String> { if (self.cancelled)() { Err("cancelled".to_owned()) } else { Ok(()) } }

    fn visit(&mut self, path: &Path) -> Result<(), String> {
        self.check()?;
        let meta = std::fs::symlink_metadata(path).map_err(|error| error.to_string())?;
        if meta.file_type().is_symlink() || (!meta.is_dir() && (!meta.is_file() || links(&meta) != 1)) { return Err("Artifact physical owned tree required".to_owned()); }
        self.observations.push((path.to_path_buf(), identity(&meta)));
        self.allocated = add(self.allocated, allocated(&meta))?;
        if meta.is_dir() {
            self.directories += 1;
            self.copy_bytes = add(self.copy_bytes, QUANTUM.max(round(allocated(&meta))))?;
            self.admit()?;
            let mut names: Vec<_> = std::fs::read_dir(path).map_err(|error| error.to_string())?.map(|entry| entry.map(|row| row.file_name()).map_err(|error| error.to_string())).collect::<Result<_, _>>()?;
            names.sort();
            for name in names { self.visit(&path.join(name))?; }
        } else {
            self.files += 1;
            self.logical = add(self.logical, meta.len())?;
            self.copy_bytes = add(self.copy_bytes, round(meta.len()).max(round(allocated(&meta))))?;
            self.admit()?;
        }
        self.visited += 1;
        if self.visited % PROGRESS_INTERVAL == 0 { (self.progress)(); }
        Ok(())
    }
}

/// 🧮️ Measures a tree without following aliases or reading payloads; the fixed backing remains the hard physical ceiling.
pub fn measure(root: &Path, options: Options, progress: &mut dyn FnMut(), cancelled: &dyn Fn() -> bool) -> Result<Measurement, String> {
    if options.maximum_bytes < 1 || ![1, 2].contains(&options.copies) { return Err("Invalid artifact measurement capacity".to_owned()); }
    let mut parent = root.parent();
    while let Some(directory) = parent {
        if cancelled() { return Err("cancelled".to_owned()); }
        let meta = std::fs::symlink_metadata(directory).map_err(|error| error.to_string())?;
        if meta.file_type().is_symlink() || !meta.is_dir() { return Err("Artifact physical ancestry required".to_owned()); }
        parent = directory.parent();
    }
    let mut walk = Walk { options, copy_bytes: 0, logical: 0, allocated: 0, files: 0, directories: 0, visited: 0, observations: Vec::new(), progress, cancelled };
    walk.visit(root)?;
    for (path, before) in std::mem::take(&mut walk.observations) {
        walk.check()?;
        let meta = std::fs::symlink_metadata(&path).map_err(|error| error.to_string())?;
        if identity(&meta) != before { return Err("Artifact physical input changed during measurement".to_owned()); }
    }
    walk.admit()?;
    let reservation_bytes = add(walk.copy_bytes, round(options.receipt_bytes) + QUANTUM * 2)?.saturating_mul(options.copies);
    Ok(Measurement { logical_bytes: walk.logical, allocated_bytes: walk.allocated, files: walk.files, directories: walk.directories, reservation_bytes })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
