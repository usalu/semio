//! 🧪️ Runs the language-agnostic fixture of `../🧬️schema/🔣️.json` and the health and lock round trips.

use super::*;
use serde_json::{json, Value};
use std::{fs, process::Command, time::{Duration, SystemTime}};

fn scratch(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("replica-lock-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    root
}

fn dead_pid() -> u64 {
    let mut child = Command::new("sleep").arg("0").spawn().unwrap();
    let pid = u64::from(child.id());
    child.wait().unwrap();
    pid
}

fn token(value: &Value, other: u64, dead: u64) -> Value {
    match value.as_str() { Some("$self") => json!(std::process::id()), Some("$other") => json!(other), Some("$dead") => json!(dead), _ => value.clone() }
}

#[test]
fn every_read_case_of_the_fixture_gets_its_verdict() {
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let schema: Value = serde_json::from_str(LOCK_SCHEMA).unwrap();
    let mut root = schema.clone();
    root["$ref"] = json!("#/definitions/Fixture");
    OwnedJsonSchemaValidator::compile(&root.to_string()).unwrap().validate_json(&fixture.to_string()).unwrap();
    let dir = scratch("reads");
    let (other, dead) = (std::os::unix::process::parent_id() as u64, dead_pid());
    for case in fixture["reads"].as_array().unwrap() {
        let file = dir.join("daemon.lock");
        let _ = fs::remove_file(&file);
        if !case["file"].is_null() {
            let text = match case["file"].as_object() {
                None => case["file"].as_str().unwrap().to_owned(),
                Some(row) => json!({"version": 1, "pid": token(&row["pid"], other, dead), "startMs": row["startMs"], "originId": "m", "bootMs": (read::boot_ms() as i64 + row["bootOffsetMs"].as_i64().unwrap()), "hb": row["hb"]}).to_string(),
            };
            fs::write(&file, text).unwrap();
            let past = SystemTime::now() - Duration::from_millis(case["ageMs"].as_u64().unwrap());
            fs::OpenOptions::new().write(true).open(&file).unwrap().set_modified(past).unwrap();
        }
        let beating = case["beat"].as_bool().unwrap();
        let got = read::read_lock(&file, wall_ms(), &|| beating.then_some(other)).unwrap();
        let want = (!case["held"].is_null()).then(|| read::Held { pid: token(&case["held"]["pid"], other, dead).as_u64().unwrap(), stale: case["held"]["stale"].as_bool().unwrap() });
        assert_eq!(got, want, "{}", case["name"]);
    }
}

#[test]
fn a_second_acquire_is_refused_until_the_first_releases_and_a_stale_lock_is_taken_over() {
    let root = scratch("acquire");
    let local = paths(&root);
    let first = acquire(&local, "m", &|| false).unwrap();
    let held: Value = serde_json::from_str(&fs::read_to_string(&local.lock).unwrap()).unwrap();
    assert_eq!((held["pid"].as_u64(), held["hb"].clone()), (Some(u64::from(std::process::id())), json!(true)));
    first.release();
    assert!(!local.lock.exists());
    fs::write(&local.lock, json!({"version": 1, "pid": dead_pid(), "startMs": 1, "originId": "m", "bootMs": 0, "hb": true}).to_string()).unwrap();
    let taken = acquire(&local, "m", &|| false).unwrap();
    assert!(!local.steal.exists());
    drop(taken);
    fs::write(&local.lock, json!({"version": 1, "pid": std::os::unix::process::parent_id(), "startMs": 0, "originId": "m", "bootMs": read::boot_ms(), "hb": false}).to_string()).unwrap();
    assert!(matches!(acquire(&local, "m", &|| false), Err(Refusal::Busy(pid)) if pid == u64::from(std::os::unix::process::parent_id())));
    assert!(matches!(acquire(&local, "m", &|| true), Err(Refusal::Cancelled)));
}

#[test]
fn a_bilingual_finding_of_the_delete_breaker_is_carried_by_the_health_record_and_a_foreign_shape_is_refused() {
    use semio_framework_replica_delete_breaker::{finding, Policy, Reason, Latch};
    let local = paths(&scratch("findings"));
    let latch = Latch { reason: Reason::Root, since_ms: 5, count: 1, roots: vec!["CLAUDE.md".into()], sample: vec!["CLAUDE.md".into()] };
    let mut health = json!({"version": 1, "wallMs": 1, "pid": 2, "code": "a".repeat(64), "store": "ok", "storeSinceMs": 0, "pending": null, "failures": [], "trust": {"scope": "shared-source", "verifiedMs": null, "lostMs": null, "lostKind": null}, "findings": [finding("publish-paused", "m1", &latch, 1, Policy::standard())]});
    health::write(&local, &health).unwrap();
    let read = health::read(&local).unwrap();
    assert!(read["findings"][0]["de"].as_str().unwrap().contains("Wurzelmanifest") && read["findings"][0]["en"].as_str().unwrap().contains("root manifest"));
    health["findings"][0]["extra"] = json!(true);
    assert!(health::write(&local, &health).is_err());
}

#[test]
fn the_heartbeat_of_its_own_timer_renews_the_record_and_says_verifying_like_the_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("../../../🛡️resilience/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["healthPulse"].as_array().unwrap() {
        let got = health::pulse(&case["last"], case["wallMs"].as_u64().unwrap(), case["phase"].as_str().unwrap(), case["minimum"].as_u64().unwrap());
        let want = case["want"].as_object().map(|fields| { let mut record = case["last"].clone(); for (key, value) in fields { record[key] = value.clone(); } record });
        assert_eq!(got, want, "{}", case["name"]);
    }
    let local = paths(&scratch("pulse"));
    let health = json!({"version": 1, "wallMs": 1, "pid": 2, "code": "a".repeat(64), "store": "ok", "storeSinceMs": 0, "pending": null, "failures": [], "trust": {"scope": "shared-source", "verifiedMs": null, "lostMs": null, "lostKind": null}});
    let next = health::pulse(&health, 5000, "walk", 1000).unwrap();
    health::write(&local, &next).unwrap();
    assert_eq!(health::read(&local).unwrap()["sweep"], json!({"state": "verifying", "phase": "walk", "sinceMs": 1}));
}

