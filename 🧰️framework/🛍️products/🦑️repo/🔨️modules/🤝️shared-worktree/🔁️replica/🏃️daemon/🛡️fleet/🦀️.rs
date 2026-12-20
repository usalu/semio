//! 🛡️ What the daemon states and decides about the fleet: the attestation with the code digest of the TypeScript twin, the admission of new code, the trust record of the health file and the convergence of this machine.
//! @see ../../../🩺️attest/🟦️.ts

use semio_framework_attest::{
    attester::{Attester, Check, GitFacts, Options, Ports, Snapshot, Tick},
    code::NativeProbe,
    gap::{cut_to_value, Cursor, Cut},
    record::{read_attestations, read_retirements},
};
use semio_framework_canary::{decide, publish_refusal, read_refusals, Input, Peer, Verdict, LIMITS};
use semio_framework_replica_converge::{clear_info_exclude, judgement_of, write, Cleared, Converge, Event, Ports as ConvergePorts, Record};
use semio_framework_replica_engine::Replica;
use semio_framework_replica_journal::read::read_flat_heads;
use semio_framework_trust::{Part, Tracker, Trust};
use serde_json::{json, Value};
use std::{collections::BTreeMap, path::{Path, PathBuf}, sync::{atomic::{AtomicBool, AtomicU64, Ordering}, mpsc::{channel, Receiver, RecvTimeoutError, Sender}, Arc, Mutex, MutexGuard}, thread, time::Duration};

use crate::{report, update::Updater};

fn held(shared: &Mutex<Shared>) -> MutexGuard<'_, Shared> { shared.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) }

#[derive(Default)]
struct Shared { latency: Option<Value>, event_source: Option<Value>, store_ok: bool, failures: Vec<(String, u64, u64)>, busy: bool, events: Vec<Event> }

struct Inputs { worktree: PathBuf, view: Arc<Mutex<View>>, native: Option<Updater>, shared: Arc<Mutex<Shared>>, probe: NativeProbe, exe: Option<String>, store: PathBuf, origin: String, group: String, running: String, first: Option<(String, u64)> }

/// 🔭️ What the store says about the fleet, read by a thread of its own: the files of every origin live on a share where one read takes a fifth of a second, which a turn of the loop must never wait for.
#[derive(Default)]
struct View { filled: bool, attestations: BTreeMap<String, Value>, retirements: BTreeMap<String, Value>, refusals: Vec<semio_framework_canary::RefusalBy>, heads: serde_json::Map<String, Value> }

const VIEW_MILLISECONDS: u64 = 5000;

/// 🧮️ How long the manifest digest of an unchanged tree (same epoch of the loop) is kept before it is computed again, so that the walk over every file does not run on each attestation.
const DIGEST_MILLISECONDS: u64 = 60_000;

/// 🕰️ How old the snapshot of the loop may be before the thread of the duties attests `sync: false` with it: the loop does not sync while no turn ends, so no peer, status, canary or lift takes this machine for a healthy one on the strength of a heartbeat.
const SNAPSHOT_STALE_MILLISECONDS: u64 = 30_000;

/// 💓️ How long the thread of the duties waits for a new snapshot before it attests the last one again: the attestation is written by this thread, so it keeps coming while a turn of the loop runs (its `activity` shows what the loop does).
const HEARTBEAT_MILLISECONDS: u64 = 5000;

fn watch_store(store: PathBuf, origin: String, view: Arc<Mutex<View>>, stop: Arc<AtomicBool>) {
    thread::spawn(move || {
        while !stop.load(Ordering::Relaxed) {
            let heads = read_flat_heads(&store).unwrap_or_default().iter().map(|(origin, head)| (origin.clone(), json!({"segment": head.segment, "bytes": head.bytes}))).collect();
            let fresh = View { filled: true, attestations: read_attestations(&store), retirements: read_retirements(&store), refusals: read_refusals(&store), heads };
            if !fresh.retirements.get(&origin).is_some_and(|record| record["retired"] == true) { crate::retirement::lift_drained(&store, &origin, semio_framework_replica_lock::wall_ms()); }
            if let Ok(mut held) = view.lock() { *held = fresh; }
            let mut waited = 0;
            while waited < VIEW_MILLISECONDS && !stop.load(Ordering::Relaxed) { thread::sleep(Duration::from_millis(100)); waited += 100; }
        }
    });
}

