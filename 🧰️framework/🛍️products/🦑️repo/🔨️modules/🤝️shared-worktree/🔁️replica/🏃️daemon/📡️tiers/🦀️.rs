//! 📡️ The change detection tiers of the daemon: the native watcher (FSEvents, inotify, ReadDirectoryChangesW or the polling fallback) feeding the hot set, the directory sweep that lists directories whose time changed and the known-file sweep that stats every known path in slices; each tier keeps its duty cycle and reports its cost to the latency of the replica.
//! @see ../../../🎣️tiers/🟦️.ts
//! @see ../../👁️watcher/🦀️.rs

use super::{notice, pace};
use semio_framework_replica_boundary::{ignore::IgnoreRules, policy::git_private};
use semio_framework_replica_engine::Replica;
use semio_framework_replica_engine_base::Known;
use semio_framework_replica_journal::event::Operation;
use semio_framework_replica_tiers::{decode_scan_cursor, next_delay, recency_order, recent_directories, scan_cursor_at, scan_resume, DirectoryTable, EventSource, SourceState, Tier, EVENT_SOURCE_POLICY};
use semio_framework_replica_watcher::{open, Kind, Message, Watch};
use semio_framework_watch_policy::roots::layout;
use serde_json::Value;
use std::{collections::BTreeMap, fs, path::{Path, PathBuf}, time::Instant};

/// 📡️ What the tiers learnt in one turn.
#[derive(Default)]
pub struct Seen { pub paths: Vec<String>, pub full: bool, pub notices: Vec<Value> }

pub(super) fn verification_source(backend: Option<&str>, probed: bool, live: bool) -> bool { matches!(backend, Some("fsevents" | "inotify" | "windows")) && probed && live }

/// 📡️ The watcher and the two sweeps of one daemon.
pub struct Tiers { watch: Option<Watch>, root: PathBuf, dirs: DirectoryTable, seeded: bool, sweep: Pass, file: Pass, scan: Scan, recent_next: u64, recent_cursor: usize, source: EventSource, seen_ms: Option<f64>, probing: bool, announced: bool, resubscribed_ms: f64, resubscribed: bool }

/// 🧭️ A pass of the file tier: the known paths newest recorded time first, their times as the pass began, the position to go on from and when the pass began.
#[derive(Default)]
struct Scan { paths: Vec<String>, times: Vec<f64>, order: Vec<u64>, index: usize, started_ms: f64, kept: u64, changed: bool }

const CANARY: &str = ".git/objects/tmp_semio-canary";

#[derive(Default)]
struct Pass { active: bool, spent: f64, next: u64 }

fn wall() -> f64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |span| span.as_secs_f64() * 1000.0) }

fn probing(root: &Path) -> bool { root.join(".git").join("objects").is_dir() }

fn modified(meta: &fs::Metadata) -> f64 { meta.modified().ok().and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0.0, |span| span.as_secs_f64() * 1000.0) }

fn ignored_event(root: &Path, path: &str, replica: &Replica) -> bool {
    if path == ".cache/f" || path.starts_with(".cache/f/") { return true; }
    if git_private(path) && path != ".git/index" { return true; }
    if path.split('/').any(|part| part == ".git") && !path.starts_with(".git/") && path != ".git" { return true; }
    if path == ".git" || path.starts_with(".git/") { return false; }
    if replica.ignore.ignores(path, false) { return true; }
    if replica.files.contains_key(path) || replica.manifest.contains_key(path) || !replica.ignore.ignores(path, true) { return false; }
    fs::symlink_metadata(root.join(path)).is_ok_and(|meta| meta.is_dir())
}

fn expand(root: &Path, directory: &str, limit: usize, out: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(root.join(directory)) else { return };
    for entry in entries.flatten() {
        if out.len() >= limit { return; }
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = if directory.is_empty() { name } else { format!("{directory}/{name}") };
        out.push(path.clone());
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) { expand(root, &path, limit, out); }
    }
}

impl Tiers {
    /// 🔓️ Opens the watcher on the worktree; the notice says so when the polling fallback runs instead of the native backend.
    pub fn open(replica: &Replica) -> (Self, Vec<Value>) {
        let root = replica.settings.worktree.clone();
        let layout = layout("replica", BTreeMap::from([(".git".to_owned(), vec!["refs".to_owned(), "objects".to_owned()])]));
        let watch = open(&root, &layout, pace("watchPollMilliseconds"));
        let notices = watch.fallback().map(|reason| notice("watch", "daemon.watch.fallback", &[("reason", reason.to_owned())])).into_iter().collect();
        (Self { watch: Some(watch), root, dirs: DirectoryTable::new(), seeded: false, sweep: Pass::default(), file: Pass::default(), scan: Scan::default(), recent_next: 0, recent_cursor: 0, source: EventSource::start(wall()), seen_ms: None, probing: probing(&replica.settings.worktree), announced: false, resubscribed_ms: 0.0, resubscribed: false }, notices)
    }

