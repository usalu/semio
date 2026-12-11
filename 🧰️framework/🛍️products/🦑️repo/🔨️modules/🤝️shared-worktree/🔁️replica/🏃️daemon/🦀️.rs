//! 🏃️ The loop of the Rust replica daemon: takes the single-daemon lock (or hands it over from the daemon that holds it), loads `state.ckp`, then per turn consumes the hints, publishes the hot set and, at its pace, the whole tree, follows the other origins, persists the state and writes the health record, the status record and the attestation. Every expensive step reports progress and honours the cancellation.
//! @see ./🧬️schema/🔣️.json

use semio_framework_replica_apply::guard::Guard as DiskGuard;
use semio_framework_replica_boundary::scan::Walker;
use semio_framework_replica_engine::{rules::walk_yield, Error as EngineError, Replica, Settings};
use semio_framework_replica_journal::event::Operation;
use semio_framework_replica_tiers::Tier;
use semio_framework_replica_lock::{acquire, hand_over, paths, wall_ms, Paths, Refusal};
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs, io, path::{Path, PathBuf}, rc::Rc, sync::{atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering}, Arc, LazyLock}, time::{Duration, Instant}};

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

/// 📐️ One number of the loop pace.
pub fn pace(key: &str) -> u64 { PACE[key].as_u64().unwrap_or_else(|| panic!("daemon pace {key}")) }

/// 💬️ One notice in both languages as an NDJSON event.
pub fn notice(event: &str, key: &str, variables: &[(&str, String)]) -> Value {
    let say = |language: &str| {
        let mut text = MESSAGES[key][language].as_str().unwrap_or_else(|| panic!("daemon message {key}")).to_owned();
        for (name, value) in variables { text = text.replace(&format!("{{{name}}}"), value); }
        text
    };
    json!({"version": 1, "event": event, "en": say("en"), "de": say("de")})
}

/// 🔧️ What the daemon needs to start.
pub struct Options { pub worktree: PathBuf, pub store: Option<PathBuf>, pub handover: bool, pub walk_seconds: Option<u64>, pub exit_after_walk: bool }

/// 🪪️ The identity of a machine from `.cache/f/machine.json`.
pub struct Machine { pub origin: String, pub group: String, pub store: PathBuf, pub key: Option<String> }

/// 🪪️ Reads and validates `machine.json`; `None` when the machine has no identity yet.
pub fn read_machine(worktree: &Path) -> Result<Option<Machine>, String> {
    let text = match fs::read_to_string(worktree.join(".cache").join("f").join("machine.json")) { Ok(text) => text, Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None), Err(error) => return Err(error.to_string()) };
    let value: Value = serde_json::from_str(&text).map_err(|error| error.to_string())?;
    let field = |name: &str| value[name].as_str().filter(|text| !text.is_empty()).map(str::to_owned).ok_or_else(|| format!("Closed replica machine required: {name}"));
    Ok(Some(Machine { origin: field("originId")?, group: field("groupId")?, store: PathBuf::from(field("storeRoot")?), key: value["key"].as_str().map(str::to_owned) }))
}

fn sync_on(worktree: &Path) -> bool {
    fs::read_to_string(worktree.join(".cache").join("f").join("sync.json")).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok()).and_then(|value| value["enabled"].as_bool()).unwrap_or(true)
}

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

fn kind_of(error: &EngineError) -> &'static str { match error { EngineError::Journal(_) => "journal", EngineError::Io(_) => "io", EngineError::ClockAhead(_) => "clock-ahead", EngineError::OriginTaken(_) => "origin-taken", EngineError::Killed => "killed" } }

fn text_of(error: &EngineError) -> String { match error { EngineError::Journal(inner) => format!("{inner:?}"), EngineError::Io(inner) => inner.to_string(), EngineError::ClockAhead(seconds) => format!("clock ahead by {seconds} s"), EngineError::OriginTaken(origin) => format!("origin {origin} taken"), EngineError::Killed => "killed".to_owned() } }

/// 🚪️ How a run ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exit { Stopped, Refused, Busy, Cancelled, Restart }

