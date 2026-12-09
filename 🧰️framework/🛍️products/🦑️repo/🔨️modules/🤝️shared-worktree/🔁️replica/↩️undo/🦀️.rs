//! ↩️ The undo of the deletes of one origin in Rust, the twin of `./🟦️.ts`: every path whose last event of the origin inside the window is a delete and which is still missing comes back from the content-addressed blob of the `base` of that delete (copied through a temporary file, checked against the sha-256, published without replacing anything) or, when the delete names a symbolic link, as that link. Progress is reported and cancellation is polled between paths and between segments.
//! @see ./🧬️schema/🔣️.json

use semio_framework_replica_journal::{blob::{blob_path, copy_verified, CopyOptions, Sync}, event::{Cursor, Event, Kind, Operation}, hlc::parse_hlc, read::{read_event_spans, read_head}, Cancelled, Error};
use serde_json::Value;
use std::{collections::HashMap, fs, io, path::{Path, PathBuf}, sync::atomic::{AtomicU64, Ordering}};

const SCHEMA: &str = include_str!("🧬️schema/🔣️.json");
const TEXTS: &str = include_str!("📖️texts/🔣️.json");

fn progress_every() -> u64 { serde_json::from_str::<Value>(SCHEMA).expect("undo schema")["definitions"]["Policy"]["const"]["progressEvery"].as_u64().expect("progressEvery") }

/// 🌐️ The language of a message; there is no default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language { En, De }

/// 💬️ One message of the catalogue in one language.
pub fn text(language: Language, key: &str) -> String {
    serde_json::from_str::<Value>(TEXTS).expect("undo texts")["messages"][key][match language { Language::En => "en", Language::De => "de" }].as_str().unwrap_or_else(|| panic!("declared undo message required: {key}")).to_owned()
}

/// ↩️ The request of an undo.
#[derive(Clone, Debug)]
pub struct Request { pub origin: String, pub since_ms: u64, pub until_ms: u64, pub dry_run: bool }

/// 📊️ What an undo found and did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report { pub dry_run: bool, pub cancelled: bool, pub scanned: u64, pub candidates: u64, pub present: u64, pub blocked: u64, pub unknown: u64, pub missing_blob: u64, pub mismatch: u64, pub restored: u64, pub links: u64 }

impl Report {
    /// 📤️ The JSON object of the report.
    pub fn to_value(&self) -> Value { serde_json::json!({"version": 1, "dryRun": self.dry_run, "cancelled": self.cancelled, "scanned": self.scanned, "candidates": self.candidates, "present": self.present, "blocked": self.blocked, "unknown": self.unknown, "missingBlob": self.missing_blob, "mismatch": self.mismatch, "restored": self.restored, "links": self.links}) }
}

/// 🚦️ The stage of a progress report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage { Scan, Restore }

fn vanished(path: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(path) { Ok(_) => Ok(false), Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(true), Err(error) => Err(error) }
}

fn blocked(worktree: &Path, path: &str) -> io::Result<bool> {
    let mut directory = worktree.to_owned();
    let parts: Vec<&str> = path.split('/').collect();
    for part in &parts[..parts.len() - 1] {
        directory.push(part);
        match fs::symlink_metadata(&directory) {
            Ok(info) if !info.is_dir() => return Ok(true),
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
            Err(error) => return Err(error),
        }
    }
    Ok(false)
}

#[cfg(unix)]
fn link_to(target: &str, at: &Path) -> io::Result<()> { std::os::unix::fs::symlink(target, at) }

#[cfg(windows)]
fn link_to(target: &str, at: &Path) -> io::Result<()> { std::os::windows::fs::symlink_file(target, at) }

static TEMPORARIES: AtomicU64 = AtomicU64::new(0);

fn temporary(near: &Path, dry_run: bool) -> PathBuf {
    let name = format!("undo-{}-{}.tmp", std::process::id(), TEMPORARIES.fetch_add(1, Ordering::Relaxed));
    if dry_run { std::env::temp_dir().join(name) } else { near.with_file_name(format!("{}.{name}", near.file_name().and_then(|name| name.to_str()).unwrap_or("restored"))) }
}

