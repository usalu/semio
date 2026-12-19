//! 🏛️ The authority side of a divergence that no event repairs: a stale put (held, refused or a stale reassert) was applied by some peers while the coordinator kept its own file, whose bytes did not change and so emitted nothing. This module holds the pure verdict on one request of the healer (`reassert-authority`), the closed drop directory (`.cache/f/authority/*.batch`) the daemon takes a rate limited slice from, and the engine step that answers a request with a proper put of the own content written on the stale content, which every receiver applies (a base that is the head of a receiver is causal proof). Twin of `🟨️.mjs` and `reassertAuthorityV1` of the TypeScript replica; the healer verdict `held_restore_verdict` plays the fixture of the held release.
//! @see ./🧬️schema/🔣️.json

use super::{mark_sets, never, Replica};
use semio_framework_replica_boundary::hash::hash_file;
use semio_framework_replica_journal::{append::append_events_marked, blob::{store_blob, StoreOptions}, event::{Entry, Event, Kind, Operation}, hlc};
use semio_framework_replica_engine_base::{absolute, wall, Error, Known};
use serde_json::{json, Value};
use std::{collections::{BTreeMap, HashMap}, fs, path::{Path, PathBuf}, sync::{LazyLock, Mutex}};

const SCHEMA: &str = include_str!("🧬️schema/🔣️.json");
const HELD_SCHEMA: &str = include_str!("../🧷️sidecars/🚑️healer/🩹️held-release/🧬️schema/🔣️.json");

static ROOT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(SCHEMA).expect("authority schema"));
static HELD: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(HELD_SCHEMA).expect("held release schema"));
static LAST: LazyLock<Mutex<HashMap<PathBuf, u64>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

fn policy() -> &'static Value { &ROOT["definitions"]["Policy"]["const"] }
fn number(name: &str) -> u64 { policy()[name].as_u64().expect("authority policy number") }

/// 🏛️ How many requests the daemon answers per turn.
pub fn per_turn() -> usize { number("perTurn") as usize }

/// 🏛️ One request of a batch file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request { pub path: String, pub sha256: String, pub base: String, pub hlc: String, pub origin: String, pub at_ms: u64 }

/// 🏛️ What the daemon sees of the file of a request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum File<'a> { Sha(&'a str), Absent, Other }

enum Probe { Sha(String, u64), Absent, Other }

/// 🏛️ What `reassert_authority` did: the puts written, the requests set aside per verdict and the requests to keep for a later turn.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Outcome { pub republished: u64, pub skipped: BTreeMap<&'static str, u64>, pub retry: Vec<Request> }

fn is_sha(text: &str) -> bool { text.len() == 64 && text.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) }

/// 🚫️ Whether a path is never answered: no plain relative path or inside a closed prefix.
pub fn excluded(path: &str) -> bool {
    if path.is_empty() || path.starts_with('/') || path.contains(['\0', '\\']) || path.split('/').any(|part| part.is_empty() || part == "." || part == "..") { return true; }
    policy()["excludedPrefixes"].as_array().expect("prefixes").iter().any(|prefix| path.starts_with(prefix.as_str().unwrap_or("")))
}

