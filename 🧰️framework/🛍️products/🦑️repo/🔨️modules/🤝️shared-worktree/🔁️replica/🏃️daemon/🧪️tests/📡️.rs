//! 🧪️ Runs two daemons whose full walk is an hour away, so that only the watcher and the sweeps can notice an edit: a new file, a new directory with files, an edit and a delete reach the peer within seconds, and the attestation then carries real latency and tier numbers.

use super::{run, Exit, Options};
use serde_json::Value;
use std::{fs, path::{Path, PathBuf}, sync::{atomic::{AtomicBool, Ordering}, Arc}, thread::JoinHandle, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};

fn temp(label: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("tiers-{label}-{}-{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos(), { static COUNT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0); COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed) }));
    fs::create_dir_all(&path).unwrap();
    fs::canonicalize(path).unwrap()
}

fn machine(worktree: &Path, store: &Path, origin: &str, key: &str) {
    fs::create_dir_all(worktree.join(".cache").join("f")).unwrap();
    fs::write(worktree.join(".cache").join("f").join("machine.json"), format!("{{\"version\":1,\"originId\":\"{origin}\",\"groupId\":\"g1\",\"storeRoot\":\"{}\",\"key\":\"{key}\"}}", store.display())).unwrap();
}

fn start(worktree: &Path) -> (Arc<AtomicBool>, JoinHandle<Result<Exit, String>>) {
    let (flag, root) = (Arc::new(AtomicBool::new(false)), worktree.to_owned());
    let seen = flag.clone();
    let handle = std::thread::spawn(move || run(&Options { worktree: root, store: None, handover: false, walk_seconds: Some(3600), exit_after_walk: false, sealed_only: false }, &|| seen.load(Ordering::Relaxed), &mut |_| {}));
    (flag, handle)
}

fn until(label: &str, seconds: u64, condition: impl Fn() -> bool) {
    let end = Instant::now() + Duration::from_secs(seconds);
    while Instant::now() < end { if condition() { return; } std::thread::sleep(Duration::from_millis(50)); }
    panic!("timeout: {label}");
}

#[test]
fn the_watcher_and_the_sweeps_carry_edits_without_a_full_walk_and_the_attestation_reports_latency() {
    let _serial = super::tests::serial();
    let (store, a, b) = (temp("store"), temp("a"), temp("b"));
    machine(&a, &store, "a", "0123456789abcdef0123456789abcdef");
    machine(&b, &store, "b", "fedcba9876543210fedcba9876543210");
    let ((first, one), (second, two)) = (start(&a), start(&b));
    std::thread::sleep(Duration::from_millis(1500));
    fs::write(a.join("one.txt"), "one").unwrap();
    until("a new file", 30, || fs::read_to_string(b.join("one.txt")).is_ok_and(|text| text == "one"));
    fs::create_dir_all(a.join("fresh").join("deep")).unwrap();
    fs::write(a.join("fresh").join("deep").join("two.txt"), "two").unwrap();
    until("a new directory with a file", 30, || fs::read_to_string(b.join("fresh").join("deep").join("two.txt")).is_ok_and(|text| text == "two"));
    fs::write(a.join("one.txt"), "one more").unwrap();
    until("an edit", 30, || fs::read_to_string(b.join("one.txt")).is_ok_and(|text| text == "one more"));
    fs::remove_file(a.join("one.txt")).unwrap();
    until("a delete", 30, || !b.join("one.txt").exists());
    let attestation = store.join("v1").join("origins").join("a").join("attest.json");
    until("latency in the attestation", 30, || {
        let record: Value = serde_json::from_str(&fs::read_to_string(&attestation).unwrap_or_default()).unwrap_or_default();
        record["latency"]["samples"]["publish"].as_u64().unwrap_or(0) > 0 && record["latency"]["tiers"]["hot"]["passes"].as_u64().unwrap_or(0) > 0 && record["latency"]["publishMs"]["p50"].is_u64()
    });
    first.store(true, Ordering::Relaxed);
    second.store(true, Ordering::Relaxed);
    let stopped = |handle, phase| super::selfcheck::join_within(handle, super::selfcheck::STOP_LIMIT, phase).unwrap_or_else(|message| panic!("{message}"));
    assert_eq!((stopped(one, "the first daemon stopping"), stopped(two, "the second daemon stopping")), (Ok(Exit::Stopped), Ok(Exit::Stopped)));
}

#[test]
fn the_canary_probe_decides_the_event_source_and_the_attestation_says_so_and_a_cold_edit_in_a_recent_directory_still_reaches_the_peer() {
    let _serial = super::tests::serial();
    let (store, a, b) = (temp("store"), temp("a"), temp("b"));
    machine(&a, &store, "a", "0123456789abcdef0123456789abcdef");
    machine(&b, &store, "b", "fedcba9876543210fedcba9876543210");
    fs::create_dir_all(a.join(".git").join("objects")).unwrap();
    fs::create_dir_all(a.join("active")).unwrap();
    fs::write(a.join("active").join("cold.txt"), "cold").unwrap();
    let ((first, one), (second, two)) = (start(&a), start(&b));
    until("the seed reaches the peer", 30, || fs::read_to_string(b.join("active").join("cold.txt")).is_ok_and(|text| text == "cold"));
    fs::write(a.join("active").join("cold.txt"), "cold, edited").unwrap();
    until("the edit reaches the peer", 30, || fs::read_to_string(b.join("active").join("cold.txt")).is_ok_and(|text| text == "cold, edited"));
    let attestation = store.join("v1").join("origins").join("a").join("attest.json");
    until("a decided event source (live, or dead where the host delivers no events)", 150, || {
        let record: Value = serde_json::from_str(&fs::read_to_string(&attestation).unwrap_or_default()).unwrap_or_default();
        matches!(record["eventSource"]["state"].as_str(), Some("live" | "dead"))
    });
    first.store(true, Ordering::Relaxed);
    second.store(true, Ordering::Relaxed);
    let stopped = |handle, phase| super::selfcheck::join_within(handle, super::selfcheck::STOP_LIMIT, phase).unwrap_or_else(|message| panic!("{message}"));
    assert_eq!((stopped(one, "the first daemon stopping"), stopped(two, "the second daemon stopping")), (Ok(Exit::Stopped), Ok(Exit::Stopped)));
}

#[test]
fn every_lap_of_the_loop_is_named_and_a_lap_that_stands_still_for_the_bound_is_a_stall() {
    assert_eq!(super::LAPS.len(), 14);
    assert_eq!(super::LAPS.last(), Some(&"pause"));
    assert!(!super::stalled(1_000, 1_000 + 1_199_999, 1_200_000));
    assert!(super::stalled(1_000, 1_000 + 1_200_000, 1_200_000));
    let phase = std::sync::Arc::new(super::Phase::new());
    let mut laps = super::Laps::new(&phase);
    assert_eq!(phase.label(), "watch");
    laps.mark("watch");
    assert_eq!(phase.label(), "publish");
    laps.mark("fleet");
    assert_eq!(phase.label(), "pause");
}
