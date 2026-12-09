//! 🔌️ A bounded probe of native claim-store access before journal I/O.

use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, Condvar, LazyLock, Mutex};
use std::time::{Duration, Instant};

#[path = "🗝️shared-verdict/🦀️.rs"]
pub mod shared_verdict;

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("store gate schema"));

/// ⏱️ Returns the authored upper wait bound for a Store observation.
pub fn deadline() -> Duration {
    Duration::from_millis(SCHEMA["definitions"]["Policy"]["const"]["probeDeadlineMilliseconds"].as_u64().expect("store probe deadline"))
}

#[derive(Default)]
enum ProbeState {
    #[default]
    Inspecting,
    Listing,
    Finished(&'static str),
}

#[derive(Default)]
struct Probe {
    state: Mutex<ProbeState>,
    changed: Condvar,
}

static PROBES: LazyLock<Mutex<HashMap<PathBuf, Arc<Probe>>>> = LazyLock::new(Mutex::default);

fn probe_at(root: &Path, duration: Duration, cancelled: Option<&dyn Fn() -> bool>,
            inspect: impl FnOnce(&dyn Fn()) -> &'static str + Send + 'static) -> &'static str {
    if cancelled.is_some_and(|stop| stop()) { return "stalled"; }
    let deadline = Instant::now() + duration;
    let mut active = PROBES.lock().unwrap();
    let probe = if let Some(existing) = active.get(root) {
        Arc::clone(existing)
    } else {
        let path = root.to_path_buf();
        let probe = Arc::new(Probe::default());
        let observer = Arc::clone(&probe);
        let thread = std::thread::Builder::new().name("fleet-store-probe".into()).spawn(move || {
            let listing = || { *observer.state.lock().unwrap() = ProbeState::Listing; };
            let result = inspect(&listing);
            PROBES.lock().unwrap().remove(&path);
            *observer.state.lock().unwrap() = ProbeState::Finished(result);
            observer.changed.notify_all();
        });
        if thread.is_err() { return "stalled"; }
        active.insert(root.to_path_buf(), Arc::clone(&probe));
        probe
    };
    drop(active);
    let mut state = probe.state.lock().unwrap();
    loop {
        if let ProbeState::Finished(result) = *state { return result; }
        if cancelled.is_some_and(|stop| stop()) { return "stalled"; }
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return if matches!(*state, ProbeState::Listing) { "waiting-for-consent" } else { "stalled" };
        }
        let timeout = if cancelled.is_some() { remaining.min(Duration::from_millis(25)) } else { remaining };
        state = probe.changed.wait_timeout(state, timeout).unwrap().0;
    }
}

/// 🔌️ Probes whether a Store directory answers bounded physical reads.
pub fn probe(root: &Path) -> &'static str { probe_observed(root,None) }

/// 🛑️ Shares the in-flight directory observation while each caller keeps its own deadline and shutdown signal.
pub fn probe_observed(root:&Path,cancelled:Option<&dyn Fn()->bool>)->&'static str{
    if let Some(access) = shared_verdict::read(root) { return access; }
    let access = probe_fresh(root, cancelled);
    if access != "stalled" || !cancelled.is_some_and(|stop| stop()) { shared_verdict::write(root, access); }
    access
}

fn probe_fresh(root:&Path,cancelled:Option<&dyn Fn()->bool>)->&'static str{
    let path = root.to_path_buf();
    probe_at(root, deadline(), cancelled, move |listing| {
        let denied = |error: io::Error| if error.kind() == io::ErrorKind::PermissionDenied { "denied" } else { "missing" };
        match fs::metadata(&path) {
            Ok(entry) if entry.is_dir() => (),
            Ok(_) => return "missing",
            Err(error) => return denied(error),
        }
        listing();
        match fs::read_dir(path).and_then(|mut entries| entries.next().transpose()) {
            Ok(_) => "ok",
            Err(error) => denied(error),
        }
    })
}

/// 📖️ Bounds an admitted read even if the store stops responding after its probe.
pub fn read_bounded<T: Send + 'static>(read: impl FnOnce() -> T + Send + 'static) -> Option<T> {read_observed(None,read)}

/// 🛟️ Rejects an interrupted observation without waiting for its filesystem operation to unblock.
pub fn read_observed<T:Send+'static>(cancelled:Option<&dyn Fn()->bool>,read:impl FnOnce()->T+Send+'static)->Option<T>{
    read_with_deadline(deadline(), cancelled, read).ok()
}