#[test]
fn the_health_record_is_validated_on_write_and_read() {
    let local = paths(&scratch("health"));
    let health = json!({"version": 1, "wallMs": 1, "pid": 2, "code": "a".repeat(64), "store": "ok", "storeSinceMs": 0, "pending": null, "failures": [], "trust": {"scope": "shared-source", "verifiedMs": null, "lostMs": null, "lostKind": null}});
    assert!(health::write(&local, &json!({"version": 1})).is_err());
    assert!(!local.health.exists());
    health::write(&local, &health).unwrap();
    assert_eq!(health::read(&local).unwrap()["pid"], 2);
}

#[test]
fn of_many_racing_acquires_exactly_one_wins_and_the_rest_see_it_busy() {
    let local = std::sync::Arc::new(paths(&scratch("race")));
    let outcomes: Vec<_> = (0..8).map(|_| { let local = local.clone(); thread::spawn(move || acquire(&local, "m", &|| false).map(|guard| { thread::sleep(Duration::from_millis(300)); guard })) }).collect::<Vec<_>>().into_iter().map(|run| run.join().unwrap()).collect();
    assert_eq!(outcomes.iter().filter(|outcome| outcome.is_ok()).count(), 1);
    assert!(outcomes.iter().filter_map(|outcome| outcome.as_ref().err()).all(|refusal| matches!(refusal, Refusal::Busy(_))));
}

