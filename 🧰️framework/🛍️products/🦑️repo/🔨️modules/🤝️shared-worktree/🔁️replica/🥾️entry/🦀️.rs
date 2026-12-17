//! 🥾️ The service entry of the replica, byte-compatible with the TypeScript entry (`🟦️.ts`, `🟨️.mjs`): the per-account entry directory the service managers run, its manifest `entry.json`, the state file `state.json` of the process that runs the daemon, the install decision and the maintenance of the boot program through its own `install` command.
//! @see ./🧬️schema/🔣️.json

use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::{json, Value};
use std::{fs, io::Read, path::{Path, PathBuf}, process::{Command, Stdio}, sync::{mpsc, LazyLock}, thread, time::Duration};

const SCHEMA: &str = include_str!("🧬️schema/🔣️.json");

static ROOT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(SCHEMA).expect("entry schema"));

fn validator(definition: &str) -> OwnedJsonSchemaValidator {
    let mut root = ROOT.clone();
    root["$ref"] = json!(format!("#/definitions/{definition}"));
    OwnedJsonSchemaValidator::compile(&root.to_string()).expect("entry definition")
}

/// 📂️ The per-account directory of the installed boot program: `~/Library/Application Support/semio/fleet/entry` on macOS, `$XDG_DATA_HOME/semio/fleet/entry` (default `~/.local/share`) on Linux, `%LOCALAPPDATA%\semio\fleet\entry` on Windows; `SEMIO_FLEET_ENTRY_DIR` overrides it.
pub fn directory(environment: &dyn Fn(&str) -> Option<String>, platform: &str, home: &str) -> String {
    if let Some(given) = environment("SEMIO_FLEET_ENTRY_DIR") { return given; }
    let pick = |name: &str| environment(name).filter(|value| !value.is_empty());
    match platform {
        "win32" => format!("{}\\semio\\fleet\\entry", pick("LOCALAPPDATA").unwrap_or_else(|| format!("{home}\\AppData\\Local"))),
        "darwin" => format!("{home}/Library/Application Support/semio/fleet/entry"),
        _ => format!("{}/semio/fleet/entry", pick("XDG_DATA_HOME").unwrap_or_else(|| format!("{home}/.local/share"))),
    }
}

/// 📂️ The entry directory of this machine and process.
pub fn own_directory() -> PathBuf {
    let environment = |name: &str| std::env::var(name).ok();
    let home = environment("HOME").or_else(|| environment("USERPROFILE")).unwrap_or_default();
    let platform = if cfg!(windows) { "win32" } else if cfg!(target_os = "macos") { "darwin" } else { "linux" };
    PathBuf::from(directory(&environment, platform, &home))
}

/// ⚖️ Decides whether the boot program of a source version may replace the installed one: a lower installed version is refused as a downgrade, the same version is current when the files are identical (else refused) unless damaged, a failing self-test refuses, anything else installs.
pub fn decide(installed: Option<u64>, source: u64, identical: bool, damaged: bool, self_test_broken: bool) -> &'static str {
    if installed.is_some_and(|version| version > source) { return "refused-downgrade"; }
    if installed == Some(source) && !damaged { return if identical { "current" } else { "refused-same-version" }; }
    if self_test_broken { "refused-selftest" } else { "installed" }
}

/// 📡️ The policy of the boot channel (`BootChannel` of the schema): at most five attempts per pinned digest, the wait before the next one doubles from a minute up to an hour.
pub const CHANNEL_MAXIMUM_ATTEMPTS: u64 = 5;
const CHANNEL_BACKOFF_MS: u64 = 60_000;
const CHANNEL_BACKOFF_MAXIMUM_MS: u64 = 3_600_000;

/// ⏳️ The wait before attempt number `attempts + 1`: doubling per failed attempt, at most an hour (twin of `bootChannelBackoffV1`).
pub fn channel_backoff(attempts: u64) -> u64 { CHANNEL_BACKOFF_MS.saturating_mul(1u64 << attempts.saturating_sub(1).min(32)).min(CHANNEL_BACKOFF_MAXIMUM_MS) }