/// ⏳ Bounds a read-only operation and distinguishes cancellation from an unavailable store.
pub fn read_with_deadline<T: Send + 'static>(
    limit: Duration, cancelled: Option<&dyn Fn() -> bool>, read: impl FnOnce() -> T + Send + 'static,
) -> io::Result<T> {
    let stop = || cancelled.is_some_and(|check| check());
    if stop() { return Err(io::ErrorKind::Interrupted.into()); }
    let started = Instant::now();
    let (writer, reader) = mpsc::sync_channel(1);
    std::thread::Builder::new().name("repo-store-read".into()).spawn(move || {
        let _ = writer.send(read());
    })?;
    loop {
        if stop() { return Err(io::ErrorKind::Interrupted.into()); }
        let remaining = limit.saturating_sub(started.elapsed());
        if remaining.is_zero() { return Err(io::ErrorKind::TimedOut.into()); }
        let wait = if cancelled.is_some() { remaining.min(Duration::from_millis(25)) } else { remaining };
        match reader.recv_timeout(wait) {
            Ok(value) => return Ok(value),
            Err(mpsc::RecvTimeoutError::Disconnected) => return Err(io::ErrorKind::BrokenPipe.into()),
            Err(mpsc::RecvTimeoutError::Timeout) => (),
        }
    }
}

/// 📚️ Bounds each read-only planning step while a large, advancing roster can finish.
pub fn read_progressing<T: Send + 'static>(
    idle_limit: Duration, cancelled: Option<&dyn Fn() -> bool>,
    read: impl FnOnce(&(dyn Fn() -> bool + Sync)) -> T + Send + 'static,
) -> io::Result<T> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let stop = || cancelled.is_some_and(|check| check());
    if stop() { return Err(io::ErrorKind::Interrupted.into()); }
    let progress = Arc::new(AtomicUsize::new(0));
    let observed = Arc::downgrade(&progress);
    let (writer, reader) = mpsc::sync_channel(1);
    let mut last_step = Instant::now();
    std::thread::Builder::new().name("repo-store-plan".into()).spawn(move || {
        let checkpoint = || match observed.upgrade() {
            Some(counter) => { counter.fetch_add(1, Ordering::Relaxed); false }
            None => true,
        };
        let _ = writer.send(read(&checkpoint));
    })?;
    let mut previous = 0;
    loop {
        if stop() { return Err(io::ErrorKind::Interrupted.into()); }
        let count = progress.load(Ordering::Relaxed);
        if count != previous {
            last_step = Instant::now();
            previous = count;
        }
        let remaining = idle_limit.saturating_sub(last_step.elapsed());
        if remaining.is_zero() { return Err(io::ErrorKind::TimedOut.into()); }
        match reader.recv_timeout(remaining.min(Duration::from_millis(25))) {
            Ok(value) => return Ok(value),
            Err(mpsc::RecvTimeoutError::Disconnected) => return Err(io::ErrorKind::BrokenPipe.into()),
            Err(mpsc::RecvTimeoutError::Timeout) => (),
        }
    }
}

/// 🗄️ Preserves preferred store ordering while an independently validated replica can answer a stalled read.
pub fn read_preferred<T: Send + 'static>(
    primary: impl FnOnce() -> Option<T> + Send + 'static,
    secondary: Option<impl FnOnce() -> Option<T> + Send + 'static>,
    cancelled: Option<&dyn Fn() -> bool>,
) -> io::Result<Option<T>> {
    let Some(secondary) = secondary else { return read_with_deadline(deadline(), cancelled, primary); };
    let grace = Duration::from_millis(SCHEMA["definitions"]["Policy"]["const"]["secondaryReadDelayMilliseconds"].as_u64().expect("secondary read delay"));
    let stop = || cancelled.is_some_and(|check| check());
    if stop() { return Err(io::ErrorKind::Interrupted.into()); }
    let started = Instant::now();
    let (writer, reader) = mpsc::channel();
    let first = writer.clone();
    std::thread::Builder::new().name("repo-primary-store".into()).spawn(move || {
        let _ = first.send(primary());
    })?;
    let mut pending = 2;
    match reader.recv_timeout(grace) {
        Ok(Some(value)) => return Ok(Some(value)),
        Ok(None) => pending -= 1,
        Err(mpsc::RecvTimeoutError::Timeout) => (),
        Err(mpsc::RecvTimeoutError::Disconnected) => return Err(io::ErrorKind::BrokenPipe.into()),
    }
    if stop() { return Err(io::ErrorKind::Interrupted.into()); }
    std::thread::Builder::new().name("repo-secondary-store".into()).spawn(move || {
        let _ = writer.send(secondary());
    })?;
    let limit = deadline();
    while pending > 0 {
        if stop() { return Err(io::ErrorKind::Interrupted.into()); }
        let remaining = limit.saturating_sub(started.elapsed());
        if remaining.is_zero() { return Err(io::ErrorKind::TimedOut.into()); }
        let wait = if cancelled.is_some() { remaining.min(Duration::from_millis(25)) } else { remaining };
        match reader.recv_timeout(wait) {
            Ok(Some(value)) => return Ok(Some(value)),
            Ok(None) => pending -= 1,
            Err(mpsc::RecvTimeoutError::Disconnected) => return Err(io::ErrorKind::BrokenPipe.into()),
            Err(mpsc::RecvTimeoutError::Timeout) => (),
        }
    }
    Ok(None)
}

