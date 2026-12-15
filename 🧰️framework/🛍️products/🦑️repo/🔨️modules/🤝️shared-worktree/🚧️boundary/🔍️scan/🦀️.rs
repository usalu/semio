//! 🔍️ Walks the worktree once and returns every shared file and link plus every refused path, both sorted by UTF-16 code units like the TypeScript scanner; it never descends into an ignored directory, a nested repository or a nested `.git`, it descends into the root `.git` except for private files, and it never follows a symbolic link. Cancellation is polled per directory and per entry.
//! @see ../🟦️.ts

use crate::{fold::fold_name, ignore::IgnoreRules, policy::{git_private, link_refusal, litter_path, local_only_path, refuse_leaf, Refusal}};
use std::{cmp::Ordering, collections::HashSet, fs, io, path::{Path, MAIN_SEPARATOR}, time::{Duration, Instant, UNIX_EPOCH}};

/// 📄️ The kind of a shared entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind { File, Link }

/// 📄️ One shared file or link as the scanner saw it.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry { pub path: String, pub kind: Kind, pub bytes: u64, pub mtime_ms: f64, pub executable: bool, pub target: Option<String> }

/// 🗂️ The shared entries and the refused paths of one scan, both sorted by path.
#[derive(Debug, Default, PartialEq)]
pub struct Scan { pub entries: Vec<Entry>, pub refused: Vec<(String, Refusal)> }

/// 🛑️ Why a scan stopped.
#[derive(Debug)]
pub enum ScanError { Io(io::Error), Cancelled }

impl From<io::Error> for ScanError { fn from(error: io::Error) -> Self { ScanError::Io(error) } }

/// 🔤️ Compares two strings by UTF-16 code units, the order of JavaScript's `<`.
pub fn compare(left: &str, right: &str) -> Ordering { left.encode_utf16().cmp(right.encode_utf16()) }

fn vanished(error: &io::Error) -> bool { error.kind() == io::ErrorKind::NotFound || error.raw_os_error() == Some(20) }

fn overlong(error: &io::Error) -> bool { matches!(error.raw_os_error(), Some(36 | 63 | 206)) }

fn millis(meta: &fs::Metadata) -> f64 {
    meta.modified().ok().and_then(|time| time.duration_since(UNIX_EPOCH).ok()).map_or(0.0, |span| span.as_secs() as f64 * 1000.0 + f64::from(span.subsec_nanos()) / 1e6)
}

fn executable(meta: &fs::Metadata) -> bool {
    #[cfg(unix)]
    { use std::os::unix::fs::PermissionsExt; meta.permissions().mode() & 0o111 != 0 }
    #[cfg(not(unix))]
    { let _ = meta; false }
}

struct Candidate { name: String, relative: String, kind: u8 }

type Listed<'a> = Option<&'a mut dyn FnMut(&str, f64)>;

