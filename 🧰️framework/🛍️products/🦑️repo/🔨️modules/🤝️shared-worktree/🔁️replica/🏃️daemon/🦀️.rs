//! 🏃️ The loop of the Rust replica daemon: takes the single-daemon lock (or hands it over from the daemon that holds it), loads `state.ckp`, then per turn consumes the hints, publishes the hot set and, at its pace, the whole tree, follows the other origins, persists the state and writes the health record, the status record and the attestation. Every expensive step reports progress and honours the cancellation.
//! @see ./🧬️schema/🔣️.json

use semio_framework_replica_apply::guard::Guard as DiskGuard;
use semio_framework_replica_boundary::scan::Walker;
use semio_framework_replica_engine::{rules::walk_yield, Replica};
use semio_framework_replica_engine_authority as authority;
use semio_framework_replica_engine_base::{Error as EngineError, Settings};
use semio_framework_replica_engine_follow::Budget;
use semio_framework_replica_engine_refresh::{drift::Drift, follow::Follow, publish::Publish, reassert::Reassert};
use semio_framework_replica_tiers::Tier;
use semio_framework_replica_lock::{acquire, hand_over, paths, wall_ms, Paths, Refusal};
use serde_json::{json, Value};
use std::{collections::{BTreeMap, BTreeSet}, fs, io, path::{Path, PathBuf}, rc::Rc, sync::{atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering}, Arc, LazyLock}, time::{Duration, Instant}};

#[path = "🌿️git-glue/🦀️.rs"]
pub mod git_glue;
#[path = "💓️beat/🦀️.rs"]
pub mod beat;
#[path = "🔢️epoch/🦀️.rs"]
pub mod epoch;
#[path = "📨️hints/🦀️.rs"]
pub mod hints;
#[path = "🛡️fleet/🦀️.rs"]
pub mod fleet;
#[path = "♻️retirement/🦀️.rs"]
pub mod retirement;
#[path = "🩺️report/🦀️.rs"]
pub mod report;
#[path = "🔄️update/🦀️.rs"]
pub mod update;
#[path = "🔬️selfcheck/🦀️.rs"]
pub mod selfcheck;
#[path = "🛟️supervise/🦀️.rs"]
pub mod supervise;
#[path = "📡️tiers/🦀️.rs"]
pub mod tiers;

const SCHEMA: &str = include_str!("🧬️schema/🔣️.json");
const TEXTS: &str = include_str!("📖️texts/🔣️.json");

static PACE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(SCHEMA).expect("daemon schema")["definitions"]["Pace"]["const"].clone());
static MESSAGES: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(TEXTS).expect("daemon texts")["messages"].clone());

/// 🔢️ How many turns the loops of this process have run: a test bounds its waits by turns of the loop and not by seconds of the host.
pub static TURNS: AtomicU64 = AtomicU64::new(0);

/// 📐️ One number of the loop pace.
pub fn pace(key: &str) -> u64 { PACE[key].as_u64().unwrap_or_else(|| panic!("daemon pace {key}")) }

/// 💬️ One notice in both languages as an NDJSON event.
pub fn notice(event: &str, key: &str, variables: &[(&str, String)]) -> Value {
    let say = |language: &str| {
        let shown: Vec<(&str, &str)> = variables.iter().map(|(name, value)| (*name, value.as_str())).collect();
        semio_framework_runtime_language::render(MESSAGES[key][language].as_str(), key, &shown)
    };
    json!({"version": 1, "event": event, "en": say("en"), "de": say("de")})
}

/// 🔧️ What the daemon needs to start.
pub struct Options { pub worktree: PathBuf, pub store: Option<PathBuf>, pub handover: bool, pub walk_seconds: Option<u64>, pub exit_after_walk: bool, pub sealed_only: bool }

/// 🪪️ The identity of a machine from `.cache/f/machine.json`.
pub struct Machine { pub origin: String, pub group: String, pub store: PathBuf, pub key: Option<String> }

/// 🪪️ Reads and validates `machine.json`; `None` when the machine has no identity yet.
pub fn read_machine(worktree: &Path) -> Result<Option<Machine>, String> {
    let text = match fs::read_to_string(worktree.join(".cache").join("f").join("machine.json")) { Ok(text) => text, Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None), Err(error) => return Err(error.to_string()) };
    let value: Value = serde_json::from_str(&text).map_err(|error| error.to_string())?;
    let field = |name: &str| value[name].as_str().filter(|text| !text.is_empty()).map(str::to_owned).ok_or_else(|| format!("Closed replica machine required: {name}"));
    Ok(Some(Machine { origin: field("originId")?, group: field("groupId")?, store: PathBuf::from(field("storeRoot")?), key: value["key"].as_str().map(str::to_owned) }))
}

fn sync_on(worktree: &Path) -> bool { semio_framework_replica_lock::sync_enabled(worktree) }

/// 🔁️ Whether a daemon that restarts for new code publishes the paths it still holds first: only while the store is reachable, sync is on and the origin is not retired; a retired origin's tree is a stale copy whose files differ from the register, so its restart flush (touched plus recent files) republished old contents over newer edits (2026-12-11 19:09, g1-m05 restart loop, 36 puts every 2 minutes after its retirement). Twin of `flushBeforeRestart` in `../🟦️.ts`.
fn flushes_on_restart(store_ok: bool, synced: bool, retired: Option<bool>) -> bool { store_ok && synced && retired == Some(false) }

/// 🚦️ Whether the daemon may publish and follow as a live origin: the store is reachable, sync is on, the own retirement view has been read and shows no retirement, and no retirement of this origin was decided since that read; an unread view or a latched retirement parks the turn like a retired one.
/// @see ./🧬️schema/🔣️.json `RetirementGate`
fn retirement_allows_work(store_ok: bool, synced: bool, retired: Option<bool>, retirement_latched: bool) -> bool { store_ok && synced && retired == Some(false) && !retirement_latched }

/// 👁️ The retirement view of the daemon after one read: the read counts only while the store answers; an unreachable store keeps the last view, so a store blip never reports `unretired` and `retired` again.
fn retired_view(store_ok: bool, read: impl FnOnce() -> bool, last: Option<bool>) -> Option<bool> { if store_ok { Some(read()) } else { last } }

/// 😴 How long the loop was not running since the previous turn began: the wall time since then less the time that turn spent working on the awake clock, so a long working turn is no gap and a sleep during it still is.
/// @see ./🧬️schema/🔣️.json `TurnGap` (vectors `🧪️tests/turn-gap.json`)
fn turn_gap(wall_ms: u64, worked_ms: u64) -> u64 { wall_ms.saturating_sub(worked_ms) }

/// 🔁️ Whether the replica engine must be told that the process resumed: the loop was not working and works now, or the loop was not running for `gap_ms`, at least the limit (a stall, a sleep and wake); a limit of 0 turns the gap rule off.
/// @see ./🧬️schema/🔣️.json `ResumeGate`
fn resumes(was_working: bool, working: bool, gap_ms: u64, gap_limit_ms: u64) -> bool { (!was_working && working) || (gap_limit_ms > 0 && gap_ms >= gap_limit_ms) }

/// 🚷️ Whether the store holds a valid retirement record of this origin that is in force (`retired: true`): a retired daemon parks its sync like the TypeScript daemon and starts only the sidecars that run while retired.
fn retired_now(store: &Path, origin: &str) -> bool {
    semio_framework_attest::record::read_retirement(store, origin).is_some_and(|record| record["retired"].as_bool() == Some(true))
}

