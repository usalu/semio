//! 🚀️ The supervisor of the sidecar processes: children are crash-isolated from the daemon (their failures only schedule a restart with back-off), start once the daemon is healthy and the delay has passed, follow the wanted set as the platform peers change, write to `.cache/f/sidecars/<name>.log` and run detached under a lease the daemon renews, so a daemon that restarts adopts them.
//! @see ../🧬️schema/🔣️.json

use super::{backoff, claim_verdict, count_peers_bounded, entry_hash, files, heartbeat_age, lease_of, protocol, read_beat, read_record, read_tail, record_lives, rotate_log, stale_note, stalled_note, wanted, write_lease, Child, Record, Settings, StaleInput};
use std::{
    collections::HashMap,
    fs, io,
    path::{Path, PathBuf},
    process::{Child as Process, Command, Stdio},
    sync::{atomic::{AtomicBool, Ordering}, Arc, Mutex},
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

/// 🛰️ The facts the daemon knows about its machine (`platform` is `linux`, `macos` or `windows`).
#[derive(Clone, Debug)]
pub struct Facts { pub worktree: PathBuf, pub store: PathBuf, pub origin: String, pub group: String, pub platform: String }

/// 🚪️ The gate of the daemon the health record states.
#[derive(Clone, Debug)]
pub struct Gate { pub attester_ready: bool, pub admitted: bool, pub parked: bool, pub store: String }

/// 🩺️ The state of one child as `health.json` reports it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State { Off, Waiting, Running, Backoff, Stopped }

impl State {
    /// 🔤️ The word of the health record.
    pub fn word(self) -> &'static str { match self { Self::Off => "off", Self::Waiting => "waiting", Self::Running => "running", Self::Backoff => "backoff", Self::Stopped => "stopped" } }
}

/// 🩺️ One row of the report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row { pub name: String, pub state: State, pub pid: Option<u64>, pub restarts: u64, pub since_ms: u64, pub last_exit: Option<String>, pub next_start_ms: Option<u64> }

/// 🚀️ Everything a launcher needs to start one child.
pub struct Launch { pub command: PathBuf, pub arguments: Vec<String>, pub environment: Vec<(String, String)>, pub log: fs::File }

/// 🚀️ Starts one child; the default launcher runs it detached with its output in the log.
pub type Launcher = Box<dyn FnMut(&Launch) -> io::Result<Process> + Send>;

/// ⏳️ The times of the supervisor in milliseconds, by default those of the protocol.
#[derive(Clone, Copy, Debug)]
pub struct Timing { pub renew: u64, pub alive: u64, pub lease: u64, pub log_maximum: u64, pub log_keep: u64, pub log_check: u64, pub peers: u64, pub stale: u64, pub heartbeat_check: u64, pub start_deadline: u64 }

impl Timing {
    /// ⏳️ The times of the protocol.
    pub fn standard() -> Self { Self { renew: protocol("renewMilliseconds"), alive: protocol("aliveMilliseconds"), lease: protocol("leaseMilliseconds"), log_maximum: protocol("logMaximumBytes"), log_keep: protocol("logKeepBytes"), log_check: protocol("logCheckMilliseconds"), peers: 60_000, stale: protocol("staleMilliseconds"), heartbeat_check: protocol("heartbeatCheckMilliseconds"), start_deadline: protocol("startDeadlineMilliseconds") } }
}

#[cfg(unix)]
mod send {
    unsafe extern "C" { fn kill(pid: i32, signal: i32) -> i32; }
    /// 🪓️ Signals the whole process group of the child (it was launched as its own group leader), so an install or compiler it started dies with it; falls back to the single process.
    pub fn signal(pid: u64, hard: bool) {
        let number = if hard { 9 } else { 15 };
        unsafe { if kill(-(pid as i32), number) != 0 { kill(pid as i32, number); } }
    }
}

#[cfg(windows)]
mod send {
    pub fn signal(pid: u64, hard: bool) {
        let mut command = std::process::Command::new("taskkill");
        command.args(["/PID", &pid.to_string(), "/T"]);
        if hard { command.arg("/F"); }
        let _ = command.stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status();
    }
}

fn now_ms() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as u64) }