enum Placed { Restored, Present, Mismatch }

fn place(source: &Path, target: &Path, sha256: &str, executable: bool, cancelled: Cancelled<'_>, dry_run: bool) -> Result<Placed, Error> {
    let temp = temporary(target, dry_run);
    if !dry_run { if let Some(parent) = target.parent() { fs::create_dir_all(parent)?; } }
    let mut options = CopyOptions::plain(cancelled);
    options.mode = if executable { 0o755 } else { 0o644 };
    options.sync = if dry_run { Sync::No } else { Sync::Yes };
    if !copy_verified(source, &temp, sha256, &mut options)? { return Ok(Placed::Mismatch); }
    if dry_run { let _ = fs::remove_file(&temp); return Ok(Placed::Restored); }
    match fs::hard_link(&temp, target) {
        Ok(()) => { let _ = fs::remove_file(&temp); Ok(Placed::Restored) }
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => { let _ = fs::remove_file(&temp); Ok(Placed::Present) }
        Err(_) if !vanished(target)? => { let _ = fs::remove_file(&temp); Ok(Placed::Present) }
        Err(_) => { fs::rename(&temp, target)?; Ok(Placed::Restored) }
    }
}

fn dotted(path: &str) -> bool { path.split('/').any(|part| part == "." || part == "..") }

/// ↩️ Takes back the deletes of one origin; cancellation ends the run with `cancelled` set and what is restored stays.
pub fn undo_deletes(store: &Path, worktree: &Path, request: &Request, cancelled: Cancelled<'_>, progress: &mut dyn FnMut(Stage, u64, u64)) -> Result<Report, Error> {
    let mut report = Report { dry_run: request.dry_run, ..Report::default() };
    match run(store, worktree, request, cancelled, progress, &mut report) { Err(Error::Cancelled) => { report.cancelled = true; Ok(report) } Err(error) => Err(error), Ok(()) => Ok(report) }
}

fn run(store: &Path, worktree: &Path, request: &Request, cancelled: Cancelled<'_>, progress: &mut dyn FnMut(Stage, u64, u64), report: &mut Report) -> Result<(), Error> {
    let mut last: HashMap<String, Event> = HashMap::new();
    let head = read_head(store, &request.origin)?;
    let mut cursor: Option<Cursor> = None;
    if let Some(head) = &head {
        while cursor.is_none_or(|at| at.segment < head.segment || (at.segment == head.segment && at.bytes < head.bytes)) {
            let spans = read_event_spans(store, &request.origin, cursor, Some(1), Some(head.clone()), None, cancelled)?;
            for event in spans.events {
                let ms = parse_hlc(&event.hlc)?.ms;
                if ms < request.since_ms || ms > request.until_ms { continue; }
                report.scanned += 1;
                last.insert(event.path.clone(), event);
            }
            if cursor == Some(spans.cursor) { break; }
            cursor = Some(spans.cursor);
            progress(Stage::Scan, spans.cursor.segment.min(head.segment + 1), head.segment + 1);
        }
    }
    let mut wanted: Vec<(String, Event)> = last.into_iter().filter(|(_, event)| event.operation == Operation::Delete).collect();
    wanted.sort_by(|left, right| left.0.cmp(&right.0));
    report.candidates = wanted.len() as u64;
    let entries = wanted.into_iter().map(|(path, event)| { let link = match &event.kind { Some(Kind::Link { target }) => Some(target.clone()), _ => None }; (path, Entry { base: event.base.clone(), link, executable: matches!(event.kind, Some(Kind::File { executable: Some(true) })) }) }).collect();
    restore_entries(store, worktree, entries, request.dry_run, cancelled, progress, report)
}

struct Entry { base: Option<String>, link: Option<String>, executable: bool }

