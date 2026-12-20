//! 🔒️ The single-daemon lock of a replica worktree (`.cache/f/daemon.lock`), the beat of the boot stage and the health record, byte-compatible with the TypeScript daemon: a TS and a Rust daemon exclude each other through the same file.
//! @see ./🧬️schema/🔣️.json

use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::{json, Value};
use std::{fs, io, path::{Path, PathBuf}, sync::{Arc, Condvar, Mutex}, thread, time::{Duration, SystemTime, UNIX_EPOCH}};

#[path = "🩺️health/🦀️.rs"]
pub mod health;
#[path = "📖️read/🦀️.rs"]
pub mod read;

pub(crate) const LOCK_SCHEMA: &str = include_str!("🧬️schema/🔣️.json");
pub(crate) const RESILIENCE_SCHEMA: &str = include_str!("../../🛡️resilience/🧬️schema/🔣️.json");

/// 📐️ The policy of the lock schema, read once.
pub fn policy(key: &str) -> u64 {
    static POLICY: std::sync::LazyLock<Value> = std::sync::LazyLock::new(|| serde_json::from_str::<Value>(LOCK_SCHEMA).expect("lock schema")["definitions"]["Policy"]["const"].clone());
    POLICY[key].as_u64().expect("lock policy key")
}

/// 🛡️ A validator of one definition of the resilience schema (`Beat`, `Health`).
pub(crate) fn resilience(definition: &str) -> OwnedJsonSchemaValidator {
    let mut schema: Value = serde_json::from_str(RESILIENCE_SCHEMA).expect("resilience schema");
    schema["$ref"] = json!(format!("#/definitions/{definition}"));
    OwnedJsonSchemaValidator::compile(&schema.to_string()).expect("resilience definition")
}

/// 📂️ The local files of one worktree.
#[derive(Clone, Debug)]
pub struct Paths { pub root: PathBuf, pub directory: PathBuf, pub lock: PathBuf, pub steal: PathBuf, pub health: PathBuf, pub cursor: PathBuf, pub converge: PathBuf, pub beat: PathBuf }

/// 📍️ The local files below `<worktree>/.cache/f`.
pub fn paths(worktree: &Path) -> Paths {
    let directory = worktree.join(".cache").join("f");
    Paths { root: worktree.to_owned(), lock: directory.join("daemon.lock"), steal: directory.join("daemon.lock.steal"), health: directory.join("health.json"), cursor: directory.join("cursor.json"), converge: directory.join("converge.json"), beat: directory.join("boot").join("beat.json"), directory }
}


/// 🔌️ Reads the closed machine-local sync switch; only a missing file enables synchronization without a valid switch.
pub fn sync_enabled(worktree: &Path) -> bool {
    static VALIDATOR: std::sync::LazyLock<OwnedJsonSchemaValidator> = std::sync::LazyLock::new(|| {
        let schema: Value = serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).expect("replica schema");
        let root = json!({"$ref": "#/definitions/SyncSwitch", "definitions": schema["definitions"]});
        OwnedJsonSchemaValidator::compile(&root.to_string()).expect("sync switch schema")
    });
    match fs::read_to_string(paths(worktree).directory.join("sync.json")) {
        Ok(text) => VALIDATOR.validate_json(&text).is_ok() && serde_json::from_str::<Value>(&text).ok().is_some_and(|value| value["enabled"] == true),
        Err(error) => error.kind() == io::ErrorKind::NotFound,
    }
}

/// ⏱️ Wall clock in epoch milliseconds.
pub fn wall_ms() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as u64) }

/// 🚫️ Why the lock was not taken.
#[derive(Debug)]
pub enum Refusal { Busy(u64), Cancelled, Io(io::Error) }

impl From<io::Error> for Refusal { fn from(error: io::Error) -> Self { Self::Io(error) } }

/// 🔑️ The held lock; its heartbeat thread keeps the modification time fresh until `release` or drop.
pub struct Guard { file: PathBuf, stop: Arc<(Mutex<bool>, Condvar)>, beat: Option<thread::JoinHandle<()>> }

impl Guard {
    /// 🔓️ Stops the heartbeat and removes the lock when this process still holds it.
    pub fn release(mut self) { self.finish(); }

    fn finish(&mut self) {
        *self.stop.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = true;
        self.stop.1.notify_all();
        if let Some(beat) = self.beat.take() { let _ = beat.join(); }
        if read::read_lock(&self.file, wall_ms(), &|| None).ok().flatten().is_some_and(|held| held.pid == u64::from(std::process::id())) { let _ = fs::remove_file(&self.file); }
    }
}