/// 🗣️ Reads the authored localized message for a skipped Store observation.
pub fn skip_text(access: &str, language: &str) -> Option<&'static str> {
    SCHEMA["definitions"]["Texts"]["const"][language][access].as_str()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stalled_plans_abandon_their_next_step() {
        let cases: Value = serde_json::from_str(include_str!("🧪️tests/plan.json")).unwrap();
        for row in cases.as_array().unwrap() {
            let (release, stalled) = mpsc::channel::<()>();
            let (seen, abandoned) = mpsc::channel();
            let advances = row["advances"].as_u64().unwrap();
            let blocked = row["blocked"].as_bool().unwrap();
            let limit = Duration::from_millis(100);
            let result = read_progressing(limit, None, move |checkpoint| {
                for _ in 0..advances {
                    std::thread::sleep(Duration::from_millis(30));
                    assert!(!checkpoint());
                }
                if blocked {
                    stalled.recv().unwrap();
                    seen.send(checkpoint()).unwrap();
                }
            });
            assert_eq!(result.is_ok(), row["completed"].as_bool().unwrap());
            if blocked {
                assert_eq!(result.unwrap_err().kind(), io::ErrorKind::TimedOut);
                release.send(()).unwrap();
                assert!(abandoned.recv_timeout(Duration::from_secs(2)).unwrap());
            }
        }
    }

    #[test]
    fn replica_selection_matches_the_neutral_store_cases() {
        let cases: Value = serde_json::from_str(include_str!("🧪️tests/replicas.json")).unwrap();
        for row in cases.as_array().unwrap() {
            let (release, stalled) = mpsc::channel::<()>();
            let primary = row["primary"].as_str().unwrap().to_owned();
            let secondary = row["secondary"] == "ready";
            let observed = read_preferred(move || {
                if primary == "stalled" { let _ = stalled.recv(); }
                (primary == "ready").then_some("primary")
            }, Some(move || secondary.then_some("secondary")), None).unwrap();
            drop(release);
            assert_eq!(observed, row["selected"].as_str());
        }
    }

    #[test]
    fn cancelled_observations_return_before_a_stalled_filesystem(){
        let (started, observed) = mpsc::channel();
        assert!(read_observed(Some(&|| true), move || started.send(())).is_none());
        assert_eq!(observed.recv(), Err(mpsc::RecvError));
        let (done,hold)=mpsc::channel::<()>();
        let start=Instant::now();
        let cancel=||start.elapsed()>Duration::from_millis(40);
        assert!(read_observed(Some(&cancel),move||hold.recv().is_ok()).is_none());
        assert!(start.elapsed()<Duration::from_secs(2));
        done.send(()).unwrap();
    }

    #[test]
    fn one_blocked_store_probe_is_shared_until_its_physical_read_ends() {
        let root = Path::new("shared-probe-fixture");
        let corpus: Value = serde_json::from_str(include_str!("🔌️probe/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        let blocked = corpus["concurrent"]["blocked"].as_str().unwrap();
        let (release, wait) = mpsc::channel::<()>();
        let (finished, observed) = mpsc::channel::<()>();
        let deadline = Duration::from_millis(150);
        assert_eq!(probe_at(root, deadline, None, move |listing| {
            listing();
            let _ = wait.recv();
            let _ = finished.send(());
            "missing"
        }), blocked);
        assert_eq!(probe_at(root, deadline, None, |_| "denied"), blocked);
        let start = Instant::now();
        let stop = || start.elapsed() >= Duration::from_millis(25);
        assert_eq!(probe_at(root, Duration::from_secs(3), Some(&stop), |_| "denied"), "stalled");
        assert!(start.elapsed() < Duration::from_secs(2));
        release.send(()).unwrap();
        observed.recv_timeout(Duration::from_secs(2)).unwrap();
        for _ in 0..100 {
            if probe_at(root, deadline, None, |_| "ok") == corpus["concurrent"]["recovered"].as_str().unwrap() { return; }
            std::thread::yield_now();
        }
        panic!("completed store probe did not release its slot");
    }

    #[test]
    fn bounded_store_probe_distinguishes_stalled_stat_from_stalled_listing() {
        for (echo, expected) in [(false, "stalled"), (true, "waiting-for-consent")] {
            let (done, hold) = mpsc::channel();
            assert_eq!(probe_at(Path::new(expected), Duration::from_millis(100), None, move |listing| {
                if echo { listing(); }
                let _ = hold.recv();
                "ok"
            }), expected);
            done.send(()).unwrap();
        }
    }
}
