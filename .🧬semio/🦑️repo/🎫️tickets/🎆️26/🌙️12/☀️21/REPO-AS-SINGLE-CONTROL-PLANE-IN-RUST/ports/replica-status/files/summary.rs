//! 🧾️ The status summary `.cache/f/replica-summary.json`: the counts `repo replica status` shows, written by the daemon so that reading them needs neither `state.ckp` nor the store. The store facts are gathered on a thread of their own.
//! @see ./🧪️tests/🔣️.json

use semio_framework_replica_engine::Replica;
use semio_framework_replica_journal::{event::Operation, hlc::parse_hlc, read::read_head, store::{list_origins, store_paths}};
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs, io::{self, Read, Seek, SeekFrom}, path::{Path, PathBuf}, thread::JoinHandle};

/// 📄️ The file name below `.cache/f`.
pub const FILE: &str = "replica-summary.json";
const MAXIMUM_BYTES: u64 = 1 << 20;
const COUNT_LIMIT: u64 = 64 << 20;

/// 📨️ What reading the summary gave: where the counts come from, how old they are and the summary itself.
pub struct Reading { pub source: &'static str, pub age_seconds: Option<u64>, pub store_age_seconds: Option<u64>, pub store_stale: bool, pub summary: Value }

/// ⚖️ Judges the text of a summary file: `daemon` while the running daemon keeps it fresh, `daemon-stale` when it runs and does not, `summary` without a daemon, `none` without a file, `broken` when it is not a summary.
pub fn judge(text: Option<Result<&[u8], ()>>, daemon_running: bool, now: u64, fresh: u64) -> Reading {
    let none = |source| Reading { source, age_seconds: None, store_age_seconds: None, store_stale: false, summary: Value::Null };
    let bytes = match text { None => return none("none"), Some(Err(())) => return none("broken"), Some(Ok(bytes)) => bytes };
    let Ok(summary) = serde_json::from_slice::<Value>(bytes) else { return none("broken") };
    let complete = summary["version"] == 1 && ["wallMs", "files", "incoming", "incomingBytes"].iter().all(|key| summary[*key].as_u64().is_some());
    if !complete { return none("broken"); }
    let age = now.saturating_sub(summary["wallMs"].as_u64().unwrap_or(now));
    let source = match (daemon_running, age <= fresh) { (true, true) => "daemon", (true, false) => "daemon-stale", (false, _) => "summary" };
    let gathered = summary["storeWallMs"].as_u64().map(|at| now.saturating_sub(at));
    Reading { source, age_seconds: Some(age / 1000), store_age_seconds: gathered.map(|age| age / 1000), store_stale: gathered.is_some_and(|age| age > fresh.saturating_mul(2)), summary }
}

fn file(worktree: &Path) -> PathBuf { worktree.join(".cache").join("f").join(FILE) }

/// 📥️ Reads and judges the summary of a worktree.
pub fn read(worktree: &Path, daemon_running: bool, now: u64) -> Reading {
    let path = file(worktree);
    let held = match fs::File::open(&path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(_) => Some(Err(())),
        Ok(handle) => {
            let mut bytes = Vec::new();
            Some(match handle.take(MAXIMUM_BYTES + 1).read_to_end(&mut bytes) { Ok(_) if bytes.len() as u64 <= MAXIMUM_BYTES => Ok(bytes), _ => Err(()) })
        }
    };
    judge(held.as_ref().map(|found| found.as_ref().map(Vec::as_slice).map_err(|_| ())), daemon_running, now, super::pace("summaryFreshMilliseconds"))
}

/// 📤️ Replaces the summary of a worktree.
pub fn write(worktree: &Path, summary: &Value) -> io::Result<()> {
    let path = file(worktree);
    let temporary = path.with_extension(format!("json.{}.tmp", std::process::id()));
    fs::write(&temporary, summary.to_string())?;
    fs::rename(&temporary, &path).inspect_err(|_| { let _ = fs::remove_file(&temporary); })
}

/// 📸️ The counts the replica holds in memory, joined with the store facts gathered last.
pub fn record(replica: &Replica, wall: u64, gathered: Option<&(u64, Value)>) -> Value {
    let incoming_bytes: u64 = replica.queue.iter().filter_map(|path| replica.manifest.get(path)).filter_map(|entry| match &entry.operation { Operation::Put { bytes, .. } => Some(*bytes), _ => None }).sum();
    json!({"version": 1, "wallMs": wall, "files": replica.files.len(), "incoming": replica.queue.len(), "incomingBytes": incoming_bytes, "indexBase": replica.files.contains_key(".cache/f/index-base"),
        "storeWallMs": gathered.map(|(at, _)| *at), "store": gathered.map_or(Value::Null, |(_, facts)| facts.clone())})
}

fn segments_of(directory: &Path) -> BTreeMap<u64, u64> {
    fs::read_dir(directory).into_iter().flatten().flatten().filter_map(|item| Some((item.file_name().to_str()?.strip_suffix(".jsonl")?.parse::<u64>().ok()?, item.metadata().ok()?.len()))).collect()
}

fn newlines(file: &Path, from: u64, to: u64) -> u64 {
    let Ok(mut handle) = fs::File::open(file) else { return 0 };
    let (mut buffer, mut seen, mut count) = (vec![0u8; 1 << 20], 0u64, 0u64);
    let _ = handle.seek(SeekFrom::Start(from));
    while seen < to.saturating_sub(from) {
        let wanted = buffer.len().min((to - from - seen) as usize);
        let Ok(read) = handle.read(&mut buffer[..wanted]) else { break };
        if read == 0 { break; }
        count += buffer[..read].iter().filter(|byte| **byte == b'\n').count() as u64;
        seen += read as u64;
    }
    count
}

fn lag(directory: &Path, sizes: &BTreeMap<u64, u64>, cursor: Option<(u64, u64)>, head_segment: u64, head_bytes: u64, head_events: u64) -> (u64, u64, bool) {
    let (segment, bytes) = cursor.unwrap_or((sizes.keys().next().copied().unwrap_or(head_segment), 0));
    if cursor.is_some() && segment < head_segment && !sizes.contains_key(&segment) { return (0, 0, true); }
    let size = |number: u64| if number == head_segment { head_bytes } else { sizes.get(&number).copied().unwrap_or(0) };
    let behind: u64 = (segment..=head_segment).map(|number| size(number) - if number == segment { bytes.min(size(number)) } else { 0 }).sum();
    let total: u64 = sizes.keys().map(|number| size(*number)).sum();
    let events = if behind <= COUNT_LIMIT { (segment..=head_segment).map(|number| newlines(&directory.join(format!("{number:012}.jsonl")), if number == segment { bytes.min(size(number)) } else { 0 }, size(number))).sum() }
        else if total > 0 { (head_events as f64 * behind as f64 / total as f64) as u64 } else { 0 };
    (events, behind, false)
}

fn json_of(file: &Path) -> Option<Value> { serde_json::from_str(&fs::read_to_string(file).ok()?).ok() }

/// 🗃️ What the store says about the fleet for `origin`: the lag behind every origin, the journal and snapshot totals, the own attestation and retirement. Each journal is listed once. `Null` when the store is not there.
pub fn store_facts(store: &Path, origin: &str, cursors: &BTreeMap<String, (u64, u64)>, now: u64) -> Value {
    if !store.is_dir() { return Value::Null; }
    let paths = store_paths(store);
    let (mut origins, mut retired, mut segments, mut bytes, mut count) = (Vec::new(), Value::Null, 0u64, 0u64, 0u64);
    for name in list_origins(store).unwrap_or_default() {
        let directory = paths.origins.join(&name).join("segments");
        let sizes = segments_of(&directory);
        (count, segments, bytes) = (count + 1, segments + sizes.len() as u64, bytes + sizes.values().sum::<u64>());
        let retirement = json_of(&paths.origins.join(&name).join("retired.json")).filter(|record| record["retired"] == true);
        if name == origin { if let Some(record) = &retirement { retired = json!({"by": record["by"], "reason": record["reason"], "wallMs": record["wallMs"]}); } }
        let Ok(Some(head)) = read_head(store, &name) else { continue };
        let (events, behind, rejoin) = if name == origin || retirement.is_some() { (0, 0, false) } else { lag(&directory, &sizes, cursors.get(&name).copied(), head.segment, head.bytes, head.events) };
        origins.push(json!({"origin": name, "behindEvents": events, "behindBytes": behind, "lastHlc": head.hlc, "ageSeconds": parse_hlc(&head.hlc).ok().map(|parsed| now.saturating_sub(parsed.ms) / 1000), "rejoinRequired": rejoin, "retired": retirement.is_some()}));
    }
    let mut newest: Option<(String, String, u64)> = None;
    for owner in fs::read_dir(&paths.snapshots).into_iter().flatten().flatten() {
        for file in fs::read_dir(owner.path()).into_iter().flatten().flatten() {
            let (name, size) = (file.file_name().to_string_lossy().into_owned(), file.metadata().map_or(0, |meta| meta.len()));
            if newest.as_ref().is_none_or(|held| name > held.1) { newest = Some((owner.file_name().to_string_lossy().into_owned(), name, size)); }
        }
    }
    let snapshot = newest.map_or(Value::Null, |(owner, name, size)| json!({"origin": owner, "ageSeconds": now.saturating_sub(name.get(..13).and_then(|digits| digits.parse::<u64>().ok()).unwrap_or(now)) / 1000, "bytes": size}));
    let attested = json_of(&paths.origins.join(origin).join("attest.json")).unwrap_or(Value::Null);
    json!({"origins": origins, "retired": retired, "indexTree": attested["indexTree"], "latency": attested.get("latency").cloned().unwrap_or(Value::Null), "store": {"journal": {"origins": count, "segments": segments, "bytes": bytes}, "snapshot": snapshot, "last": Value::Null}})
}

/// 🧵️ Gathers the store facts beside the daemon's loop, one run at a time.
#[derive(Default)]
pub struct Gatherer { running: Option<JoinHandle<(u64, Value)>>, held: Option<(u64, Value)>, started: u64 }

impl Gatherer {
    /// 📦️ The facts gathered last.
    pub fn held(&self) -> Option<&(u64, Value)> { self.held.as_ref() }

    /// 🔁️ Takes a finished run and starts the next one when `every` milliseconds have passed; returns the facts gathered last.
    pub fn tick(&mut self, now: u64, every: u64, make: impl FnOnce() -> Box<dyn FnOnce() -> Value + Send>) -> Option<&(u64, Value)> {
        if let Some(run) = self.running.take_if(|run| run.is_finished()) { if let Ok(found) = run.join() { self.held = Some(found); } }
        if self.running.is_none() && now >= self.started.saturating_add(every) {
            let work = make();
            (self.started, self.running) = (now, Some(std::thread::spawn(move || (now, work()))));
        }
        self.held.as_ref()
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