/// 🛒️ The digests of the sealed snapshots of the store that hold the native binary of this target: code that a healthy daemon ran for the publish time, so a machine may take it without a canary of its own.
fn offered(store: &Path) -> Vec<String> {
    let name = semio_framework_replica_native::snapshot_name(&semio_framework_replica_native::target()).split('/').fold(PathBuf::from("files"), |base, part| base.join(part));
    semio_framework_replica_supervisor::code::list_store(store).into_iter().filter(|snapshot| snapshot.directory.join(&name).is_file()).map(|snapshot| snapshot.digest).collect()
}

fn peers(view: &Mutex<View>) -> Vec<Peer> { view.lock().map(|held| held.attestations.values().map(Peer::from_value).collect()).unwrap_or_default() }

impl Ports for Inputs {
    fn now(&self) -> u64 { semio_framework_replica_lock::wall_ms() }
    fn code(&mut self) -> Option<String> {
        if self.running.is_empty() {
            if let Some(installed) = self.native.as_ref().and_then(Updater::installed) { self.running = installed.clone(); return Some(installed); }
        }
        let digest = self.probe.digest().or_else(|| Some(self.exe.get_or_insert_with(report::code_digest).clone()));
        if self.running.is_empty() { self.running = digest.clone().unwrap_or_default(); }
        digest
    }
    fn reachable(&mut self) -> bool { held(&self.shared).store_ok }
    fn admit(&mut self, digest: &str) -> Result<(), String> {
        let now = self.now();
        let waited = match &self.first { Some((first, since)) if first == digest => now.saturating_sub(*since), _ => { self.first = Some((digest.to_owned(), now)); 0 } };
        let found = peers(&self.view);
        let input = Input { digest: digest.to_owned(), running: self.running.clone(), origin_id: self.origin.clone(), group_id: self.group.clone(), now, waited, authored: false, retired: self.view.lock().map(|held| held.retirements.iter().filter(|(_, item)| item["retired"] == true).map(|(origin, _)| origin.clone()).collect()).unwrap_or_default(),
            snapshots: offered(&self.store), refusals: self.view.lock().map(|held| held.refusals.clone()).unwrap_or_default(), healthy: found.iter().filter(|peer| peer.code == digest && peer.sync).map(|peer| (peer.origin_id.clone(), peer.wall_ms)).collect(), peers: found, limits: LIMITS };
        match decide(&input) { Verdict::Ok(_) => Ok(()), Verdict::Wait { why, origin, seconds } => Err(semio_framework_canary::reason(why, origin.as_deref(), seconds * 1000)) }
    }
    fn check(&mut self, digest: &str) -> Check { match &mut self.native { Some(native) => native.check(digest), None => Check::Passed } }
    fn refused(&mut self, digest: &str, reason: &str) { let _ = publish_refusal(&self.store, &self.origin, digest, reason, self.now()); }
    fn git(&mut self) -> Option<GitFacts> { Some(GitFacts { present: false, head: None, commit: None, index_tree: None, observation: None }) }
    fn failures(&self) -> Vec<(String, u64, u64)> { held(&self.shared).failures.clone() }
    fn latency(&self) -> Value { held(&self.shared).latency.clone().unwrap_or_else(semio_framework_attest::record::silent_latency) }
    fn event_source(&self) -> Option<Value> { held(&self.shared).event_source.clone() }
    /// 🚪️ This code attests the publish level of its schema policy, so that a receiving replica does not hold its events as those of an old build.
    fn publish_code(&self) -> Option<u64> { Some(semio_framework_replica_tiers::current_publish_code()) }
    fn busy(&self) -> bool { held(&self.shared).busy }
    fn local_git(&self) -> Option<Value> {
        let text = std::fs::read_to_string(self.worktree.join(".git").join("logs").join("HEAD")).ok()?;
        let tail: Vec<&str> = text.lines().rev().take(9).collect::<Vec<_>>().into_iter().rev().collect();
        Some(json!({"porcelain": null, "reflog": semio_framework_attest::attester::reflog_entries(&tail.join("\n"), 8)}))
    }
}

struct Machine { shared: Arc<Mutex<Shared>>, store: PathBuf, worktree: PathBuf, origin: String }