fn scan_directory(worktree: &Path, directory: &str, ignore: &dyn IgnoreRules, cancelled: &dyn Fn() -> bool, entries: &mut Vec<Entry>, refused: &mut Vec<(String, Refusal)>, listed: &mut Listed<'_>) -> Result<Vec<String>, ScanError> {
    let gate = || if cancelled() { Err(ScanError::Cancelled) } else { Ok(()) };
    gate()?;
    let absolute = if directory.is_empty() { worktree.to_path_buf() } else { worktree.join(directory.replace('/', &MAIN_SEPARATOR.to_string())) };
    if let Some(report) = listed.as_mut() {
        if let Ok(info) = fs::symlink_metadata(&absolute) { if info.is_dir() { report(directory, millis(&info)); } }
    }
    let (mut nested, mut candidates, mut subdirectories) = (false, Vec::<Candidate>::new(), Vec::new());
    let reader = match fs::read_dir(&absolute) {
        Ok(reader) => reader,
        Err(error) if !directory.is_empty() && overlong(&error) => { refused.push((directory.to_owned(), Refusal::TooLong)); return Ok(Vec::new()); }
        Err(error) if !directory.is_empty() && vanished(&error) => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    for item in reader {
        gate()?;
        let item = match item { Ok(item) => item, Err(error) if !directory.is_empty() && vanished(&error) => return Ok(Vec::new()), Err(error) => return Err(error.into()) };
        let name = item.file_name().to_string_lossy().into_owned();
        if name == ".git" && !directory.is_empty() { nested = true; continue; }
        let relative = if directory.is_empty() { name.clone() } else { format!("{directory}/{name}") };
        let root_git = relative == ".git" || relative.starts_with(".git/");
        if root_git && (git_private(&relative) || ignore.local(&relative)) { continue; }
        let Ok(kind) = item.file_type() else { continue; };
        let kind = if kind.is_dir() { 1 } else if kind.is_symlink() { 2 } else if kind.is_file() { 3 } else { continue; };
        if !local_only_path(&relative) && !litter_path(&relative) && (root_git || !ignore.child(&relative, kind == 1)) { candidates.push(Candidate { name, relative, kind }); }
    }
    if nested { return Ok(Vec::new()); }
    candidates.sort_by(|left, right| compare(&left.name, &right.name));
    let mut seen = HashSet::new();
    for Candidate { name, relative, kind } in candidates {
        gate()?;
        if let Some(reason) = refuse_leaf(&relative, &name) { refused.push((relative, reason)); continue; }
        if !seen.insert(fold_name(&name)) { refused.push((relative, Refusal::CaseCollision)); continue; }
        if kind == 1 { subdirectories.push(relative); continue; }
        let path = absolute.join(&name);
        let outcome: io::Result<Option<Result<Entry, Refusal>>> = (|| {
            let info = fs::symlink_metadata(&path)?;
            if kind == 2 {
                let raw = fs::read_link(&path)?.to_string_lossy().into_owned();
                let target = if cfg!(windows) { raw.replace('\\', "/") } else { raw };
                return Ok(Some(match link_refusal(&relative, &target) {
                    Some(unsafe_link) => Err(unsafe_link),
                    None => Ok(Entry { path: relative.clone(), kind: Kind::Link, bytes: info.len(), mtime_ms: millis(&info), executable: false, target: Some(target) }),
                }));
            }
            Ok(info.is_file().then(|| Ok(Entry { path: relative.clone(), kind: Kind::File, bytes: info.len(), mtime_ms: millis(&info), executable: executable(&info), target: None })))
        })();
        match outcome {
            Ok(Some(Ok(entry))) => entries.push(entry),
            Ok(Some(Err(reason))) => refused.push((relative, reason)),
            Ok(None) => {}
            Err(error) if overlong(&error) => refused.push((relative, Refusal::TooLong)),
            Err(error) if vanished(&error) => {}
            Err(error) => return Err(error.into()),
        }
    }
    Ok(subdirectories)
}

/// 🚶️ A scan that a caller drives in time slices: a turn of a daemon never waits for the whole tree, because the walk of a huge worktree on a slow file system takes minutes.
#[derive(Default)]
pub struct Walker { pending: Vec<String>, kept: Vec<Entry>, refused: Vec<(String, Refusal)>, begun: bool }

impl Walker {
    pub fn new() -> Self { Walker { pending: vec![String::new()], begun: true, ..Walker::default() } }

    /// ⏱️ Scans whole directories until `budget` has passed; returns whether the tree is done.
    pub fn step(&mut self, worktree: &Path, ignore: &dyn IgnoreRules, cancelled: &dyn Fn() -> bool, budget: Duration) -> Result<bool, ScanError> {
        let started = Instant::now();
        while let Some(directory) = self.pending.pop() {
            let mut found = Vec::new();
            let more = scan_directory(worktree, &directory, ignore, cancelled, &mut found, &mut self.refused, &mut None)?;
            self.pending.extend(more);
            self.kept.extend(found);
            if started.elapsed() >= budget { break; }
        }
        Ok(self.pending.is_empty())
    }

    pub fn active(&self) -> bool { self.begun }

    /// 🏁️ The sorted result once `step` reported the tree done.
    pub fn finish(self) -> Scan {
        let (mut entries, mut refused) = (self.kept, self.refused);
        entries.sort_by(|left, right| compare(&left.path, &right.path));
        refused.sort_by(|left, right| compare(&left.0, &right.0).then(left.1.name().cmp(right.1.name())));
        Scan { entries, refused }
    }
}

/// 🔍️ Walks the worktree once; with `visit` the entries are handed over one by one in discovery order and not kept, so a caller can fold a huge tree in constant memory; with `listed` every scanned directory is reported with its modification time as read just before it was listed.
pub fn scan_shared(worktree: &Path, ignore: &dyn IgnoreRules, cancelled: &dyn Fn() -> bool, mut visit: Option<&mut dyn FnMut(Entry)>, mut listed: Listed<'_>) -> Result<Scan, ScanError> {
    let (mut kept, mut refused, mut pending) = (Vec::new(), Vec::new(), vec![String::new()]);
    while let Some(directory) = pending.pop() {
        let mut found = Vec::new();
        pending.extend(scan_directory(worktree, &directory, ignore, cancelled, &mut found, &mut refused, &mut listed)?);
        match visit.as_mut() { Some(sink) => found.into_iter().for_each(|entry| sink(entry)), None => kept.extend(found) }
    }
    kept.sort_by(|left, right| compare(&left.path, &right.path));
    refused.sort_by(|left, right| compare(&left.0, &right.0).then(left.1.name().cmp(right.1.name())));
    Ok(Scan { entries: kept, refused })
}
