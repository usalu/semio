//! 💓️ The watchdog record of the service shim: when the boot program started this daemon (`SEMIO_FLEET_ENTRY=boot`) a thread writes `.cache/f/boot/beat.json` every second with the lag of the loop, and `ready.json` once the daemon runs, exactly as the TypeScript supervisor does.
//! @see ../../🛟️supervisor/🟦️.ts

use semio_framework_replica_lock::{read::boot_ms, wall_ms};
use serde_json::json;
use std::{fs, path::PathBuf, sync::{atomic::{AtomicBool, AtomicU64, Ordering}, Arc}, thread, time::Duration};

const EVERY_MILLISECONDS: u64 = 1000;

/// 🛑️ The pulse the daemon loop gives: the turn counter and the time of its last turn.
#[derive(Clone, Default)]
pub struct Pulse { turns: Arc<AtomicU64>, last: Arc<AtomicU64>, stop: Arc<AtomicBool>, running: Arc<AtomicBool>, step: Arc<std::sync::Mutex<&'static str>>, done: Arc<AtomicU64>, total: Arc<AtomicU64>, writes: Arc<AtomicU64> }

impl Pulse {
    /// 🛑️ Marks one turn of the loop at `now`.
    pub fn turn(&self, now: u64) { self.turns.fetch_add(1, Ordering::Relaxed); self.last.store(now, Ordering::Relaxed); }

    /// 🔖️ Names the step that runs now: the beat carries it, so the boot program sees a long turn that goes on from step to step.
    pub fn step(&self, step: &'static str) { if let Ok(mut held) = self.step.lock() { *held = step; } }

    /// 📈️ Sets the progress counters of the step that runs now.
    pub fn progress(&self, done: u64, total: u64) { self.done.store(done, Ordering::Relaxed); self.total.store(total, Ordering::Relaxed); }

    /// 🔢️ How many times the writer wrote `beat.json`: a count of writes, so a test waits for the next record and not for seconds.
    pub fn written(&self) -> u64 { self.writes.load(Ordering::Relaxed) }
}

/// 💓️ The running writer.
pub struct Beat { pulse: Pulse, directory: PathBuf, handle: Option<thread::JoinHandle<()>> }

fn write_atomic(file: &PathBuf, text: &str) {
    let temporary = file.with_extension(format!("{}.tmp", std::process::id()));
    if fs::write(&temporary, text).is_ok() && fs::rename(&temporary, file).is_err() { let _ = fs::remove_file(&temporary); }
}

impl Beat {
    /// 💓️ Starts the writer when the boot program started this process; `None` otherwise.
    pub fn open(environment: &dyn Fn(&str) -> Option<String>, worktree: &std::path::Path) -> Option<Self> {
        if environment("SEMIO_FLEET_ENTRY").as_deref() != Some("boot") { return None; }
        let root = environment("SEMIO_FLEET_BOOT_ROOT").map_or_else(|| worktree.to_owned(), PathBuf::from);
        let directory = root.join(".cache").join("f").join("boot");
        fs::create_dir_all(&directory).ok()?;
        let pulse = Pulse::default();
        pulse.last.store(wall_ms(), Ordering::Relaxed);
        let (base, source) = (environment("SEMIO_FLEET_BOOT_BASE").unwrap_or_default(), environment("SEMIO_FLEET_BOOT_SOURCE").unwrap_or_default());
        let (own, started) = (u64::from(std::process::id()), wall_ms());
        let start = semio_framework_process_identity::process_start(own).unwrap_or(started);
        let (file, view) = (directory.join("beat.json"), pulse.clone());
        let handle = thread::spawn(move || {
            while !view.stop.load(Ordering::Relaxed) {
                let now = wall_ms();
                let lag = now.saturating_sub(view.last.load(Ordering::Relaxed));
                let record = json!({"version": 1, "pid": own, "startMs": start, "bootMs": boot_ms(), "parent": parent_pid(), "startedMs": started, "wallMs": now, "phase": if view.running.load(Ordering::Relaxed) { "run" } else { "open" }, "base": base, "source": source, "lagMs": lag, "activity": "idle", "turns": view.turns.load(Ordering::Relaxed), "step": view.step.lock().map_or("", |held| *held), "done": view.done.load(Ordering::Relaxed), "total": view.total.load(Ordering::Relaxed)});
                write_atomic(&file, &record.to_string());
                view.writes.fetch_add(1, Ordering::Relaxed);
                thread::sleep(Duration::from_millis(EVERY_MILLISECONDS));
            }
        });
        Some(Self { pulse, directory, handle: Some(handle) })
    }

    /// 💓️ Whether the writer thread still runs.
    pub fn alive(&self) -> bool { self.handle.as_ref().is_some_and(|handle| !handle.is_finished()) }

    /// 🛑️ The pulse the loop calls once per turn.
    pub fn pulse(&self) -> Pulse { self.pulse.clone() }

    /// 🚦️ Records that the daemon runs (`waiting` when it waits for access to the worktree).
    pub fn ready(&self, waiting: bool) { self.pulse.last.store(wall_ms(), Ordering::Relaxed); self.pulse.running.store(true, Ordering::Relaxed); write_atomic(&self.directory.join("ready.json"), &json!({"pid": std::process::id(), "waiting": waiting}).to_string()); }

    /// 🛑️ Stops the writer and removes its record.
    pub fn close(&mut self) {
        self.pulse.stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.handle.take() { let _ = handle.join(); }
        let _ = fs::remove_file(self.directory.join("beat.json"));
    }
}

#[cfg(unix)]
fn parent_pid() -> u64 { unsafe extern "C" { fn getppid() -> i32; } unsafe { getppid() as u64 } }

#[cfg(not(unix))]
fn parent_pid() -> u64 { 0 }

impl Drop for Beat { fn drop(&mut self) { self.close(); } }
