//! 🧪️ Runs two daemons on scratch worktrees and one scratch store in this process: convergence in both directions with a delete and a symbolic link, restart on the saved state, the lock, and the mass-delete breaker.

use super::{attest_gap_of, pace, read_machine, run, Exit, Options, TURNS};
use semio_framework_replica_engine_refresh::{follow::Follow, publish::Publish};
use serde_json::Value;
use std::{fs, path::{Path, PathBuf}, sync::{atomic::{AtomicBool, Ordering}, Arc, Mutex}, thread::JoinHandle, time::{Duration, SystemTime, UNIX_EPOCH}};

/// 🚦️ Lets one test at a time run daemons: the daemons walk, watch and sweep, so parallel tests starve each other under load.
pub fn serial() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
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

pub struct Running { stop: Arc<AtomicBool>, handle: Option<JoinHandle<Result<Exit, String>>>, events: Arc<Mutex<Vec<Value>>> }

pub fn start(worktree: &Path) -> Running { start_walking(worktree, 1) }

pub fn start_walking(worktree: &Path, walk_seconds: u64) -> Running {
    let stop = Arc::new(AtomicBool::new(false));
    let events = Arc::new(Mutex::new(Vec::new()));
    let (flag, sink, root) = (stop.clone(), events.clone(), worktree.to_owned());
    let handle = std::thread::spawn(move || run(&Options { worktree: root, store: None, handover: false, walk_seconds: Some(walk_seconds), exit_after_walk: false, sealed_only: false }, &|| flag.load(Ordering::Relaxed), &mut |event| sink.lock().unwrap().push(event)));
    Running { stop, handle: Some(handle), events }
}

impl Running {
    pub fn finish(mut self) -> (Result<Exit, String>, Vec<Value>) {
        self.stop.store(true, Ordering::Relaxed);
        let outcome = super::selfcheck::join_within_turns(self.handle.take().unwrap(), pace("stopTurns"), &TURNS, None, "the daemon stopping").unwrap_or_else(|message| panic!("{message}"));
        (outcome, self.events.lock().unwrap().clone())
    }

    fn alive(&self) -> bool { self.handle.as_ref().is_some_and(|handle| !handle.is_finished()) }

    fn saw(&self, event: &str) -> bool { self.events.lock().unwrap().iter().any(|line| line["event"] == event) }

    fn saw_retirement(&self) -> bool { self.events.lock().unwrap().iter().any(|line| line["event"] == "retired" && line["en"].as_str().is_some_and(|text| text.contains("is retired"))) }
}

impl Drop for Running { fn drop(&mut self) { self.stop.store(true, Ordering::Relaxed); } }