fn restore_entries(store: &Path, worktree: &Path, wanted: Vec<(String, Entry)>, dry_run: bool, cancelled: Cancelled<'_>, progress: &mut dyn FnMut(Stage, u64, u64), report: &mut Report) -> Result<(), Error> {
    let total = wanted.len() as u64;
    for (index, (path, event)) in wanted.into_iter().enumerate() {
        if cancelled() { return Err(Error::Cancelled); }
        let done = index as u64 + 1;
        if done % progress_every() == 0 || done == total { progress(Stage::Restore, done, total); }
        let target = worktree.join(path.split('/').collect::<PathBuf>());
        if dotted(&path) || blocked(worktree, &path)? { report.blocked += 1; continue; }
        if !vanished(&target)? { report.present += 1; continue; }
        if let Some(destination) = &event.link {
            if !dry_run {
                if let Some(parent) = target.parent() { fs::create_dir_all(parent)?; }
                match link_to(destination, &target) { Ok(()) => {} Err(error) if error.kind() == io::ErrorKind::AlreadyExists => { report.present += 1; continue; } Err(error) => return Err(error.into()) }
            }
            report.restored += 1;
            report.links += 1;
            continue;
        }
        let Some(base) = &event.base else { report.unknown += 1; continue };
        let source = blob_path(store, base)?;
        if vanished(&source)? { report.missing_blob += 1; continue; }
        match place(&source, &target, base, event.executable, cancelled, dry_run)? { Placed::Restored => report.restored += 1, Placed::Present => report.present += 1, Placed::Mismatch => report.mismatch += 1 }
    }
    Ok(())
}

/// 🗑️ What a restore from the delete batches of the last 24 h asks for: a path or directory (the newest batch that deleted each path below it wins), or one whole batch.
#[derive(Clone, Debug, Default)]
pub struct RestoreRequest { pub target: Option<String>, pub batch: Option<String>, pub dry_run: bool }

/// 🗑️ Restores deleted files from the trash: the audit records of the delete batches in the store name the content-addressed blob of every deleted path, which the reclaim keeps for 24 h. A path that exists again, or whose ancestor is a file or a link, is left alone; cancellation ends the run with `cancelled` set and what is restored stays.
pub fn restore_deleted(store: &Path, worktree: &Path, request: &RestoreRequest, now_ms: u64, cancelled: Cancelled<'_>, progress: &mut dyn FnMut(Stage, u64, u64)) -> Result<Report, Error> {
    let mut report = Report { dry_run: request.dry_run, ..Report::default() };
    let result = (|| {
        use semio_framework_replica_delete_breaker::ledger;
        let batches = ledger::list_batches(store, now_ms.saturating_sub(ledger::trash_retention_ms()), None);
        let target = request.target.as_deref().map(|text| text.trim_end_matches('/'));
        let mut wanted: std::collections::BTreeMap<String, Entry> = std::collections::BTreeMap::new();
        for (index, batch) in batches.iter().enumerate() {
            if cancelled() { return Err(Error::Cancelled); }
            if request.batch.as_ref().is_some_and(|id| *id != batch.id) { continue; }
            let Some((_, rows)) = ledger::read_batch(store, &batch.origin, &batch.id) else { continue };
            for row in rows {
                report.scanned += 1;
                if target.is_some_and(|target| !target.is_empty() && row.path != target && !row.path.starts_with(&format!("{target}/"))) { continue; }
                let entry = match &row.kind { ledger::RowKind::Link { target } => Entry { base: row.base.clone(), link: Some(target.clone()), executable: false }, ledger::RowKind::File { executable } => Entry { base: row.base.clone(), link: None, executable: *executable }, ledger::RowKind::None => Entry { base: row.base.clone(), link: None, executable: false } };
                wanted.entry(row.path).or_insert(entry);
            }
            progress(Stage::Scan, index as u64 + 1, batches.len() as u64);
        }
        report.candidates = wanted.len() as u64;
        restore_entries(store, worktree, wanted.into_iter().collect(), request.dry_run, cancelled, progress, &mut report)
    })();
    match result { Err(Error::Cancelled) => { report.cancelled = true; Ok(report) } Err(error) => Err(error), Ok(()) => Ok(report) }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