impl ConvergePorts for Machine {
    fn origin(&self) -> String { self.origin.clone() }
    fn now(&self) -> u64 { semio_framework_replica_lock::wall_ms() }
    fn clear(&mut self) -> Result<Option<Cleared>, String> { Ok(clear_info_exclude(&self.worktree)) }
    fn publish(&mut self, record: &Record) -> Result<(), String> { write(&self.store, &self.worktree, record).map_err(|error| format!("{error:?}")) }
    fn say(&mut self, event: Event) { held(&self.shared).events.push(event); }
}

/// 🛡️ The fleet duties of one daemon.
pub struct Fleet { first: Arc<AtomicBool>, view: Arc<Mutex<View>>, stop: Arc<AtomicBool>, shared: Arc<Mutex<Shared>>, work: Sender<Work>, done: Receiver<Done>, idle: Arc<AtomicBool>, running: String, trust: Tracker, noted: BTreeMap<String, u64>, origin: String, restart: bool, digest: report::ManifestDigest, digest_at: Option<(u64, u64, (String, u64, u64))>, rounds: Arc<AtomicU64>, store: PathBuf, heads_at: Option<(u64, u64)>, heads_busy: Arc<AtomicBool> }

/// 🩺️ What one round of the fleet duties needs from the replica, copied so that the round can run on the thread of the duties.
struct Work { snapshot: Snapshot, now: u64 }

/// 🩺️ What one round found: the notices to emit and whether new code asks for a restart.
struct Done { notices: Vec<Value>, restart: bool }

/// 🩺️ The duties themselves (the attestation, the judgement of the fleet and the convergence of this machine): they write to the store, so they run on a thread of their own and a turn of the loop never waits for a write to the share.
struct Core { phase: Arc<crate::Phase>, store: PathBuf, attester: Attester<Inputs>, converge: Converge<Machine>, view: Arc<Mutex<View>>, shared: Arc<Mutex<Shared>>, origin: String, judged: u64 }

impl Core {
    fn round(&mut self, work: Work) -> Done {
        let _ = semio_framework_attest::record::write_activity(&self.store, &self.phase.activity(&self.origin));
        let restart = self.attester.tick(&work.snapshot) == Tick::Restart;
        if work.now >= self.judged + 5000 {
            self.judged = work.now;
            let (heads, attestations, retirements): (serde_json::Map<String, Value>, serde_json::Map<String, Value>, serde_json::Map<String, Value>) = self.view.lock().map(|held| (held.heads.clone(), held.attestations.clone().into_iter().collect(), held.retirements.clone().into_iter().collect())).unwrap_or_default();
            let report = semio_framework_attest::fleet::judge_fleet(&json!({"now": work.now, "heads": heads, "attestations": attestations, "retirements": retirements}));
            self.converge.judge(judgement_of(&report, &self.origin, self.attester.pending()));
            self.converge.tend(false);
        }
        let notices = held(&self.shared).events.drain(..).map(|event| json!({"version": 1, "event": "converge", "reason": event.reason, "en": event.en, "de": event.de})).collect();
        Done { notices, restart }
    }
}

/// 🏷️ The fleet name of the platform, the one `platformV1` of the TypeScript twin gives (`macos`, `windows`, `linux`).
fn platform() -> &'static str { if cfg!(target_os = "macos") { "macos" } else if cfg!(windows) { "windows" } else { "linux" } }

