//! 🔬️ The self-check of the native daemon, the twin of `selfCheckV1`: it validates every text catalogue and schema this binary embeds, then boots two daemons on scratch worktrees and a scratch store and requires a file to reach the second one. It opens neither the real store nor the real worktree and takes no part in the service entry.
//! @see ../../🛡️resilience/🟦️.ts

use super::{run, Options};
use serde_json::{json, Value};
use std::{fs, path::{Path, PathBuf}, sync::{atomic::{AtomicBool, AtomicU64, Ordering}, Arc}, thread, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};

const CATALOGUES: [(&str, &str); 3] = [("daemon", include_str!("../📖️texts/🔣️.json")), ("supervise", include_str!("../🛟️supervise/📖️texts/🔣️.json")), ("git-glue", include_str!("../🌿️git-glue/📖️texts/🔣️.json"))];
const SCHEMAS: [(&str, &str); 1] = [("daemon", include_str!("../🧬️schema/🔣️.json"))];
const ENTRY_VARIABLES: [&str; 4] = ["SEMIO_FLEET_ENTRY", "SEMIO_FLEET_ENTRY_DIR", "SEMIO_FLEET_BOOT_ROOT", "SEMIO_FLEET_RESTART"];

/// 📋️ What the check found: the members of the `SelfCheck` record.
pub struct Report { pub ok: bool, pub digest: Option<String>, pub modules: u64, pub schemas: u64, pub texts: u64, pub error: Option<String> }

impl Report {
    /// 📋️ The record as JSON.
    pub fn to_value(&self) -> Value { json!({"version": 1, "ok": self.ok, "digest": self.digest, "modules": self.modules, "schemas": self.schemas, "texts": self.texts, "error": self.error}) }
}