/// ⏱️ Waits until `condition` holds, bounded by wall time (`turns / 50` seconds, at least 30 s): the loop turns are shared with the scratch daemons of the other tests of this process and slow down with the load of the host, so they bound nothing; a failure names the events the daemons said.
pub fn until(label: &str, turns: u64, daemons: &[&Running], mut condition: impl FnMut() -> bool) {
    let (limit, began) = (Duration::from_secs((turns / 50).max(30)), std::time::Instant::now());
    loop {
        if condition() { return; }
        assert!(daemons.iter().all(|daemon| daemon.alive()), "a daemon ended while waiting for {label}");
        assert!(began.elapsed() < limit, "no result within {} s: {label}; events: {:?}", limit.as_secs(), daemons.iter().map(|daemon| { let mut said: Vec<String> = daemon.events.lock().unwrap().iter().filter(|line| line["event"] != "scan").map(|line| format!("{}: {}", line["event"].as_str().unwrap_or(""), line["en"].as_str().unwrap_or(""))).collect(); said.dedup(); said }).collect::<Vec<_>>());
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// ⏱️ Lets the loops of the daemons run `turns` more turns, at most 30 s of wall time: the wait of a test that has to show that something does not happen.
pub fn after_turns(turns: u64, daemons: &[&Running]) {
    let (end, began) = (TURNS.load(Ordering::Relaxed) + turns, std::time::Instant::now());
    while TURNS.load(Ordering::Relaxed) < end && began.elapsed() < Duration::from_secs(30) { assert!(daemons.iter().all(|daemon| daemon.alive()), "a daemon ended while the test waited for {turns} loop turns"); std::thread::sleep(Duration::from_millis(20)); }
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
    until("a to b", 3000, &[&first, &second], || fs::read_to_string(b.join("x").join("one.txt")).is_ok_and(|text| text == "one") && fs::read_link(b.join("link")).is_ok_and(|target| target.to_string_lossy() == "x/one.txt"));
    fs::write(b.join("back.txt"), "back").unwrap();
    until("b to a", 3000, &[&first, &second], || fs::read_to_string(a.join("back.txt")).is_ok_and(|text| text == "back"));
    fs::remove_file(a.join("x").join("one.txt")).unwrap();
    until("delete", 3000, &[&first, &second], || !b.join("x").join("one.txt").exists() && !b.join("x").exists());
    let health: Value = serde_json::from_str(&fs::read_to_string(a.join(".cache").join("f").join("health.json")).unwrap_or_default()).unwrap_or_default();
    let status: Value = serde_json::from_str(&fs::read_to_string(a.join(".cache").join("f").join("replica-status.json")).unwrap_or_default()).unwrap_or_default();
    until("records", 2000, &[&first, &second], || a.join(".cache").join("f").join("health.json").exists() && a.join(".cache").join("f").join("replica-status.json").exists());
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
    assert!(semio_framework_attest::record::valid_attestation(&attest), "the attestation the daemon wrote is closed under the attestation schema");
    let refused = |list: &Value| list.as_array().is_some_and(|items| items.iter().any(|item| item["kind"] == "attest-refused"));
    assert!(!refused(&attest["failures"]) && !refused(&attest["faults"]), "the daemon never fell back to the plain attestation");
    assert!(attest["driftAudit"].as_object().is_none_or(|audit| audit.values().all(|value| !value.is_null())), "no member of the drift audit is null");
}

#[test]
fn the_tree_epoch_rises_after_a_local_write_and_after_an_applied_remote_change_and_a_stop_is_marked() {
    let _serial = serial();
    let (_store, a, b) = world();
    let epoch = |root: &Path| super::epoch::read(root);
    let (first, second) = (start(&a), start(&b));
    until("epoch of a and b", 2000, &[&first, &second], || epoch(&a).is_some() && epoch(&b).is_some());
    let (before_a, before_b) = (epoch(&a).unwrap().epoch, epoch(&b).unwrap().epoch);
    fs::write(a.join("note.txt"), "note").unwrap();
    until("local write raises the epoch of a", 3000, &[&first, &second], || epoch(&a).is_some_and(|record| record.epoch > before_a));
    until("remote change raises the epoch of b once applied", 3000, &[&first, &second], || fs::read_to_string(b.join("note.txt")).is_ok_and(|text| text == "note") && epoch(&b).is_some_and(|record| record.epoch > before_b));
    let running = epoch(&b).unwrap();
    assert!(running.running && running.origin == "b" && running.pid == u64::from(std::process::id()));
    assert_eq!(first.finish().0, Ok(Exit::Stopped));
    assert_eq!(second.finish().0, Ok(Exit::Stopped));
    let stopped = epoch(&b).unwrap();
    assert!(!stopped.running && stopped.epoch > running.epoch);
    let again = start(&b);
    until("a restart continues the counter", 2000, &[&again], || epoch(&b).is_some_and(|record| record.running && record.epoch > stopped.epoch));
    assert_eq!(again.finish().0, Ok(Exit::Stopped));
}

#[test]
fn a_restart_loads_the_saved_state_and_publishes_what_changed_while_it_was_down() {
    let _serial = serial();
    let (_store, a, b) = world();
    let (first, second) = (start(&a), start(&b));
    fs::write(a.join("kept.txt"), "kept").unwrap();
    until("first copy", 3000, &[&first, &second], || fs::read_to_string(b.join("kept.txt")).is_ok_and(|text| text == "kept"));
    assert_eq!(first.finish().0, Ok(Exit::Stopped));
    assert!(a.join(".cache").join("f").join("state.ckp").exists());
    fs::write(a.join("later.txt"), "later").unwrap();
    let again = start(&a);
    until("later copy", 3000, &[&again, &second], || fs::read_to_string(b.join("later.txt")).is_ok_and(|text| text == "later"));
    assert_eq!(again.finish().0, Ok(Exit::Stopped));
    assert_eq!(second.finish().0, Ok(Exit::Stopped));
}

#[test]
fn a_second_daemon_on_the_same_worktree_is_refused_and_a_missing_identity_stops_the_start() {
    let _serial = serial();
    let (_store, a, _b) = world();
    let first = start(&a);
    until("lock", 2000, &[&first], || a.join(".cache").join("f").join("daemon.lock").exists());
    let second = start(&a);
    until("refusal", 2000, &[&first], || second.saw("blocked"));
    assert_eq!(second.finish().0, Ok(Exit::Busy));
    assert_eq!(first.finish().0, Ok(Exit::Stopped));
    let bare = temp("bare");
    assert_eq!(run(&Options { worktree: bare, store: None, handover: false, walk_seconds: None, exit_after_walk: false, sealed_only: false }, &|| true, &mut |_| {}), Ok(Exit::Refused));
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
    until("copy", 24000, &[&first, &second], || fs::read_dir(b.join("d")).is_ok_and(|list| list.count() == limit + 5) && fs::read_dir(b.join("keep")).is_ok_and(|list| list.count() == limit * 2));
    fs::rename(a.join("d"), a.parent().unwrap().join(format!("{}-gone", a.file_name().unwrap().to_string_lossy()))).unwrap();
    until("finding", 6000, &[&first, &second], || fs::read_to_string(a.join(".cache").join("f").join("health.json")).is_ok_and(|text| text.contains("publish-paused")));
    assert!(b.join("d").join("0.txt").exists());
    fs::write(a.join(".cache").join("f").join("delete-breaker-confirm.json"), format!("{{\"version\":1,\"wallMs\":1,\"scope\":\"publish\",\"decision\":\"confirm\",\"count\":{}}}", limit + 5)).unwrap();
    until("quarantine on b", 12000, &[&first, &second], || fs::read_to_string(b.join(".cache").join("f").join("health.json")).is_ok_and(|text| text.contains("apply-quarantined")));
    assert!(fs::read_dir(b.join("d")).unwrap().count() >= 5, "the deletes above the limit of a burst are held back: at most {limit} applied before the breaker tripped");
    fs::write(b.join(".cache").join("f").join("delete-breaker-confirm.json"), format!("{{\"version\":1,\"wallMs\":1,\"scope\":\"origin\",\"origin\":\"a\",\"decision\":\"confirm\",\"count\":{}}}", limit + 5)).unwrap();
    until("delete arrives", 12000, &[&first, &second], || !b.join("d").exists());
    assert_eq!(first.finish().0, Ok(Exit::Stopped));
    assert_eq!(second.finish().0, Ok(Exit::Stopped));
}

#[test]
fn the_delete_count_runs_over_turns_and_restarts_so_that_slices_stay_under_the_limit_only_once() {
    let _serial = serial();
    let (_store, a, b) = world();
    let limit = semio_framework_replica_delete_breaker::Policy::standard().maximum_deletes as usize;
    let slice = limit / 2 + 1;
    fs::create_dir_all(a.join("keep")).unwrap();
    for index in 0..limit * 4 { fs::write(a.join("keep").join(format!("{index}.txt")), "k").unwrap(); }
    for name in ["one", "two"] { for index in 0..slice { fs::write(a.join("keep").join(format!("{name}-{index}.txt")), "x").unwrap(); } }
    let left = |name: &str| fs::read_dir(b.join("keep")).map_or(0, |list| list.filter(|entry| entry.as_ref().is_ok_and(|entry| entry.file_name().to_string_lossy().starts_with(name))).count());
    let (first, second) = (start(&a), start(&b));
    until("copy", 48000, &[&first, &second], || fs::read_dir(b.join("keep")).is_ok_and(|list| list.count() == limit * 4 + slice * 2));
    for index in 0..slice { fs::remove_file(a.join("keep").join(format!("one-{index}.txt"))).unwrap(); }
    until("first slice", 12000, &[&first, &second], || left("one-") == 0);
    assert_eq!(first.finish().0, Ok(Exit::Stopped));
    for index in 0..slice { fs::remove_file(a.join("keep").join(format!("two-{index}.txt"))).unwrap(); }
    let first = start(&a);
    until("finding", 12000, &[&first, &second], || fs::read_to_string(a.join(".cache").join("f").join("health.json")).is_ok_and(|text| text.contains("publish-paused")));
    assert_eq!(left("two-"), slice, "the second slice after a restart is held whole");
    assert_eq!(first.finish().0, Ok(Exit::Stopped));
    assert_eq!(second.finish().0, Ok(Exit::Stopped));
}

#[test]
fn a_retired_daemon_keeps_applying_what_the_fleet_publishes_and_publishes_only_new_paths() {
    let _serial = serial();
    let (store, a, b) = world();
    let first = start(&a);
    fs::write(a.join("seed.txt"), "seed").unwrap();
    let second = start(&b);
    until("seed reaches b", 3000, &[&first, &second], || fs::read_to_string(b.join("seed.txt")).is_ok_and(|text| text == "seed"));
    let record = serde_json::json!({"version": 1, "originId": "b", "by": "a", "hlc": "1700000000000-000000-a", "wallMs": 1_700_000_000_000u64, "reason": "left the fleet", "retired": true});
    semio_framework_attest::record::write_retirement(&store, &record).unwrap();
    until("b reads its retirement", 3000, &[&first, &second], || second.saw_retirement());
    fs::write(b.join("seed.txt"), "modified while retired").unwrap();
    fs::write(b.join("fresh.txt"), "new while retired").unwrap();
    fs::write(a.join("later.txt"), "later").unwrap();
    until("retired b applies", 3000, &[&first, &second], || fs::read_to_string(b.join("later.txt")).is_ok_and(|text| text == "later"));
    until("the first put of a new path of the retired b reaches a", 6000, &[&first, &second], || fs::read_to_string(a.join("fresh.txt")).is_ok_and(|text| text == "new while retired"));
    after_turns(60, &[&first, &second]);
    assert_eq!(fs::read_to_string(a.join("seed.txt")).unwrap(), "seed", "a retired daemon publishes no modification");
    assert_eq!(second.finish().0, Ok(Exit::Stopped));
    assert_eq!(first.finish().0, Ok(Exit::Stopped));
}

#[test]
fn a_daemon_that_ends_within_the_stop_turns_is_joined_and_one_that_does_not_is_named_by_turns() {
    use super::selfcheck::join_within_turns;
    use std::sync::atomic::AtomicU64;
    let counter = Arc::new(AtomicU64::new(0));
    let driver = |counter: Arc<AtomicU64>, turns: u64| std::thread::spawn(move || { for _ in 0..turns { std::thread::sleep(Duration::from_millis(5)); counter.fetch_add(1, Ordering::Relaxed); } });
    let quick = { let counter = counter.clone(); std::thread::spawn(move || { while counter.load(Ordering::Relaxed) < 3 { std::thread::sleep(Duration::from_millis(2)); } 7 }) };
    let pump = driver(counter.clone(), 40);
    assert_eq!(join_within_turns(quick, 10, &counter, Some(Duration::from_secs(5)), "the quick daemon"), Ok(7));
    let _ = pump.join();
    let stuck = { let release = Arc::new(AtomicBool::new(false)); let flag = release.clone(); (std::thread::spawn(move || { while !flag.load(Ordering::Relaxed) { std::thread::sleep(Duration::from_millis(2)); } }), release) };
    let pump = driver(counter.clone(), 40);
    let error = join_within_turns(stuck.0, 10, &counter, Some(Duration::from_secs(5)), "the stuck daemon").unwrap_err();
    stuck.1.store(true, Ordering::Relaxed);
    assert!(error.contains("the stuck daemon") && error.contains("10 loop turns"), "{error}");
    let _ = pump.join();
    let still = { let release = Arc::new(AtomicBool::new(false)); let flag = release.clone(); (std::thread::spawn(move || { while !flag.load(Ordering::Relaxed) { std::thread::sleep(Duration::from_millis(2)); } }), release) };
    let error = join_within_turns(still.0, 10, &counter, Some(Duration::from_millis(150)), "the frozen daemon").unwrap_err();
    still.1.store(true, Ordering::Relaxed);
    assert!(error.contains("the frozen daemon") && error.contains("no loop turn"), "{error}");
    let slow = std::thread::spawn(|| { std::thread::sleep(Duration::from_millis(400)); 9 });
    assert_eq!(join_within_turns(slow, 10, &counter, None, "the slow daemon"), Ok(9), "without a stall guard a daemon that makes no turn is waited for, however long the host takes");
    assert_eq!(pace("stopTurns"), 16);
}

#[test]
fn the_follow_slice_grows_with_the_backlog_and_returns_when_it_is_small() {
    use super::follow_slice_milliseconds;
    for (queued, expected) in [(0usize, 500u64), (1999, 500), (2000, 4000), (323_000, 4000)] { assert_eq!(follow_slice_milliseconds(queued, false), expected, "queued {queued}"); }
}

#[test]
fn a_working_turn_is_not_a_gap() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("turn-gap.json")).unwrap();
    for row in vectors.as_array().unwrap() { assert_eq!(super::turn_gap(row["wallMs"].as_u64().unwrap(), row["workedMs"].as_u64().unwrap()), row["gapMs"].as_u64().unwrap(), "{row}"); }
}