fn reachable(store: &Path) -> bool {
    let (send, receive) = std::sync::mpsc::channel();
    let root = store.to_owned();
    std::thread::spawn(move || { let _ = send.send(fs::metadata(&root).is_ok_and(|meta| meta.is_dir())); });
    receive.recv_timeout(Duration::from_millis(2000)).unwrap_or(false)
}

/// 🔏️ Whether an unsealed daemon asks the store again for the seal of its binary in this turn: started with `sealed_only`, still unsealed, the store answers and the recheck is due.
/// @see ./🧬️schema/🔣️.json `SealRecheck` (vectors `🧪️tests/🔏️seal-recheck.json`)
fn seal_recheck_due(sealed_only: bool, unsealed: bool, reachable: bool, now: u64, due: u64) -> bool { sealed_only && unsealed && reachable && now >= due }

/// 🔏️ The seal recheck of a daemon that started receive-only because the store held no seal of its binary (for instance a store unreadable during a disk shortage): every `period` ms it asks `check` on a thread of its own (at most one look in flight, so a hanging store never holds the loop) and leaves receive-only with one `sealed` notice as soon as the store holds the seal.
pub(crate) struct SealRecheck { due: u64, period: u64, pending: Option<std::sync::mpsc::Receiver<bool>>, check: Arc<dyn Fn() -> bool + Send + Sync> }

impl SealRecheck {
    /// 🔏️ A recheck whose first look is due `period` ms after `now`.
    pub(crate) fn new(now: u64, period: u64, check: Arc<dyn Fn() -> bool + Send + Sync>) -> Self { Self { due: now.saturating_add(period), period, pending: None, check } }

    /// 🔁️ One turn: takes the answer of a finished look (a found seal clears `unsealed` and says `daemon.sealed`), else starts the next look when it is due.
    pub(crate) fn turn(&mut self, sealed_only: bool, unsealed: &mut bool, reachable: bool, now: u64, emit: &mut dyn FnMut(Value)) {
        if let Some(answer) = &self.pending {
            match answer.try_recv() {
                Ok(found) => { self.pending = None; if found && *unsealed { *unsealed = false; emit(notice("sealed", "daemon.sealed", &[])); } }
                Err(std::sync::mpsc::TryRecvError::Empty) => return,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => self.pending = None,
            }
        }
        if !seal_recheck_due(sealed_only, *unsealed, reachable, now, self.due) { return; }
        self.due = now.saturating_add(self.period);
        let (send, answer) = std::sync::mpsc::channel();
        let check = self.check.clone();
        std::thread::spawn(move || { let _ = send.send(check()); });
        self.pending = Some(answer);
    }
}

#[cfg(unix)]
fn stop_holder(pid: u64) -> io::Result<()> { std::process::Command::new("kill").args(["-TERM", &pid.to_string()]).status().map(|_| ()) }
#[cfg(not(unix))]
fn stop_holder(pid: u64) -> io::Result<()> { std::process::Command::new("taskkill").args(["/PID", &pid.to_string()]).status().map(|_| ()) }

fn sleep_until(milliseconds: u64, cancelled: &dyn Fn() -> bool) {
    let end = Instant::now() + Duration::from_millis(milliseconds);
    while Instant::now() < end && !cancelled() { std::thread::sleep(Duration::from_millis(10).min(end.saturating_duration_since(Instant::now()))); }
}

struct Failures { rows: BTreeMap<String, (u64, u64)>, streak: u32 }

impl Failures {
    fn note(&mut self, kind: &str, now: u64) { let row = self.rows.entry(kind.to_owned()).or_insert((0, now)); row.0 += 1; row.1 = now; self.streak += 1; }
    fn list(&self) -> Vec<(String, u64, u64)> { self.rows.iter().map(|(kind, (count, last))| (kind.clone(), *count, *last)).collect() }
    fn backoff(&self) -> u64 { if self.streak == 0 { 0 } else { (pace("failureBackoffMilliseconds") << self.streak.min(7)).min(pace("failureBackoffMaximumMilliseconds")) } }
}

/// ⏳️ The wait before the next try of a step that failed `attempts` times in a row for the same deterministic reason: `base` doubled per attempt, at most `maximum` and never under `base`.
fn retry_gap(base: u64, attempts: u32, maximum: u64) -> u64 { (base << attempts.min(7)).min(maximum.max(base)) }

fn kind_of(error: &EngineError) -> &'static str { match error { EngineError::Journal(_) => "journal", EngineError::Io(_) => "io", EngineError::ClockAhead(_) => "clock-ahead", EngineError::OriginTaken(_) => "origin-taken", EngineError::Killed => "killed" } }

fn text_of(error: &EngineError) -> String { match error { EngineError::Journal(inner) => format!("{inner:?}"), EngineError::Io(inner) => inner.to_string(), EngineError::ClockAhead(seconds) => format!("clock ahead by {seconds} s"), EngineError::OriginTaken(origin) => format!("origin {origin} taken"), EngineError::Killed => "killed".to_owned() } }

/// 🚪️ How a run ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exit { Stopped, Refused, Busy, Cancelled, Restart }

/// 🏃️ Runs the daemon until `cancelled` answers true (exit 0), or until it cannot start (exit 1: no identity, busy lock, taken origin, unreadable state). `emit` receives one NDJSON notice at a time.
/// ⏱️ The time each phase of one loop turn took, reported as a `slow-turn` notice when the turn exceeded `slowTurnMilliseconds`.
struct Laps { at: Instant, rows: Vec<(&'static str, u64)>, phase: Arc<Phase> }

/// 🧭️ The laps of one loop turn in order, then the pause (named `sync-paused` while the switch file of the worktree turns synchronization off and `store-down` while the store does not answer, so that a loop that follows nothing says why in its activity record): every await of the loop belongs to exactly one lap, so a turn that hangs is always named.
const LAPS: [&str; 14] = ["watch", "publish", "hot", "walk", "follow", "git", "step", "supervise", "epoch", "persist", "health", "status", "fleet", "pause"];

/// 🛑️ Ends a background writer when the run that started it returns on any path.
struct Stop(Arc<AtomicBool>);

impl Drop for Stop { fn drop(&mut self) { self.0.store(true, Ordering::Relaxed); } }

/// 🧭️ The lap that runs now and since when: what the stall watchdog names when the loop stops moving.
struct Phase { lap: AtomicUsize, since_ms: AtomicU64, started_ms: u64, done: AtomicU64, total: AtomicU64, progress_ms: AtomicU64, absorb: [AtomicU64; 3], step: std::sync::Mutex<&'static str>, pulse: std::sync::Mutex<Option<beat::Pulse>>, last: std::sync::Mutex<(u64, Vec<(&'static str, u64)>)> }