/// 🛠️ The default launcher: the child is detached (own process group on POSIX, no console on Windows) so it outlives the daemon.
pub fn detached(launch: &Launch) -> io::Result<Process> {
    let mut command = Command::new(&launch.command);
    command.args(&launch.arguments).envs(launch.environment.iter().map(|(key, value)| (key, value))).stdin(Stdio::null()).stdout(launch.log.try_clone()?).stderr(launch.log.try_clone()?);
    #[cfg(unix)]
    { use std::os::unix::process::CommandExt; command.process_group(0); }
    #[cfg(windows)]
    { use std::os::windows::process::CommandExt; command.creation_flags(0x0000_0008 | 0x0000_0200 | 0x0800_0000); }
    command.spawn()
}

/// 🔎️ The JavaScript runtime that runs the TypeScript sidecar scripts: the cached bun of the machine, newest first (`SEMIO_FLEET_SIDECAR_RUNTIME` overrides it).
pub fn runtime(environment: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    if let Some(given) = environment("SEMIO_FLEET_SIDECAR_RUNTIME") { return Some(PathBuf::from(given)); }
    let home = environment("HOME").or_else(|| environment("USERPROFILE")).map(PathBuf::from)?;
    let cache = [home.join("Library/Caches/semio/runtimes/bun"), PathBuf::from(environment("XDG_CACHE_HOME").unwrap_or_else(|| home.join(".cache").to_string_lossy().into_owned())).join("semio/runtimes/bun"), PathBuf::from(environment("LOCALAPPDATA").unwrap_or_default()).join("semio/runtimes/bun")];
    let name = if cfg!(windows) { "bun.exe" } else { "bun" };
    cache.iter().flat_map(|root| fs::read_dir(root).into_iter().flatten().flatten()).map(|entry| entry.path().join(name)).filter_map(|path| Some((fs::metadata(&path).ok()?.modified().ok()?, path))).max().map(|(_, path)| path)
}

struct Slot { spec: Child, state: State, process: Option<Process>, adopted: Option<Record>, pid: Option<u64>, started_ms: u64, since_ms: u64, failures: u32, restarts: u64, last_exit: Option<String>, next_start_ms: Option<u64>, halt: Option<State>, note: Option<String>, checked_ms: Option<u64>, ended_ms: Option<u64>, stalled: bool }

/// 🔌️ The running supervisor: `tick` is called by the daemon on every round and never blocks, `report` is what `health.json` carries, `stop` ends every child (SIGTERM, kill after the grace), `release` lets go of them so that the next daemon adopts them.
pub struct Sidecars {
    settings: Settings,
    facts: Facts,
    environment: Vec<(String, String)>,
    override_: Option<String>,
    timing: Timing,
    server: bool,
    runtime: PathBuf,
    launcher: Launcher,
    peers_source: Arc<dyn Fn() -> Option<usize> + Send + Sync>,
    peers: Arc<Mutex<Option<usize>>>,
    reading: Arc<AtomicBool>,
    peers_at: Option<u64>,
    zero_reads: Arc<Mutex<u32>>,
    slots: Vec<Slot>,
    booted_ms: u64,
    last_tick: Option<u64>,
    ticked_ms: Option<u64>,
    ticks: u64,
    last_healthy: bool,
    leased_at: Option<u64>,
    logged_at: Option<u64>,
    retiring: HashMap<u64, u64>,
    stopping: bool,
}