#[test]
fn the_resume_vectors_hold_for_the_daemon() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("resume.json")).unwrap();
    for row in vectors.as_array().unwrap() { assert_eq!(super::resumes(row["wasWorking"].as_bool().unwrap(), row["working"].as_bool().unwrap(), row["gapMs"].as_u64().unwrap(), row["gapLimitMs"].as_u64().unwrap()), row["resumed"].as_bool().unwrap(), "{row}"); }
    assert!(pace("resumeGapMilliseconds") > pace("slowTurnMilliseconds") && pace("resumeGapMilliseconds") < pace("stallMilliseconds"));
}

#[test]
fn the_publish_window_vectors_hold_for_the_daemon() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("publish-window.json")).unwrap();
    let number = |row: &serde_json::Value, key: &str| row[key].as_u64().unwrap();
    for row in vectors["windows"].as_array().unwrap() {
        let list = |key: &str| row[key].as_array().unwrap().iter().map(|path| path.as_str().unwrap().to_owned()).collect::<Vec<_>>();
        let mut after = row["after"].as_str().unwrap().to_owned();
        assert_eq!(super::publish_window(&list("pending").into_iter().collect(), &mut after, number(row, "limit") as usize, &|path| list("gone").iter().any(|gone| gone == path)), list("window"), "{row}");
        assert_eq!(after, list("window").iter().rfind(|path| !list("gone").contains(path)).cloned().unwrap_or_else(|| row["after"].as_str().unwrap().to_owned()), "{row}");
    }
    for row in vectors["budgets"].as_array().unwrap() { assert_eq!(super::follow_budget(number(row, "base"), number(row, "published"), number(row, "cap")), number(row, "budget"), "{row}"); }
}

#[test]
fn a_replica_that_publishes_nothing_says_why() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("publish-blocked.json")).unwrap();
    for row in vectors.as_array().unwrap() {
        let number = |key: &str| row[key].as_u64().unwrap();
        assert_eq!(super::publish_blocked_reason(row["ground"].as_str().unwrap(), number("waiting") as usize, number("quiet"), pace("publishQuietMilliseconds")), row["reason"].as_str(), "{row}");
    }
}