impl Drop for Guard { fn drop(&mut self) { self.finish(); } }

fn take_steal(file: &Path) -> io::Result<bool> {
    match fs::OpenOptions::new().write(true).create_new(true).open(file) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            let age = fs::metadata(file).and_then(|meta| meta.modified()).ok().and_then(|time| SystemTime::now().duration_since(time).ok()).map_or(0, |elapsed| elapsed.as_millis() as u64);
            if age > policy("stealStaleMilliseconds") { let _ = fs::remove_file(file); }
            Ok(false)
        }
        Err(error) => Err(error),
    }
}

/// 🔐️ Takes the lock: creates it exclusively with the identity of this process, takes over a stale one through the steal file, refuses a live holder (`Busy`). `cancelled` is polled between attempts. The holder must call `release` (or drop the guard) at its orderly end.
pub fn acquire(paths: &Paths, origin: &str, cancelled: &dyn Fn() -> bool) -> Result<Guard, Refusal> {
    use std::io::Write;
    fs::create_dir_all(&paths.directory)?;
    let own = u64::from(std::process::id());
    let start = semio_framework_process_identity::process_start(own).unwrap_or_else(wall_ms);
    let body = json!({"version": 1, "pid": own, "startMs": start, "originId": origin, "bootMs": read::boot_ms(), "hb": true}).to_string();
    for _ in 0..policy("attempts") {
        if cancelled() { return Err(Refusal::Cancelled); }
        match fs::OpenOptions::new().write(true).create_new(true).open(&paths.lock) {
            Ok(mut file) => {
                file.write_all(body.as_bytes())?;
                file.sync_all()?;
                let stop = Arc::new((Mutex::new(false), Condvar::new()));
                let (signal, path) = (stop.clone(), paths.lock.clone());
                let beat = thread::spawn(move || loop {
                    let held = signal.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
                    let (done, _) = signal.1.wait_timeout_while(held, Duration::from_millis(policy("heartbeatMilliseconds")), |done| !*done).unwrap_or_else(|poisoned| poisoned.into_inner());
                    if *done { return; }
                    drop(done);
                    if let Ok(file) = fs::OpenOptions::new().write(true).open(&path) { let _ = file.set_modified(SystemTime::now()); }
                });
                return Ok(Guard { file: paths.lock.clone(), stop, beat: Some(beat) });
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                let beat = || read::beat_pid(paths, wall_ms());
                let Some(held) = read::read_lock(&paths.lock, wall_ms(), &beat)? else { continue };
                if held.stale {
                    if !take_steal(&paths.steal)? { thread::sleep(Duration::from_millis(policy("retryMilliseconds"))); continue; }
                    if read::read_lock(&paths.lock, wall_ms(), &beat)?.is_some_and(|again| again.stale) { let _ = fs::remove_file(&paths.lock); }
                    let _ = fs::remove_file(&paths.steal);
                    continue;
                }
                if held.pid == 0 { thread::sleep(Duration::from_millis(policy("retryMilliseconds"))); continue; }
                return Err(Refusal::Busy(held.pid));
            }
            Err(error) => return Err(error.into()),
        }
    }
    Err(Refusal::Busy(0))
}

/// 🤝️ The cooperative handover of the daemon: takes the lock like `acquire`; a live holder (the previous daemon, whichever implementation) is asked once to stop through `stop` (its process id; the entry sends the termination signal the holder answers by persisting its state and releasing the lock) and the lock is retried until it is free or `deadline_milliseconds` have passed, then the holder stays (`Busy`). The lock is created exclusively, so two daemons never run at once, and a holder that was killed instead is taken over as a stale one.
pub fn hand_over(paths: &Paths, origin: &str, deadline_milliseconds: u64, cancelled: &dyn Fn() -> bool, stop: &mut dyn FnMut(u64) -> io::Result<()>) -> Result<Guard, Refusal> {
    let started = std::time::Instant::now();
    let mut asked = None;
    loop {
        match acquire(paths, origin, cancelled) {
            Err(Refusal::Busy(pid)) => {
                if pid != 0 && asked != Some(pid) { stop(pid)?; asked = Some(pid); }
                if started.elapsed() >= Duration::from_millis(deadline_milliseconds) { return Err(Refusal::Busy(pid)); }
                if cancelled() { return Err(Refusal::Cancelled); }
                thread::sleep(Duration::from_millis(policy("retryMilliseconds")));
            }
            other => return other,
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