#[test]
fn a_beat_of_the_holder_is_read_only_while_valid_alive_and_fresh() {
    let local = paths(&scratch("beat"));
    fs::create_dir_all(local.beat.parent().unwrap()).unwrap();
    let own = u64::from(std::process::id());
    let start = semio_framework_process_identity::process_start(own).unwrap();
    let beat = |wall: u64| json!({"version": 1, "pid": own, "startMs": start, "parent": 0, "startedMs": 1, "wallMs": wall, "phase": "run", "base": "b", "source": "worktree", "lagMs": 0}).to_string();
    fs::write(&local.beat, beat(1_000)).unwrap();
    assert_eq!(read::beat_pid(&local, 1_000 + policy("beatStaleMilliseconds")), Some(own));
    assert_eq!(read::beat_pid(&local, 1_001 + policy("beatStaleMilliseconds")), None);
    fs::write(&local.beat, "{}").unwrap();
    assert_eq!(read::beat_pid(&local, 1_000), None);
}

#[test]
fn a_handover_asks_the_live_holder_once_waits_for_it_and_never_runs_two_daemons() {
    let local = paths(&scratch("handover"));
    fs::create_dir_all(&local.directory).unwrap();
    let mut holder = Command::new("sleep").arg("60").spawn().unwrap();
    let started = semio_framework_process_identity::process_start(u64::from(holder.id())).unwrap();
    let body = json!({"version": 1, "pid": holder.id(), "startMs": started, "originId": "m", "bootMs": read::boot_ms(), "hb": false}).to_string();
    fs::write(&local.lock, &body).unwrap();
    let mut asked = vec![];
    let refused = hand_over(&local, "m", 300, &|| false, &mut |pid| { asked.push(pid); Ok(()) });
    assert!(matches!(refused, Err(Refusal::Busy(pid)) if pid == u64::from(holder.id())));
    assert_eq!(asked, vec![u64::from(holder.id())]);
    assert_eq!(fs::read_to_string(&local.lock).unwrap(), body);
    assert!(matches!(hand_over(&local, "m", 300, &|| true, &mut |_| Ok(())), Err(Refusal::Cancelled)));
    let mut stopped = vec![];
    let guard = hand_over(&local, "m", 5000, &|| false, &mut |pid| { stopped.push(pid); holder.kill().unwrap(); holder.wait().unwrap(); Ok(()) }).unwrap();
    assert_eq!(stopped.len(), 1);
    let held: Value = serde_json::from_str(&fs::read_to_string(&local.lock).unwrap()).unwrap();
    assert_eq!(held["pid"].as_u64(), Some(u64::from(std::process::id())));
    guard.release();
    assert!(!local.lock.exists());
}

#[test]
fn sync_switch_cases_follow_the_closed_fixture() {
    let cases: Value = serde_json::from_str(include_str!("🔌️sync.json")).unwrap();
    for (index, case) in cases.as_array().unwrap().iter().enumerate() {
        let root = scratch(&format!("sync-{index}"));
        let directory = paths(&root).directory;
        fs::create_dir_all(&directory).unwrap();
        let file = directory.join("sync.json");
        match case["kind"].as_str().unwrap() {
            "file" => fs::write(&file, case["text"].as_str().unwrap()).unwrap(),
            "directory" => fs::create_dir(&file).unwrap(),
            "missing" => {},
            other => panic!("unknown switch fixture kind {other}"),
        }
        assert_eq!(sync_enabled(&root), case["expected"].as_bool().unwrap(), "{}", case["name"]);
        fs::remove_dir_all(root).unwrap();
    }
}

#[test]
fn heartbeat_uses_the_latest_health_record_after_a_main_update() {
    let case: Value = serde_json::from_str(include_str!("💓️health-order.json")).unwrap();
    let local = paths(&scratch("health-order"));
    let pid = case["pid"].as_u64().unwrap();
    let mut health = json!({"version": 1, "wallMs": case["initialWallMs"], "pid": pid, "code": "a".repeat(64), "store": "ok", "storeSinceMs": 0, "pending": null, "failures": [], "trust": {"scope": "shared-source", "verifiedMs": null, "lostMs": null, "lostKind": null}});
    health::write(&local, &health).unwrap();
    let stale = health::read(&local).unwrap();
    health["wallMs"] = case["changedWallMs"].clone();
    health["trust"]["verifiedMs"] = case["verifiedMs"].clone();
    health::write(&local, &health).unwrap();
    assert_ne!(stale["trust"], health["trust"]);
    assert!(health::renew(&local, pid, case["heartbeatWallMs"].as_u64().unwrap(), case["phase"].as_str().unwrap(), case["minimumMs"].as_u64().unwrap()).unwrap());
    let latest = health::read(&local).unwrap();
    assert_eq!(latest["trust"]["verifiedMs"], case["verifiedMs"]);
    assert_eq!(latest["sweep"]["state"], case["expectedSweep"]);
}