#[test]
fn the_drain_policy_vectors_hold_for_the_daemon() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("drain-policy.json")).unwrap();
    let flag = |row: &serde_json::Value, key: &str| row[key].as_bool().unwrap();
    let number = |row: &serde_json::Value, key: &str| row[key].as_u64().unwrap();
    for row in vectors["drains"].as_array().unwrap() { assert_eq!(super::drains(flag(row, "receiveOnly"), flag(row, "rebasing"), number(row, "queued") as usize), flag(row, "expected"), "{row}"); }
    for row in vectors["slices"].as_array().unwrap() { assert_eq!(super::follow_slice_milliseconds(number(row, "queued") as usize, flag(row, "draining")), number(row, "expected"), "{row}"); }
    for row in vectors["publish"].as_array().unwrap() { assert_eq!(super::publish_skipped(flag(row, "receiveOnly"), number(row, "queued") as usize, flag(row, "compareOpen")), flag(row, "expected"), "{row}"); }
    for row in vectors["duties"].as_array().unwrap() { assert_eq!(super::duty_due(flag(row, "draining"), number(row, "now"), number(row, "last")), flag(row, "expected"), "{row}"); }
    for row in vectors["gitGaps"].as_array().unwrap() { assert_eq!(super::git_gap(number(row, "cost"), number(row, "dutyPercent"), number(row, "maximum")), number(row, "expected"), "{row}"); }
    assert_eq!((pace("gitDutyPercent"), pace("gitMaximumGapMilliseconds")), (10, 120000));
    assert_eq!((pace("catchUpQueue"), pace("drainFollowSliceMilliseconds"), pace("drainDutyMilliseconds")), (2000, 20000, 30000));
    assert!(pace("drainDutyMilliseconds") < pace("stallMilliseconds") && pace("drainFollowSliceMilliseconds") < pace("healthMilliseconds") * 6);
}

#[test]
fn an_unreachable_store_keeps_the_last_retirement_view() {
    assert_eq!(super::retired_view(false, || true, Some(true)), Some(true), "a store blip must not unretire");
    assert_eq!(super::retired_view(false, || false, Some(false)), Some(false));
    assert_eq!(super::retired_view(false, || true, None), None, "an unread view stays unread without a store");
    assert_eq!(super::retired_view(true, || true, Some(false)), Some(true));
    assert_eq!(super::retired_view(true, || false, Some(true)), Some(false), "a lift read while the store answers is taken");
}

#[test]
fn continuous_events_cannot_postpone_a_pending_flush() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("flush-deadlines.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let number = |name| row[name].as_u64().unwrap();
        assert_eq!(super::flush_deadline(number("queued") as usize, number("added") as usize, number("now"), number("deadline"), number("delay")), number("expected"));
    }
}

#[test]
fn pending_paths_coalesce_while_repeated_events_refresh_hot_paths() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("pending-paths.json")).unwrap();
    let (mut pending, mut hot) = (std::collections::BTreeSet::new(), std::collections::BTreeMap::new());
    for row in rows.as_array().unwrap() {
        let paths = row["events"].as_array().unwrap();
        let events = super::record_pending_paths(paths.iter().map(|path| path.as_str().unwrap().to_owned()), &mut pending, &mut hot, row["now"].as_u64().unwrap());
        assert_eq!(events, paths.len());
        assert_eq!(serde_json::json!(pending), row["pending"]);
        assert_eq!(serde_json::json!(hot), row["hot"]);
    }
}

#[test]
fn a_retired_daemon_flushes_nothing_when_it_restarts() {
    assert!(super::flushes_on_restart(true, true, Some(false)));
    assert!(!super::flushes_on_restart(true, true, Some(true)), "a retired origin must not republish its stale tree on restart");
    assert!(!super::flushes_on_restart(true, false, Some(false)));
    assert!(!super::flushes_on_restart(false, true, Some(false)));
    assert!(!super::flushes_on_restart(true, true, None), "an unread retirement state must not republish");
    assert!(super::retirement_allows_work(true, true, Some(false), false));
    assert!(!super::retirement_allows_work(true, true, None, false));
    assert!(!super::retirement_allows_work(true, true, Some(false), true), "a latched retirement stops work until the read clears it");
}

#[test]
fn a_pause_that_cannot_be_read_or_understood_is_a_pause_and_only_a_missing_file_means_sync_is_on() {
    for row in serde_json::from_str::<Value>(include_str!("../../🧪️tests/🧫️fixtures/🔇️sync-switch.json")).unwrap().as_array().unwrap() {
        let tree = std::env::temp_dir().join(format!("sync-switch-{}-{}", std::process::id(), row["name"].as_str().unwrap().len()));
        let file = tree.join(".cache").join("f").join("sync.json");
        let _ = fs::remove_dir_all(&tree);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        match row["file"].as_str().unwrap() { "text" => fs::write(&file, row["text"].as_str().unwrap()).unwrap(), "directory" => fs::create_dir(&file).unwrap(), _ => {} }
        assert_eq!(super::sync_on(&tree), row["enabled"].as_bool().unwrap(), "{}", row["name"]);
        let _ = fs::remove_dir_all(&tree);
    }
}

