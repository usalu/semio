//! 🛟️ What lets the daemon be supervised and update itself: it watches its own executable, checks new code with a self-check and restarts for it (exit 75 of the service shim) after the stable time, its jitter, the minimum uptime and a quiet moment; it seals the running code as a fallback and publishes it to the store; it keeps the state file and the boot program of the entry directory; it runs the sidecars of the topology. Slow work runs on helper threads and is polled, so the loop never waits.
//! @see ../../🛟️supervisor/🦀️.rs
//! @see ../../🧷️sidecars/🦀️.rs
//! @see ../../🥾️entry/🦀️.rs

use semio_framework_attest::code as source;
use semio_framework_replica_entry as entry;
use semio_framework_replica_journal::store::replace_origin_file;
use semio_framework_process_js_runtime as js_runtime;
use semio_framework_replica_sidecars::{check_health, gate_open, protocol as sidecar_protocol, Retirement, slots::{Facts, Gate, Sidecars}, Settings as SidecarSettings};
use semio_framework_replica_supervisor::{code, code_snapshot_directory, code_stale_milliseconds, policy, seal_companions, seal_roles, retryable, History, Action, Rule, Watch};
use serde_json::{json, Value};
use std::{collections::{BTreeSet, HashMap}, fs, io, path::{Component, Path, PathBuf}, process::{Command, Stdio}, sync::{mpsc::{channel, Receiver}, Arc, LazyLock}, thread, time::{Duration, Instant, SystemTime}};

const TEXTS: &str = include_str!("📖️texts/🔣️.json");
static MESSAGES: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(TEXTS).expect("supervise texts")["messages"].clone());

/// 🧭️ Where the module lives below the repository root.
pub const MODULE: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree";

fn notice(event: &str, key: &str, variables: &[(&str, String)]) -> Value {
    let say = |language: &str| { let shown: Vec<(&str, &str)> = variables.iter().map(|(name, value)| (*name, value.as_str())).collect(); semio_framework_runtime_language::render(MESSAGES[key][language].as_str(), key, &shown) };
    json!({"version": 1, "event": event, "en": say("en"), "de": say("de")})
}

/// 🔬️ Runs the self-check of the binary `exe` (`replica self-check`): it must answer a `SelfCheck` record with `ok` before `timeout`; the service entry variables are removed so that the check never takes part in the service.
pub fn check_binary(exe: &Path, timeout: Duration, cancelled: &dyn Fn() -> bool) -> Result<(), String> { check_digest(exe, timeout, cancelled).map(|_| ()) }

/// 🔬️ The self-check of the binary `exe` that also resolves to the digest of the native sources the binary reports (`digest` of its `SelfCheck` record; `None` for a build that embeds none).
pub fn check_digest(exe: &Path, timeout: Duration, cancelled: &dyn Fn() -> bool) -> Result<Option<String>, String> {
    let boot = (timeout.as_secs() * 2 / 3).max(1).to_string();
    let mut command = Command::new(exe);
    command.args(["replica", "self-check", "--boot-seconds", &boot]).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    for name in ["SEMIO_FLEET_ENTRY", "SEMIO_FLEET_ENTRY_DIR", "SEMIO_FLEET_BOOT_ROOT"] { command.env_remove(name); }
    let mut child = command.spawn().map_err(|error| format!("self-check could not start: {error}"))?;
    let started = Instant::now();
    let mut reader = child.stdout.take().map(|pipe| thread::spawn(move || { let mut text = String::new(); let _ = std::io::Read::read_to_string(&mut { pipe }, &mut text); text }));
    let status = loop {
        match child.try_wait() { Ok(Some(status)) => break status, Ok(None) => {} Err(error) => return Err(format!("self-check lost: {error}")) }
        if cancelled() || started.elapsed() >= timeout { let _ = child.kill(); let _ = child.wait(); return Err(if cancelled() { "self-check cancelled".to_owned() } else { format!("self-check timed out after {} s", timeout.as_secs()) }); }
        thread::sleep(Duration::from_millis(50));
    };
    let text = reader.take().and_then(|handle| handle.join().ok()).unwrap_or_default();
    let record: Value = text.lines().rev().find_map(|line| serde_json::from_str(line).ok()).unwrap_or(Value::Null);
    if status.success() && record["ok"] == true { Ok(record["digest"].as_str().map(str::to_owned)) } else { Err(format!("self-check failed: {}", record["error"].as_str().map_or_else(|| status.to_string(), str::to_owned))) }
}