/// ⚖️ The verdict on one request (twin of `authorityVerdictV1` and of the oracle `🧪️tests/🐍️.py`).
/// @see ./🧪️tests/🧫️fixtures/🔣️.json
pub fn verdict(path: &str, sha256: &str, base: &str, file: File<'_>, head: Option<&str>) -> &'static str {
    if excluded(path) { return "excluded"; }
    if base == sha256 { return "same-base"; }
    match file {
        File::Absent => "gone",
        File::Other => "not-file",
        File::Sha(found) if found != sha256 => "moved",
        File::Sha(_) => if head == Some(sha256) { "republish" } else { "unregistered" },
    }
}

/// 📮️ The drop directory of the requests of a worktree.
pub fn directory(worktree: &Path) -> PathBuf { worktree.join(policy()["directory"].as_str().expect("directory")) }

fn row_of(request: &Request) -> Value { json!({"version": 1, "path": request.path, "sha256": request.sha256, "base": request.base, "hlc": request.hlc, "origin": request.origin, "atMs": request.at_ms}) }

fn request_of(line: &str, now_ms: u64) -> Option<Request> {
    let row: Value = serde_json::from_str(line).ok()?;
    let (path, sha256, base, at_ms) = (row["path"].as_str()?, row["sha256"].as_str()?, row["base"].as_str()?, row["atMs"].as_u64()?);
    if row["version"] != 1 || !is_sha(sha256) || !is_sha(base) || now_ms.saturating_sub(at_ms) > number("maximumAgeMilliseconds") { return None; }
    Some(Request { path: path.to_owned(), sha256: sha256.to_owned(), base: base.to_owned(), hlc: row["hlc"].as_str()?.to_owned(), origin: row["origin"].as_str()?.to_owned(), at_ms })
}

/// 🖋️ Writes the requests as one batch file (a dot name first, then renamed) and returns its name; nothing for an empty list.
pub fn write_batch(worktree: &Path, requests: &[Request]) -> Option<String> {
    if requests.is_empty() { return None; }
    let directory = directory(worktree);
    fs::create_dir_all(&directory).ok()?;
    let name = format!("{}-{:08x}{}", requests[0].at_ms, std::process::id() ^ (requests.len() as u32).wrapping_mul(2_654_435_761), policy()["suffix"].as_str().expect("suffix"));
    let name = (0u32..).map(|attempt| if attempt == 0 { name.clone() } else { format!("{attempt}-{name}") }).find(|candidate| !directory.join(candidate).exists())?;
    let temporary = directory.join(format!(".{name}"));
    let text: String = requests.iter().map(|request| format!("{}\n", row_of(request))).collect();
    fs::write(&temporary, text).ok()?;
    fs::rename(&temporary, directory.join(&name)).ok()?;
    Some(name)
}

/// 📊️ How many requests wait in the drop directory.
pub fn pending(worktree: &Path) -> usize {
    let suffix = policy()["suffix"].as_str().expect("suffix");
    let mut names: Vec<_> = fs::read_dir(directory(worktree)).into_iter().flatten().flatten().map(|entry| entry.file_name().to_string_lossy().into_owned()).filter(|name| name.ends_with(suffix) && !name.starts_with('.')).collect();
    names.sort();
    names.iter().take(number("maximumBatches") as usize).map(|name| fs::read_to_string(directory(worktree).join(name)).map_or(0, |text| text.lines().filter(|line| !line.is_empty()).count())).sum()
}

/// 🪣️ Takes at most `limit` requests from the oldest batch files, at most one turn per `intervalMilliseconds` of a worktree: a batch read completely is removed, a partly read one is rewritten with the rest; malformed rows and rows older than `maximumAgeMilliseconds` are dropped.
pub fn take(worktree: &Path, now_ms: u64, limit: usize) -> Vec<Request> {
    let directory = directory(worktree);
    let Ok(listing) = fs::read_dir(&directory) else { return Vec::new() };
    let mut names: Vec<String> = listing.flatten().map(|entry| entry.file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    {
        let mut last = LAST.lock().expect("authority clock");
        if now_ms.saturating_sub(last.get(worktree).copied().unwrap_or(0)) < number("intervalMilliseconds") && last.contains_key(worktree) { return Vec::new(); }
        last.insert(worktree.to_owned(), now_ms);
    }
    let suffix = policy()["suffix"].as_str().expect("suffix");
    let mut out: Vec<Request> = Vec::new();
    for name in names {
        let file = directory.join(&name);
        if name.starts_with('.') {
            let old = fs::metadata(&file).and_then(|meta| meta.modified()).ok().and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok()).is_some_and(|age| now_ms.saturating_sub(age.as_millis() as u64) > number("maximumAgeMilliseconds"));
            if old { let _ = fs::remove_file(&file); }
            continue;
        }
        if !name.ends_with(suffix) { continue; }
        if out.len() >= limit { break; }
        if fs::metadata(&file).is_ok_and(|meta| meta.len() > number("maximumBatchBytes")) { let _ = fs::remove_file(&file); continue; }
        let Ok(text) = fs::read_to_string(&file) else { continue };
        let mut rest: Vec<&str> = Vec::new();
        for line in text.lines().filter(|line| !line.is_empty()) {
            let Some(request) = request_of(line, now_ms) else { continue };
            if out.len() < limit { out.push(request); } else { rest.push(line); }
        }
        if rest.is_empty() { let _ = fs::remove_file(&file); }
        else {
            let temporary = directory.join(format!(".{name}.{}", std::process::id()));
            if fs::write(&temporary, format!("{}\n", rest.join("\n"))).is_ok() { let _ = fs::rename(&temporary, &file); }
        }
    }
    out
}

/// ↩️ The verdict on one held or re-asserted event (twin of `heldRestoreVerdictV1` and of the oracle of the held release): `restore` (the coordinator's file holds the stale content), `republish` (it holds other content and the event is the newest of its path: the authority republishes), or the first reason that forbids both.
/// @see ../🧷️sidecars/🚑️healer/🩹️held-release/🧪️tests/🧫️fixtures/🔣️.json `restoreCases`
pub fn held_restore_verdict(case: &Value) -> &'static str {
    let text = |name: &str| case[name].as_str();
    let path = text("path").unwrap_or("");
    let held = &HELD["definitions"]["Policy"]["const"];
    let name = path.rsplit('/').next().unwrap_or("");
    let listed = |key: &str, test: &dyn Fn(&str) -> bool| held[key].as_array().is_some_and(|items| items.iter().filter_map(Value::as_str).any(test));
    if path.is_empty() || path.starts_with('/') || path.contains(['\0', '\\']) || path.split('/').any(|part| part.is_empty() || part == "." || part == "..") || listed("excludedNames", &|each| each == name) || listed("excludedSuffixes", &|each| name.ends_with(each)) || listed("excludedPrefixes", &|each| path.starts_with(each)) { return "excluded"; }
    if case["ignored"] == true { return "ignored"; }
    let (current, latest) = (case["current"].as_str(), case["latest"] == true);
    if let Some(found) = current.filter(|found| *found != "other" && Some(*found) != text("sha256")) { return if latest { "republish" } else if Some(found) == text("newer") { "restored" } else { "moved" }; }
    if case["newer"].is_null() { return "no-newer"; }
    if current != text("sha256") { return "moved"; }
    if !latest { return "superseded"; }
    if text("newerPut") == Some("coordinator") { return "intended"; }
    if text("newerPut") != Some("ok") { return "no-newer"; }
    if text("older") != Some("ok") { return "not-older"; }
    if text("blob") == Some("ok") { "restore" } else { "no-blob" }
}