#[test]
fn a_daemon_whose_sync_is_switched_off_or_whose_store_is_gone_names_it_as_the_stage_it_waits_in() {
    let _serial = serial();
    let (store, a, _b) = world();
    let first = start(&a);
    until("the loop runs", 3000, &[&first], || semio_framework_attest::record::read_activity(&store, "a").is_some_and(|activity| activity["stage"] == "pause"));
    fs::create_dir_all(a.join(".cache").join("f")).unwrap();
    fs::write(a.join(".cache").join("f").join("sync.json"), r#"{"version":1,"enabled":false}"#).unwrap();
    until("the paused loop names its stage", 3000, &[&first], || semio_framework_attest::record::read_activity(&store, "a").is_some_and(|activity| activity["stage"] == "sync-paused"));
    fs::remove_file(a.join(".cache").join("f").join("sync.json")).unwrap();
    until("the stage is the pause again once sync is on", 3000, &[&first], || semio_framework_attest::record::read_activity(&store, "a").is_some_and(|activity| activity["stage"] == "pause"));
    let _ = first.finish();
}

fn attested_at(store: &Path, origin: &str) -> Option<u64> {
    semio_framework_attest::record::read_attestation(store, origin).and_then(|record| record["wallMs"].as_u64())
}

#[test]
fn a_retired_daemon_with_a_large_queue_and_an_idle_retired_daemon_attest_again_and_again() {
    let _serial = serial();
    let (store, a, b) = world();
    let first = start(&a);
    fs::write(a.join("seed.txt"), "seed").unwrap();
    let second = start(&b);
    until("seed reaches b", 3000, &[&first, &second], || fs::read_to_string(b.join("seed.txt")).is_ok_and(|text| text == "seed"));
    let record = serde_json::json!({"version": 1, "originId": "b", "by": "a", "hlc": "1700000000000-000000-a", "wallMs": 1_700_000_000_000u64, "reason": "left the fleet", "retired": true});
    semio_framework_attest::record::write_retirement(&store, &record).unwrap();
    until("b reads its retirement", 3000, &[&first, &second], || second.saw_retirement());
    for index in 0..4000 { let directory = a.join("bulk").join(format!("d{}", index % 40)); fs::create_dir_all(&directory).unwrap(); fs::write(directory.join(format!("f{index}.txt")), format!("content {index}")).unwrap(); }
    let mut stamps: Vec<u64> = Vec::new();
    let mut turn_marks: Vec<u64> = Vec::new();
    until("seven attestations of the retired daemon while its queue is applied", 20_000, &[&first, &second], || {
        let now = attested_at(&store, "b").unwrap_or(0);
        if now != 0 && stamps.last() != Some(&now) { stamps.push(now); turn_marks.push(TURNS.load(Ordering::Relaxed)); }
        stamps.len() > 7
    });
    let longest = turn_marks.windows(2).map(|pair| pair[1].saturating_sub(pair[0])).max().unwrap_or(0);
    let longest_ms = stamps.windows(2).map(|pair| pair[1].saturating_sub(pair[0])).max().unwrap_or(0);
    println!("ATTEST longest gap {longest} loop turns, {longest_ms} ms");
    let queue = semio_framework_attest::record::read_attestation(&store, "b").map(|record| record["queue"]["incoming"].clone());
    assert!(semio_framework_attest::record::read_attestation(&store, "b").is_some_and(|record| record.get("activity").is_none()), "the attestation stays the closed record older daemons read");
    let activity = semio_framework_attest::record::read_activity(&store, "b").unwrap_or_default();
    let _ = (second.finish(), first.finish());
    assert!(activity["stage"].is_string() && activity["startedMs"].as_u64().is_some_and(|started| started > 0) && activity["stages"].is_object(), "the attestation states what the loop does: {activity}");
    assert!(longest < 600, "the retired daemon attested {} times; the longest silence between two attestations was {longest} loop turns, {longest_ms} ms (queue {queue:?})", stamps.len());
}

#[test]
fn the_attestation_keeps_coming_while_no_turn_of_the_loop_runs_and_states_the_stage_that_stands_still() {
    let _serial = serial();
    let (store, a, _b) = world();
    let settings = semio_framework_replica_engine_base::Settings { worktree: a.clone(), store: store.clone(), origin: "a".into(), group: "g1".into(), key: None, modeless: false, now: std::rc::Rc::new(semio_framework_replica_lock::wall_ms), kill: None };
    let replica = semio_framework_replica_engine::Replica::open(settings).unwrap();
    let phase = Arc::new(super::Phase::new());
    phase.enter(4);
    let mut fleet = super::fleet::Fleet::open(&replica, None, phase.clone(), Arc::new(AtomicBool::new(false)));
    let mut first = 0u64;
    for _ in 0..5000 { if first != 0 { break; } fleet.tick(&replica, semio_framework_replica_lock::wall_ms(), true, 0); first = attested_at(&store, "a").unwrap_or(0); std::thread::sleep(Duration::from_millis(20)); }
    assert!(first > 0, "the first attestation");
    let seen = fleet.rounds();
    let mut second = false;
    while !second && fleet.rounds() < seen + 40 { second = attested_at(&store, "a").is_some_and(|at| at > first); std::thread::sleep(Duration::from_millis(20)); }
    assert!(second, "a second attestation without any further tick of the loop within 40 rounds of the duties");
    assert!(semio_framework_attest::record::read_attestation(&store, "a").is_some_and(|record| record.get("activity").is_none()));
    let activity = semio_framework_attest::record::read_activity(&store, "a").unwrap();
    assert_eq!(activity["stage"], "follow", "the stage that stands still is named: {activity}");
    assert!(activity["wallMs"].as_u64() > activity["sinceMs"].as_u64(), "a stage that stands still ages in the record: {activity}");
    let limit = fleet.rounds() + 40;
    let mut syncing = true;
    while syncing && fleet.rounds() < limit { syncing = semio_framework_attest::record::read_attestation(&store, "a").map_or(true, |record| record["sync"] != false); std::thread::sleep(Duration::from_millis(20)); }
    assert!(!syncing, "a loop that ends no turn is attested as not syncing within 40 rounds of the duties");
    fleet.close();
}

#[test]
fn the_activity_record_exists_before_the_state_is_loaded_and_names_the_stage_the_start_is_in() {
    let _serial = serial();
    let (store, a, _b) = world();
    fs::write(a.join(".cache").join("f").join("state.ckp"), vec![0u8; 64]).unwrap();
    let outcome = run(&Options { worktree: a.clone(), store: None, handover: false, walk_seconds: None, exit_after_walk: false, sealed_only: false }, &|| true, &mut |_| {});
    let activity = semio_framework_attest::record::read_activity(&store, "a").unwrap_or_else(|| panic!("a start that never reached the loop still states its stage: {outcome:?}"));
    assert!(["lock", "state-load"].contains(&activity["stage"].as_str().unwrap_or("")), "the stage of the start is named: {activity}");
    assert!(activity["startedMs"].as_u64().is_some_and(|started| started > 0));
}

#[test]
fn the_beat_carries_the_step_and_the_progress_of_a_long_turn() {
    let root = temp("beat");
    let environment = |name: &str| match name { "SEMIO_FLEET_ENTRY" => Some("boot".to_owned()), "SEMIO_FLEET_BOOT_ROOT" => Some(root.to_string_lossy().into_owned()), _ => None };
    let beat = super::beat::Beat::open(&environment, &root).expect("a boot child writes a beat");
    let pulse = beat.pulse();
    pulse.step("refresh-fold");
    pulse.progress(7, 40);
    let file = root.join(".cache").join("f").join("boot").join("beat.json");
    let written = pulse.written();
    while pulse.written() < written + 2 { assert!(beat.alive(), "the beat writer ended"); std::thread::sleep(Duration::from_millis(10)); }
    let record = fs::read_to_string(&file).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok()).expect("a beat record");
    assert!(record["step"] == "refresh-fold" && record["done"] == 7 && record["total"] == 40, "the beat names the step and the progress: {record}");
}