fn short(digest: &str) -> String { digest.chars().take(12).collect() }

/// 🎚️ The timing of the supervision in milliseconds.
#[derive(Clone, Copy, Debug)]
pub struct Timing { pub heartbeat: u64, pub self_check: u64, pub retry: u64, pub seal_after: u64, pub publish_after: u64, pub share_after: u64, pub share_every: u64, pub code_stale: u64, pub entry_first: u64, pub entry_every: u64, pub code_keep: usize, pub health: u64, pub native_after: u64, pub native_every: u64 }

impl Timing {
    /// 🎚️ The defaults of the TypeScript daemon.
    pub fn standard() -> Self { Self { heartbeat: 5000, self_check: 180_000, retry: 300_000, seal_after: 60_000, publish_after: 600_000, share_after: policy("shareAfterMilliseconds"), share_every: policy("shareEveryMilliseconds"), code_stale: code_stale_milliseconds(), entry_first: 30_000, entry_every: 3_600_000, code_keep: 4, health: sidecar_protocol("healthPublishMilliseconds"), native_after: semio_framework_replica_native::policy("upgradeAfterMilliseconds"), native_every: semio_framework_replica_native::policy("upgradeEveryMilliseconds") } }
}

/// 🔧️ What the supervision is switched on for: the entry directory (set when the service shim started the daemon, or by `SEMIO_FLEET_ENTRY_DIR`) and the self-restart (switched off by `SEMIO_FLEET_RESTART=off`).
#[derive(Clone, Debug)]
pub struct Config { pub entry: Option<PathBuf>, pub restart: bool, pub rule: Rule, pub timing: Timing, pub runtime: Option<PathBuf>, pub exe: Option<PathBuf> }

impl Config {
    /// 🔧️ Reads the configuration from the environment (`SEMIO_FLEET_RESTART_STABLE_MS`, `SEMIO_FLEET_RESTART_DEFER_MS` set the rule).
    pub fn from_environment(environment: &dyn Fn(&str) -> Option<String>) -> Self {
        let number = |name: &str| environment(name).and_then(|text| text.parse::<u64>().ok());
        let mut rule = Rule::standard();
        if let Some(stable) = number("SEMIO_FLEET_RESTART_STABLE_MS") { rule.stable = stable; }
        if let Some(limit) = number("SEMIO_FLEET_RESTART_DEFER_MS") { rule.defer_limit = limit; }
        let entry = environment("SEMIO_FLEET_ENTRY_DIR").map(PathBuf::from).or_else(|| (environment("SEMIO_FLEET_ENTRY").as_deref() == Some("boot")).then(entry::own_directory));
        Self { entry, restart: environment("SEMIO_FLEET_RESTART").as_deref() != Some("off"), rule, timing: Timing::standard(), runtime: js_runtime::runtime(environment), exe: None }
    }
}

type Probe = Arc<dyn Fn() -> String + Send + Sync>;

fn platform() -> &'static str { if cfg!(target_os = "macos") { "macos" } else if cfg!(windows) { "windows" } else { "linux" } }

fn normalised(path: &Path) -> PathBuf {
    let mut parts: Vec<Component> = Vec::new();
    for component in path.components() { match component { Component::CurDir => {} Component::ParentDir => { if matches!(parts.last(), Some(Component::Normal(_))) { parts.pop(); } } other => parts.push(other) } }
    parts.iter().collect()
}

/// 🚪️ The sources that start the daemon, relative to the module (twin of `sealEntriesV1`): a seal whose static imports from them have a hole is refused.
pub const SEAL_ENTRIES: [&str; 4] = ["🔁️replica/🛟️supervisor/🟦️.ts", "🔁️replica/⌨️command/🟦️.ts", "🛡️resilience/🟦️.ts", "🩺️attest/🟦️.ts"];

fn incomplete(hole: &source::Hole) -> io::Error { io::Error::other(format!("incomplete-tree:{} {} {}", if hole.path.is_empty() { "entry" } else { hole.path.as_str() }, if hole.kind == "read" { "reads" } else { "imports" }, hole.target).chars().take(256).collect::<String>()) }

fn module_directory(root: &Path) -> PathBuf { MODULE.split('/').fold(root.to_owned(), |base, part| base.join(part)) }