    /// 🏷️ The name of the watcher backend in use, `none` once it stopped.
    pub fn backend(&self) -> &'static str { self.watch.as_ref().map_or("none", Watch::backend) }

    /// 📥️ The paths the watcher reported since the last turn: directories that appeared are listed, losses of events and a changed `.gitignore` ask for a full walk.
    pub fn watch(&mut self, replica: &Replica) -> Seen {
        let mut seen = Seen::default();
        let Some(watch) = self.watch.as_mut() else { return seen };
        for message in watch.drain() {
            match message {
                Message::Overflow => seen.full = true,
                Message::Failed(reason) => { seen.notices.push(notice("error", "daemon.watch.failed", &[("reason", reason)])); self.watch = None; break; }
                Message::Event { kind, path } => {
                    self.seen_ms = Some(wall());
                    if path == CANARY { continue; }
                    if ignored_event(&self.root, &path, replica) { continue; }
                    if path == ".gitignore" { seen.full = true; }
                    seen.paths.push(path.clone());
                    if kind == Kind::Rename && fs::symlink_metadata(self.root.join(&path)).is_ok_and(|meta| meta.is_dir()) { expand(&self.root, &path, pace("watchBurst") as usize, &mut seen.paths); }
                }
            }
            if seen.paths.len() > pace("watchBurst") as usize { seen.full = true; seen.paths.clear(); break; }
        }
        seen
    }

    fn seed(&mut self, replica: &Replica) {
        self.seeded = true;
        self.dirs.set("", fs::metadata(&self.root).map_or(0.0, |meta| modified(&meta)));
        for path in replica.files.keys() {
            let mut parent = path.as_str();
            while let Some((head, _)) = parent.rsplit_once('/') {
                parent = head;
                if self.dirs.has(parent) { break; }
                self.dirs.set(parent, fs::symlink_metadata(self.root.join(parent)).map_or(0.0, |meta| modified(&meta)));
            }
        }
    }

    fn due(pass: &mut Pass, now: u64) -> bool { pass.active || now >= pass.next }