#[test]
fn a_long_walk_of_a_retired_replica_leaves_follow_at_least_half_of_every_turn_and_the_waiting_rows_arrive() {
    use semio_framework_replica_engine_follow::Budget;
    let _serial = serial();
    let store = temp("wkstore");
    let (a, b) = (temp("wka"), temp("wkb"));
    let settings = |worktree: &Path, origin: &str| semio_framework_replica_engine_base::Settings { worktree: worktree.to_owned(), store: store.clone(), origin: origin.into(), group: "g1".into(), key: None, modeless: false, now: std::rc::Rc::new(semio_framework_replica_lock::wall_ms), kill: None };
    for index in 0..300 { let file = a.join(format!("rows/f{index}.txt")); fs::create_dir_all(file.parent().unwrap()).unwrap(); fs::write(file, format!("row {index}")).unwrap(); }
    let mut writer = semio_framework_replica_engine::Replica::open(settings(&a, "walk-a")).unwrap();
    assert_eq!(writer.publish_all().unwrap().published, 300);
    for index in 0..1500 { let file = b.join(format!("local/l{index}.dat")); fs::create_dir_all(file.parent().unwrap()).unwrap(); fs::write(file, vec![index as u8; 512]).unwrap(); }
    let mut replica = semio_framework_replica_engine::Replica::open(settings(&b, "walk-b")).unwrap();
    let paths: Vec<String> = (0..1500).map(|index| format!("local/l{index}.dat")).collect();
    let (stop, room) = (|| false, |_: u64| true);
    let (mut cursor, mut turns, mut applied) = (0usize, 0u32, 0u64);
    let steps_a_turn = 4usize;
    let step = 16usize;
    while replica.open_queue() > 0 || cursor < paths.len() {
        let followed = replica.follow_within(&Budget { paths: usize::MAX - 1, slice: Some(Duration::from_millis(30)), stop: &stop, room: &room }).unwrap();
        applied += followed.applied;
        turns += 1;
        if cursor >= paths.len() { continue; }
        let mut steps = 1usize;
        let (end, published, error) = super::walk_turn(&mut replica, &paths, cursor, &mut || { let more = steps < steps_a_turn; steps += 1; more }, step);
        assert!(error.is_none());
        assert!(end - cursor <= steps_a_turn * step, "a walk turn walked {} paths: no more than {steps_a_turn} steps of {step}", end - cursor);
        assert!(end > cursor && published <= (end - cursor) as u64, "a walk turn always makes progress");
        cursor = end;
        assert!(turns < 2000, "the rows did not arrive in bounded turns");
    }
    assert_eq!(applied, 300);
    assert!(turns >= (paths.len() / (steps_a_turn * step)) as u32, "the walk was cut into turns of at most {} paths, took {turns}", steps_a_turn * step);
    for index in 0..300 { assert_eq!(fs::read_to_string(b.join(format!("rows/f{index}.txt"))).unwrap(), format!("row {index}")); }
}

/// 🚰️ Rows of the virtual index realm stay queued by design and a row without a manifest entry cannot be applied: neither may keep a receive-only replica draining or hold its publish, because the lift of the rebaseline runs inside that publish (g1-m04, m05, m06 and m21 stayed in `rebaseline` for hours).
#[test]
fn queued_index_realm_rows_and_unappliable_rows_neither_drain_nor_hold_the_rebaseline_lift() {
    let _serial = serial();
    let (store, worktree) = (temp("openstore"), temp("openwork"));
    let settings = semio_framework_replica_engine_base::Settings { worktree, store, origin: "open-a".into(), group: "g1".into(), key: None, modeless: false, now: std::rc::Rc::new(semio_framework_replica_lock::wall_ms), kill: None };
    let mut replica = semio_framework_replica_engine::Replica::open(settings).unwrap();
    replica.queue.insert(semio_framework_replica_git::INDEX_BASE.to_owned());
    replica.queue.insert(format!("{}src/a.ts", semio_framework_replica_git::INDEX_PREFIX));
    replica.queue.insert("gone/without-manifest-row.txt".to_owned());
    assert_eq!((replica.queue.len(), replica.open_queue()), (3, 0));
    assert!(!super::drains(true, false, replica.open_queue()) && !super::publish_skipped(true, replica.open_queue(), false));
}

/// 🏎️ The attestation round of the loop thread cost 7 s of every 12 s turn on a worker with 353k rows and left the apply of its 250k queue 40 paths a minute: the wait after a round now grows with its cost so that the round takes at most `attestDutyPercent` of the turns, and stays below the age at which the duties thread attests `sync: false` (30 s).
#[test]
fn a_slow_attestation_round_waits_so_that_it_takes_a_fifth_of_the_turns_at_most_and_a_fast_one_keeps_the_pace() {
    assert_eq!(attest_gap_of(0), pace("attestMilliseconds"));
    assert_eq!(attest_gap_of(300), pace("attestMilliseconds"));
    assert_eq!(attest_gap_of(2_000), 8_000);
    assert_eq!(attest_gap_of(7_000), pace("attestMaximumMilliseconds"));
    assert_eq!(attest_gap_of(u64::MAX), pace("attestMaximumMilliseconds"));
    assert!(pace("attestMaximumMilliseconds") < 30_000);
    let share = |cost: u64| cost * 100 / (cost + attest_gap_of(cost));
    assert!(share(1_000) <= pace("attestDutyPercent") && share(4_000) <= pace("attestDutyPercent"));
}

#[test]
fn directory_modes_are_counted_and_sampled_as_the_shared_vectors_say() {
    let vectors: Value = serde_json::from_str(include_str!("../../🔏️dir-modes/🧬️vectors.json")).unwrap();
    let policy: Value = serde_json::from_str::<Value>(include_str!("../../🔏️dir-modes/🧬️schema/🔣️.json")).unwrap()["definitions"]["DirModesPolicy"]["const"].clone();
    for case in vectors["cases"].as_array().unwrap() {
        let rows: Vec<(String, u32)> = case["rows"].as_array().unwrap().iter().map(|row| (row["path"].as_str().unwrap().to_owned(), row["mode"].as_u64().unwrap() as u32)).collect();
        let found = super::report::dir_mode_findings(&rows, policy["requiredOwnerBits"].as_u64().unwrap() as u32, policy["sampleMaximum"].as_u64().unwrap() as usize);
        assert_eq!(found, serde_json::json!({"count": case["count"], "sample": case["sample"]}));
    }
}

#[test]
fn the_change_meter_states_the_events_per_minute_of_the_last_window_like_the_independent_model() {
    let steps: Vec<(u64, u64)> = (0..40u64).map(|index| (1_000_000 + index * 7_000, index * index * 3 + index)).collect();
    let mut meter = super::report::ChangeMeter::default();
    let actual: Vec<f64> = steps.iter().map(|(wall, events)| meter.sample(*wall, *events)["eventsPerMinute"].as_f64().unwrap()).collect();
    let script = "import json,sys\nsteps=json.loads(sys.argv[1]);out=[];kept=[]\nfor wall,events in steps:\n    kept.append((wall,events))\n    while len(kept)>2 and wall-kept[1][0]>=60000:kept.pop(0)\n    w0,e0=kept[0];span=max(wall-w0,1)\n    out.append((events-e0)*60000.0/span)\nprint(json.dumps(out))";
    let encoded = format!("[{}]", steps.iter().map(|(wall, events)| format!("[{wall},{events}]")).collect::<Vec<_>>().join(","));
    let run = std::process::Command::new("python3").args(["-I", "-c", script, &encoded]).output().expect("python3 model");
    let model: Vec<f64> = serde_json::from_slice(&run.stdout).expect("model rates");
    assert_eq!(actual.len(), model.len());
    for (left, right) in actual.iter().zip(&model) { assert!((left - right).abs() < 1e-6, "{left} != {right}"); }
    assert!(actual.last().unwrap() > &0.0);
}