#[test]
fn concurrent_health_publications_do_not_collide_or_leave_invalid_json() {
    let local = paths(&scratch("health-concurrent"));
    let barrier = std::sync::Arc::new(std::sync::Barrier::new(8));
    let jobs: Vec<_> = (0..8).map(|index| {
        let local = local.clone();
        let barrier = barrier.clone();
        std::thread::spawn(move || {
            let health = json!({"version": 1, "wallMs": index, "pid": 2, "code": "a".repeat(64), "store": "ok", "storeSinceMs": 0, "pending": null, "failures": [], "trust": {"scope": "shared-source", "verifiedMs": null, "lostMs": null, "lostKind": null}});
            barrier.wait();
            for _ in 0..32 { health::write(&local, &health).unwrap(); }
        })
    }).collect();
    for job in jobs { job.join().unwrap(); }
    assert!(health::read(&local).is_some());
}

#[test]
fn a_main_update_after_a_heartbeat_keeps_its_state_without_reversing_time() {
    let case: Value = serde_json::from_str(include_str!("💓️health-order.json")).unwrap();
    let local = paths(&scratch("health-main-after-pulse"));
    let pid = case["pid"].as_u64().unwrap();
    let mut health = json!({"version": 1, "wallMs": case["initialWallMs"], "pid": pid, "code": "a".repeat(64), "store": "ok", "storeSinceMs": 0, "pending": null, "failures": [], "trust": {"scope": "shared-source", "verifiedMs": null, "lostMs": null, "lostKind": null}});
    health::write(&local, &health).unwrap();
    assert!(health::renew(&local, pid, case["heartbeatWallMs"].as_u64().unwrap(), case["phase"].as_str().unwrap(), case["minimumMs"].as_u64().unwrap()).unwrap());
    health["wallMs"] = case["changedWallMs"].clone();
    health["trust"]["verifiedMs"] = case["verifiedMs"].clone();
    health::write(&local, &health).unwrap();
    let latest = health::read(&local).unwrap();
    assert_eq!(latest["trust"]["verifiedMs"], case["verifiedMs"]);
    assert_eq!(latest["wallMs"], case["heartbeatWallMs"]);
}

#[test]
fn a_broken_finding_is_dropped_and_the_others_are_written() {
    let fixture: Value = serde_json::from_str(include_str!("../../../🛡️resilience/🧪️tests/🧫️fixtures/🩺️findings/🔣️.json")).unwrap();
    let expanded = |value: &Value| value.as_str().map_or_else(|| value["unit"].as_str().unwrap().repeat(value["repeat"].as_u64().unwrap() as usize) + value["tail"].as_str().unwrap_or(""), str::to_owned);
    for (number, case) in fixture["sift"].as_array().unwrap().iter().enumerate() {
        let local = paths(&scratch(&format!("findings-{number}")));
        let mut record = fixture["record"].clone();
        record["findings"] = case["findings"].as_array().unwrap().iter().map(|finding| { let mut finding = finding.clone(); finding["de"] = Value::from(expanded(&finding["de"])); finding }).collect();
        let dropped = health::write(&local, &record).unwrap();
        let written = health::read(&local).unwrap();
        let kinds: Vec<Value> = written["findings"].as_array().into_iter().flatten().map(|finding| finding["kind"].clone()).collect();
        assert_eq!(Value::Array(kinds), case["kept"], "{}", case["name"]);
        assert_eq!(dropped.len(), case["dropped"].as_array().unwrap().len(), "{}", case["name"]);
        for (line, index) in dropped.iter().zip(case["dropped"].as_array().unwrap()) { assert!(line.starts_with(&format!("findings[{index}] ")), "{line}"); }
    }
}