fn catalogue(name: &str, text: &str) -> Result<u64, String> {
    let document: Value = serde_json::from_str(text).map_err(|error| format!("{name} texts are not valid JSON: {error}"))?;
    let languages: Vec<&str> = document["languages"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    if languages.is_empty() { return Err(format!("{name} texts: languages must be a non-empty list of names")); }
    let messages = document["messages"].as_object().ok_or_else(|| format!("{name} texts have no messages"))?;
    for (key, row) in messages { for language in &languages { if row[*language].as_str().is_none_or(str::is_empty) { return Err(format!("{name} texts: {key} has no {language} text")); } } }
    Ok(1)
}

fn schema(name: &str, text: &str) -> Result<u64, String> {
    let document: Value = serde_json::from_str(text).map_err(|error| format!("{name} schema is not valid JSON: {error}"))?;
    document["definitions"].as_object().filter(|definitions| !definitions.is_empty()).map(|_| 1).ok_or_else(|| format!("{name} schema has no definitions"))
}

fn scratch(label: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("self-check-{label}-{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_nanos())));
    let _ = fs::create_dir_all(&path);
    path
}

fn identity(worktree: &Path, store: &Path, origin: &str, key: &str) -> std::io::Result<()> {
    fs::create_dir_all(worktree.join(".cache").join("f"))?;
    fs::write(worktree.join(".cache").join("f").join("machine.json"), json!({"version": 1, "originId": origin, "groupId": "check", "storeRoot": store.to_string_lossy(), "key": key}).to_string())
}

/// ⏱️ How long a daemon may take to end after its stop flag is raised.
pub const STOP_LIMIT: Duration = Duration::from_secs(60);

/// ⏱️ Joins a thread within `limit`: a thread that does not end is named by its `phase` in the error instead of being waited for forever. A panicked thread is named the same way.
pub fn join_within<T>(handle: thread::JoinHandle<T>, limit: Duration, phase: &str) -> Result<T, String> {
    let end = Instant::now() + limit;
    while !handle.is_finished() {
        if Instant::now() >= end { return Err(format!("timeout: {phase} did not end within {} s", limit.as_secs())); }
        thread::sleep(Duration::from_millis(20));
    }
    handle.join().map_err(|_| format!("{phase} panicked"))
}

/// ⏱️ Joins a daemon within `turns` loop turns of `counter` (`stopTurns` of the pace) instead of seconds of the host: a loaded host runs fewer turns a second and is given the time it needs. A thread that does not end within the turns is named by its `phase`; a counter that does not move for `stall` (a loop frozen inside one turn) is named too; `None` judges by turns alone and waits for a loop that runs no turn, which a loaded host needs and the test budget of the caller bounds.
pub fn join_within_turns<T>(handle: thread::JoinHandle<T>, turns: u64, counter: &AtomicU64, stall: Option<Duration>, phase: &str) -> Result<T, String> {
    let (start, mut seen, mut moved) = (counter.load(Ordering::Relaxed), counter.load(Ordering::Relaxed), Instant::now());
    while !handle.is_finished() {
        let now = counter.load(Ordering::Relaxed);
        if now.saturating_sub(start) > turns { return Err(format!("timeout: {phase} did not end within {turns} loop turns")); }
        if now != seen { seen = now; moved = Instant::now(); }
        else if stall.is_some_and(|stall| moved.elapsed() >= stall) { return Err(format!("timeout: {phase} did not end and no loop turn ran for {} ms", stall.map_or(0, |stall| stall.as_millis()))); }
        thread::sleep(Duration::from_millis(20));
    }
    handle.join().map_err(|_| format!("{phase} panicked"))
}

/// 🚀️ Boots two daemons on scratch directories and requires a file written on the first to arrive on the second within `limit`.
pub fn boot_proof(limit: Duration, cancelled: &dyn Fn() -> bool) -> Result<(), String> {
    for name in ENTRY_VARIABLES { std::env::remove_var(name); }
    let (store, first, second) = (scratch("store"), scratch("a"), scratch("b"));
    let result = (|| {
        identity(&first, &store, "a", "0123456789abcdef0123456789abcdef").and_then(|()| identity(&second, &store, "b", "fedcba9876543210fedcba9876543210")).map_err(|error| format!("scratch identity: {error}"))?;
        let stop = Arc::new(AtomicBool::new(false));
        let start = |root: PathBuf| { let flag = stop.clone(); thread::spawn(move || run(&Options { worktree: root, store: None, handover: false, walk_seconds: Some(1), exit_after_walk: false, sealed_only: false }, &|| flag.load(Ordering::Relaxed), &mut |_| {})) };
        let (left, right) = (start(first.clone()), start(second.clone()));
        fs::write(first.join("proof.txt"), "native daemon boot proof\n").map_err(|error| format!("scratch write: {error}"))?;
        let end = Instant::now() + limit;
        let arrived = loop {
            if fs::read_to_string(second.join("proof.txt")).is_ok_and(|text| text == "native daemon boot proof\n") { break true; }
            if cancelled() || Instant::now() >= end || left.is_finished() || right.is_finished() { break false; }
            thread::sleep(Duration::from_millis(50));
        };
        stop.store(true, Ordering::Relaxed);
        let (one, two) = (join_within(left, STOP_LIMIT, "the first daemon stopping")?, join_within(right, STOP_LIMIT, "the second daemon stopping")?);
        if let (Err(error), _) | (_, Err(error)) = (&one, &two) { return Err(format!("a daemon failed: {error}")); }
        if arrived { Ok(()) } else { Err(format!("a file did not reach the second daemon within {} s", limit.as_secs())) }
    })();
    for path in [&store, &first, &second] { let _ = fs::remove_dir_all(path); }
    result
}

/// 🔬️ The whole check; never panics, the first problem comes back in `error`.
pub fn check(boot: Duration, cancelled: &dyn Fn() -> bool) -> Report {
    let (mut texts, mut schemas) = (0, 0);
    let outcome = (|| {
        for (name, text) in CATALOGUES { texts += catalogue(name, text)?; }
        for (name, text) in SCHEMAS { schemas += schema(name, text)?; }
        boot_proof(boot, cancelled)
    })();
    match outcome { Ok(()) => Report { ok: true, digest: semio_framework_replica_native::embedded_digest(), modules: 1, schemas, texts, error: None }, Err(error) => Report { ok: false, digest: semio_framework_replica_native::embedded_digest(), modules: 1, schemas, texts, error: Some(error.chars().take(2048).collect()) } }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