impl Fleet {
    /// 🏭️ Opens the duties of `replica`; reads the code digest of the worktree.
    pub fn open(replica: &Replica, entry: Option<PathBuf>, phase: Arc<crate::Phase>, first: Arc<AtomicBool>) -> Self {
        let settings = &replica.settings;
        let shared = Arc::new(Mutex::new(Shared { store_ok: true, ..Shared::default() }));
        let (view, stop) = (Arc::new(Mutex::new(View::default())), Arc::new(AtomicBool::new(false)));
        watch_store(settings.store.clone(), settings.origin.clone(), view.clone(), stop.clone());
        let inputs = Inputs { worktree: settings.worktree.clone(), view: view.clone(), native: Updater::open(entry, settings.worktree.clone(), settings.store.clone()), shared: shared.clone(), probe: NativeProbe::new(settings.worktree.clone(), Duration::from_secs(30)), exe: None, store: settings.store.clone(), origin: settings.origin.clone(), group: settings.group.clone(), running: String::new(), first: None };
        let mut attester = Attester::new(inputs, Options::new(settings.store.clone(), &settings.origin, &settings.group, platform()));
        attester.start();
        let machine = Machine { shared: shared.clone(), store: settings.store.clone(), worktree: settings.worktree.clone(), origin: settings.origin.clone() };
        let running = attester.running().to_owned();
        let mut core = Core { phase, store: settings.store.clone(), attester, converge: Converge::new(machine), view: view.clone(), shared: shared.clone(), origin: settings.origin.clone(), judged: 0 };
        let ((work, incoming), (outgoing, done), idle) = (channel::<Work>(), channel::<Done>(), Arc::new(AtomicBool::new(true)));
        let (ready, rounds) = (idle.clone(), Arc::new(AtomicU64::new(0)));
        let counted = rounds.clone();
        thread::spawn(move || {
            let mut latest: Option<(Work, u64)> = None;
            loop {
                match incoming.recv_timeout(Duration::from_millis(HEARTBEAT_MILLISECONDS)) {
                    Ok(job) => latest = Some((job, semio_framework_replica_lock::wall_ms())),
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => break,
                }
                let Some((job, received)) = &latest else { continue };
                let now = semio_framework_replica_lock::wall_ms();
                let mut snapshot = job.snapshot.clone();
                if now.saturating_sub(*received) > SNAPSHOT_STALE_MILLISECONDS { snapshot.sync = false; }
                let result = core.round(Work { snapshot, now });
                ready.store(true, Ordering::Release);
                counted.fetch_add(1, Ordering::Relaxed);
                if outgoing.send(result).is_err() { break; }
            }
        });
        Self { first, view, stop, shared, work, done, idle, running, trust: Tracker::new(), noted: BTreeMap::new(), origin: settings.origin.clone(), restart: false, digest: report::ManifestDigest::default(), digest_at: None, rounds, store: settings.store.clone(), heads_at: None, heads_busy: Arc::new(AtomicBool::new(false)) }
    }

    /// 🔢️ How many rounds of the duties ran: one at least every heartbeat, so a test waits for rounds and not for seconds.
    pub fn rounds(&self) -> u64 { self.rounds.load(Ordering::Relaxed) }

    /// 🔏️ The digest of the code that runs.
    pub fn code(&self) -> String { self.running.clone() }

    /// 🔏️ The trust record for the health file.
    pub fn trust(&self) -> Trust { self.trust.record() }

    /// 🚨️ Feeds the failure list; a failure that can make the manifest wrong loses the trust.
    pub fn failures(&mut self, list: &[(String, u64, u64)], now: u64) {
        let gone: Vec<String> = self.noted.keys().filter(|kind| !list.iter().any(|row| &row.0 == *kind)).cloned().collect();
        for kind in gone { self.noted.remove(&kind); self.trust.resolved(&kind); }
        for (kind, count, _) in list { if self.noted.insert(kind.clone(), *count) != Some(*count) { self.trust.failure(kind, now); } }
        held(&self.shared).failures = list.to_vec();
    }

    /// 🌳️ A complete walk that began at `started` verified the manifest.
    pub fn walked(&mut self, started: u64) { self.trust.verified(Part::Walk, started); }

    /// 📡️ States whether the store answers and whether the replica is busy.
    pub fn conditions(&mut self, store_ok: bool, busy: bool) { let mut shared = held(&self.shared); shared.store_ok = store_ok; shared.busy = busy; }

    /// 🐤️ States the state of the event source for the next attestation.
    pub fn event_source(&mut self, state: Option<Value>) { held(&self.shared).event_source = state; }

    /// 🚪️ Whether the attester finished booting: its first view of the store is filled.
    pub fn booted(&self) -> bool { self.view.lock().is_ok_and(|held| held.filled) }