/// 💀️ The policy of the dead recovery (`DeadRecovery` of the schema).
pub const DEAD_RECOVERY_GRACE_MS: u64 = 60_000;
const DEAD_RECOVERY_LEGACY_DEADLINE_MS: u64 = 900_000;

/// 💀️ Whether an upgrade record is a dead recovery (`DeadRecoveryCase`; twin of `deadRecoveryVerdictV1`, played by the same vectors): `abandon` for a `recovering` record while no daemon runs whose deadline plus the grace passed (`atMs` plus the legacy deadline without one) or when a native engine is about to start while a `sealed-run.json` waits, else `keep`.
pub fn dead_recovery_verdict(state: &str, at_ms: u64, deadline_ms: Option<u64>, now_ms: u64, native_sealed_run: bool) -> &'static str {
    if state != "recovering" { return "keep"; }
    if native_sealed_run || now_ms >= deadline_ms.unwrap_or(at_ms.saturating_add(DEAD_RECOVERY_LEGACY_DEADLINE_MS)).saturating_add(DEAD_RECOVERY_GRACE_MS) { "abandon" } else { "keep" }
}

/// 📌️ The snapshot the boot channel follows as `(digest, created_ms, complete)` rows: the first pin that is complete, else the newest complete one (lower digest on equal time); twin of `bootChannelPickV1`.
pub fn channel_pick<'a>(pins: &[&'a str], snapshots: &[(&'a str, u64, bool)]) -> Option<&'a str> {
    if let Some(pin) = pins.iter().find(|pin| snapshots.iter().any(|row| row.0 == **pin && row.2)) { return Some(*pin); }
    snapshots.iter().filter(|row| row.2).min_by(|left, right| right.1.cmp(&left.1).then(left.0.cmp(right.0))).map(|row| row.0)
}

/// 📡️ What the boot channel knows about the pinned snapshot and its own attempts.
pub struct ChannelInput<'a> { pub pinned: Option<&'a str>, pub complete: bool, pub snapshot_boot: Option<u64>, pub installed_boot: u64, pub state_digest: Option<&'a str>, pub attempts: u64, pub next_ms: u64, pub now_ms: u64 }

/// ⚖️ The verdict of the boot channel as `(action, reason)`: nothing without a pin, with an incomplete or boot-less snapshot or when the snapshot is not strictly newer; for a newer one the attempts per digest are bounded and spaced by their backoff (twin of `bootChannelVerdictV1`).
/// @see ./🧪️tests/🧫️fixtures/🔣️.json `channel`
pub fn channel_verdict(input: &ChannelInput) -> (&'static str, &'static str) {
    let Some(pinned) = input.pinned else { return ("idle", "channel.pin-missing") };
    if !input.complete { return ("idle", "channel.incomplete"); }
    let Some(snapshot) = input.snapshot_boot else { return ("idle", "channel.no-boot") };
    if snapshot <= input.installed_boot { return ("idle", "channel.not-newer"); }
    if input.state_digest == Some(pinned) {
        if input.attempts >= CHANNEL_MAXIMUM_ATTEMPTS { return ("stop", "channel.exhausted"); }
        if input.now_ms < input.next_ms { return ("wait", "channel.backoff"); }
    }
    ("install", "channel.install")
}

/// 🤝️ Whether a ready receipt of a worker proves a graceful reload: exactly the keys `pid`, `reloadToken` and `waiting`, the worker's pid, `waiting` false and the issued token.
pub fn graceful_reload(receipt: &Value, pid: u64, token: &str) -> bool {
    let Some(map) = receipt.as_object() else { return false };
    let mut keys: Vec<&str> = map.keys().map(String::as_str).collect();
    keys.sort_unstable();
    keys == ["pid", "reloadToken", "waiting"] && receipt["pid"].as_u64() == Some(pid) && receipt["waiting"] == false && receipt["reloadToken"].as_str() == Some(token)
}

/// 📖️ Reads the manifest `entry.json`; `None` when absent or not closed.
pub fn read_manifest(entry: &Path) -> Option<Value> {
    let text = fs::read_to_string(entry.join("entry.json")).ok()?;
    validator("EntryManifest").validate_json(&text).ok()?;
    serde_json::from_str(&text).ok()
}

/// 🩺️ The phases of the process that runs the daemon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase { Starting, Running, Waiting, Exhausted }

impl Phase {
    /// 🔤️ The word of the state file.
    pub fn word(self) -> &'static str { match self { Self::Starting => "starting", Self::Running => "running", Self::Waiting => "waiting", Self::Exhausted => "exhausted" } }
}

/// 🩺️ The state file `<entry>/state.json` kept by the process that runs the daemon: its phase, the code it runs and the last eight attempts.
pub struct StateFile { file: PathBuf, value: Value }

impl StateFile {
    /// 🩺️ Starts the record of this process (`boot_version` is that of the installed manifest, 1 without one).
    pub fn start(entry: &Path, pid: u64, started_ms: u64, boot_version: u64, now: u64) -> Self {
        let value = json!({"version": 1, "pid": pid, "startedMs": started_ms, "bootVersion": boot_version, "phase": "starting", "source": null, "digest": null, "base": null, "reason": "", "attempts": [], "nextMs": null, "step": null, "stepSinceMs": null, "child": null, "wallMs": now});
        let state = Self { file: entry.join("state.json"), value };
        state.write();
        state
    }

    fn write(&self) {
        if validator("EntryState").validate_json(&self.value.to_string()).is_err() { return; }
        let _ = (|| -> std::io::Result<()> {
            if let Some(parent) = self.file.parent() { fs::create_dir_all(parent)?; }
            let temporary = self.file.with_extension(format!("json.{}.tmp", std::process::id()));
            fs::write(&temporary, self.value.to_string()).and_then(|()| fs::rename(&temporary, &self.file)).inspect_err(|_| { let _ = fs::remove_file(&temporary); })
        })();
    }

    /// ✍️ Sets fields of the record (keys of the state) and stamps the write.
    pub fn set(&mut self, patch: &[(&str, Value)], now: u64) {
        for (key, value) in patch { self.value[*key] = value.clone(); }
        self.value["wallMs"] = json!(now);
        self.write();
    }

    /// 📜️ Appends an attempt, keeping the last eight.
    pub fn attempt(&mut self, source: &str, digest: Option<&str>, outcome: &str, now: u64) {
        let mut rows = self.value["attempts"].as_array().cloned().unwrap_or_default();
        rows.push(json!({"source": source, "digest": digest, "outcome": outcome, "atMs": now}));
        let drop = rows.len().saturating_sub(8);
        self.value["attempts"] = Value::Array(rows.split_off(drop));
        self.value["wallMs"] = json!(now);
        self.write();
    }

    /// 📖️ The current record.
    pub fn get(&self) -> &Value { &self.value }
}

/// 📖️ Reads the state file of an entry directory; `None` when absent or not closed.
pub fn read_state(entry: &Path) -> Option<Value> {
    let text = fs::read_to_string(entry.join("state.json")).ok()?;
    validator("EntryState").validate_json(&text).ok()?;
    serde_json::from_str(&text).ok()
}

fn last_json_line(text: &str) -> &str { text.trim().lines().rfind(|line| line.starts_with('{')).unwrap_or("") }

/// 🪃️ Refreshes the boot program by running the `install` command of the source `<module_root>/🔁️replica/🥾️entry/*.mjs` with `runtime`: the source proves itself first, a lower or equal version never replaces the installed one and a refused update leaves the installed files untouched. Runs the install through `spawn_install`; `maintain_with` takes any port. Never panics; any failure is a `refused-selftest` result. `cancelled` is polled every 50 ms.
pub fn maintain(worktree: &Path, module_root: &Path, store: Option<&Path>, entry: Option<&Path>, runtime: &Path, timeout: Duration, cancelled: &dyn Fn() -> bool) -> Value {
    maintain_with(worktree, module_root, store, entry, runtime, timeout, cancelled, &spawn_install)
}

/// 🔌️ What one install of the boot program asks of its spawner: the runtime, the exact arguments, the entry directory it runs for and the time limit.
pub struct InstallRequest { pub program: PathBuf, pub args: Vec<std::ffi::OsString>, pub entry: Option<PathBuf>, pub timeout: Duration }

/// 🔌️ Runs one install and answers what the boot program printed (standard output, standard error); an error is a failed start. The product's entry point passes `spawn_install`, tests pass a recording fake.
pub type InstallPort<'a> = &'a dyn Fn(&InstallRequest, &dyn Fn() -> bool) -> Result<(String, String), String>;

/// 🚀️ The real install port: starts the program as a child of this process and kills it on the time limit or a cancellation.
pub fn spawn_install(request: &InstallRequest, cancelled: &dyn Fn() -> bool) -> Result<(String, String), String> {
    let mut command = Command::new(&request.program);
    command.args(&request.args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    if let Some(entry) = &request.entry { command.env("SEMIO_FLEET_ENTRY_DIR", entry); }
    let mut child = command.spawn().map_err(|error| error.to_string())?;
    let (mut out, mut err) = (child.stdout.take().expect("piped stdout"), child.stderr.take().expect("piped stderr"));
    let (sender, receiver) = mpsc::channel();
    let reader = thread::spawn(move || { let (mut text, mut error) = (String::new(), String::new()); let _ = out.read_to_string(&mut text); let _ = err.read_to_string(&mut error); let _ = sender.send((text, error)); });
    let started = std::time::Instant::now();
    let done = loop {
        if let Ok(done) = receiver.recv_timeout(Duration::from_millis(50)) { break done; }
        if started.elapsed() >= request.timeout || cancelled() { let _ = child.kill(); let _ = child.wait(); return Err(if cancelled() { "cancelled".to_owned() } else { "the install command timed out".to_owned() }); }
    };
    let _ = child.wait();
    let _ = reader.join();
    Ok(done)
}

/// 🪃️ `maintain` with an explicit install port.
pub fn maintain_with(worktree: &Path, module_root: &Path, store: Option<&Path>, entry: Option<&Path>, runtime: &Path, timeout: Duration, cancelled: &dyn Fn() -> bool, install: InstallPort<'_>) -> Value {
    let refused = |reason: String| json!({"action": "refused-selftest", "version": 1, "reason": reason.chars().take(512).collect::<String>()});
    let source = module_root.join("🔁️replica").join("🥾️entry");
    let Some(program) = fs::read_dir(&source).ok().and_then(|rows| rows.flatten().map(|row| row.path()).find(|path| path.extension().is_some_and(|extension| extension == "mjs"))) else { return json!({"action": "refused-incomplete", "version": 1, "reason": format!("no boot program in {}", source.display())}) };
    let relative = module_root.strip_prefix(worktree).map_or_else(|_| module_root.to_string_lossy().into_owned(), |path| path.to_string_lossy().replace('\\', "/"));
    let mut args: Vec<std::ffi::OsString> = vec![program.into_os_string(), "install".into(), "--worktree".into(), worktree.as_os_str().to_owned(), "--module".into(), relative.into()];
    if let Some(store) = store { args.push("--store".into()); args.push(store.as_os_str().to_owned()); }
    let request = InstallRequest { program: runtime.to_path_buf(), args, entry: entry.map(Path::to_path_buf), timeout };
    let (text, error) = match install(&request, cancelled) { Ok(done) => done, Err(reason) => return refused(reason) };
    match serde_json::from_str::<Value>(last_json_line(&text)) { Ok(result) if validator("EntryResult").validate_json(&result.to_string()).is_ok() => result, _ => refused(if error.is_empty() { if text.is_empty() { "the install command gave no result".to_owned() } else { text } } else { error }) }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