    /// 🌳️ One slice of the directory sweep: every known directory whose time changed is listed, a vanished one hands its known files to the next publish; returns the paths to publish.
    pub fn sweep(&mut self, replica: &mut Replica, now: u64) -> Vec<String> {
        if !Self::due(&mut self.sweep, now) { return Vec::new(); }
        if !self.seeded { self.seed(replica); }
        let started = Instant::now();
        let mut found = Vec::new();
        if !self.sweep.active { self.dirs.begin(); self.sweep.active = true; self.sweep.spent = 0.0; }
        let budget = pace("sweepSliceMilliseconds") as f64;
        while started.elapsed().as_secs_f64() * 1000.0 < budget {
            let Some(directory) = self.dirs.next() else { self.sweep.active = false; break };
            match fs::symlink_metadata(self.root.join(&directory)) {
                Ok(meta) if meta.is_dir() => {
                    let time = modified(&meta);
                    if self.dirs.get(&directory) == Some(time) { continue; }
                    self.dirs.set(&directory, time);
                    let mut listed = Vec::new();
                    let Ok(entries) = fs::read_dir(self.root.join(&directory)) else { continue };
                    for entry in entries.flatten() {
                        let name = entry.file_name().to_string_lossy().into_owned();
                        let path = if directory.is_empty() { name } else { format!("{directory}/{name}") };
                        if ignored_event(&self.root, &path, replica) { continue; }
                        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                            if !self.dirs.has(&path) { self.dirs.set(&path, f64::NEG_INFINITY); expand(&self.root, &path, pace("watchBurst") as usize, &mut listed); }
                        } else { listed.push(path); }
                    }
                    found.extend(listed);
                }
                _ => {
                    self.dirs.delete(&directory);
                    let prefix = format!("{directory}/");
                    found.extend(replica.files.range(prefix.clone()..).take_while(|(path, _)| path.starts_with(&prefix)).filter(|(_, known)| !matches!(known.entry.operation, Operation::Delete)).map(|(path, _)| path.clone()));
                }
            }
        }
        self.sweep.spent += started.elapsed().as_secs_f64() * 1000.0;
        if !self.sweep.active { let delay = next_delay(pace("sweepMilliseconds") as f64, self.sweep.spent, pace("sweepDutyPercent") as f64); self.sweep.next = now + delay; replica.latency.tiers.record(Tier::Sweep, self.sweep.spent, delay as f64); }
        found
    }

    /// 📂️ One slice of the known-file sweep: stats the known paths newest recorded time first (behind the files an earlier run of the same pass covered) and returns those that are gone or differ from what was published or applied.
    pub fn files(&mut self, replica: &mut Replica, now: u64) -> Vec<String> {
        if !Self::due(&mut self.file, now) { return Vec::new(); }
        let started = Instant::now();
        if !self.file.active { self.begin_scan(replica); self.file.active = true; self.file.spent = 0.0; }
        let (mut found, budget) = (Vec::new(), pace("fileSliceMilliseconds") as f64);
        while started.elapsed().as_secs_f64() * 1000.0 < budget {
            let Some(id) = self.scan.order.get(self.scan.index).copied() else { self.file.active = false; break };
            self.scan.index += 1;
            let path = &self.scan.paths[id as usize];
            let Some(known) = replica.files.get(path) else { continue };
            if differs(&self.root.join(path), known) { found.push(path.clone()); }
        }
        self.file.spent += started.elapsed().as_secs_f64() * 1000.0;
        self.keep_scan(replica, now, !self.file.active);
        if !self.file.active {
            self.scan = Scan::default();
            let delay = next_delay(pace("fileSeconds") as f64 * 1000.0, self.file.spent, pace("fileDutyPercent") as f64); self.file.next = now + delay; replica.latency.tiers.record(Tier::File, self.file.spent, delay as f64);
        }
        found
    }

    fn begin_scan(&mut self, replica: &Replica) {
        let (paths, times): (Vec<String>, Vec<f64>) = replica.files.iter().map(|(path, known)| (path.clone(), known.mtime_ms)).unzip();
        let ids: Vec<u64> = (0..paths.len() as u64).collect();
        let order = recency_order(&ids, |id| times[id as usize]);
        let kept = replica.memos.get("scan-file").and_then(|bytes| std::str::from_utf8(bytes).ok()).and_then(decode_scan_cursor);
        let index = scan_resume(&order, |id| times[id as usize], kept.as_ref(), wall(), pace("scanMaxAgeMilliseconds") as f64);
        let started_ms = if index > 0 { kept.map_or_else(wall, |cursor| cursor.started_ms) } else { wall() };
        self.scan = Scan { paths, times, order, index, started_ms, kept: 0, changed: false };
    }

    fn keep_scan(&mut self, replica: &mut Replica, now: u64, ended: bool) {
        if !ended && now < self.scan.kept + pace("scanKeepMilliseconds") { return; }
        self.scan.kept = now;
        if ended || self.scan.index == 0 { if replica.memos.remove("scan-file").is_some() { self.scan.changed = true; } return; }
        let Some(cursor) = scan_cursor_at(&self.scan.order, |id| self.scan.times[id as usize], self.scan.index, self.scan.started_ms) else { return };
        replica.memos.insert("scan-file".to_owned(), serde_json::json!({"version": 1, "startedMs": cursor.started_ms, "mtimeMs": cursor.mtime_ms, "id": cursor.id}).to_string().into_bytes());
        self.scan.changed = true;
    }

    /// 💾️ Whether the kept cursor changed since the last call, so the state is saved with it.
    pub fn take_changed(&mut self) -> bool { std::mem::take(&mut self.scan.changed) }

    /// 🌿️ The files of the directories that were written lately, listed completely every `recentProvingMilliseconds` while the event source is not proven live and every `recentLiveMilliseconds` when it is: a new file or an in-place edit of a cold sibling publishes within seconds without any event.
    pub fn recent(&mut self, replica: &Replica, now: u64) -> Vec<String> {
        if now < self.recent_next { return Vec::new(); }
        let started = Instant::now();
        let since = wall() - pace("recentWindowMilliseconds") as f64;
        let rows: Vec<(String, f64)> = replica.files.iter().filter(|(path, known)| known.mtime_ms >= since && !path.starts_with(".git/objects/") && !matches!(known.entry.operation, Operation::Delete)).map(|(path, known)| (path.clone(), known.mtime_ms)).collect();
        let mut found = Vec::new();
        let all = recent_directories(&rows, since, pace("recentFileLimit") as usize, pace("recentDirectoryLimit") as usize);
        let round: Vec<String> = (0..all.len().min(pace("recentRoundDirectories") as usize)).map(|step| all[(self.recent_cursor + step) % all.len()].clone()).collect();
        self.recent_cursor = if all.is_empty() { 0 } else { (self.recent_cursor + round.len()) % all.len() };
        for directory in round {
            let prefix = if directory.is_empty() { String::new() } else { format!("{directory}/") };
            let mut seen = std::collections::BTreeSet::new();
            if let Ok(entries) = fs::read_dir(self.root.join(&directory)) {
                for entry in entries.flatten() {
                    let path = format!("{prefix}{}", entry.file_name().to_string_lossy());
                    if ignored_event(&self.root, &path, replica) || entry.file_type().is_ok_and(|kind| kind.is_dir()) { continue; }
                    if replica.files.get(&path).is_none_or(|known| differs(&self.root.join(&path), known)) { found.push(path.clone()); }
                    seen.insert(path);
                }
            }
            for (path, known) in replica.files.range(prefix.clone()..).take_while(|(path, _)| path.starts_with(&prefix)) {
                if !seen.contains(path) && !path[prefix.len()..].contains('/') && differs(&self.root.join(path), known) { found.push(path.clone()); }
            }
        }
        let every = pace(if self.source.state == SourceState::Live { "recentLiveMilliseconds" } else { "recentProvingMilliseconds" });
        self.recent_next = now.saturating_add(next_delay(every as f64, started.elapsed().as_secs_f64() * 1000.0, pace("recentDutyPercent") as f64));
        found
    }

    /// 🐤️ One step of the canary probe: touches the canary file below `.git/objects` when a probe is due; returns the notice when the source turned dead.
    pub fn probe(&mut self) -> Vec<Value> {
        if !self.probing || self.watch.is_none() { return Vec::new(); }
        let (next, touch) = self.source.step(wall(), self.seen_ms, &EVENT_SOURCE_POLICY);
        self.source = next;
        if touch { let _ = fs::write(self.root.join(CANARY), wall().to_string()); }
        let mut lines = Vec::new();
        if self.source.state == SourceState::Dead && wall() - self.resubscribed_ms >= pace("resubscribeMilliseconds") as f64 {
            self.resubscribed_ms = wall();
            self.resubscribed = true;
            self.watch = None;
            self.watch = Some(open(&self.root, &layout("replica", BTreeMap::from([(".git".to_owned(), vec!["refs".to_owned(), "objects".to_owned()])])), pace("watchPollMilliseconds")));
            lines.push(notice("watch", "daemon.watch.resubscribed", &[("misses", self.source.misses.to_string())]));
        }
        match (self.source.state == SourceState::Dead, self.announced) {
            (true, false) => { self.announced = true; lines.push(notice("blocked", "daemon.event-source-dead", &[])); lines }
            (false, true) => { self.announced = false; lines }
            _ => lines,
        }
    }

    /// 🔁️ Whether the watcher was opened anew since the last call: events of the gap were never seen, so the replica must treat the tree as resumed.
    pub fn take_resubscribed(&mut self) -> bool { std::mem::take(&mut self.resubscribed) }

    /// 👁️ Whether a probed native watcher can witness a verification walk.
    pub fn observing(&self) -> bool { verification_source(self.watch.as_ref().map(Watch::backend), self.probing, self.source.state == SourceState::Live) }

    /// 🩺️ The `eventSource` member of the attestation; `None` without a probe.
    pub fn event_source(&self) -> Option<Value> {
        if !self.probing || self.watch.is_none() { return None; }
        Some(serde_json::json!({"state": self.source.state.name(), "sinceMs": self.source.since_ms as u64, "misses": self.source.misses}))
    }
}

fn differs(path: &Path, known: &Known) -> bool {
    let meta = fs::symlink_metadata(path);
    match (&known.entry.operation, meta) {
        (Operation::Delete, Err(_)) => false,
        (Operation::Delete, Ok(_)) => true,
        (_, Err(_)) => true,
        (Operation::Link { .. }, Ok(meta)) => !meta.file_type().is_symlink(),
        (Operation::Put { bytes, .. }, Ok(meta)) => meta.is_dir() || meta.len() != *bytes || (modified(&meta) - known.mtime_ms).abs() > 1.0,
    }
}

/// ⏱️ Notes the cost of a pass of the hot or the walk tier and the wait that follows from its duty cycle.
pub fn record(replica: &mut Replica, tier: Tier, cost_ms: f64, floor_ms: u64, duty_percent: u64) { replica.latency.tiers.record(tier, cost_ms, next_delay(floor_ms as f64, cost_ms, duty_percent as f64) as f64); }