    /// 🩺️ Hands the state of the replica to the thread of the duties when it is idle (a round still writing is not interrupted) and returns the notices of the rounds that ended. A restart on new code is a `restart` notice, see `restarting`.
    pub fn tick(&mut self, replica: &Replica, now: u64, synced: bool, epoch: u64) -> Vec<Value> {
        let mut notices = Vec::new();
        while let Ok(done) = self.done.try_recv() { notices.extend(done.notices); if done.restart { self.restart = true; } }
        if !self.view.lock().is_ok_and(|held| held.filled) || !self.idle.load(Ordering::Acquire) { return notices; }
        held(&self.shared).latency = Some(replica.latency.report());
        let (manifest, files, expected) = match &self.digest_at { Some((at, seen, known)) if *seen == epoch && now.saturating_sub(*at) < DIGEST_MILLISECONDS => known.clone(), _ => { let found = self.digest.of(replica); self.digest_at = Some((now, epoch, found.clone())); found } };
        let cursors: Cut = replica.cursors.iter().map(|(origin, cursor)| (origin.clone(), Cursor { segment: cursor.segment, bytes: cursor.bytes })).collect();
        self.publish_heads(replica, &cursors, now, epoch);
        let hlc = semio_framework_replica_journal::hlc::format_hlc(replica.clock, &self.origin).unwrap_or_default();
        let busy = held(&self.shared).busy;
        let (manifest_rows, manifest_digest) = replica.manifest_rows();
        let snapshot = Snapshot { sync: synced, files, expected: Some(expected), manifest_rows: Some(manifest_rows), manifest_digest: Some(manifest_digest), manifest_finding: replica.manifest_finding.clone(), manifest_explained: Some(json!(replica.manifest_explained)), publish_ground: Some(replica.publish_ground().to_owned()), drift_audit: replica.drift_report(), manifest_judged: Some({ let judged = replica.manifest_judgement(); json!({"missing": judged.missing, "extra": judged.extra, "digest": judged.digest}) }), manifest_basis: Some(replica.manifest_basis().to_owned()), manifest_heads: Some(replica.manifest_heads()), queue_blobs: replica.queue_blobs(), unappliable: Some({ let (count, examples) = replica.unappliable_report(); json!({"count": count, "examples": examples.into_iter().map(|(path, reason)| json!({"path": path, "reason": reason})).collect::<Vec<_>>()}) }), manifest, cursors, incoming: replica.incoming() as u64, checkout: replica.checkout() as u64, hlc, buckets: None, busy };
        self.idle.store(false, Ordering::Release);
        self.first.store(true, Ordering::Release);
        if self.work.send(Work { snapshot, now }).is_err() { self.idle.store(true, Ordering::Release); }
        notices
    }

    /// 🪞️ Publishes the bounded summary of the heads of the manifest at the cut of this tick as `origins/<origin>/heads.json` next to the attestation, at most every `intervalMilliseconds` of the policy, the summary computed once per epoch of the loop and the file written on a thread of its own (one at a time), so that no turn waits for the share; a refused or failed write is retried at the next interval. The heads of a replica that does not publish yet (booting, refolding) are not stated.
    /// @see ../../../🎣️tiers/🪞️heads/🧬️schema/🔣️.json
    fn publish_heads(&mut self, replica: &Replica, cursors: &Cut, now: u64, epoch: u64) {
        let policy = semio_framework_replica_tiers::heads::policy();
        let interval = policy["intervalMilliseconds"].as_u64().unwrap_or(30_000);
        if self.heads_busy.load(Ordering::Acquire) || self.heads_at.is_some_and(|(_, at)| now.saturating_sub(at) < interval) || replica.refold_active() || replica.seed_active() { return; }
        let summary = replica.heads_summary(policy["sampleLimit"].as_u64().unwrap_or(256) as usize);
        let record = semio_framework_replica_tiers::heads::record(&self.origin, now, cut_to_value(cursors), summary);
        self.heads_at = Some((epoch, now));
        self.heads_busy.store(true, Ordering::Release);
        let (store, busy) = (self.store.clone(), self.heads_busy.clone());
        thread::spawn(move || { let _ = semio_framework_attest::record::write_heads(&store, &record); busy.store(false, Ordering::Release); });
    }

    /// 🛑️ Stops the thread that reads the store.
    pub fn close(&mut self) { self.stop.store(true, Ordering::Relaxed); }

    /// 🔁️ Whether the code on disk is admitted and the daemon shall stop to be started on it.
    pub fn restarting(&self) -> bool { self.restart }
}