#[test]
fn the_live_cut_is_published_when_a_cursor_moves_and_as_a_heartbeat_in_the_record_the_typescript_reader_serves() {
    let worktree = temp("live-cut");
    let mut cut = super::report::LiveCut::default();
    let mut cursors = std::collections::BTreeMap::from([("g1-m01".to_owned(), (3u64, 120u64))]);
    assert!(cut.tick(&worktree, "g1-server", 10_000, &cursors));
    assert!(!cut.tick(&worktree, "g1-server", 11_000, &cursors));
    assert!(cut.tick(&worktree, "g1-server", 12_000, &cursors));
    cursors.insert("g1-m02".to_owned(), (4, 7));
    assert!(cut.tick(&worktree, "g1-server", 12_100, &cursors));
    let record: Value = serde_json::from_str(&fs::read_to_string(worktree.join(".cache").join("f").join("replica-cut.json")).unwrap()).unwrap();
    assert_eq!(record, serde_json::json!({"version": 1, "origin": "g1-server", "wallMs": 12_100, "cursors": {"g1-m01": {"segment": 3, "bytes": 120}, "g1-m02": {"segment": 4, "bytes": 7}}}));
    let _ = fs::remove_dir_all(&worktree);
}

#[test]
fn a_publish_pass_longer_than_the_freshness_bound_keeps_the_live_cut_fresh_between_its_files() {
    use semio_framework_replica_engine::Replica;
    use semio_framework_replica_engine_base::Settings;
    let _guard = serial();
    let (worktree, store) = (temp("beat-worktree"), temp("beat-store"));
    let cursors = std::collections::BTreeMap::from([("g1-m01".to_owned(), (3u64, 120u64))]);
    let mut cut = super::report::LiveCut::default();
    assert!(!cut.beat(&worktree, "w", 10_000));
    assert!(cut.tick(&worktree, "w", 10_000, &cursors));
    assert!(!cut.beat(&worktree, "w", 11_000));
    assert!(cut.beat(&worktree, "w", 400_000));
    let record: Value = serde_json::from_str(&fs::read_to_string(worktree.join(".cache").join("f").join("replica-cut.json")).unwrap()).unwrap();
    assert_eq!(record, serde_json::json!({"version": 1, "origin": "w", "wallMs": 400_000, "cursors": {"g1-m01": {"segment": 3, "bytes": 120}}}));
    let settings = Settings { worktree: worktree.clone(), store, origin: "w".into(), group: "g1".into(), key: None, modeless: false, now: std::rc::Rc::new(|| SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64), kill: None };
    let mut replica = Replica::open(settings).unwrap();
    use std::rc::Rc;
    let cut = Rc::new(std::cell::RefCell::new(cut));
    let now = Rc::new(std::cell::Cell::new(400_000u64));
    let clock = { let now = now.clone(); Rc::new(move || { let value = now.get() + 40_000; now.set(value); value }) };
    replica.marker = Some(super::live_cut_progress(Arc::new(super::Phase::new()), cut, worktree.clone(), "w".into(), clock));
    let paths: Vec<String> = (0..3).map(|index| format!("beat-{index}.txt")).collect();
    for path in &paths { fs::write(worktree.join(path), path).unwrap(); }
    replica.publish_paths(&paths).unwrap();
    assert_eq!(now.get(), 520_000);
    let record: Value = serde_json::from_str(&fs::read_to_string(worktree.join(".cache").join("f").join("replica-cut.json")).unwrap()).unwrap();
    assert_eq!(record["wallMs"], 520_000);
    assert_eq!(record["cursors"], serde_json::json!({"g1-m01": {"segment": 3, "bytes": 120}}));
}

#[test]
fn a_native_replica_far_behind_the_journal_jumps_to_the_newest_snapshot_and_reads_only_the_tail() {
    use semio_framework_replica_engine::Replica;
    use semio_framework_replica_engine_base::Settings;
    use semio_framework_replica_engine_follow::Budget;
    use semio_framework_replica_journal::{append::append_events, event::{Event, Operation}};
    let _guard = serial();
    let (store, count) = (temp("jump-store"), 80_000usize);
    let link = |index: usize| Event { hlc: format!("{:013}-{:06}-x", 1_700_000_000_000u64 + index as u64, index), path: format!("far/{}/{index}", index % 50), operation: Operation::Link { target: "../keep.txt".to_owned() }, base: None, kind: None };
    for chunk in (0..count).collect::<Vec<_>>().chunks(5000) { append_events(&store, "x", &chunk.iter().map(|index| link(*index)).collect::<Vec<_>>(), &mut |_| {}, &|| false).unwrap(); }
    semio_framework_replica_operations::snapshot(&store, "x", &|| SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64, &|| false, &mut |_, _| {}).unwrap().unwrap();
    let tail: Vec<Event> = (count..count + 10).map(link).collect();
    append_events(&store, "x", &tail, &mut |_| {}, &|| false).unwrap();
    let settings = Settings { worktree: temp("jump-worktree"), store: store.clone(), origin: "w".into(), group: "g1".into(), key: None, modeless: false, now: std::rc::Rc::new(|| SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64), kill: None };
    let mut joiner = Replica::open(settings).unwrap();
    let mut notices = Vec::new();
    super::far_jump(&mut joiner, super::wall_ms(), &mut |event| notices.push(event));
    assert!(joiner.jump_wanted, "the replica asks for the jump");
    assert_eq!(notices.len(), 1);
    assert_eq!(joiner.jump_tried_ms.is_some(), true);
    super::far_jump(&mut joiner, super::wall_ms(), &mut |event| notices.push(event));
    assert_eq!(notices.len(), 1, "the next look waits for the retry");
    let room = |_: u64| true;
    for _ in 0..200 {
        joiner.follow_within(&Budget { paths: usize::MAX - 1, slice: Some(Duration::from_millis(2000)), stop: &|| false, room: &room }).unwrap();
        if joiner.seeded && joiner.seed.is_none() && !joiner.jump_wanted && joiner.manifest.len() >= count + tail.len() { break; }
    }
    assert!(joiner.seeded, "the manifest came from the snapshot");
    assert!(joiner.cursors["x"].segment >= 1);
    assert_eq!(joiner.manifest.len(), count + tail.len());
}