/// 🏃️ Runs the daemon until `cancelled` answers true (exit 0), or until it cannot start (exit 1: no identity, busy lock, taken origin, unreadable state). `emit` receives one NDJSON notice at a time.
/// ⏱️ The time each phase of one loop turn took, reported as a `slow-turn` notice when the turn exceeded `slowTurnMilliseconds`.
struct Laps { at: Instant, rows: Vec<(&'static str, u64)>, phase: Arc<Phase> }

/// 🧭️ The laps of one loop turn in order, then the pause: every await of the loop belongs to exactly one lap, so a turn that hangs is always named.
const LAPS: [&str; 14] = ["watch", "publish", "hot", "walk", "follow", "git", "step", "supervise", "epoch", "persist", "health", "status", "fleet", "pause"];

/// 🧭️ The lap that runs now and since when: what the stall watchdog names when the loop stops moving.
struct Phase { lap: AtomicUsize, since_ms: AtomicU64 }

impl Phase {
    fn new() -> Self { Self { lap: AtomicUsize::new(0), since_ms: AtomicU64::new(wall_ms()) } }
    fn enter(&self, lap: usize) { self.lap.store(lap, Ordering::Relaxed); self.since_ms.store(wall_ms(), Ordering::Relaxed); }
    fn label(&self) -> &'static str { LAPS[self.lap.load(Ordering::Relaxed).min(LAPS.len() - 1)] }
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
struct WalkRun { walker: Walker, paths: Vec<String>, scanned: bool, cursor: usize, spent: u64, published: u64, deleted: u64, held: bool }

pub fn run(options: &Options, cancelled: &dyn Fn() -> bool, emit: &mut dyn FnMut(Value)) -> Result<Exit, String> {
    let worktree = options.worktree.clone();
    let Some(machine) = read_machine(&worktree)? else { emit(notice("error", "daemon.identity", &[])); return Ok(Exit::Refused) };
    let store = options.store.clone().unwrap_or_else(|| machine.store.clone());
    let local: Paths = paths(&worktree);
    fs::create_dir_all(&local.directory).map_err(|error| error.to_string())?;
    let guard = if options.handover { hand_over(&local, &machine.origin, pace("handoverMilliseconds"), cancelled, &mut stop_holder) } else { acquire(&local, &machine.origin, cancelled) };
    let guard = match guard { Ok(guard) => guard, Err(Refusal::Busy(pid)) => { emit(notice("blocked", "daemon.busy", &[("pid", pid.to_string())])); return Ok(Exit::Busy) } Err(Refusal::Cancelled) => return Ok(Exit::Cancelled), Err(Refusal::Io(error)) => return Err(error.to_string()) };
    let settings = Settings { worktree: worktree.clone(), store: store.clone(), origin: machine.origin.clone(), group: machine.group.clone(), key: machine.key.clone(), modeless: cfg!(windows), now: Rc::new(wall_ms), kill: None };
    let mut beat = beat::Beat::open(&|name| std::env::var(name).ok(), &worktree);
    let mut replica = match Replica::open(settings) {
        Ok(replica) => replica,
        Err(EngineError::OriginTaken(origin)) => { emit(notice("blocked", "daemon.taken", &[("origin", origin)])); guard.release(); return Ok(Exit::Refused) }
        Err(error) => { emit(notice("error", "daemon.state", &[("reason", text_of(&error))])); guard.release(); return Ok(Exit::Refused) }
    };
    if let Err(EngineError::OriginTaken(origin)) = replica.check_home() { emit(notice("blocked", "daemon.taken", &[("origin", origin)])); guard.release(); return Ok(Exit::Refused); }
    emit(notice("started", "daemon.started", &[("origin", machine.origin.clone()), ("group", machine.group.clone()), ("worktree", worktree.to_string_lossy().into_owned()), ("store", store.to_string_lossy().into_owned())]));
    if let Some(beat) = &beat { beat.ready(false); }
    let pulse = beat.as_ref().map(beat::Beat::pulse);
    let config = supervise::Config::from_environment(&|name| std::env::var(name).ok());
    let mut fleet = fleet::Fleet::open(&replica, config.entry.clone());
    let (phase, finished) = (Arc::new(Phase::new()), Arc::new(AtomicBool::new(false)));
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
        let Some(last) = semio_framework_replica_lock::health::read(&local).filter(|record| record["pid"] == std::process::id()) else { continue };
        if let Some(next) = semio_framework_replica_lock::health::pulse(&last, wall_ms(), phase.label(), minimum.max(1000)) { let _ = semio_framework_replica_lock::health::write(&local, &next); }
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

/// 🛬️ One follow turn of the daemon: applies the queue in slices of `followSliceMilliseconds` while the disk allows it; a retired origin runs only this turn, so its tree keeps up with the fleet while it publishes nothing. Returns whether the tree changed.
fn follow_slice(replica: &mut Replica, disk: &mut DiskGuard, failures: &mut Failures, tree: &mut epoch::Epoch, due: &mut u64, now: u64, cancelled: &dyn Fn() -> bool, emit: &mut dyn FnMut(Value)) -> Result<bool, EngineError> {
    let (sliced, mut changed) = (Instant::now(), false);
    while now >= *due {
        *due = now + pace("pollMilliseconds");
        let incoming: f64 = replica.queue.iter().filter_map(|path| match &replica.manifest.get(path)?.operation { Operation::Put { bytes, .. } => Some(*bytes as f64), _ => None }).sum();
        if !replica.queue.is_empty() && disk.check(incoming).short { failures.note("disk-short", now); break; }
        let queued = replica.queue.len();
        let followed = replica.follow_once()?;
        if followed.applied + followed.dropped + followed.kept > 0 { changed = true; tree.bump(); emit(notice("applied", "daemon.applied", &[("applied", followed.applied.to_string()), ("dropped", followed.dropped.to_string())])); }
        if followed.applied == 0 || queued == 0 || replica.queue.is_empty() || sliced.elapsed() >= Duration::from_millis(pace("followSliceMilliseconds")) || cancelled() { break; }
    }
    Ok(changed)
}

struct Clock { follow: u64, health: u64, status: u64, attest: u64, persist: u64, hot: u64, walk: u64, flush: u64, probe: u64, sync: u64, retired: u64 }

fn turns(options: &Options, replica: &mut Replica, local: &Paths, code: &str, supervision: &mut supervise::Supervision, fleet: &mut fleet::Fleet, pulse: Option<&beat::Pulse>, tree: &mut epoch::Epoch, phase: &Arc<Phase>, cancelled: &dyn Fn() -> bool, emit: &mut dyn FnMut(Value)) -> Result<(), String> {
    let (worktree, origin) = (replica.settings.worktree.clone(), replica.settings.origin.clone());
    let walk_every = options.walk_seconds.unwrap_or(pace("walkSeconds")) * 1000;
    let mut clock = Clock { follow: 0, health: 0, status: 0, attest: 0, persist: wall_ms(), hot: 0, walk: 0, flush: 0, probe: 0, sync: 0, retired: 0 };
    let (mut store_ok, mut store_since, mut synced, mut dirty) = (true, wall_ms(), true, false);
    let mut retired = false;
    let (mut touched, mut hot): (Vec<String>, BTreeMap<String, u64>) = (Vec::new(), BTreeMap::new());
    let mut walk_deferrals = 0u32;
    let mut noted = 0u64;
    let mut hot_cursor = 0usize;
    let mut saving: Option<semio_framework_replica_engine::persist::Saving> = None;
    let mut walk: Option<WalkRun> = None;
    let mut failures = Failures { rows: BTreeMap::new(), streak: 0 };
    let mut disk = DiskGuard::new(&worktree, || wall_ms() as f64);
    let mut over: Vec<(String, u64)> = Vec::new();
    let mut git = git_glue::Glue::new(wall_ms());
    let (mut watched, opened) = tiers::Tiers::open(replica);
    for line in opened { emit(line); }
    while !cancelled() && !supervision.restarting() {
        let now = wall_ms();
        let mut laps = Laps::new(phase);
        if let Some(pulse) = pulse { pulse.turn(now); }
        if now >= clock.probe { clock.probe = now + pace("storeProbeMilliseconds"); let up = reachable(&replica.settings.store); if up != store_ok { store_ok = up; store_since = now; let store = replica.settings.store.to_string_lossy().into_owned(); emit(if up { notice("store-reachable", "daemon.store.up", &[("store", store)]) } else { notice("store-unreachable", "daemon.store.down", &[("store", store)]) }); } }
        if now >= clock.sync { clock.sync = now + pace("pollMilliseconds"); let on = sync_on(&worktree); if on != synced { synced = on; emit(if on { notice("paused", "daemon.resumed", &[]) } else { notice("paused", "daemon.paused", &[]) }); } }
        if now >= clock.retired { clock.retired = now + pace("pollMilliseconds") * 2; retired = store_ok && retired_now(&replica.settings.store, &origin); }
        let working = store_ok && synced && !retired;
        let mut busy = false;
        if store_ok && synced && retired {
            match follow_slice(replica, &mut disk, &mut failures, tree, &mut clock.follow, now, cancelled, &mut *emit) {
                Ok(changed) => { failures.streak = 0; if changed { dirty = true; busy = true; } }
                Err(error) => { failures.note(kind_of(&error), now); emit(notice("error", "daemon.error", &[("reason", text_of(&error))])); }
            }
        }
        if working {
            let step = (|| -> Result<(), EngineError> {
                let queued = touched.len();
                for path in hints::take(&worktree, now) { hot.insert(path.clone(), now); touched.push(path); }
                let seen = watched.watch(replica);
                laps.mark("watch");
                for line in watched.probe() { emit(line); }
                fleet.event_source(watched.event_source());
                dirty |= watched.take_changed();
                for line in seen.notices { emit(line); }
                if seen.full { clock.walk = 0; }
                for path in seen.paths.into_iter().chain(watched.sweep(replica, now)).chain(watched.files(replica, now)).chain(watched.recent(replica, now)) { hot.insert(path.clone(), now); touched.push(path); }
                if queued == 0 && !touched.is_empty() { noted = now; }
                if touched.len() > queued { clock.flush = now + pace("debounceMilliseconds"); tree.bump(); }
                if !touched.is_empty() && now >= clock.flush {
                    let list = std::mem::take(&mut touched);
                    let done = replica.publish_paths(&list)?;
                    touched = done.retry.clone();
                    clock.flush = now + pace("debounceMilliseconds");
                    if done.published + done.deleted > 0 { dirty = true; busy = true; emit(notice("published", "daemon.published", &[("published", done.published.to_string()), ("deleted", done.deleted.to_string()), ("waited", wall_ms().saturating_sub(noted).to_string())])); }
                    if replica.paused { emit(notice("blocked", "daemon.delete-breaker", &[])); }
                }
                laps.mark("publish");
                if now >= clock.hot && !hot.is_empty() {
                    clock.hot = now + pace("hotMilliseconds");
                    hot.retain(|_, noted| now.saturating_sub(*noted) < pace("hotSeconds") * 1000);
                    if hot_cursor >= hot.len() { hot_cursor = 0; }
                    let list: Vec<String> = hot.keys().skip(hot_cursor).take(pace("hotChunk") as usize).cloned().collect();
                    hot_cursor += list.len();
                    let spent = Instant::now();
                    let done = replica.publish_paths(&list)?;
                    let cost = spent.elapsed().as_secs_f64() * 1000.0;
                    tiers::record(replica, Tier::Hot, cost, pace("hotMilliseconds"), pace("hotDutyPercent"));
                    clock.hot = wall_ms() + pace("hotMilliseconds").max((cost * (100.0 / pace("hotDutyPercent") as f64 - 1.0)) as u64);
                    if done.published + done.deleted > 0 { dirty = true; busy = true; }
                }
                laps.mark("hot");
                let (walk_now, deferred) = walk_yield(now >= clock.walk, touched.len(), walk_deferrals);
                walk_deferrals = deferred;
                if walk_now && walk.is_none() { walk = Some(WalkRun { walker: Walker::new(), paths: Vec::new(), scanned: false, cursor: 0, spent: 0, published: 0, deleted: 0, held: false }); clock.walk = u64::MAX; }
                if let Some(run) = walk.as_mut() {
                    let slice = Instant::now();
                    let pulse_check = || { if let Some(pulse) = pulse { pulse.turn(wall_ms()); } cancelled() };
                    if !run.scanned {
                        if let Some(paths) = replica.walk_step(&mut run.walker, &pulse_check, Duration::from_millis(pace("walkSliceMilliseconds"))) { run.paths = paths; run.scanned = true; }
                    } else if run.cursor < run.paths.len() {
                        let end = (run.cursor + pace("walkChunk") as usize).min(run.paths.len());
                        replica.sampling = false;
                        let done = replica.publish_paths(&run.paths[run.cursor..end]);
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
                        fleet.walked(wall_ms().saturating_sub(cost));
                        clock.walk = wall_ms() + walk_every.max(cost * (100 / pace("walkDutyPercent") - 1));
                        dirty |= run.published + run.deleted > 0;
                        if run.published + run.deleted > 0 { tree.bump(); }
                        if run.held { emit(notice("blocked", "daemon.delete-breaker", &[])); }
                        emit(notice("scan", "daemon.walk", &[("files", run.paths.len().to_string()), ("milliseconds", cost.to_string()), ("published", run.published.to_string()), ("deleted", run.deleted.to_string())]));
                        if options.exit_after_walk { return Err(EngineError::Killed); }
                    }
                    busy = true;
                }
                laps.mark("walk");
                if follow_slice(replica, &mut disk, &mut failures, tree, &mut clock.follow, now, cancelled, &mut *emit)? { dirty = true; busy = true; }
                laps.mark("follow");
                git.publish(replica, now, &mut *emit, cancelled);
                git.apply(replica, &mut *emit, cancelled);
                git.watch(replica, now, &mut *emit, cancelled);
                if git.take_full() { clock.walk = 0; }
                laps.mark("git");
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
        supervision.tick(now, store_ok, retired || !synced, busy, &mut *emit);
        laps.mark("supervise");
        tree.flush(now);
        laps.mark("epoch");
        if let Some(ended) = saving.take_if(|running| running.done()) { if ended.finish().is_err() { dirty = true; } }
        if dirty && saving.is_none() && now >= clock.persist + pace("persistMilliseconds") { if let Ok(running) = replica.save_state_in_background() { saving = Some(running); dirty = false; clock.persist = now; } }
        laps.mark("persist");
        if now >= clock.health + pace("healthMilliseconds") {
            clock.health = now;
            over = replica.capped.iter().map(|name| (name.clone(), semio_framework_replica_engine::policy("readEvents"))).collect();
            let vitals = report::Vitals { wall: now, code: code.to_owned(), store_ok, store_since, failures: failures.list(), findings: replica.gate.findings(&origin).into_iter().chain(replica.faults.findings(4)).chain(replica.torn.findings(&origin, now)).take(8).collect(), trust: fleet.trust().to_value(), sidecars: supervision.sidecar_rows() };
            if let Err(error) = report::write_health(local, &vitals) { failures.note("health", now); emit(notice("error", "daemon.error", &[("reason", error.to_string())])); }
        }
        laps.mark("health");
        if now >= clock.status + pace("statusMilliseconds") { clock.status = now; let _ = report::write_status(&worktree, &origin, now, &over); }
        laps.mark("status");
        if store_ok && now >= clock.attest + pace("attestMilliseconds") { clock.attest = now; fleet.conditions(store_ok, busy || !touched.is_empty()); fleet.failures(&failures.list(), now); for line in fleet.tick(replica, now, synced) { emit(line); } if fleet.restarting() { break; } }
        laps.mark("fleet");
        if let Some(line) = laps.slow() { emit(line); }
        let wait = if busy { 1 } else if !touched.is_empty() { pace("debounceMilliseconds") } else { pace("hintMilliseconds") };
        phase.enter(LAPS.len() - 1);
        sleep_until(wait.max(failures.backoff()), cancelled);
    }
    if let Some(running) = saving.take() { let _ = running.finish(); }
    if supervision.restarting() && store_ok && synced {
        let mut list = std::mem::take(&mut touched);
        list.extend(watched.recent(replica, u64::MAX));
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
