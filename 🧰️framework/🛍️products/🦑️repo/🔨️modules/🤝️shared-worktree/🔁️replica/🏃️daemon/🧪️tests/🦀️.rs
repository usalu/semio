//! 🧪️ Runs two daemons on scratch worktrees and one scratch store in this process: convergence in both directions with a delete and a symbolic link, restart on the saved state, the lock, and the mass-delete breaker.

use super::{read_machine, run, Exit, Options};
use serde_json::Value;
use std::{fs, path::{Path, PathBuf}, sync::{atomic::{AtomicBool, Ordering}, Arc, Mutex}, thread::JoinHandle, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};

/// 🚦️ Lets one test at a time run daemons: the daemons walk, watch and sweep, so parallel tests starve each other under load.
pub fn serial() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let end = Instant::now() + Duration::from_secs(1800);
    loop {
        match LOCK.try_lock() {
            Ok(guard) => return guard,
            Err(std::sync::TryLockError::Poisoned(poisoned)) => return poisoned.into_inner(),
            Err(std::sync::TryLockError::WouldBlock) => { if Instant::now() >= end { panic!("timeout: waiting for the serial daemon guard"); } std::thread::sleep(Duration::from_millis(50)); }
        }
    }
}

fn temp(label: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("daemon-{label}-{}-{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos(), { static COUNT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0); COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed) }));
    fs::create_dir_all(&path).unwrap();
    path
}

fn machine(worktree: &Path, store: &Path, origin: &str, key: &str) {
    fs::create_dir_all(worktree.join(".cache").join("f")).unwrap();
    fs::write(worktree.join(".cache").join("f").join("machine.json"), format!("{{\"version\":1,\"originId\":\"{origin}\",\"groupId\":\"g1\",\"storeRoot\":\"{}\",\"key\":\"{key}\"}}", store.display())).unwrap();
}

struct Running { stop: Arc<AtomicBool>, handle: Option<JoinHandle<Result<Exit, String>>>, events: Arc<Mutex<Vec<Value>>> }

fn start(worktree: &Path) -> Running {
    let stop = Arc::new(AtomicBool::new(false));
    let events = Arc::new(Mutex::new(Vec::new()));
    let (flag, sink, root) = (stop.clone(), events.clone(), worktree.to_owned());
    let handle = std::thread::spawn(move || run(&Options { worktree: root, store: None, handover: false, walk_seconds: Some(1), exit_after_walk: false }, &|| flag.load(Ordering::Relaxed), &mut |event| sink.lock().unwrap().push(event)));
    Running { stop, handle: Some(handle), events }
}

impl Running {
    fn finish(mut self) -> (Result<Exit, String>, Vec<Value>) {
        self.stop.store(true, Ordering::Relaxed);
        let outcome = super::selfcheck::join_within(self.handle.take().unwrap(), super::selfcheck::STOP_LIMIT, "the daemon stopping").unwrap_or_else(|message| panic!("{message}"));
        (outcome, self.events.lock().unwrap().clone())
    }
}

impl Drop for Running { fn drop(&mut self) { self.stop.store(true, Ordering::Relaxed); } }

fn until(label: &str, seconds: u64, condition: impl Fn() -> bool) {
    let end = Instant::now() + Duration::from_secs(seconds);
    while Instant::now() < end { if condition() { return; } std::thread::sleep(Duration::from_millis(50)); }
    panic!("timeout: {label}");
}

fn world() -> (PathBuf, PathBuf, PathBuf) {
    let (store, a, b) = (temp("store"), temp("a"), temp("b"));
    machine(&a, &store, "a", "0123456789abcdef0123456789abcdef");
    machine(&b, &store, "b", "fedcba9876543210fedcba9876543210");
    (store, a, b)
}

#[test]
fn two_daemons_converge_in_both_directions_with_deletes_and_links() {
    let _serial = serial();
    let (_store, a, b) = world();
    let (first, second) = (start(&a), start(&b));
    fs::create_dir_all(a.join("x")).unwrap();
    fs::write(a.join("x").join("one.txt"), "one").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink("x/one.txt", a.join("link")).unwrap();
    until("a to b", 30, || fs::read_to_string(b.join("x").join("one.txt")).is_ok_and(|text| text == "one") && fs::read_link(b.join("link")).is_ok_and(|target| target.to_string_lossy() == "x/one.txt"));
    fs::write(b.join("back.txt"), "back").unwrap();
    until("b to a", 30, || fs::read_to_string(a.join("back.txt")).is_ok_and(|text| text == "back"));
    fs::remove_file(a.join("x").join("one.txt")).unwrap();
    until("delete", 30, || !b.join("x").join("one.txt").exists() && !b.join("x").exists());
    let health: Value = serde_json::from_str(&fs::read_to_string(a.join(".cache").join("f").join("health.json")).unwrap_or_default()).unwrap_or_default();
    let status: Value = serde_json::from_str(&fs::read_to_string(a.join(".cache").join("f").join("replica-status.json")).unwrap_or_default()).unwrap_or_default();
    until("records", 20, || a.join(".cache").join("f").join("health.json").exists() && a.join(".cache").join("f").join("replica-status.json").exists());
    let _ = (health, status);
    let (outcome, events) = first.finish();
    assert_eq!(outcome, Ok(Exit::Stopped));
    assert!(events.iter().any(|event| event["event"] == "started" && event["en"].is_string() && event["de"].is_string()));
    assert_eq!(second.finish().0, Ok(Exit::Stopped));
    let health: Value = serde_json::from_str(&fs::read_to_string(a.join(".cache").join("f").join("health.json")).unwrap()).unwrap();
    assert_eq!(health["store"], "ok");
    let status: Value = serde_json::from_str(&fs::read_to_string(a.join(".cache").join("f").join("replica-status.json")).unwrap()).unwrap();
    assert_eq!(status["source"], "daemon");
    assert!(a.join(".cache").join("f").join("state.ckp").exists());
    let attest: Value = serde_json::from_str(&fs::read_to_string(_store.join("v1").join("origins").join("a").join("attest.json")).unwrap()).unwrap();
    assert_eq!(attest["publishCode"].as_u64(), Some(semio_framework_replica_tiers::current_publish_code()), "a Rust daemon attests its publish level, otherwise every receiver holds its events");
}

#[test]
fn the_tree_epoch_rises_after_a_local_write_and_after_an_applied_remote_change_and_a_stop_is_marked() {
    let _serial = serial();
    let (_store, a, b) = world();
    let epoch = |root: &Path| super::epoch::read(root);
    let (first, second) = (start(&a), start(&b));
    until("epoch of a and b", 20, || epoch(&a).is_some() && epoch(&b).is_some());
    let (before_a, before_b) = (epoch(&a).unwrap().epoch, epoch(&b).unwrap().epoch);
    fs::write(a.join("note.txt"), "note").unwrap();
    until("local write raises the epoch of a", 30, || epoch(&a).is_some_and(|record| record.epoch > before_a));
    until("remote change raises the epoch of b once applied", 30, || fs::read_to_string(b.join("note.txt")).is_ok_and(|text| text == "note") && epoch(&b).is_some_and(|record| record.epoch > before_b));
    let running = epoch(&b).unwrap();
    assert!(running.running && running.origin == "b" && running.pid == u64::from(std::process::id()));
    assert_eq!(first.finish().0, Ok(Exit::Stopped));
    assert_eq!(second.finish().0, Ok(Exit::Stopped));
    let stopped = epoch(&b).unwrap();
    assert!(!stopped.running && stopped.epoch > running.epoch);
    let again = start(&b);
    until("a restart continues the counter", 20, || epoch(&b).is_some_and(|record| record.running && record.epoch > stopped.epoch));
    assert_eq!(again.finish().0, Ok(Exit::Stopped));
}

#[test]
fn a_restart_loads_the_saved_state_and_publishes_what_changed_while_it_was_down() {
    let _serial = serial();
    let (_store, a, b) = world();
    let (first, second) = (start(&a), start(&b));
    fs::write(a.join("kept.txt"), "kept").unwrap();
    until("first copy", 30, || fs::read_to_string(b.join("kept.txt")).is_ok_and(|text| text == "kept"));
    assert_eq!(first.finish().0, Ok(Exit::Stopped));
    assert!(a.join(".cache").join("f").join("state.ckp").exists());
    fs::write(a.join("later.txt"), "later").unwrap();
    let again = start(&a);
    until("later copy", 30, || fs::read_to_string(b.join("later.txt")).is_ok_and(|text| text == "later"));
    assert_eq!(again.finish().0, Ok(Exit::Stopped));
    assert_eq!(second.finish().0, Ok(Exit::Stopped));
}

#[test]
fn a_second_daemon_on_the_same_worktree_is_refused_and_a_missing_identity_stops_the_start() {
    let _serial = serial();
    let (_store, a, _b) = world();
    let first = start(&a);
    until("lock", 20, || a.join(".cache").join("f").join("daemon.lock").exists());
    let second = start(&a);
    until("refusal", 20, || second.events.lock().unwrap().iter().any(|event| event["event"] == "blocked"));
    assert_eq!(second.finish().0, Ok(Exit::Busy));
    assert_eq!(first.finish().0, Ok(Exit::Stopped));
    let bare = temp("bare");
    assert_eq!(run(&Options { worktree: bare, store: None, handover: false, walk_seconds: None, exit_after_walk: false }, &|| true, &mut |_| {}), Ok(Exit::Refused));
    assert!(read_machine(&temp("none")).unwrap().is_none());
}

#[test]
fn a_mass_delete_pauses_until_the_operator_confirms() {
    let _serial = serial();
    let (_store, a, b) = world();
    let limit = semio_framework_replica_delete_breaker::Policy::standard().maximum_deletes as usize;
    for index in 0..limit + 5 { fs::create_dir_all(a.join("d")).unwrap(); fs::write(a.join("d").join(format!("{index}.txt")), "x").unwrap(); }
    for index in 0..limit * 2 { fs::create_dir_all(a.join("keep")).unwrap(); fs::write(a.join("keep").join(format!("{index}.txt")), "k").unwrap(); }
    let (first, second) = (start(&a), start(&b));
    until("copy", 240, || fs::read_dir(b.join("d")).is_ok_and(|list| list.count() == limit + 5) && fs::read_dir(b.join("keep")).is_ok_and(|list| list.count() == limit * 2));
    fs::rename(a.join("d"), a.parent().unwrap().join(format!("{}-gone", a.file_name().unwrap().to_string_lossy()))).unwrap();
    until("finding", 60, || fs::read_to_string(a.join(".cache").join("f").join("health.json")).is_ok_and(|text| text.contains("publish-paused")));
    assert!(b.join("d").join("0.txt").exists());
    fs::write(a.join(".cache").join("f").join("delete-breaker-confirm.json"), format!("{{\"version\":1,\"wallMs\":1,\"scope\":\"publish\",\"decision\":\"confirm\",\"count\":{}}}", limit + 5)).unwrap();
    until("quarantine on b", 120, || fs::read_to_string(b.join(".cache").join("f").join("health.json")).is_ok_and(|text| text.contains("apply-quarantined")));
    assert!(b.join("d").join("0.txt").exists());
    fs::write(b.join(".cache").join("f").join("delete-breaker-confirm.json"), format!("{{\"version\":1,\"wallMs\":1,\"scope\":\"origin\",\"origin\":\"a\",\"decision\":\"confirm\",\"count\":{}}}", limit + 5)).unwrap();
    until("delete arrives", 120, || !b.join("d").exists());
    assert_eq!(first.finish().0, Ok(Exit::Stopped));
    assert_eq!(second.finish().0, Ok(Exit::Stopped));
}

#[test]
fn a_retired_daemon_keeps_applying_what_the_fleet_publishes_and_publishes_nothing() {
    let _serial = serial();
    let (store, a, b) = world();
    let first = start(&a);
    fs::write(a.join("seed.txt"), "seed").unwrap();
    let second = start(&b);
    until("seed reaches b", 30, || fs::read_to_string(b.join("seed.txt")).is_ok_and(|text| text == "seed"));
    let record = serde_json::json!({"version": 1, "originId": "b", "by": "a", "hlc": "1700000000000-000000-a", "wallMs": 1_700_000_000_000u64, "reason": "left the fleet", "retired": true});
    semio_framework_attest::record::write_retirement(&store, &record).unwrap();
    std::thread::sleep(Duration::from_millis(2500));
    std::thread::sleep(Duration::from_millis(1500));
    fs::write(b.join("never.txt"), "never").unwrap();
    fs::write(a.join("later.txt"), "later").unwrap();
    until("retired b applies", 30, || fs::read_to_string(b.join("later.txt")).is_ok_and(|text| text == "later"));
    std::thread::sleep(Duration::from_millis(1500));
    assert!(!a.join("never.txt").exists(), "a retired daemon publishes nothing");
    assert_eq!(second.finish().0, Ok(Exit::Stopped));
    assert_eq!(first.finish().0, Ok(Exit::Stopped));
}