impl Sidecars {
    /// 🏭️ Creates the supervisor; `runtime` runs the entry scripts, `override_` is `SEMIO_FLEET_SIDECARS`.
    pub fn new(settings: Settings, facts: Facts, runtime: PathBuf, override_: Option<String>, environment: Vec<(String, String)>) -> Self {
        let source = { let (store, origin, platform) = (facts.store.clone(), facts.origin.clone(), facts.platform.clone()); Arc::new(move || count_peers_bounded(&store, &origin, &platform, now_ms(), Duration::from_secs(5))) as Arc<dyn Fn() -> Option<usize> + Send + Sync> };
        let server = facts.origin == format!("{}-server", facts.group);
        let booted_ms = now_ms();
        let slots = settings.children.iter().map(|spec| Slot { spec: spec.clone(), state: State::Off, process: None, adopted: None, pid: None, started_ms: 0, since_ms: booted_ms, failures: 0, restarts: 0, last_exit: None, next_start_ms: None, halt: None, note: None, checked_ms: None, ended_ms: None, stalled: false }).collect();
        Self { settings, facts, environment, override_, timing: Timing::standard(), server, runtime, launcher: Box::new(detached), peers_source: source, peers: Arc::new(Mutex::new(None)), reading: Arc::new(AtomicBool::new(false)), peers_at: None, zero_reads: Arc::new(Mutex::new(0)), slots, booted_ms, last_tick: None, ticked_ms: None, ticks: 0, last_healthy: false, leased_at: None, logged_at: None, retiring: HashMap::new(), stopping: false }
    }

    /// 🧪️ Replaces the launcher, the peer source and the times (tests).
    pub fn with(mut self, launcher: Option<Launcher>, peers: Option<Arc<dyn Fn() -> Option<usize> + Send + Sync>>, timing: Option<Timing>) -> Self {
        if let Some(launcher) = launcher { self.launcher = launcher; }
        if let Some(peers) = peers { self.peers_source = peers; }
        if let Some(timing) = timing { self.timing = timing; }
        self
    }

    fn entry_of(&self, slot: &Slot) -> PathBuf { slot.spec.script.split('/').fold(self.facts.worktree.clone(), |base, part| base.join(part)) }

    fn set(slot: &mut Slot, state: State, now: u64) { if slot.state != state { slot.state = state; slot.since_ms = now; } }

    fn revoke(&self, slot: &Slot, pid: Option<u64>) {
        let base = files(&self.facts.worktree, &slot.spec.name).lease;
        let _ = fs::remove_file(&base);
        if let Some(pid) = pid { let _ = fs::remove_file(lease_of(&base, pid)); }
    }

    fn renew(&self, slot: &Slot) {
        if let Some(pid) = slot.pid { let _ = write_lease(&lease_of(&files(&self.facts.worktree, &slot.spec.name).lease, pid), u64::from(std::process::id()), now_ms()); }
    }

    fn refresh_peers(&mut self, now: u64) {
        if self.reading.load(Ordering::Relaxed) || self.peers_at.is_some_and(|at| now.saturating_sub(at) < self.timing.peers) { return; }
        self.peers_at = Some(now);
        self.reading.store(true, Ordering::Relaxed);
        let (source, peers, reading, zeros) = (self.peers_source.clone(), self.peers.clone(), self.reading.clone(), self.zero_reads.clone());
        thread::spawn(move || {
            if let Some(count) = source() { let mut zero = zeros.lock().unwrap(); *zero = if count == 0 { *zero + 1 } else { 0 }; *peers.lock().unwrap() = Some(count); }
            reading.store(false, Ordering::Relaxed);
        });
    }

    fn settle(&mut self, index: usize, why: String, now: u64) {
        let (restart, stopping) = (self.settings.restart, self.stopping);
        let ended = self.slots[index].pid;
        self.revoke(&self.slots[index], ended);
        let slot = &mut self.slots[index];
        let ran = now.saturating_sub(slot.started_ms);
        slot.process = None;
        slot.adopted = None;
        slot.pid = None;
        slot.last_exit = Some(slot.note.take().map_or(why.clone(), |note| format!("{note} ({why})")));
        slot.ended_ms = None;
        if stopping || slot.halt.is_some() {
            let state = slot.halt.take().unwrap_or(State::Stopped);
            Self::set(slot, state, now);
            slot.next_start_ms = None;
        } else {
            slot.failures = if !slot.stalled && ran >= restart.stable { 1 } else { slot.failures + 1 };
            slot.stalled = false;
            slot.restarts += 1;
            slot.next_start_ms = Some(now + backoff(&restart, slot.failures));
            Self::set(slot, State::Backoff, now);
        }
    }