/// 📸️ The code snapshot of the worktree: the digest of the module sources and what they import (the digest the attestation of the TypeScript daemon names) and the files that make it, with the closure of the sidecar roles (their imports and their literal run-time reads, `SealRolesPolicy`); a tree with a hole (a static import of the entries or a file of a role that the tree lacks) is refused as `incomplete-tree:…`, as `(path relative to the worktree, file)` pairs; `None` when the worktree has no module.
pub fn code_snapshot(root: &Path) -> io::Result<Option<(String, Vec<(String, PathBuf)>)>> {
    let module = module_directory(root);
    if !module.is_dir() { return Ok(None); }
    let own = source::module_sources(&module)?;
    let (extra, digest) = (source::import_closure(&module, &own)?, source::code_digest(&module)?);
    let mut paths: BTreeSet<PathBuf> = own.iter().chain(&extra).map(|path| normalised(&path.split('/').fold(module.clone(), |base, part| base.join(part)))).collect();
    for name in seal_companions() { let file = name.split('/').fold(module.clone(), |base, part| base.join(part)); if file.is_file() { paths.insert(file); } }
    let sources: BTreeSet<&str> = own.iter().map(String::as_str).collect();
    let entries: Vec<String> = SEAL_ENTRIES.iter().filter(|path| sources.contains(**path)).map(|path| (*path).to_owned()).collect();
    if let Some(hole) = source::missing_static_imports(&module, &entries).first() { return Err(incomplete(hole)); }
    let roles = seal_roles();
    if roles.directory().split('/').fold(root.to_owned(), |base, part| base.join(part)).is_dir() {
        let (carried, holes) = source::role_closure(root, &roles.entries(), &roles.extensions);
        if let Some(hole) = holes.first() { return Err(incomplete(hole)); }
        paths.extend(carried.iter().map(|path| normalised(&path.split('/').fold(root.to_owned(), |base, part| base.join(part)))));
    }
    let base = normalised(root);
    let mut files = Vec::new();
    for file in paths {
        let relative = file.strip_prefix(&base).map_err(|_| io::Error::other(format!("a source lies outside the worktree: {}", file.display())))?;
        files.push((relative.components().map(|part| part.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/"), file));
    }
    Ok(Some((digest, files)))
}

fn pinned(store: &Path) -> Vec<String> {
    let text = fs::read_to_string(store.join("v1").join("bootstrap").join("event-pins.json")).unwrap_or_default();
    serde_json::from_str::<Value>(&text).ok().and_then(|record| record["pins"].as_object().map(|pins| pins.values().filter_map(|digest| digest.as_str().map(str::to_owned)).collect())).unwrap_or_default()
}

fn attested(store: &Path) -> Vec<String> {
    fs::read_dir(store.join("v1").join("origins")).into_iter().flatten().flatten().filter_map(|row| serde_json::from_str::<Value>(&fs::read_to_string(row.path().join("attest.json")).ok()?).ok()?["code"].as_str().map(str::to_owned)).collect()
}

/// 📤️ Shares the code of the worktree as a snapshot of the store (the twin of the sharing of the TypeScript daemon, which the native daemon replaced): the machine that runs it is healthy, and when no snapshot that carries the module is younger than `stale` the sources, the files they import and the companions are sealed below `.cache/f/k/<first 12 hex of the digest>`, the copy must have the digest that was read (else the code changed while it was copied), and the seal is published. Resolves to the published digest, `None` when nothing was due.
pub fn share_code(root: &Path, store: &Path, origin: &str, started: &str, keep: usize, stale: u64, now: u64) -> Result<Option<String>, String> {
    let top = MODULE.split('/').next().unwrap_or_default();
    if code::list_store(store).iter().any(|snapshot| snapshot.directory.join("files").join(top).is_dir() && now.saturating_sub(snapshot.created_ms) < stale) { return Ok(None); }
    let Some((digest, files)) = code_snapshot(root).map_err(|error| error.to_string())? else { return Ok(None) };
    if code::verify(&code::store_directory(store).join(&digest)).is_none() { return Ok(None); }
    code::seal(root, MODULE, &digest, &files, now).map_err(|error| error.to_string())?;
    let copy = module_directory(&code_snapshot_directory(root, &digest).join("files"));
    if source::code_digest(&copy).map_err(|error| error.to_string())? != digest { let _ = fs::remove_dir_all(code_snapshot_directory(root, &digest)); return Err("the code changed while it was copied".to_owned()); }
    code::publish(root, store, &digest, origin)?;
    let mut protect = attested(store);
    protect.extend(pinned(store));
    protect.extend(semio_framework_replica_native::source_digests(store));
    protect.push(digest.clone());
    code::prune_keeping(root, keep, &[started]);
    code::prune_store(store, keep, &protect, now);
    Ok(Some(digest))
}

/// 🛟️ The supervision of one daemon run.
pub struct Supervision {
    config: Config,
    worktree: PathBuf,
    store: PathBuf,
    origin: String,
    started: String,
    boot_ms: u64,
    watch: Watch,
    exe: PathBuf,
    stat: Option<(u64, SystemTime)>,
    probe: Probe,
    hashing: Option<Receiver<String>>,
    observed: Option<String>,
    checking: Option<(String, Receiver<Result<(), String>>)>,
    attempts: HashMap<String, u32>,
    beat_at: u64,
    restarting: bool,
    managed: bool,
    sidecars: Option<Sidecars>,
    group: String,
    sidecars_at: u64,
    attester_ready: bool,
    health_at: Option<u64>,
    publishing: Option<Receiver<()>>,
    state: Option<entry::StateFile>,
    sealed: bool,
    sealing: Option<(bool, Receiver<Result<bool, String>>)>,
    published: bool,
    entry_at: u64,
    maintaining: Option<Receiver<Value>>,
    sharing: Option<Receiver<Result<Option<String>, String>>>,
    share_at: u64,
    seal_at: u64,
    upgrading: Option<Receiver<Result<Option<String>, String>>>,
    native_at: u64,
}

fn exe_stat(exe: &Path) -> Option<(u64, SystemTime)> { fs::metadata(exe).ok().and_then(|info| Some((info.len(), info.modified().ok()?))) }

/// 🧷️ The sidecars of the daemon from the topology of `worktree`, `None` while that topology cannot be read or parsed or no script runtime is found (a worktree still catching up holds an older topology).
fn load_sidecars(config: &Config, worktree: &Path, store: &Path, origin: &str, group: &str) -> Option<Sidecars> {
    let topology: Value = serde_json::from_str(&fs::read_to_string(MODULE.split('/').fold(worktree.to_owned(), |base, part| base.join(part)).join("🗺️topology").join("🔣️.json")).ok()?).ok()?;
    let settings = SidecarSettings::from_json(&topology["sidecars"]).ok()?;
    let environment = |name: &str| std::env::var(name).ok();
    let runtime = config.runtime.clone().or_else(|| js_runtime::runtime(&environment))?;
    let facts = Facts { worktree: worktree.to_owned(), store: store.to_owned(), origin: origin.to_owned(), group: group.to_owned(), platform: platform().to_owned() };
    Some(Sidecars::new(settings, facts, runtime, std::env::var("SEMIO_FLEET_SIDECARS").ok(), std::env::vars().collect()))
}

/// ⏲️ How long a daemon without sidecars waits before it reads the topology of its worktree again.
const SIDECARS_RETRY_MILLISECONDS: u64 = 60_000;

impl Supervision {
    /// 🛟️ Starts the supervision of the code `started` (the digest `probe` reports for the running executable) at `now`.
    pub fn open(config: Config, worktree: &Path, store: &Path, origin: &str, group: &str, started: &str, probe: Probe, now: u64) -> Self {
        let exe = config.exe.clone().or_else(|| std::env::current_exe().ok()).unwrap_or_default();
        let managed = config.entry.as_ref().is_some_and(|directory| semio_framework_replica_native::is_installed(directory, &exe));
        let sidecars = load_sidecars(&config, worktree, store, origin, group);
        let state = config.entry.as_ref().map(|directory| {
            let version = entry::read_manifest(directory).and_then(|manifest| manifest["bootVersion"].as_u64()).unwrap_or(1);
            let mut state = entry::StateFile::start(directory, u64::from(std::process::id()), now, version, now);
            state.set(&[("phase", json!("running")), ("source", json!("worktree")), ("digest", json!(started)), ("base", json!(worktree.to_string_lossy()))], now);
            state
        });
        Self { watch: Watch::new(config.rule, origin, started, now), config, worktree: worktree.to_owned(), store: store.to_owned(), origin: origin.to_owned(), started: started.to_owned(), boot_ms: now, stat: exe_stat(&exe), exe, probe, hashing: None, observed: None, checking: None, attempts: HashMap::new(), beat_at: now, restarting: false, managed, sidecars, group: group.to_owned(), sidecars_at: now, attester_ready: false, health_at: None, publishing: None, state, sealed: false, sealing: None, published: false, entry_at: now, maintaining: None, sharing: None, share_at: now, seal_at: 0, upgrading: None, native_at: now }
    }

    /// 🔁️ Whether the daemon asked to be restarted for new code.
    pub fn restarting(&self) -> bool { self.restarting }

    /// 🩺️ The rows of `health.json` for the sidecars.
    pub fn sidecar_rows(&self) -> Vec<Value> {
        self.sidecars.as_ref().map_or_else(Vec::new, |sidecars| sidecars.report().iter().map(|row| json!({"name": row.name, "state": row.state.word(), "pid": row.pid, "restarts": row.restarts, "sinceMs": row.since_ms, "lastExit": row.last_exit, "nextStartMs": row.next_start_ms})).collect())
    }

    /// 🚪️ Tells the supervision the attester finished booting (its first view of the store is filled): from then on the sidecars tick; before, they tick only after the boot grace, so a hung boot never leaves them unsupervised.
    pub fn attester_ready(&mut self) { self.attester_ready = true; }

    /// 🩺️ Publishes `origins/<origin>/sidecars.json` through the store path of the attestation every `healthPublishMilliseconds`, on a thread of its own so that a store that does not answer never blocks a round.
    fn publish_health(&mut self, now: u64, healthy: bool, retired: bool) {
        if let Some(running) = &self.publishing { if matches!(running.try_recv(), Err(std::sync::mpsc::TryRecvError::Empty)) { return; } self.publishing = None; }
        let Some(sidecars) = &self.sidecars else { return };
        if self.health_at.is_some_and(|at| now.saturating_sub(at) < self.config.timing.health) { return; }
        self.health_at = Some(now);
        let gate = Gate { attester_ready: self.attester_ready, admitted: true, parked: retired, store: (if healthy { "ok" } else { "stalled" }).to_owned() };
        let record = sidecars.health(&gate, now);
        if check_health(&record).is_err() { return; }
        let (store, origin, (sender, receiver)) = (self.store.clone(), self.origin.clone(), channel());
        self.publishing = Some(receiver);
        thread::spawn(move || { let _ = replace_origin_file(&store, &origin, "sidecars.json", &record.to_string()); let _ = sender.send(()); });
    }

    /// 🩺️ Whether a sidecar waits or backs off.
    pub fn sidecars_pending(&self) -> bool { self.sidecars.as_ref().is_some_and(|sidecars| sidecars.pending()) }

    fn self_check(&mut self, digest: &str, now: u64) {
        let attempt = *self.attempts.entry(digest.to_owned()).and_modify(|count| *count += 1).or_insert(1) - 1;
        let base = self.config.timing.self_check;
        let timeout = Duration::from_millis((base << attempt.min(10)).min(base.max(1_800_000)));
        let (exe, (sender, receiver)) = (self.exe.clone(), channel());
        self.checking = Some((digest.to_owned(), receiver));
        let _ = now;
        thread::spawn(move || { let _ = sender.send(check_binary(&exe, timeout, &|| false)); });
    }

    fn seal(&mut self, now: u64) {
        let (root, store, exe, digest, origin, keep) = (self.worktree.clone(), self.store.clone(), self.exe.clone(), self.started.clone(), self.origin.clone(), self.config.timing.code_keep);
        let publish = self.sealed && !self.published;
        let (sender, receiver) = channel();
        self.sealing = Some((publish, receiver));
        thread::spawn(move || {
            let outcome = (|| -> Result<bool, String> {
                let name = semio_framework_replica_native::snapshot_name(&semio_framework_replica_native::target());
                if !publish {
                    let created = code::seal(&root, MODULE, &digest, &[(name, exe)], now).map_err(|error| error.to_string())?;
                    let mut history = History::read(&root);
                    history.run(&digest, now);
                    history.write(&root).map_err(|error| error.to_string())?;
                    code::prune_keeping(&root, keep, &[&digest]);
                    return Ok(created);
                }
                let published = code::publish(&root, &store, &digest, &origin)?;
                let mut protect: Vec<String> = fs::read_dir(store.join("v1").join("origins")).into_iter().flatten().flatten().filter_map(|row| serde_json::from_str::<Value>(&fs::read_to_string(row.path().join("attest.json")).ok()?).ok()?["code"].as_str().map(str::to_owned)).collect();
                protect.extend(pinned(&store));
                protect.extend(semio_framework_replica_native::source_digests(&store));
                protect.push(digest);
                code::prune_store(&store, keep, &protect, now);
                Ok(published)
            })();
            let _ = sender.send(outcome);
        });
    }

    fn maintain(&mut self) {
        let (Some(entry_dir), Some(runtime)) = (self.config.entry.clone(), self.config.runtime.clone()) else { return };
        let (worktree, store) = (self.worktree.clone(), self.store.clone());
        let module = MODULE.split('/').fold(worktree.clone(), |base, part| base.join(part));
        let (sender, receiver) = channel();
        self.maintaining = Some(receiver);
        thread::spawn(move || { let _ = sender.send(entry::maintain(&worktree, &module, Some(&store), Some(&entry_dir), &runtime, Duration::from_secs(180), &|| false)); });
    }

    /// ⏱️ One round of the loop: `healthy` tells the store answers, `retirement` whether the origin is retired by record (`onRetired: run` and `execute-only` children start), held (sync off or the retirement not read yet: only `run` children start) or not retired, `busy` that the daemon has work. Never blocks.
    pub fn tick(&mut self, now: u64, healthy: bool, retirement: Retirement, busy: bool, emit: &mut dyn FnMut(Value)) {
        let retired = retirement != Retirement::None;
        if self.sidecars.is_none() && now.saturating_sub(self.sidecars_at) >= SIDECARS_RETRY_MILLISECONDS { self.sidecars_at = now; self.sidecars = load_sidecars(&self.config, &self.worktree, &self.store, &self.origin, &self.group); }
        self.publish_health(now, healthy, retired);
        if gate_open(self.attester_ready, self.boot_ms, now, sidecar_protocol("bootGraceMilliseconds")) { if let Some(sidecars) = &mut self.sidecars { sidecars.tick(healthy, retirement); } }
        if let Some(hashing) = &self.hashing { if let Ok(digest) = hashing.try_recv() { self.observed = Some(digest); self.hashing = None; } }
        if now.saturating_sub(self.beat_at) >= self.config.timing.heartbeat && self.hashing.is_none() {
            self.beat_at = now;
            let seen = exe_stat(&self.exe);
            if seen != self.stat || self.observed.is_none() && seen.is_some() && self.stat.is_none() {
                self.stat = seen;
                let (probe, (sender, receiver)) = (self.probe.clone(), channel());
                self.hashing = Some(receiver);
                thread::spawn(move || { let _ = sender.send(probe()); });
            }
        }
        if let Some((digest, receiver)) = &self.checking {
            if let Ok(result) = receiver.try_recv() {
                let digest = digest.clone();
                self.checking = None;
                match result {
                    Ok(()) => self.watch.answer(&digest, Some(Ok(()))),
                    Err(reason) => {
                        let again = retryable(&reason);
                        emit(notice("error", "supervise.refused", &[("digest", short(&digest)), ("reason", reason.clone())]));
                        if !again { if let Some(state) = &mut self.state { state.attempt("worktree", Some(&digest), &format!("early: {reason}"), now); } }
                        self.watch.answer(&digest, Some(Err((reason, again.then_some(now + self.config.timing.retry)))));
                    }
                }
            }
        }
        if self.config.restart {
            let observed = self.observed.take();
            match self.watch.tick(now, observed.as_deref(), busy) {
                Action::Check => { let digest = self.watch.adopted().unwrap_or_default().to_owned(); emit(notice("sync", "supervise.checking", &[("digest", short(&digest))])); self.self_check(&digest, now); }
                Action::Restart => { self.restarting = true; emit(notice("restart", "supervise.restart", &[("digest", short(&self.started))])); }
                Action::Idle => {}
            }
        }
        if let Some((publishing, receiver)) = &self.sealing {
            if let Ok(outcome) = receiver.try_recv() {
                let publishing = *publishing;
                self.sealing = None;
                match outcome {
                    Ok(created) => { if publishing { self.published = true; } else { self.sealed = true; } if created { emit(notice("sealed", if publishing { "supervise.published" } else { "supervise.sealed" }, &[("digest", short(&self.started))])); } }
                    Err(reason) => {
                        if publishing && reason.starts_with("local snapshot:") { self.sealed = false; }
                        self.seal_at = now.saturating_add(self.config.timing.retry);
                        emit(notice("error", "supervise.seal.failed", &[("reason", reason)]));
                    }
                }
            }
        } else if healthy && !retired && !self.restarting && self.managed {
            let up = now.saturating_sub(self.boot_ms);
            if now >= self.seal_at && (!self.sealed && up >= self.config.timing.seal_after || self.sealed && !self.published && up >= self.config.timing.publish_after) { self.seal(now); }
        }
        if let Some(receiver) = &self.sharing {
            if let Ok(outcome) = receiver.try_recv() {
                self.sharing = None;
                match outcome {
                    Ok(Some(digest)) => emit(notice("sealed", "supervise.code.shared", &[("digest", short(&digest))])),
                    Ok(None) => {}
                    Err(reason) => emit(notice("error", "supervise.code.share.failed", &[("reason", reason)])),
                }
            }
        } else if healthy && !retired && !self.restarting && self.managed && now.saturating_sub(self.boot_ms) >= self.config.timing.share_after && now >= self.share_at {
            self.share_at = now.saturating_add(self.config.timing.share_every);
            let (root, store, origin, started, keep, stale, (sender, receiver)) = (self.worktree.clone(), self.store.clone(), self.origin.clone(), self.started.clone(), self.config.timing.code_keep, self.config.timing.code_stale, channel());
            self.sharing = Some(receiver);
            thread::spawn(move || { let _ = sender.send(share_code(&root, &store, &origin, &started, keep, stale, now)); });
        }
        if let Some(receiver) = &self.upgrading {
            if let Ok(outcome) = receiver.try_recv() {
                self.upgrading = None;
                match outcome {
                    Ok(Some(sha)) => emit(notice("sync", "supervise.native.staged", &[("digest", short(&sha))])),
                    Ok(None) => {}
                    Err(reason) => emit(notice("error", "supervise.native.failed", &[("reason", reason)])),
                }
            }
        } else if healthy && !retired && !self.restarting && self.managed && now.saturating_sub(self.boot_ms) >= self.config.timing.native_after && now >= self.native_at && !semio_framework_replica_native::native_release_held(&self.worktree) {
            self.native_at = now.saturating_add(self.config.timing.native_every);
            let (entry_dir, store, limit, (sender, receiver)) = (self.config.entry.clone().unwrap_or_default(), self.store.clone(), Duration::from_millis(self.config.timing.self_check), channel());
            let hold = semio_framework_replica_native::Hold { uptime_ms: now.saturating_sub(self.boot_ms), rebaseline_age_ms: semio_framework_replica_native::rebaseline_age(&self.worktree, now) };
            let flight = format!("dwell:{}", self.origin);
            self.upgrading = Some(receiver);
            thread::spawn(move || { let _ = semio_framework_replica_native::promote_running(&entry_dir, &store, &semio_framework_replica_native::target(), now, hold, &flight); let _ = sender.send(semio_framework_replica_native::upgrade_from_store(&entry_dir, &store, &semio_framework_replica_native::target(), now, Some(hold), &|file| check_digest(file, limit, &|| false))); });
        }
        if let Some(receiver) = &self.maintaining {
            if let Ok(result) = receiver.try_recv() {
                self.maintaining = None;
                let action = result["action"].as_str().unwrap_or("").to_owned();
                if action == "installed" { emit(notice("sync", "supervise.entry.installed", &[("version", result["version"].to_string())])); }
                else if action.starts_with("refused") { emit(notice("error", "supervise.entry.refused", &[("action", action), ("reason", result["reason"].as_str().unwrap_or("").to_owned())])); }
            }
        } else if self.config.entry.is_some() && now.saturating_sub(self.boot_ms) >= self.config.timing.entry_first && now >= self.entry_at && !self.restarting {
            self.entry_at = now.saturating_add(self.config.timing.entry_every);
            self.maintain();
        }
    }

    /// 🛑️ Ends the supervision: the sidecars are released for the next daemon on a restart for new code and stopped otherwise, and the state file records how the run ended.
    pub fn close(&mut self, now: u64) {
        if let Some(sidecars) = &mut self.sidecars { if self.restarting { sidecars.release(); } else { sidecars.stop(); } }
        let outcome = if self.restarting { "graceful reload" } else { "exit 0" };
        if let Some(state) = &mut self.state { state.attempt("worktree", Some(&self.started), outcome, now); state.set(&[("phase", json!(if self.restarting { "starting" } else { "waiting" }))], now); }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