#[test]
fn sliced_walk_trust_uses_its_true_start_and_requires_a_stable_uninterrupted_walk() {
    let fixture: Value = serde_json::from_str(include_str!("🔏️walk-trust.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let number = |name| row[name].as_u64().unwrap();
        let actual = super::walk_trust_start(number("started"), row["uninterrupted"].as_bool().unwrap(), row["held"].as_bool().unwrap(), number("published"), number("deleted"), row["settled"].as_bool().unwrap());
        assert_eq!(actual.is_some(), row["eligible"].as_bool().unwrap(), "{}", row["name"]);
        let mut trust = semio_framework_trust::Tracker::new();
        trust.failure("journal", number("loss"));
        if let Some(started) = actual { trust.verified(semio_framework_trust::Part::Walk, started); }
        let state = trust.record();
        assert_eq!(state.verified_ms.is_some_and(|verified| state.lost_ms.is_none_or(|lost| verified > lost)), row["trusted"].as_bool().unwrap(), "{}", row["name"]);
    }
}

#[test]
fn idle_follow_yields_bounded_time_to_a_verification_walk() {
    let fixture: Value = serde_json::from_str(include_str!("🚰️walk-follow.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let number = |name| row[name].as_u64().unwrap();
        let actual = super::walk_follow_delay(row["verifying"].as_bool().unwrap(), row["idle"].as_bool().unwrap(), number("cost"), number("poll"), number("cap"));
        assert_eq!(actual, row["delay"].as_u64(), "{}", row["name"]);
    }
}

#[test]
fn verification_follow_delay_never_skips_known_replication_work() {
    let fixture: Value = serde_json::from_str(include_str!("🚰️walk-follow-guard.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let flag = |name| row[name].as_bool().unwrap();
        let ready = super::walk_follow_ready(flag("draining"), row["open"].as_u64().unwrap() as usize, flag("more"), flag("retained"), flag("capped"), flag("pending"), flag("fault"));
        assert_eq!(ready, flag("ready"), "{}", row["name"]);
    }
}

#[test]
fn verification_walk_rejects_watcher_gaps() {
    let fixture: Value = serde_json::from_str(include_str!("🔏️walk-observation.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let flag = |name| row[name].as_bool().unwrap();
        let actual = super::walk_observation_continues(flag("previous"), flag("full"), flag("resubscribed"), flag("observing"));
        assert_eq!(actual, flag("continuous"), "{}", row["name"]);
    }
}

#[test]
fn verification_requires_probed_native_watcher() {
    let fixture: Value = serde_json::from_str(include_str!("🔏️watch-proof.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let actual = super::tiers::verification_source(row["backend"].as_str(), row["probed"].as_bool().unwrap(), row["live"].as_bool().unwrap());
        assert_eq!(actual, row["verified"].as_bool().unwrap(), "{}", row["name"]);
    }
}

#[test]
fn the_seal_recheck_vectors_hold_for_the_daemon() {
    let vectors: Value = serde_json::from_str(include_str!("🔏️seal-recheck.json")).unwrap();
    for row in vectors.as_array().unwrap() { assert_eq!(super::seal_recheck_due(row["sealedOnly"].as_bool().unwrap(), row["unsealed"].as_bool().unwrap(), row["reachable"].as_bool().unwrap(), row["nowMs"].as_u64().unwrap(), row["dueMs"].as_u64().unwrap()), row["due"].as_bool().unwrap(), "{}", row["name"]); }
    assert!(pace("sealRecheckMilliseconds") >= pace("storeProbeMilliseconds") && pace("sealRecheckMilliseconds") < pace("stallMilliseconds"));
}

#[test]
fn an_unsealed_daemon_leaves_receive_only_once_the_store_becomes_readable_and_holds_its_seal() {
    let store = temp("seal-store");
    let (binary, snapshot) = ("c".repeat(64), "d".repeat(64));
    let folder = store.join("v1").join("bootstrap").join("code").join(&snapshot);
    fs::create_dir_all(&folder).unwrap();
    let path = semio_framework_replica_native::snapshot_name(&semio_framework_replica_native::target());
    let seal = serde_json::json!({"version": 1, "digest": snapshot, "createdMs": 1, "moduleRoot": "m", "files": [{"path": path, "bytes": 6, "sha256": binary, "executable": true}]});
    let check: Arc<dyn Fn() -> bool + Send + Sync> = { let (store, binary) = (store.clone(), binary.clone()); Arc::new(move || semio_framework_replica_native::sealed(&store, &binary)) };
    let mut recheck = super::SealRecheck::new(0, 100, check);
    let mut unsealed = true;
    let mut said: Vec<Value> = Vec::new();
    let play = |recheck: &mut super::SealRecheck, unsealed: &mut bool, now: u64, said: &mut Vec<Value>| { recheck.turn(true, unsealed, true, now, &mut |line| said.push(line)); let began = std::time::Instant::now(); while began.elapsed() < Duration::from_secs(10) { std::thread::sleep(Duration::from_millis(10)); recheck.turn(true, unsealed, true, now, &mut |line| said.push(line)); if recheck.pending.is_none() { break; } } };
    play(&mut recheck, &mut unsealed, 50, &mut said);
    assert!(unsealed && said.is_empty(), "nothing is asked before the period: {said:?}");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::write(folder.join("sealed.json"), seal.to_string()).unwrap();
        fs::set_permissions(folder.join("sealed.json"), fs::Permissions::from_mode(0o000)).unwrap();
        play(&mut recheck, &mut unsealed, 100, &mut said);
        assert!(unsealed && said.is_empty(), "an unreadable store keeps the daemon receive-only: {said:?}");
        play(&mut recheck, &mut unsealed, 150, &mut said);
        assert!(unsealed && said.is_empty(), "no second look before the next period: {said:?}");
        fs::set_permissions(folder.join("sealed.json"), fs::Permissions::from_mode(0o644)).unwrap();
        play(&mut recheck, &mut unsealed, 200, &mut said);
    }
    #[cfg(not(unix))]
    {
        play(&mut recheck, &mut unsealed, 100, &mut said);
        assert!(unsealed && said.is_empty(), "a store without the seal keeps the daemon receive-only: {said:?}");
        fs::write(folder.join("sealed.json"), seal.to_string()).unwrap();
        play(&mut recheck, &mut unsealed, 200, &mut said);
    }
    assert!(!unsealed, "the seal in the store ends receive-only: {said:?}");
    assert_eq!(said.iter().filter(|line| line["event"] == "sealed").count(), 1, "{said:?}");
    assert!(said[0]["en"].as_str().is_some_and(|text| text.contains("leaves receive-only")) && said[0]["de"].as_str().is_some_and(|text| text.contains("Nur-Empfangen")), "{said:?}");
    play(&mut recheck, &mut unsealed, 10_000, &mut said);
    assert_eq!(said.len(), 1, "a sealed daemon never asks or says it again: {said:?}");
    let _ = fs::remove_dir_all(&store);
}

#[test]
fn the_retry_of_a_deterministic_failure_backs_off_up_to_the_maximum() {
    assert_eq!((0..5).map(|attempts| super::retry_gap(5000, attempts, 30000)).collect::<Vec<_>>(), [5000, 10000, 20000, 30000, 30000]);
    assert_eq!(super::retry_gap(5000, u32::MAX, 1000), 5000);
}