    fn begin(&mut self, index: usize, now: u64) {
        let (entry, name) = (self.entry_of(&self.slots[index]), self.slots[index].spec.name.clone());
        let local = files(&self.facts.worktree, &name);
        let started = (|| -> io::Result<Process> {
            fs::create_dir_all(local.record.parent().expect("sidecar directory"))?;
            let log = fs::OpenOptions::new().create(true).append(true).open(local.record.with_extension("log"))?;
            let _ = fs::remove_file(&local.record);
            let _ = fs::remove_file(&local.lease);
            let mut environment = self.environment.clone();
            let facts = &self.facts;
            let root = facts.worktree.to_string_lossy().into_owned();
            environment.extend([("SEMIO_FLEET_ROOT", root.clone()), ("SEMIO_WORKSPACE_ROOT", root), ("SEMIO_FLEET_ORIGIN", facts.origin.clone()), ("SEMIO_FLEET_GROUP", facts.group.clone()), ("SEMIO_FLEET_STORE_ROOT", facts.store.to_string_lossy().into_owned()), ("SEMIO_FLEET_SIDECAR", name.clone()), ("SEMIO_FLEET_SIDECAR_RECORD", local.record.to_string_lossy().into_owned()), ("SEMIO_FLEET_SIDECAR_LEASE", local.lease.to_string_lossy().into_owned()), ("SEMIO_FLEET_SIDECAR_LEASE_MS", self.timing.lease.to_string())].map(|(key, value)| (key.to_owned(), value)));
            let mut arguments = vec![entry.to_string_lossy().into_owned()];
            arguments.extend(self.slots[index].spec.arguments.clone());
            (self.launcher)(&Launch { command: self.runtime.clone(), arguments, environment, log })
        })();
        let restart = self.settings.restart;
        let slot = &mut self.slots[index];
        match started {
            Ok(process) => { slot.pid = Some(u64::from(process.id())); slot.process = Some(process); slot.started_ms = now; slot.next_start_ms = None; Self::set(slot, State::Running, now); let renewed = &self.slots[index]; self.renew(renewed); }
            Err(error) => { slot.failures += 1; slot.restarts += 1; slot.last_exit = Some(format!("could not start: {error}")); slot.next_start_ms = Some(now + backoff(&restart, slot.failures)); Self::set(slot, State::Backoff, now); }
        }
    }