impl Phase {
    fn new() -> Self { Self { lap: AtomicUsize::new(0), since_ms: AtomicU64::new(wall_ms()), started_ms: wall_ms(), done: AtomicU64::new(0), total: AtomicU64::new(0), progress_ms: AtomicU64::new(wall_ms()), absorb: [AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0)], step: std::sync::Mutex::new(""), pulse: std::sync::Mutex::new(None), last: std::sync::Mutex::new((0, Vec::new())) } }
    fn enter(&self, lap: usize) { self.lap.store(lap, Ordering::Relaxed); self.since_ms.store(wall_ms(), Ordering::Relaxed); if let Ok(mut step) = self.step.lock() { *step = ""; } }
    /// 🔖️ Names the step inside the lap that runs now (a read of the store, the apply of a path), so a hang inside `refresh` is told from one inside `apply`; a step is a progress as well.
    pub(crate) fn mark(&self, step: &'static str) { if let Ok(mut held) = self.step.lock() { *held = step; } self.since_ms.store(wall_ms(), Ordering::Relaxed); if let Ok(held) = self.pulse.lock() { if let Some(pulse) = held.as_ref() { pulse.step(step); } } }
    /// 💓️ Hands the pulse of the beat to the phase, so every step and progress count of the phase reaches `beat.json`.
    fn attach(&self, pulse: beat::Pulse) { if let Ok(mut held) = self.pulse.lock() { *held = Some(pulse); } }
    fn label(&self) -> &'static str { LAPS[self.lap.load(Ordering::Relaxed).min(LAPS.len() - 1)] }
    fn stage(&self) -> &'static str { let step = self.step.lock().map_or("", |held| *held); if step.is_empty() { self.label() } else { step } }
    fn progress(&self, done: u64, total: u64) { if let Ok(held) = self.pulse.lock() { if let Some(pulse) = held.as_ref() { pulse.progress(done, total); } } if self.done.swap(done, Ordering::Relaxed) != done { self.progress_ms.store(wall_ms(), Ordering::Relaxed); } self.total.store(total, Ordering::Relaxed); }
    /// 📊️ Keeps the counters of the absorb pass (examined, settled, left) for the activity record.
    fn absorbed(&self, (examined, settled, left): (u64, u64, u64)) { self.absorb[0].store(examined, Ordering::Relaxed); self.absorb[1].store(settled, Ordering::Relaxed); self.absorb[2].store(left, Ordering::Relaxed); }
    fn finish(&self, rows: &[(&'static str, u64)]) { if let Ok(mut last) = self.last.lock() { *last = (rows.iter().map(|row| row.1).sum(), rows.to_vec()); } }
    /// 🏃️ The activity record of `origin` (schema `Activity`, file `activity.json`): the stage that runs now and since when, the progress and the stage times of the last turn.
    fn activity(&self, origin: &str) -> Value {
        let (turn, rows) = self.last.lock().map(|last| last.clone()).unwrap_or_default();
        let stages: serde_json::Map<String, Value> = rows.iter().filter(|row| row.1 > 0).map(|row| (row.0.to_owned(), json!(row.1))).collect();
        json!({"version": 1, "originId": origin, "wallMs": wall_ms(), "stage": self.stage(), "sinceMs": self.since_ms.load(Ordering::Relaxed), "progressMs": self.progress_ms.load(Ordering::Relaxed), "startedMs": self.started_ms, "done": self.done.load(Ordering::Relaxed), "total": self.total.load(Ordering::Relaxed), "turnMs": turn, "stages": stages, "absorb": {"examined": self.absorb[0].load(Ordering::Relaxed), "settled": self.absorb[1].load(Ordering::Relaxed), "left": self.absorb[2].load(Ordering::Relaxed)}})
    }
}

/// 🐕️ Whether a lap that began at `since_ms` stood still for `limit_ms` at `now`.
fn stalled(since_ms: u64, now: u64, limit_ms: u64) -> bool { now.saturating_sub(since_ms) >= limit_ms }

impl Laps {
    fn new(phase: &Arc<Phase>) -> Self { phase.enter(0); Self { at: Instant::now(), rows: Vec::new(), phase: phase.clone() } }
    fn mark(&mut self, name: &'static str) { self.rows.push((name, self.at.elapsed().as_millis() as u64)); self.at = Instant::now(); if let Some(index) = LAPS.iter().position(|lap| *lap == name) { self.phase.enter(index + 1); } }
    fn slow(&self) -> Option<Value> {
        let total: u64 = self.rows.iter().map(|row| row.1).sum();
        if total < pace("slowTurnMilliseconds") { return None; }
        let phases = self.rows.iter().filter(|row| row.1 > 0).map(|row| format!("{}={}", row.0, row.1)).collect::<Vec<_>>().join(" ");
        let mut line = notice("slow-turn", "daemon.slow-turn", &[("milliseconds", total.to_string()), ("phases", phases)]);
        line["endMs"] = json!(wall_ms());
        line["milliseconds"] = json!(total);
        Some(line)
    }
}

/// 🚶️ One publish walk in flight: the scan runs in time slices, then the paths are published chunk by chunk, one slice per turn, so edits the watcher reports never wait for the walk.
struct WalkRun { walker: Walker, paths: Vec<String>, gone: usize, scanned: bool, cursor: usize, spent: u64, published: u64, deleted: u64, held: bool, started: u64, uninterrupted: bool }

fn walk_observation_continues(previous: bool, full: bool, resubscribed: bool, observing: bool) -> bool { previous && !full && !resubscribed && observing }

fn walk_trust_start(started: u64, uninterrupted: bool, held: bool, published: u64, deleted: u64, settled: bool) -> Option<u64> {
    (uninterrupted && !held && published == 0 && deleted == 0 && settled).then_some(started)
}

pub fn run(options: &Options, cancelled: &dyn Fn() -> bool, emit: &mut dyn FnMut(Value)) -> Result<Exit, String> {
    let worktree = options.worktree.clone();
    let Some(machine) = read_machine(&worktree)? else { emit(notice("error", "daemon.identity", &[])); return Ok(Exit::Refused) };
    let store = options.store.clone().unwrap_or_else(|| machine.store.clone());
    let local: Paths = paths(&worktree);
    fs::create_dir_all(&local.directory).map_err(|error| error.to_string())?;
    let (phase, finished) = (Arc::new(Phase::new()), Arc::new(AtomicBool::new(false)));
    let early = Arc::new(AtomicBool::new(false));
    let _early_done = Stop(early.clone());
    phase.mark("lock");
    let _ = semio_framework_attest::record::write_activity(&store, &phase.activity(&machine.origin));
    { let (phase, early, finished, store, origin) = (phase.clone(), early.clone(), finished.clone(), store.clone(), machine.origin.clone()); std::thread::spawn(move || while !early.load(Ordering::Relaxed) && !finished.load(Ordering::Relaxed) {
        std::thread::sleep(Duration::from_millis(pace("earlyActivityMilliseconds")));
        if early.load(Ordering::Relaxed) || finished.load(Ordering::Relaxed) { break; }
        let _ = semio_framework_attest::record::write_activity(&store, &phase.activity(&origin));
    }); }
    let guard = if options.handover { hand_over(&local, &machine.origin, pace("handoverMilliseconds"), cancelled, &mut stop_holder) } else { acquire(&local, &machine.origin, cancelled) };
    let guard = match guard { Ok(guard) => guard, Err(Refusal::Busy(pid)) => { emit(notice("blocked", "daemon.busy", &[("pid", pid.to_string())])); return Ok(Exit::Busy) } Err(Refusal::Cancelled) => return Ok(Exit::Cancelled), Err(Refusal::Io(error)) => return Err(error.to_string()) };
    let settings = Settings { worktree: worktree.clone(), store: store.clone(), origin: machine.origin.clone(), group: machine.group.clone(), key: machine.key.clone(), modeless: cfg!(windows), now: Rc::new(wall_ms), kill: None };
    let mut beat = beat::Beat::open(&|name| std::env::var(name).ok(), &worktree);
    phase.mark("state-load");
    let mut replica = match Replica::open(settings) {
        Ok(replica) => replica,
        Err(EngineError::OriginTaken(origin)) => { emit(notice("blocked", "daemon.taken", &[("origin", origin)])); guard.release(); return Ok(Exit::Refused) }
        Err(error) => { emit(notice("error", "daemon.state", &[("reason", text_of(&error))])); guard.release(); return Ok(Exit::Refused) }
    };
    replica.group_sets = true;
    if options.sealed_only && !semio_framework_replica_native::sealed(&store, &report::code_digest()) { replica.unsealed = true; emit(notice("blocked", "daemon.unsealed", &[])); }
    if let Err(EngineError::OriginTaken(origin)) = replica.check_home() { emit(notice("blocked", "daemon.taken", &[("origin", origin)])); guard.release(); return Ok(Exit::Refused); }
    emit(notice("started", "daemon.started", &[("origin", machine.origin.clone()), ("group", machine.group.clone()), ("worktree", worktree.to_string_lossy().into_owned()), ("store", store.to_string_lossy().into_owned())]));
    if let Some(beat) = &beat { beat.ready(false); }
    let pulse = beat.as_ref().map(beat::Beat::pulse);
    if let Some(pulse) = &pulse { phase.attach(pulse.clone()); }
    let config = supervise::Config::from_environment(&|name| std::env::var(name).ok());
    { let phase = phase.clone(); replica.marker = Some(Box::new(move |step| phase.mark(step))); }
    phase.mark("fleet-open");
    let mut fleet = fleet::Fleet::open(&replica, config.entry.clone(), phase.clone(), early.clone());
    { let (phase, finished) = (phase.clone(), finished.clone()); let origin = machine.origin.clone(); std::thread::spawn(move || while !finished.load(Ordering::Relaxed) {
        std::thread::sleep(Duration::from_millis(pace("stallPollMilliseconds")));
        if finished.load(Ordering::Relaxed) || !stalled(phase.since_ms.load(Ordering::Relaxed), wall_ms(), pace("stallMilliseconds")) { continue; }
        let mut line = notice("error", "daemon.apply-stalled", &[("phase", phase.label().to_owned()), ("seconds", (pace("stallMilliseconds") / 1000).to_string())]);
        line["originId"] = json!(origin);
        println!("{line}");
        std::process::exit(75);
    }); }
    { let (phase, finished, local) = (phase.clone(), finished.clone(), local.clone()); std::thread::spawn(move || while !finished.load(Ordering::Relaxed) {
        let minimum = pace("healthMilliseconds") / 3;
        std::thread::sleep(Duration::from_millis(minimum.max(1000)));
        if finished.load(Ordering::Relaxed) { break; }
        let _ = semio_framework_replica_lock::health::renew(&local, u64::from(std::process::id()), wall_ms(), phase.label(), minimum.max(1000));
    }); }
    let code = fleet.code();
    let mut supervision = supervise::Supervision::open(config, &worktree, &store, &machine.origin, &machine.group, &code, std::sync::Arc::new(report::code_digest), wall_ms());
    let mut tree = epoch::Epoch::open(&worktree, &machine.origin);
    replica.read_in_background();
    let outcome = turns(options, &mut replica, &local, &code, &mut supervision, &mut fleet, pulse.as_ref(), &mut tree, &phase, cancelled, emit);
    finished.store(true, Ordering::Relaxed);
    tree.close();
    supervision.close(wall_ms());
    fleet.close();
    if let Some(beat) = &mut beat { beat.close(); }
    let _ = replica.save_state(&|| false);
    emit(notice("stopped", "daemon.stopped", &[("origin", machine.origin)]));
    guard.release();
    outcome.map(|()| if supervision.restarting() || fleet.restarting() { Exit::Restart } else { Exit::Stopped })
}

/// 🛡️ How long the attestation round of the loop thread waits after it cost `cost` milliseconds: `attestMilliseconds` at least, and long enough that the round takes at most `attestDutyPercent` of the turns, but never longer than `attestMaximumMilliseconds` (below the age at which the duties thread attests `sync: false`). A round that costs seconds on a table of hundreds of thousands of rows must not take the time the apply of the queue needs (m06: 7 s of every 12 s).
pub(crate) fn attest_gap_of(cost: u64) -> u64 { pace("attestMilliseconds").max(cost.saturating_mul(100 / pace("attestDutyPercent") - 1).min(pace("attestMaximumMilliseconds"))) }

/// 🛬️ One follow turn of the daemon: applies the queue in slices of `followSliceMilliseconds` while the disk allows it; a retired origin runs only this turn, so its tree keeps up with the fleet while it publishes nothing. Returns whether the tree changed.
/// 🚶️ One bounded step of the walk of a retired replica: publishes the new paths from `cursor` on in steps of `step` paths and stops once `more` answers false (asked after at least one step), so the follow of the same turn keeps at least half of it; the loop passes the spending of `walkTurnMilliseconds`, a test passes a count of steps. Returns where it stopped, how many it published and the error that ended it.
pub(crate) fn walk_turn(replica: &mut Replica, paths: &[String], cursor: usize, more: &mut dyn FnMut() -> bool, step: usize) -> (usize, u64, Option<EngineError>) {
    let (mut end, mut published) = (cursor, 0u64);
    while end < paths.len() && (end == cursor || more()) {
        let next = (end + step.max(1)).min(paths.len());
        match replica.publish_new_paths(&paths[end..next]) { Ok(done) => { published += done.published; end = next; } Err(error) => return (end, published, Some(error)) }
    }
    (end, published, None)
}

/// 🚰️ Whether the replica drains (`queued` counts the open queue only: the paths of the virtual index realm stay queued by design and the unappliable ones wait for something else, so counting them kept every receive-only replica draining and its lift of the rebaseline held back forever): it is receive-only with paths still to apply or a compare still running, or at least `catchUpQueue` paths wait. A draining replica spends its turn on the apply (`drainFollowSliceMilliseconds`), publishes nothing that cannot be published yet and runs the watch and git duties only every `drainDutyMilliseconds` (vectors `🧪️tests/drain-policy.json`).
pub(crate) fn drains(receive_only: bool, rebasing: bool, queued: usize) -> bool { (receive_only && (queued > 0 || rebasing)) || queued as u64 >= pace("catchUpQueue") }

/// 🚰️ Whether the publish of a receive-only replica is skipped this turn: while paths wait or the compare runs, a publish only answers `retry` (the lift of the marker needs both done), so it costs the turn and gives nothing.
pub(crate) fn publish_skipped(receive_only: bool, queued: usize, compare_open: bool) -> bool { receive_only && (queued > 0 || compare_open) }

/// 🚰️ Whether a nonessential duty (watch, git) runs this turn: always while the replica does not drain, else once `drainDutyMilliseconds` passed since its last run.
pub(crate) fn git_gap(cost: u64, duty_percent: u64, maximum: u64) -> u64 { cost.saturating_mul((100 / duty_percent.clamp(1, 100)).saturating_sub(1)).min(maximum) }

/// 🌿️ The pause after a git phase that cost `cost` milliseconds: the phase may spend at most `gitDutyPercent` of the time (a 20 s phase waits 180 s), never longer than `gitMaximumGapMilliseconds`, so a slow git on a huge tree cannot hold the apply behind it turn after turn while the stage still lands (vectors `🧪️tests/drain-policy.json`).
pub(crate) fn duty_due(draining: bool, now: u64, last: u64) -> bool { !draining || now >= last.saturating_add(pace("drainDutyMilliseconds")) }

/// 🛬️ The slice of one follow turn: `followSliceMilliseconds`, `catchUpFollowSliceMilliseconds` once at least `catchUpQueue` paths wait and `drainFollowSliceMilliseconds` while the replica drains, so a replica far behind the fleet or receive-only spends most of its turn applying (the other duties keep their own duty bounds).
pub(crate) fn follow_slice_milliseconds(queued: usize, draining: bool) -> u64 { if draining { pace("drainFollowSliceMilliseconds") } else if queued as u64 >= pace("catchUpQueue") { pace("catchUpFollowSliceMilliseconds") } else { pace("followSliceMilliseconds") } }

/// 🦘️ The jump of the native replica over a journal it lags far behind (the Rust twin of `jumpIfFar`, the rule and its vectors live in `semio-framework-compaction`): when the newest snapshot of the store saves the replica at least `replica.compaction.catchUpEvents` events, the next `jump_step` seeds the manifest and the cursors from it and the replica reads the tail only; each store probe is followed by a `jumpRetryMilliseconds` cooldown.
/// @see ../../🗜️compaction/🧲️lag-snapshot/🧬️schema/🔣️.json
fn far_jump(replica: &mut Replica, now: u64, emit: &mut dyn FnMut(Value)) {
    static TOPOLOGY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../🗺️topology/🔣️.json")).expect("fleet topology"));
    if replica.jump_wanted || replica.seed.is_some() { return; }
    let Some(settings) = semio_framework_compaction::Settings::from_value(&TOPOLOGY["replica"]["compaction"]) else { return };
    let (probed, jump) = semio_framework_compaction::joiner_jump_of(&replica.settings.store, &replica.settings.origin, &replica.cursors, replica.jump_tried_ms, now, &settings);
    if probed { replica.jump_tried_ms = Some(now.max(wall_ms())); }
    if jump { replica.jump_wanted = true; emit(notice("jump", "daemon.jump", &[])); }
}

fn walk_follow_ready(draining: bool, open: usize, more: bool, retained: bool, capped: bool, pending: bool, fault: bool) -> bool {
    !draining && open == 0 && !more && !retained && !capped && !pending && !fault
}

fn walk_follow_delay(verifying: bool, idle: bool, cost: u64, poll: u64, cap: u64) -> Option<u64> {
    (verifying && idle).then_some(poll.max(cost.min(cap)))
}

fn follow_slice(replica: &mut Replica, disk: &std::cell::RefCell<DiskGuard>, failures: &mut Failures, tree: &mut epoch::Epoch, due: &mut u64, now: u64, draining: bool, published: u64, verifying: bool, cancelled: &dyn Fn() -> bool, emit: &mut dyn FnMut(Value)) -> Result<bool, EngineError> {
    let (sliced, mut changed) = (Instant::now(), false);
    if now < *due { return Ok(false); }
    loop {
        *due = now + pace("pollMilliseconds");
        let queued = replica.queue.len();
        far_jump(replica, now, emit);
        let room = |bytes: u64| !disk.borrow_mut().check(bytes as f64).short;
        let budget = follow_budget(follow_slice_milliseconds(queued, draining), published, pace("drainFollowSliceMilliseconds"));
        let started = Instant::now();
        let followed = replica.follow_within(&Budget { paths: usize::MAX - 1, slice: Some(Duration::from_millis(budget)), stop: cancelled, room: &room })?;
        let idle = verifying && walk_follow_ready(draining, replica.open_queue(), followed.more, followed.kept > 0 || followed.held > 0, !replica.capped.is_empty(), !replica.pending_is_empty(), !replica.read_faults_empty()) && replica.sync_complete();
        if let Some(delay) = walk_follow_delay(verifying, idle, started.elapsed().as_millis() as u64, pace("pollMilliseconds"), pace("walkFollowIdleMaximumMilliseconds")) { *due = wall_ms().saturating_add(delay); }
        if followed.held > 0 { failures.note("disk-short", now); }
        if followed.applied + followed.dropped + followed.kept > 0 { changed = true; tree.bump(); emit(notice("applied", "daemon.applied", &[("applied", followed.applied.to_string()), ("dropped", followed.dropped.to_string())])); }
        let idle_read = replica.pending_is_empty() && (followed.applied == 0 || queued == 0 || replica.queue.is_empty());
        if idle_read || followed.held > 0 || sliced.elapsed() >= Duration::from_millis(budget) || cancelled() { break; }
    }
    Ok(changed)
}

struct Clock { drift: u64, git: u64, follow: u64, health: u64, status: u64, attest: u64, persist: u64, hot: u64, walk: u64, flush: u64, probe: u64, sync: u64, retired: u64, modes: u64, duties: u64 }

fn flush_deadline(queued: usize, added: usize, now: u64, deadline: u64, delay: u64) -> u64 {
    if queued == 0 && added > 0 { now.saturating_add(delay) } else { deadline }
}

/// 🚨️ What a replica says when it publishes nothing: at once when its binary is unsealed, else when outgoing paths have waited `limit` milliseconds without a publish, with the ground or `held` when the ground is `ok`.
pub(crate) fn publish_blocked_reason(ground: &str, waiting: usize, quiet: u64, limit: u64) -> Option<&str> {
    if ground == "unsealed" { Some(ground) } else if waiting > 0 && quiet >= limit { Some(if ground == "ok" { "held" } else { ground }) } else { None }
}

/// 🪟️ Every outstanding path whose file is gone, then the next `limit` present ones after `after`, wrapping around: the delete breaker judges the deletes it is given at once, so they are never published window by window, and present paths that are held and come back never starve the others.
fn publish_window(pending: &BTreeSet<String>, after: &mut String, limit: usize, gone: &dyn Fn(&str) -> bool) -> Vec<String> {
    let past = pending.range::<str, _>((std::ops::Bound::Excluded(after.as_str()), std::ops::Bound::Unbounded));
    let (mut list, present): (Vec<String>, Vec<String>) = past.chain(pending.range::<str, _>((std::ops::Bound::Unbounded, std::ops::Bound::Included(after.as_str())))).cloned().partition(|path| gone(path));
    let window = &present[..limit.min(present.len())];
    if let Some(last) = window.last() { after.clone_from(last); }
    list.extend_from_slice(window);
    list
}

/// 🕳️ Whether nothing is at `path` any more.
fn vanished(worktree: &Path, path: &str) -> bool { fs::symlink_metadata(worktree.join(path)).is_err_and(|error| matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::NotADirectory)) }

/// ⚖️ The follow time of one turn: its configured slice, and as long as the last publish step took up to `cap`, so that reading and applying never starve behind publishing.
fn follow_budget(base: u64, published: u64, cap: u64) -> u64 { base.max(published.min(cap)) }

/// 📬️ Retains each outstanding path once while counting repeated events for the tree epoch.
fn record_pending_paths(paths: impl IntoIterator<Item = String>, pending: &mut BTreeSet<String>, hot: &mut BTreeMap<String, u64>, now: u64) -> usize {
    let mut events = 0;
    for path in paths {
        hot.insert(path.clone(), now);
        pending.insert(path);
        events += 1;
    }
    events
}

fn live_cut_progress(phase: Arc<Phase>, cut: Rc<std::cell::RefCell<report::LiveCut>>, worktree: PathBuf, origin: String, now: Rc<dyn Fn() -> u64>) -> Box<dyn Fn(&'static str)> {
    Box::new(move |step| { phase.mark(step); if step == "publish-file" { cut.borrow_mut().beat(&worktree, &origin, now()); } })
}

fn turns(options: &Options, replica: &mut Replica, local: &Paths, code: &str, supervision: &mut supervise::Supervision, fleet: &mut fleet::Fleet, pulse: Option<&beat::Pulse>, tree: &mut epoch::Epoch, phase: &Arc<Phase>, cancelled: &dyn Fn() -> bool, emit: &mut dyn FnMut(Value)) -> Result<(), String> {
    let (worktree, origin) = (replica.settings.worktree.clone(), replica.settings.origin.clone());
    let walk_every = options.walk_seconds.unwrap_or(pace("walkSeconds")) * 1000;
    let mut clock = Clock { drift: 0, git: 0, follow: 0, health: 0, status: 0, attest: 0, persist: wall_ms(), hot: 0, walk: 0, flush: 0, probe: 0, sync: 0, retired: 0, modes: 0, duties: 0 };
    let (mut store_ok, mut store_since, mut synced, mut dirty) = (true, wall_ms(), true, false);
    let mut retired: Option<bool> = None;
    let mut retirement_latched = false;
    let (mut was_working, mut last_turn, mut worked_ms) = (true, wall_ms(), 0u64);
    let (mut touched, mut hot) = (BTreeSet::<String>::new(), BTreeMap::<String, u64>::new());
    let (mut published_to, mut published_for) = (String::new(), 0u64);
    let mut last_published = wall_ms();
    let mut walk_deferrals = 0u32;
    let mut peak = 0u64;
    let mut persist_gap = pace("persistMilliseconds");
    let mut attest_gap = pace("attestMilliseconds");
    let mut noted = 0u64;
    let mut hot_cursor = 0usize;
    let base_workers = replica.apply_state.limits.stage_workers;
    let mut saving: Option<semio_framework_replica_engine_persist::Saving> = None;
    let mut walk: Option<WalkRun> = None;
    let mut failures = Failures { rows: BTreeMap::new(), streak: 0 };
    let (mut health_attempts, mut health_dropped) = (0u32, Vec::<String>::new());
    let disk = std::cell::RefCell::new(DiskGuard::new(&worktree, || wall_ms() as f64));
    let mut over: Vec<(String, u64)> = Vec::new();
    let mut modes = Value::Null;
    let mut changes = report::ChangeMeter::default();
    let live_cut = Rc::new(std::cell::RefCell::new(report::LiveCut::default()));
    replica.marker = Some(live_cut_progress(phase.clone(), live_cut.clone(), worktree.clone(), origin.clone(), Rc::new(wall_ms)));
    let mut git = git_glue::Glue::new(wall_ms());
    let (mut watched, opened) = tiers::Tiers::open(replica);
    let mut seal = SealRecheck::new(wall_ms(), pace("sealRecheckMilliseconds"), { let store = replica.settings.store.clone(); Arc::new(move || semio_framework_replica_native::sealed(&store, &report::code_digest())) });
    for line in opened { emit(line); }
    while !cancelled() && !supervision.restarting() {
        published_for = 0;
        let now = wall_ms();
        let turn_started = Instant::now();
        TURNS.fetch_add(1, Ordering::Relaxed);
        let mut laps = Laps::new(phase);
        if let Some(pulse) = pulse { pulse.turn(now); }
        phase.mark("store-probe");
        if now >= clock.probe { clock.probe = now + pace("storeProbeMilliseconds"); let up = reachable(&replica.settings.store); if up != store_ok { store_ok = up; store_since = now; let store = replica.settings.store.to_string_lossy().into_owned(); emit(if up { notice("store-reachable", "daemon.store.up", &[("store", store)]) } else { notice("store-unreachable", "daemon.store.down", &[("store", store)]) }); } }
        phase.mark("seal-recheck");
        seal.turn(options.sealed_only, &mut replica.unsealed, store_ok, now, &mut *emit);
        phase.mark("sync-read");
        if now >= clock.sync { clock.sync = now + pace("pollMilliseconds"); let on = sync_on(&worktree); if on != synced { synced = on; emit(if on { notice("paused", "daemon.resumed", &[]) } else { notice("paused", "daemon.paused", &[]) }); } }
        phase.mark("retired-read");
        if now >= clock.retired { clock.retired = now + pace("pollMilliseconds") * 2; let view = retired_view(store_ok, || retired_now(&replica.settings.store, &origin), retired); retirement_latched = false; if view != retired { retired = view; emit(if view == Some(true) { notice("retired", "daemon.retired", &[]) } else { notice("retired", "daemon.unretired", &[]) }); } }
        phase.mark("turn");
        let working = retirement_allows_work(store_ok, synced, retired, retirement_latched);
        let resumed = resumes(was_working, working, turn_gap(now.saturating_sub(last_turn), worked_ms), pace("resumeGapMilliseconds"));
        if !working || resumed { if let Some(run) = walk.as_mut() { run.uninterrupted = false; } }
        if resumed {
            replica.mark_resumed();
            emit(notice("resumed", "daemon.replica-resumed", &[("cause", (if was_working { "gap" } else { "work" }).to_owned())]));
        }
        was_working = working;
        last_turn = now;
        if !replica.probation_breaches.is_empty() { for (breached, path, hlc) in replica.confirm_breaches() { retirement::retire_after_breach(&replica.settings.store, &origin, &breached, &path, &hlc, now); if breached == origin { retirement_latched = true; } } }
        let rebasing = replica.rebaseline_active();
        let draining = drains(replica.receive_only, rebasing, replica.open_queue());
        replica.draining = draining;
        replica.apply_state.limits.stage_workers = if draining { base_workers.max(pace("drainStageWorkers") as usize) } else { base_workers };
        let mut busy = false;
        if store_ok && synced && retired == Some(true) {
            match follow_slice(replica, &disk, &mut failures, tree, &mut clock.follow, now, draining, published_for, false, cancelled, &mut *emit) {
                Ok(changed) => { failures.streak = 0; if changed { dirty = true; busy = true; } }
                Err(error) => { failures.note(kind_of(&error), now); emit(notice("error", "daemon.error", &[("reason", text_of(&error))])); }
            }
            phase.mark("walk");
            let slice = Instant::now();
            if walk.is_none() && now >= clock.walk { walk = Some(WalkRun { walker: Walker::new(), paths: Vec::new(), gone: 0, scanned: false, cursor: 0, spent: 0, published: 0, deleted: 0, held: false, started: now, uninterrupted: working }); clock.walk = u64::MAX; }
            if let Some(run) = walk.as_mut() {
                if !run.scanned {
                    if let Some(paths) = replica.walk_step(&mut run.walker, cancelled, Duration::from_millis(pace("walkSliceMilliseconds"))) { run.paths = paths; run.scanned = true; }
                } else if run.cursor < run.paths.len() {
                    replica.sampling = false;
                    let (end, published, failed) = walk_turn(replica, &run.paths, run.cursor, &mut || slice.elapsed() < Duration::from_millis(pace("walkTurnMilliseconds")), pace("walkStepChunk") as usize);
                    replica.sampling = true;
                    run.published += published;
                    run.cursor = end;
                    if let Some(error) = failed { failures.note(kind_of(&error), now); emit(notice("error", "daemon.error", &[("reason", text_of(&error))])); }
                }
                run.spent += slice.elapsed().as_millis() as u64;
                if run.scanned && run.cursor >= run.paths.len() {
                    let run = walk.take().unwrap();
                    clock.walk = wall_ms() + walk_every.max(run.spent * (100 / pace("walkDutyPercent") - 1));
                    let held = std::mem::take(&mut replica.held_edits);
                    if let Some(first) = held.iter().next() { emit(notice("blocked", "daemon.retired-unpublished", &[("count", held.len().to_string()), ("path", first.clone())])); }
                    if run.published > 0 { dirty = true; tree.bump(); emit(notice("published", "daemon.published", &[("published", run.published.to_string()), ("deleted", "0".to_owned()), ("waited", "0".to_owned())])); }
                }
                busy = true;
            }
        }
        if working {
            let step = (|| -> Result<(), EngineError> {
                let queued = touched.len();
                let watching = duty_due(draining, now, clock.duties);
                let holding = replica.receive_only && publish_skipped(true, replica.open_queue(), rebasing && !replica.compare_done());
                if holding { if let Some(run) = walk.as_mut() { run.uninterrupted = false; } }
                if watching {
                    clock.duties = now;
                    let hints = hints::take(&worktree, now);
                    let seen = watched.watch(replica);
                    laps.mark("watch");
                    for line in watched.probe() { emit(line); }
                    let resubscribed = watched.take_resubscribed();
                    if let Some(run) = walk.as_mut() { run.uninterrupted = walk_observation_continues(run.uninterrupted, seen.full, resubscribed, watched.observing()); }
                    if resubscribed { replica.mark_resumed(); emit(notice("resumed", "daemon.replica-resumed", &[("cause", "watcher".to_owned())])); }
                    fleet.event_source(watched.event_source());
                    dirty |= watched.take_changed();
                    for line in seen.notices { emit(line); }
                    if seen.full { clock.walk = 0; }
                    let paths = hints.into_iter().chain(seen.paths).chain(watched.sweep(replica, now)).chain(watched.files(replica, now)).chain(watched.recent(replica, now));
                    let events = record_pending_paths(paths, &mut touched, &mut hot, now);
                    if queued == 0 && !touched.is_empty() { noted = now; }
                    if events > 0 { clock.flush = flush_deadline(queued, events, now, clock.flush, pace("debounceMilliseconds")); tree.bump(); }
                } else { laps.mark("watch"); }
                replica.stop_checks = cancelled();
                if !holding && !touched.is_empty() && now >= clock.flush {
                    let list = publish_window(&touched, &mut published_to, pace("publishTurnPaths") as usize, &|path| vanished(&worktree, path));
                    for path in &list { touched.remove(path); }
                    let waiting = !touched.is_empty();
                    let spent = Instant::now();
                    let done = replica.publish_paths(&list)?;
                    published_for = spent.elapsed().as_millis() as u64;
                    touched.extend(done.retry);
                    if done.published + done.deleted > 0 || touched.is_empty() { last_published = wall_ms(); }
                    clock.flush = if waiting { now } else { now + pace("debounceMilliseconds") };
                    if done.published + done.deleted > 0 { dirty = true; busy = true; emit(notice("published", "daemon.published", &[("published", done.published.to_string()), ("deleted", done.deleted.to_string()), ("waited", wall_ms().saturating_sub(noted).to_string())])); }
                    if replica.paused { emit(notice("blocked", "daemon.delete-breaker", &[])); }
                }
                if !holding {
                    let asked = authority::take(&worktree, now, authority::per_turn());
                    if !asked.is_empty() {
                        let done = replica.reassert_authority(&asked)?;
                        let waiting = authority::pending(&worktree) + done.retry.len();
                        authority::write_batch(&worktree, &done.retry);
                        emit(notice("progress", "daemon.authority.progress", &[("done", done.republished.to_string()), ("waiting", waiting.to_string())]));
                        if done.republished > 0 { dirty = true; busy = true; emit(notice("published", "daemon.authority.published", &[("published", done.republished.to_string())])); }
                    }
                }
                laps.mark("publish");
                if !holding && now >= clock.hot && !hot.is_empty() {
                    clock.hot = now + pace("hotMilliseconds");
                    hot.retain(|_, noted| now.saturating_sub(*noted) < pace("hotSeconds") * 1000);
                    if hot_cursor >= hot.len() { hot_cursor = 0; }
                    let mut list: Vec<String> = hot.keys().skip(hot_cursor).take(pace("hotChunk") as usize).cloned().collect();
                    hot_cursor += list.len();
                    list.retain(|path| !vanished(&worktree, path));
                    let spent = Instant::now();
                    let done = replica.publish_paths(&list)?;
                    let cost = spent.elapsed().as_secs_f64() * 1000.0;
                    published_for = published_for.saturating_add(cost as u64);
                    tiers::record(replica, Tier::Hot, cost, pace("hotMilliseconds"), pace("hotDutyPercent"));
                    clock.hot = wall_ms() + pace("hotMilliseconds").max((cost * (100.0 / pace("hotDutyPercent") as f64 - 1.0)) as u64);
                    if done.published + done.deleted > 0 { dirty = true; busy = true; }
                }
                laps.mark("hot");
                if rebasing && walk.is_none() { clock.walk = clock.walk.min(now + walk_every); }
                let (walk_now, deferred) = walk_yield(now >= clock.walk, touched.len(), walk_deferrals);
                walk_deferrals = deferred;
                if walk_now && !holding && walk.is_none() { walk = Some(WalkRun { walker: Walker::new(), paths: Vec::new(), gone: 0, scanned: false, cursor: 0, spent: 0, published: 0, deleted: 0, held: false, started: now, uninterrupted: working }); clock.walk = u64::MAX; }
                if let Some(run) = walk.as_mut().filter(|_| !holding) {
                    let slice = Instant::now();
                    let pulse_check = || { if let Some(pulse) = pulse { pulse.turn(wall_ms()); } cancelled() };
                    if !run.scanned {
                        if let Some(paths) = replica.walk_step(&mut run.walker, &pulse_check, Duration::from_millis(pace("walkSliceMilliseconds"))) {
                            let (gone, present): (Vec<String>, Vec<String>) = paths.into_iter().partition(|path| vanished(&worktree, path));
                            run.gone = gone.len();
                            run.paths = gone.into_iter().chain(present).collect();
                            run.scanned = true;
                        }
                    } else if run.cursor < run.paths.len() {
                        let end = (run.cursor + pace("walkChunk") as usize).max(run.gone).min(run.paths.len());
                        replica.sampling = false;
                        let spent = Instant::now();
                        let done = replica.publish_paths(&run.paths[run.cursor..end]);
                        published_for = published_for.saturating_add(spent.elapsed().as_millis() as u64);
                        replica.sampling = true;
                        let done = done?;
                        touched.extend(done.retry.iter().cloned());
                        run.held |= replica.paused;
                        (run.published, run.deleted) = (run.published + done.published, run.deleted + done.deleted);
                        run.cursor = end;
                        if run.paths.len() > pace("walkChunk") as usize { emit(notice("progress", "daemon.walk.progress", &[("done", run.cursor.to_string()), ("total", run.paths.len().to_string())])); }
                    }
                    run.spent += slice.elapsed().as_millis() as u64;
                    if run.scanned && run.cursor >= run.paths.len() {
                        let run = walk.take().unwrap();
                        let cost = run.spent;
                        tiers::record(replica, Tier::Walk, cost as f64, walk_every, pace("walkDutyPercent"));
                        if let Some(started) = walk_trust_start(run.started, run.uninterrupted, run.held, run.published, run.deleted, watched.observing() && touched.is_empty() && replica.open_queue() == 0 && replica.capped.is_empty() && replica.pending_is_empty() && replica.read_faults_empty() && replica.sync_complete()) { fleet.walked(started); }
                        clock.walk = wall_ms() + walk_every.max(cost * (100 / pace("walkDutyPercent") - 1));
                        dirty |= run.published + run.deleted > 0;
                        if run.published + run.deleted > 0 { tree.bump(); }
                        if run.held { emit(notice("blocked", "daemon.delete-breaker", &[])); }
                        emit(notice("scan", "daemon.walk", &[("files", run.paths.len().to_string()), ("milliseconds", cost.to_string()), ("published", run.published.to_string()), ("deleted", run.deleted.to_string())]));
                        if options.exit_after_walk { return Err(EngineError::Killed); }
                    }
                    busy = true;
                }
                if let Some((path, done, total)) = replica.check_progress.clone() { phase.mark("pack-check"); phase.progress(done, total); emit(notice("progress", "daemon.pack-check.progress", &[("path", path), ("done", done.to_string()), ("total", total.to_string())])); }
                laps.mark("walk");
                if follow_slice(replica, &disk, &mut failures, tree, &mut clock.follow, now, draining, published_for, walk.as_ref().is_some_and(|run| run.uninterrupted), cancelled, &mut *emit)? { dirty = true; busy = true; }
                laps.mark("follow");
                if watching && now >= clock.git {
                    let spent = Instant::now();
                    git.publish(replica, now, &mut *emit, cancelled);
                    git.apply(replica, &mut *emit, cancelled);
                    git.watch(replica, now, &mut *emit, cancelled);
                    clock.git = wall_ms() + git_gap(spent.elapsed().as_millis() as u64, pace("gitDutyPercent"), pace("gitMaximumGapMilliseconds"));
                }
                if git.take_full() { clock.walk = 0; }
                laps.mark("git");
                if !draining && !holding && ((!busy && walk.is_none() && touched.is_empty()) || semio_framework_replica_tiers::drift_audit_starved((clock.drift > 0).then_some(clock.drift), wall_ms(), semio_framework_replica_tiers::drift_audit_bound("starveSeconds"))) {
                    clock.drift = wall_ms();
                    let audited = replica.drift_step(&|path| touched.contains(path) || hot.contains_key(path), cancelled);
                    if audited.released > 0 { dirty = true; busy = true; tree.bump(); emit(notice("drift", "daemon.drift.released", &[("released", audited.released.to_string())])); }
                    if audited.restored > 0 { dirty = true; busy = true; tree.bump(); emit(notice("drift", "daemon.drift.restored", &[("restored", audited.restored.to_string()), ("looked", audited.looked.to_string())])); }
                }
                Ok(())
            })();
            match step {
                Ok(()) => failures.streak = 0,
                Err(EngineError::Killed) if options.exit_after_walk => return Ok(()),
                Err(error) => { failures.note(kind_of(&error), now); emit(notice("error", "daemon.error", &[("reason", text_of(&error))])); }
            }
        }
                let now = wall_ms();
        laps.mark("step");
        if fleet.booted() { supervision.attester_ready(); }
        supervision.tick(now, store_ok, { use semio_framework_replica_sidecars::Retirement::{Held, None as Free, Record}; if !synced { Held } else { match retired { Some(false) => Free, Some(true) => Record, Option::None => Held } } }, busy, &mut *emit);
        laps.mark("supervise");
        tree.flush(now);
        laps.mark("epoch");
        if let Some(ended) = saving.take_if(|running| running.done()) { if ended.finish().is_err() { dirty = true; } }
        dirty |= replica.take_unsaved();
        if dirty && saving.is_none() && now >= clock.persist + persist_gap { phase.mark("snapshot-copy"); let spent = Instant::now(); let started = replica.save_state_in_background(); let cost = spent.elapsed().as_millis() as u64; if let Ok(running) = started { saving = Some(running); dirty = false; clock.persist = now; persist_gap = pace("persistMilliseconds").max(cost.saturating_mul(100 / pace("persistDutyPercent") - 1)); } }
        laps.mark("persist");
        if now >= clock.health + pace("healthMilliseconds") {
            clock.health = now;
            over = replica.capped.iter().map(|name| (name.clone(), semio_framework_replica_engine_base::policy("readEvents"))).collect();
            match publish_blocked_reason(replica.publish_ground(), touched.len(), now.saturating_sub(last_published), pace("publishQuietMilliseconds")) {
                Some(reason) => { let reason = reason.to_owned(); replica.faults.note(semio_framework_replica_journal::faults::Fault { kind: "publish-blocked", origin: origin.clone(), path: None, segment: None, byte: None, event: None, reason, since_ms: now, last_ms: now, count: 0 }, now); }
                None => replica.faults.resolve_kind("publish-blocked"),
            }
            let vitals = report::Vitals { wall: now, code: code.to_owned(), store_ok, store_since, failures: failures.list(), findings: replica.gate.findings(&origin).into_iter().chain(replica.faults.findings(4)).chain(replica.torn.findings(&origin, now)).take(8).collect(), trust: fleet.trust().to_value(), sidecars: supervision.sidecar_rows() };
            match report::write_health(local, &vitals) {
                Ok(dropped) => {
                    for finding in dropped.iter().filter(|finding| !health_dropped.contains(finding)) { emit(notice("error", "daemon.health.finding-dropped", &[("finding", finding.clone())])); }
                    (health_dropped, health_attempts) = (dropped, 0);
                }
                Err(error) => {
                    if error.kind() == std::io::ErrorKind::InvalidData {
                        clock.health = now + retry_gap(pace("healthMilliseconds"), health_attempts, pace("failureBackoffMaximumMilliseconds")) - pace("healthMilliseconds");
                        health_attempts = health_attempts.saturating_add(1);
                    }
                    failures.note("health", now);
                    emit(notice("error", "daemon.error", &[("reason", error.to_string())]));
                }
            }
        }
        laps.mark("health");
        if now >= clock.modes + report::dir_modes_refresh() { clock.modes = now; modes = report::dir_modes(&worktree); }
        if now >= clock.status + pace("statusMilliseconds") { clock.status = now; let sample = changes.sample(now, replica.stats.folded_events); let _ = report::write_status(&worktree, &origin, now, &over, &modes, &sample); }
        { let cut: std::collections::BTreeMap<String, (u64, u64)> = replica.cursors.iter().map(|(name, cursor)| (name.clone(), (cursor.segment, cursor.bytes))).collect(); live_cut.borrow_mut().tick(&worktree, &origin, now, &cut); }
        laps.mark("status");
        if store_ok && now >= clock.attest + attest_gap { clock.attest = now; let spent = Instant::now(); fleet.conditions(store_ok, busy || !touched.is_empty()); fleet.failures(&failures.list(), now); let complete = replica.sync_complete(); for line in fleet.tick(replica, now, synced && complete, tree.epoch()) { emit(line); } attest_gap = attest_gap_of(spent.elapsed().as_millis() as u64); if fleet.restarting() { break; } }
        laps.mark("fleet");
        { let left = replica.queue.len() as u64; peak = peak.max(left); phase.absorbed(replica.absorb_counters()); let (checked, total) = if replica.refold_active() || replica.proof_active() || replica.seed_active() { replica.refold_progress() } else if replica.rebaseline_active() && !replica.compare_rows_done() { replica.compare_progress() } else { (0, 0) }; if total > 0 { phase.progress(checked, total); } else { phase.progress(peak - left, peak); } }
        phase.finish(&laps.rows);
        if let Some(line) = laps.slow() { emit(line); }
        let wait = if busy { 1 } else if !touched.is_empty() { pace("debounceMilliseconds") } else { pace("hintMilliseconds") };
        phase.enter(LAPS.len() - 1);
        if !store_ok { phase.mark("store-down"); } else if !synced { phase.mark("sync-paused"); }
        worked_ms = turn_started.elapsed().as_millis() as u64;
        sleep_until(wait.max(failures.backoff()), cancelled);
    }
    if let Some(running) = saving.take() { let _ = running.finish(); }
    if supervision.restarting() && flushes_on_restart(store_ok, synced, retired) {
        touched.extend(watched.recent(replica, u64::MAX));
        let list: Vec<_> = touched.into_iter().collect();
        let _ = replica.publish_paths(&list);
        let _ = replica.save_state(&|| false);
    }
    Ok(())
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
#[cfg(test)]
#[path = "🧪️tests/📡️.rs"]
mod tier_tests;

#[cfg(test)]
#[path = "🧪️tests/📮️.rs"]
mod stage_tests;