impl Replica {
    /// 🏛️ Answers the requests of the healer (`reassert-authority`): for every request whose file is still exactly the content this authority keeps (`verdict`) it appends a proper put of that content written on the stale content, which every receiver applies, and moves the register to the new event; the file is never written. Requests that could not be answered now (the replica may not publish) come back in `retry`.
    pub fn reassert_authority(&mut self, requests: &[Request]) -> Result<Outcome, Error> {
        let mut outcome = Outcome::default();
        if requests.is_empty() { return Ok(outcome); }
        if self.publish_blocked() || self.publish_ground() != "ok" || self.rebaseline_active() { outcome.retry = requests.to_vec(); return Ok(outcome); }
        let (mut events, mut updates): (Vec<Event>, Vec<(String, Known)>) = (Vec::new(), Vec::new());
        for request in requests {
            let target = absolute(&self.settings.worktree, &request.path);
            let (head, known) = (self.manifest.get(&request.path).cloned(), self.files.get(&request.path).cloned());
            let probe = if excluded(&request.path) { Probe::Other } else {
                match fs::symlink_metadata(&target) {
                    Ok(meta) if meta.is_file() => match hash_file(&target) { Ok(found) if found.stable => Probe::Sha(found.sha256, found.bytes), Ok(_) => { outcome.retry.push(request.clone()); continue; } Err(_) => Probe::Absent },
                    Ok(_) => Probe::Other,
                    Err(_) => Probe::Absent,
                }
            };
            let file = match &probe { Probe::Sha(sha, _) => File::Sha(sha), Probe::Absent => File::Absent, Probe::Other => File::Other };
            let head_sha = head.as_ref().and_then(|entry| match &entry.operation { Operation::Put { sha256, .. } if !request.path.starts_with(".git/") => Some(sha256.as_str()), _ => None });
            let decided = verdict(&request.path, &request.sha256, &request.base, file, head_sha);
            let (Some(head), Some(known), Probe::Sha(_, bytes), "republish") = (head, known, probe, decided) else { *outcome.skipped.entry(if decided == "republish" { "unregistered" } else { decided }).or_default() += 1; continue; };
            let Operation::Put { executable, .. } = head.operation else { continue };
            let stored = self.settings.mutate("blob", || Ok(store_blob(&self.settings.store, &self.settings.origin, &target, StoreOptions { known: Some((request.sha256.clone(), bytes)), ..StoreOptions::plain(&never) })?))?;
            if !stored.stable { outcome.retry.push(request.clone()); continue; }
            if let Ok(clock) = hlc::merge(self.clock, &request.hlc, wall(&self.settings)) { self.clock = clock; }
            let at = self.mint()?;
            events.push(Event { hlc: at.clone(), path: request.path.clone(), operation: Operation::Put { sha256: request.sha256.clone(), bytes, executable }, base: Some(request.base.clone()), kind: Some(Kind::File { executable: None }) });
            updates.push((request.path.clone(), Known { entry: Entry { hlc: at, operation: Operation::Put { sha256: request.sha256.clone(), bytes, executable } }, mtime_ms: known.mtime_ms, seen_ms: known.seen_ms, unverified: false }));
        }
        if events.is_empty() { return Ok(outcome); }
        self.ensure_home()?;
        let marks = if self.group_sets && self.fleet_reads_sets() { mark_sets(&events) } else { Vec::new() };
        self.settings.mutate("append", || Ok(append_events_marked(&self.settings.store, &self.settings.origin, &events, &marks, &mut |_| {}, &never).map(|_| ())?))?;
        outcome.republished = events.len() as u64;
        for event in &events {
            if let Some(Entry { operation: Operation::Put { sha256: head, .. }, .. }) = self.manifest.get(&event.path) { self.lineage.supersede(&event.path, head); }
            self.manifest.insert(event.path.clone(), event.entry());
            if let Some(base) = &event.base { self.bases.insert(event.path.clone(), base.clone()); }
        }
        for (path, known) in updates { self.files.insert(path, known); }
        Ok(outcome)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