    fn claim(&mut self, index: usize, now: u64) -> &'static str {
        let local = files(&self.facts.worktree, &self.slots[index].spec.name);
        let Some(record) = read_record(&local.record).filter(|record| record.name == self.slots[index].spec.name && record_lives(record)) else { return "free" };
        let silent = now_ms().saturating_sub(record.wall_ms);
        let matches = entry_hash(&self.entry_of(&self.slots[index])).as_deref() == Some(record.entry_sha256.as_str());
        match claim_verdict(silent, matches, self.timing.alive, self.timing.stale) {
            "free" => return "free",
            "adopted" => {
                let slot = &mut self.slots[index];
                slot.pid = Some(record.pid); slot.started_ms = record.started_ms; slot.next_start_ms = None; slot.last_exit = None; slot.adopted = Some(record);
                Self::set(slot, State::Running, now);
                self.revoke(&self.slots[index], None);
                self.renew(&self.slots[index]);
                return "adopted";
            }
            "retire-stale" => self.slots[index].last_exit = Some(format!("heartbeat-stale record {} s old, bound {} s (process {} alive, ended before the restart)", (silent + 500) / 1000, (self.timing.stale + 500) / 1000, record.pid)),
            _ => {}
        }
        match self.retiring.get(&record.pid) {
            None => { self.retiring.insert(record.pid, now); send::signal(record.pid, false); }
            Some(first) if now.saturating_sub(*first) >= self.settings.grace_seconds * 1000 => send::signal(record.pid, true),
            Some(_) => {}
        }
        self.slots[index].next_start_ms = Some(now + 250);
        "waiting"
    }

    fn reap(&mut self, now: u64) {
        for index in 0..self.slots.len() {
            let slot = &mut self.slots[index];
            let ended = match (&mut slot.process, &slot.adopted) {
                (Some(process), _) => process.try_wait().ok().flatten().map(|status| status.code().map_or_else(|| "signal".to_owned(), |code| format!("exit {code}"))),
                (None, Some(record)) => (!record_lives(record)).then(|| "adopted process ended".to_owned()),
                (None, None) => None,
            };
            if let Some(why) = ended { self.settle(index, why, now); }
        }
    }

    /// ⏱️ One round of the daemon: reap ended children, follow the wanted set, claim or start what is due. Never blocks, never panics.
    pub fn tick(&mut self, healthy: bool, retired: bool) { self.tick_at(healthy, retired, now_ms()); }

    /// ⏱️ One round at an explicit time.
    pub fn tick_at(&mut self, healthy: bool, retired: bool, now: u64) {
        if self.stopping || self.last_tick.is_some_and(|at| now.saturating_sub(at) < 200) { return; }
        self.last_tick = Some(now);
        self.ticked_ms = Some(now);
        self.ticks += 1;
        self.last_healthy = healthy;
        self.refresh_peers(now);
        self.reap(now);
        let peers = (*self.peers.lock().unwrap()).unwrap_or(0);
        let zeros = *self.zero_reads.lock().unwrap();
        let ready = healthy && now.saturating_sub(self.booted_ms) >= self.settings.start_after_seconds * 1000;
        let wanted_names: Vec<String> = wanted(&self.settings, self.server, peers, self.override_.as_deref()).iter().map(|child| child.name.clone()).collect();
        let kept_by_one: Vec<String> = wanted(&self.settings, self.server, 1, self.override_.as_deref()).iter().map(|child| child.name.clone()).collect();
        let renewing = self.leased_at.is_none_or(|at| now.saturating_sub(at) >= self.timing.renew);
        if renewing { self.leased_at = Some(now); }
        if self.logged_at.is_none_or(|at| now.saturating_sub(at) >= self.timing.log_check) {
            self.logged_at = Some(now);
            let directory = self.facts.worktree.join(".cache").join("f").join("sidecars");
            for slot in &self.slots { rotate_log(&directory.join(format!("{}.log", slot.spec.name)), self.timing.log_maximum, self.timing.log_keep); }
        }
        for index in 0..self.slots.len() {
            let name = self.slots[index].spec.name.clone();
            let keep = wanted_names.contains(&name) || self.slots[index].spec.requires == "platform-peer" && self.slots[index].state == State::Running && zeros < 3 && kept_by_one.contains(&name);
            match self.slots[index].state {
                State::Running => {
                    if !keep { self.slots[index].halt = Some(State::Off); self.signal_slot(index, false); }
                    else {
                        if renewing { self.renew(&self.slots[index]); }
                        self.check_heartbeat(index, now);
                    }
                    continue;
                }
                State::Stopped => continue,
                _ => {}
            }
            if !wanted_names.contains(&name) {
                if self.slots[index].state != State::Off { Self::set(&mut self.slots[index], State::Off, now); self.slots[index].next_start_ms = None; }
                continue;
            }
            if self.slots[index].next_start_ms.is_some_and(|at| now < at) { continue; }
            if self.slots[index].state == State::Off { Self::set(&mut self.slots[index], State::Waiting, now); }
            if self.claim(index, now) != "free" || !ready || retired && self.slots[index].spec.on_retired != "run" { continue; }
            self.begin(index, now);
        }
    }

    fn check_heartbeat(&mut self, index: usize, now: u64) {
        let slot = &self.slots[index];
        if let (Some(since), Some(pid)) = (slot.ended_ms, slot.pid) {
            if now.saturating_sub(since) >= self.settings.grace_seconds * 1000 { send::signal(pid, true); }
            return;
        }
        if slot.note.is_some() || slot.checked_ms.is_some_and(|at| now.saturating_sub(at) < self.timing.heartbeat_check) { return; }
        let (name, pid, started) = (slot.spec.name.clone(), slot.pid, slot.started_ms);
        self.slots[index].checked_ms = Some(now);
        let Some(pid) = pid else { return };
        let record_silent = read_record(&files(&self.facts.worktree, &name).record).map(|record| now_ms().saturating_sub(record.wall_ms));
        let beat = read_beat(&self.facts.worktree, &name);
        let heartbeat = heartbeat_age(&self.facts.store, &self.facts.origin, &name, now);
        let beat_ms = [heartbeat.as_ref().map(|(_, age)| now.saturating_sub(*age)), beat.as_ref().map(|beat| beat.at_ms)].into_iter().flatten().max();
        let never = stalled_note(started, now, self.timing.start_deadline, beat_ms);
        if never.is_some() { self.slots[index].stalled = true; }
        let note = never.or_else(|| if now.saturating_sub(started) < self.timing.stale { None } else { stale_note(&StaleInput { pid, started_ms: started, now_ms: now, stale_ms: self.timing.stale, record_silent_ms: record_silent, beat: beat.as_ref(), heartbeat: heartbeat.as_ref().map(|(file, age)| (file.as_str(), *age)) }) });
        if note.is_some() { self.slots[index].note = note; self.slots[index].ended_ms = Some(now); self.signal_slot(index, false); }
    }

    fn signal_slot(&mut self, index: usize, hard: bool) {
        let slot = &mut self.slots[index];
        match (&mut slot.process, slot.pid) {
            (Some(process), _) if hard => { let _ = process.kill(); }
            (_, Some(pid)) => send::signal(pid, hard),
            _ => {}
        }
    }

    /// 🩺️ The rows `health.json` carries.
    pub fn report(&self) -> Vec<Row> { self.slots.iter().map(|slot| Row { name: slot.spec.name.clone(), state: slot.state, pid: slot.pid, restarts: slot.restarts, since_ms: slot.since_ms, last_exit: slot.last_exit.clone(), next_start_ms: slot.next_start_ms }).collect() }

    /// 🩺️ The record the daemon publishes as `origins/<origin>/sidecars.json` (`Health` of the schema): the last tick of the supervisor loop, the gate and, per role, process, start, age of its launcher record, last exit and restarts.
    pub fn health(&self, gate: &Gate, now: u64) -> serde_json::Value {
        let roles: Vec<serde_json::Value> = self.slots.iter().map(|slot| {
            let age = read_record(&files(&self.facts.worktree, &slot.spec.name).record).map(|record| now.saturating_sub(record.wall_ms));
            serde_json::json!({"name": slot.spec.name, "state": slot.state.word(), "pid": slot.pid, "startedMs": slot.pid.map(|_| slot.started_ms), "recordAgeMs": age, "lastExit": slot.last_exit.as_ref().map(|text| text.chars().take(300).collect::<String>()), "restarts": slot.restarts, "tail": read_tail(&files(&self.facts.worktree, &slot.spec.name).record.with_extension("log"))})
        }).collect();
        serde_json::json!({"version": 1, "originId": self.facts.origin, "wallMs": now, "tickMs": self.ticked_ms, "ticks": self.ticks, "gate": {"healthy": self.last_healthy, "attesterReady": gate.attester_ready, "admitted": gate.admitted, "parked": gate.parked, "store": gate.store}, "roles": roles})
    }

    /// 🩺️ Whether a child waits or backs off (the service definition is kept while it does).
    pub fn pending(&self) -> bool { self.slots.iter().any(|slot| matches!(slot.state, State::Waiting | State::Backoff)) }

    /// 🛑️ Ends every child: SIGTERM, then a kill after the grace; returns when they are gone.
    pub fn stop(&mut self) {
        self.stopping = true;
        let started = now_ms();
        for index in 0..self.slots.len() { if self.slots[index].pid.is_some() { self.signal_slot(index, false); } }
        let grace = self.settings.grace_seconds * 1000;
        let mut killed = false;
        loop {
            let now = now_ms();
            self.reap(now);
            if self.slots.iter().all(|slot| slot.pid.is_none()) { break; }
            if !killed && now.saturating_sub(started) >= grace { killed = true; for index in 0..self.slots.len() { if self.slots[index].pid.is_some() { self.signal_slot(index, true); } } }
            if now.saturating_sub(started) >= grace + 5000 { break; }
            thread::sleep(Duration::from_millis(20));
        }
    }

    /// 🫳️ Lets go of the children without ending them, so that the next daemon adopts them.
    pub fn release(&mut self) { self.stopping = true; for slot in &mut self.slots { slot.process = None; slot.adopted = None; } }

    /// 📍️ The log of one child.
    pub fn log_of(worktree: &Path, name: &str) -> PathBuf { files(worktree, name).record.with_extension("log") }
}
