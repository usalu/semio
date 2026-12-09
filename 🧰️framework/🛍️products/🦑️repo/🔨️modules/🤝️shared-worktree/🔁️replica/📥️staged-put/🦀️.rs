//! 📥️ Keeps verified private inputs briefly when an ordinary worktree destination rejects replacement; synchronous twin of the TypeScript staged puts.
//! @see ./🔣️.json

use serde_json::Value;
use std::{collections::{HashMap, HashSet}, fs, io, path::Path, sync::LazyLock};

static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🔣️.json")).expect("staged put policy"));

/// 📐️ One number of the staged put policy.
pub fn policy(key: &str) -> u64 { POLICY[key].as_u64().unwrap_or_else(|| panic!("staged put policy {key}")) }

/// 📦️ The inbound put a staged copy stands for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Put { pub hlc: String, pub sha256: String, pub bytes: u64, pub executable: bool }

/// 🗂️ One staged copy with the proofs of its source and its image.
#[derive(Clone, Debug)]
pub struct Stage { pub put: Put, pub file: String, pub source: String, pub original: String, pub image: String, pub started: f64, pub invalid: bool }

/// 🔏️ Reads the exact no-follow identity of a regular, single-link staged or CAS file of `bytes` bytes; limited to the size and the modification time where the platform has no inode identity.
pub fn stamp(path: &Path, bytes: u64) -> Option<String> {
    let row = fs::symlink_metadata(path).ok()?;
    if !row.is_file() || row.len() != bytes { return None; }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if row.nlink() != 1 || row.ino() == 0 { return None; }
        let ns = |seconds: i64, nanos: i64| i128::from(seconds) * 1_000_000_000 + i128::from(nanos);
        Some(format!("{}:{}:{}:{}:{}:{}:{}", row.dev(), row.ino(), row.mode(), row.nlink(), row.len(), ns(row.mtime(), row.mtime_nsec()), ns(row.ctime(), row.ctime_nsec())))
    }
    #[cfg(not(unix))]
    {
        let modified = row.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_nanos();
        Some(format!("{}:{}", row.len(), modified))
    }
}

/// 🧺️ The table of staged copies, bounded in files, bytes, size of one file and age.
#[derive(Default)]
pub struct StagedPuts { rows: HashMap<String, Stage>, owners: HashSet<String>, allocated: u64, closed: bool, epoch: u64 }

/// ⚖️ The test of a retained copy against the current inbound entry of its path.
pub type Current<'a> = &'a dyn Fn(&str, &Put) -> bool;

fn exact(left: &Put, right: &Put) -> bool { left == right }

impl StagedPuts {
    /// 🆕️ An empty table.
    pub fn new() -> Self { Self::default() }

    fn live(row: &Stage, now: f64) -> bool { !row.invalid && now >= row.started && now - row.started < policy("maximumAgeMilliseconds") as f64 }

    fn leave(&mut self, path: &str, file: &str) {
        if self.rows.get(path).is_some_and(|row| row.file == file) { if let Some(row) = self.rows.remove(path) { self.allocated -= row.put.bytes; } }
    }

    fn drop_row(&mut self, path: &str) {
        let Some(row) = self.rows.get_mut(path) else { return };
        row.invalid = true;
        let file = row.file.clone();
        match fs::remove_file(&file) { Ok(()) => self.leave(path, &file), Err(error) if error.kind() == io::ErrorKind::NotFound => self.leave(path, &file), Err(_) => {} }
    }

    /// 🚪️ Claims the path for one apply; `false` when closed or already claimed.
    pub fn begin(&mut self, path: &str) -> bool { if self.closed || self.owners.contains(path) { return false; } self.owners.insert(path.to_owned()); true }

    /// 🚪️ Releases the path and removes an invalidated copy.
    pub fn end(&mut self, path: &str) { if self.rows.get(path).is_some_and(|row| row.invalid) { self.drop_row(path); } self.owners.remove(path); }

    /// 🧮️ Whether a put still fits the bounds.
    pub fn admits(&self, put: &Put) -> bool { !self.closed && put.bytes <= policy("maximumFileBytes") && (self.rows.len() as u64) < policy("maximumFiles") && self.allocated + put.bytes <= policy("maximumBytes") }

    /// 🔍️ The live copy of `path` for exactly `put` read from exactly `source`, still intact on disk; any other copy is dropped.
    pub fn find(&mut self, path: &str, put: &Put, source: &str, now: f64) -> Option<Stage> {
        let row = self.rows.get(path)?.clone();
        if !Self::live(&row, now) || !exact(&row.put, put) || row.source != source { self.drop_row(path); return None; }
        let original = stamp(Path::new(source), put.bytes);
        let image = stamp(Path::new(&row.file), put.bytes);
        if self.rows.get(path).is_some_and(|held| !held.invalid && held.file == row.file) && original.as_deref() == Some(&row.original) && image.as_deref() == Some(&row.image) { return Some(row); }
        self.drop_row(path);
        None
    }

    /// 📌️ Retains the copy `file` of `put` when the source is unchanged since `original`, the bounds admit it and the entry is still current.
    #[allow(clippy::too_many_arguments)]
    pub fn retain(&mut self, path: &str, put: &Put, file: &str, source: &str, original: &str, image: &str, now: f64, current: Current<'_>, cancelled: &dyn Fn() -> bool) -> bool {
        if self.rows.contains_key(path) || !self.admits(put) { return false; }
        let turn = self.epoch;
        let checked = stamp(Path::new(source), put.bytes);
        if checked.as_deref() != Some(original) || turn != self.epoch || cancelled() || self.rows.contains_key(path) || !self.admits(put) || !current(path, put) { return false; }
        self.rows.insert(path.to_owned(), Stage { put: put.clone(), file: file.to_owned(), source: source.to_owned(), original: original.to_owned(), image: image.to_owned(), started: now, invalid: false });
        self.allocated += put.bytes;
        true
    }

    /// 🚫️ Drops the copy of `path`.
    pub fn invalidate(&mut self, path: &str) { self.drop_row(path); }

    /// ✅️ The copy of `path` was installed: it leaves the table without being removed.
    pub fn applied(&mut self, path: &str, file: &str) { self.leave(path, file); }

    /// 🧹️ Drops every unowned copy that expired or whose entry is no longer current.
    pub fn sweep(&mut self, now: f64, current: Current<'_>) {
        let stale: Vec<String> = self.rows.iter().filter(|(path, row)| !self.owners.contains(*path) && (!Self::live(row, now) || !current(path, &row.put))).map(|(path, _)| path.clone()).collect();
        for path in stale { self.drop_row(&path); }
    }

    /// 🧹️ Invalidates every copy and drops the unowned ones; `close` refuses new ones.
    pub fn clear(&mut self, close: bool) {
        if close { self.closed = true; }
        self.epoch += 1;
        let all: Vec<String> = self.rows.keys().cloned().collect();
        for path in &all { if let Some(row) = self.rows.get_mut(path) { row.invalid = true; } }
        for path in all { if !self.owners.contains(&path) { self.drop_row(&path); } }
    }

    /// 🔢️ How many copies the table holds.
    pub fn len(&self) -> usize { self.rows.len() }

    /// 🔢️ Whether the table is empty.
    pub fn is_empty(&self) -> bool { self.rows.is_empty() }
}
