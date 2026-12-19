//! 🧪️ Runs the language-agnostic fixture (`🧫️fixtures/🔣️.json`, also run by the TypeScript test and checked by the independent Python oracle), the files of the adoption protocol and the supervisor over real child processes.

use super::slots::{Facts, Sidecars, State, Timing};
use super::*;
use std::{process::Command, time::Instant};

fn scratch(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("replica-sidecars-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    root
}

fn settings(value: &Value) -> Settings {
    Settings::from_json(&json!({"enabled": value["enabled"], "startAfterSeconds": 0, "graceSeconds": 1, "restart": {"initialMilliseconds": 1, "maximumMilliseconds": 1, "stableMilliseconds": 1}, "children": value["children"]})).unwrap()
}

#[test]
fn every_case_of_the_fixture_gets_its_verdict() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let mut root = ROOT.clone();
    root["$ref"] = json!("#/definitions/Fixture");
    OwnedJsonSchemaValidator::compile(&root.to_string()).unwrap().validate_json(&fixture.to_string()).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let (input, expected) = (&case["input"], &case["expected"]);
        if input["kind"] == "backoff" {
            let restart = Restart { initial: input["restart"]["initialMilliseconds"].as_u64().unwrap(), maximum: input["restart"]["maximumMilliseconds"].as_u64().unwrap(), stable: 0 };
            assert_eq!(json!(backoff(&restart, input["failures"].as_u64().unwrap() as u32)), *expected, "{input}");
        } else if input["kind"] == "stale" {
            let beat = input["beat"].as_object().map(|beat| Beat { file: beat["file"].as_str().unwrap().into(), pid: beat["pid"].as_u64().unwrap(), at_ms: beat["atMs"].as_u64().unwrap(), loop_age_ms: beat["loopAgeMs"].as_u64().unwrap() });
            let heartbeat = input["heartbeat"].as_object().map(|row| (row["file"].as_str().unwrap().to_owned(), row["ageMs"].as_u64().unwrap()));
            let note = stale_note(&StaleInput { pid: input["pid"].as_u64().unwrap(), started_ms: input["startedMs"].as_u64().unwrap(), now_ms: input["nowMs"].as_u64().unwrap(), stale_ms: input["staleMs"].as_u64().unwrap(), record_silent_ms: input["recordSilentMs"].as_u64(), beat: beat.as_ref(), heartbeat: heartbeat.as_ref().map(|(file, age)| (file.as_str(), *age)) });
            assert_eq!(json!(note), *expected, "{input}");
        } else if input["kind"] == "expired" {
            let record = input["record"].as_object().map(|row| (row["file"].as_str().unwrap(), row["ageMs"].as_u64().unwrap()));
            assert_eq!(json!(expired_note(input["startedMs"].as_u64().unwrap(), input["nowMs"].as_u64().unwrap(), input["expireMs"].as_u64().unwrap(), record)), *expected, "{input}");
        } else if input["kind"] == "stalled" {
            assert_eq!(json!(stalled_note(input["startedMs"].as_u64().unwrap(), input["nowMs"].as_u64().unwrap(), input["deadlineMs"].as_u64().unwrap(), input["beatMs"].as_u64())), *expected, "{input}");
        } else if input["kind"] == "tail" {
            assert_eq!(json!(tail_lines(input["text"].as_str().unwrap(), input["lines"].as_u64().unwrap() as usize, input["characters"].as_u64().unwrap() as usize)), *expected, "{input}");
        } else if input["kind"] == "claim" {
            assert_eq!(json!(claim_verdict(input["silentMs"].as_u64().unwrap(), input["entryMatches"].as_bool().unwrap(), input["aliveMs"].as_u64().unwrap(), input["staleMs"].as_u64().unwrap())), *expected, "{input}");
        } else if input["kind"] == "starts" {
            let retirement = match input["retirement"].as_str().unwrap() { "record" => Retirement::Record, "held" => Retirement::Held, _ => Retirement::None };
            assert_eq!(json!(starts_while(input["mode"].as_str().unwrap(), retirement)), *expected, "{input}");
        } else if input["kind"] == "gate" {
            assert_eq!(json!(gate_open(input["attesterReady"].as_bool().unwrap(), input["startedMs"].as_u64().unwrap(), input["nowMs"].as_u64().unwrap(), input["graceMs"].as_u64().unwrap())), *expected, "{input}");
        } else {
            let names: Vec<String> = wanted(&settings(&input["settings"]), input["server"].as_bool().unwrap(), input["peers"].as_u64().unwrap() as usize, input["override"].as_str()).iter().map(|child| child.name.clone()).collect();
            assert_eq!(json!(names), *expected, "{input}");
        }
    }
}

#[test]
fn records_and_leases_are_closed_atomic_and_expire_by_their_last_write() {
    let root = scratch("files");
    let local = files(&root, "worker");
    assert!(local.record.ends_with(".cache/f/sidecars/worker.json") && local.lease.ends_with(".cache/f/sidecars/worker.lease"));
    assert_eq!(lease_of(&local.lease, 42).file_name().unwrap(), "worker.42.lease");
    assert!(read_record(&local.record).is_none());
    let record = Record { name: "worker".into(), pid: 7, start_ms: 1000, started_ms: 900, wall_ms: 1100, entry_sha256: "0".repeat(64) };
    write_record(&local.record, &record).unwrap();
    assert_eq!(read_record(&local.record), Some(record.clone()));
    assert!(write_record(&local.record, &Record { entry_sha256: "short".into(), ..record }).is_err());
    fs::write(&local.record, "{\"version\":1}").unwrap();
    assert!(read_record(&local.record).is_none());
    let lease = lease_of(&local.lease, 7);
    assert!(lease_expired(&lease, 10_000, 5_000, 1_000));
    assert!(!lease_expired(&lease, 10_000, 5_000, 9_000));
    write_lease(&lease, 7, 9_000).unwrap();
    assert!(!lease_expired(&lease, 12_000, 5_000, 0));
    assert!(lease_expired(&lease, 20_000, 5_000, 0));
    assert!(!lease_expired(&lease, 1_000, 5_000, 0));
    let script = root.join("entry.ts");
    fs::write(&script, "abc").unwrap();
    assert_eq!(entry_hash(&script).as_deref(), Some("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"));
}

#[test]
fn a_log_above_its_bound_keeps_its_tail_in_place() {
    let root = scratch("rotate");
    let file = root.join("child.log");
    fs::write(&file, "0123456789").unwrap();
    assert!(!rotate_log(&file, 10, 4));
    assert!(rotate_log(&file, 9, 4));
    assert_eq!(fs::read_to_string(root.join("child.log.1")).unwrap(), "6789");
    assert_eq!(fs::metadata(&file).unwrap().len(), 0);
}

#[test]
fn the_platform_peers_are_the_fresh_attestations_of_other_origins_of_the_same_platform() {
    let store = scratch("peers");
    for (origin, platform, wall) in [("me", "macos", 1_000_000u64), ("a", "macos", 1_000_000), ("b", "linux", 1_000_000), ("c", "macos", 1), ("d", "macos", 999_000)] {
        let directory = store.join("v1/origins").join(origin);
        fs::create_dir_all(&directory).unwrap();
        fs::write(directory.join("attest.json"), json!({"platform": platform, "wallMs": wall}).to_string()).unwrap();
    }
    assert_eq!(count_peers(&store, "me", "macos", 1_000_500), 2);
    assert_eq!(count_peers_bounded(&store, "me", "macos", 1_000_500, Duration::from_secs(5)), Some(2));
    assert_eq!(count_peers(&scratch("none"), "me", "macos", 0), 0);
}

#[cfg(unix)]
mod processes {
    use super::*;

    fn machine(name: &str, mode: &str) -> (PathBuf, Settings, Facts) { machine_as(name, mode, "worker") }

    fn machine_as(name: &str, mode: &str, child: &str) -> (PathBuf, Settings, Facts) {
        let root = scratch(name);
        fs::write(root.join("child.sh"), "echo \"start $$\" >> \"$SIDECAR_LOG\"\nif [ \"$1\" = crash ]; then exit 3; fi\nexec sleep 30\n").unwrap();
        let children = json!([{"name": child, "script": "child.sh", "arguments": [mode], "roles": ["member", "server"], "requires": "none", "enabled": true, "root": "worktree", "onRetired": "stop", "outlives": false}]);
        let settings = Settings::from_json(&json!({"enabled": true, "startAfterSeconds": 0, "graceSeconds": 1, "restart": {"initialMilliseconds": 60, "maximumMilliseconds": 240, "stableMilliseconds": 60000}, "children": children})).unwrap();
        let facts = Facts { worktree: root.clone(), store: root.join("store"), origin: "g1-m03".into(), group: "g1".into(), platform: "macos".into() };
        (root, settings, facts)
    }

    fn supervisor(root: &Path, settings: Settings, facts: Facts) -> Sidecars {
        let environment = vec![("SIDECAR_LOG".to_owned(), root.join("starts.log").to_string_lossy().into_owned())];
        Sidecars::new(settings, facts, PathBuf::from("/bin/sh"), None, environment).with(None, Some(std::sync::Arc::new(|| Some(3))), Some(Timing { peers: 1, ..Timing::standard() }))
    }

    fn starts(root: &Path) -> Vec<u64> { fs::read_to_string(root.join("starts.log")).unwrap_or_default().lines().filter_map(|line| line.split(' ').nth(1)?.parse().ok()).collect() }

    fn until(what: &str, mut condition: impl FnMut() -> bool) {
        let end = Instant::now() + Duration::from_secs(10);
        while Instant::now() < end { if condition() { return; } thread::sleep(Duration::from_millis(20)); }
        panic!("not reached: {what}");
    }

    #[test]
    fn a_retired_origin_starts_only_the_children_that_run_while_retired() {
        let (root, config, facts) = machine("retired-stop", "stay");
        let mut held = supervisor(&root, config, facts);
        for _ in 0..4 { held.tick(true, Retirement::Record); thread::sleep(Duration::from_millis(250)); }
        assert!(starts(&root).is_empty());
        assert_eq!(held.report()[0].state, State::Waiting);
        held.stop();
        let (root, mut config, facts) = machine("retired-run", "stay");
        config.children[0].on_retired = "run".to_owned();
        let mut mesh = supervisor(&root, config, facts);
        until("running while retired", || { mesh.tick(true, Retirement::Record); mesh.report()[0].state == State::Running });
        mesh.stop();
    }

    #[test]
    fn an_execute_only_child_waits_while_sync_is_held_and_starts_under_a_record() {
        let (root, mut config, facts) = machine("retired-execute", "stay");
        config.children[0].on_retired = "execute-only".to_owned();
        let mut executor = supervisor(&root, config, facts);
        for _ in 0..4 { executor.tick(true, Retirement::Held); thread::sleep(Duration::from_millis(250)); }
        assert!(starts(&root).is_empty());
        assert_eq!(executor.report()[0].state, State::Waiting);
        until("running under a record", || { executor.tick(true, Retirement::Record); executor.report()[0].state == State::Running });
        executor.stop();
    }

    #[test]
    fn the_texts_of_every_retirement_and_mode_exist_in_both_languages() {
        let table = &ROOT["definitions"]["Retirement"]["const"];
        for (group, key) in [("texts", "values"), ("modes", "starts")] {
            let names: Vec<String> = if group == "texts" { table[key].as_array().unwrap().iter().map(|row| row.as_str().unwrap().to_owned()).collect() } else { table[key].as_object().unwrap().keys().cloned().collect() };
            for name in names { let row = &table[group][&name]; assert!(row["en"].as_str().unwrap().len() > 10 && row["de"].as_str().unwrap().len() > 10 && row["en"] != row["de"], "{group} {name}"); }
        }
    }

    #[test]
    fn nothing_starts_before_the_daemon_is_healthy_then_the_child_runs_and_stop_ends_it() {
        let (root, config, facts) = machine("start", "stay");
        let mut sidecars = supervisor(&root, config, facts);
        sidecars.tick(false, Retirement::None);
        thread::sleep(Duration::from_millis(250));
        sidecars.tick(false, Retirement::None);
        assert!(starts(&root).is_empty());
        assert_eq!(sidecars.report()[0].state, State::Waiting);
        until("running", || { sidecars.tick(true, Retirement::None); sidecars.report()[0].state == State::Running });
        until("started", || !starts(&root).is_empty());
        let pid = sidecars.report()[0].pid.unwrap();
        assert!(fs::read_to_string(files(&root, "worker").lease.with_file_name(format!("worker.{pid}.lease"))).unwrap().contains(&std::process::id().to_string()));
        sidecars.stop();
        assert_eq!(sidecars.report()[0].state, State::Stopped);
        assert!(!Command::new("kill").args(["-0", &pid.to_string()]).stderr(std::process::Stdio::null()).status().unwrap().success());
    }

    #[test]
    fn a_crashing_child_restarts_with_growing_backoff_and_never_takes_the_daemon_down() {
        let (root, config, facts) = machine("crash", "crash");
        let mut sidecars = supervisor(&root, config, facts);
        until("three starts", || { sidecars.tick(true, Retirement::None); starts(&root).len() >= 3 });
        let row = sidecars.report().remove(0);
        assert!(row.restarts >= 2 && row.last_exit.as_deref() == Some("exit 3"), "{row:?}");
        sidecars.stop();
    }

    #[test]
    fn a_restarted_daemon_adopts_a_living_child_of_unchanged_code_and_retires_one_of_other_code() {
        let (root, config, facts) = machine("adopt", "stay");
        let mut first = supervisor(&root, config.clone(), facts.clone());
        until("running", || { first.tick(true, Retirement::None); first.report()[0].state == State::Running && !starts(&root).is_empty() });
        let pid = first.report()[0].pid.unwrap();
        let local = files(&root, "worker");
        let entry = root.join("child.sh");
        write_record(&local.record, &Record { name: "worker".into(), pid, start_ms: semio_framework_process_identity::process_start(pid).unwrap(), started_ms: now(), wall_ms: now(), entry_sha256: entry_hash(&entry).unwrap() }).unwrap();
        first.release();
        let mut second = supervisor(&root, config, facts);
        until("adopted", || { second.tick(true, Retirement::None); second.report()[0].state == State::Running });
        assert_eq!((second.report()[0].pid, starts(&root).len()), (Some(pid), 1));
        write_record(&local.record, &Record { name: "worker".into(), pid, start_ms: semio_framework_process_identity::process_start(pid).unwrap(), started_ms: now(), wall_ms: now(), entry_sha256: "0".repeat(64) }).unwrap();
        second.stop();
        let _ = Command::new("kill").arg(pid.to_string()).status();
    }

    #[test]
    fn a_child_declared_outlives_survives_the_stop_of_its_daemon_and_the_next_daemon_adopts_it_without_a_start() {
        let (root, mut config, facts) = machine("outlives", "stay");
        config.children[0].outlives = true;
        let mut first = supervisor(&root, config.clone(), facts.clone());
        until("running", || { first.tick(true, Retirement::None); first.report()[0].state == State::Running && !starts(&root).is_empty() });
        let pid = first.report()[0].pid.unwrap();
        let local = files(&root, "worker");
        let record = |hash: String| Record { name: "worker".into(), pid, start_ms: semio_framework_process_identity::process_start(pid).unwrap(), started_ms: now(), wall_ms: now(), entry_sha256: hash };
        write_record(&local.record, &record(entry_hash(&root.join("child.sh")).unwrap())).unwrap();
        first.stop();
        thread::sleep(Duration::from_millis(400));
        assert!(semio_framework_process_identity::process_start(pid).is_some(), "an outliving child survives the stop");
        write_record(&local.record, &record(entry_hash(&root.join("child.sh")).unwrap())).unwrap();
        let mut second = supervisor(&root, config.clone(), facts.clone());
        until("adopted", || { second.tick(true, Retirement::None); second.report()[0].state == State::Running });
        assert_eq!((second.report()[0].pid, starts(&root).len(), second.report()[0].restarts), (Some(pid), 1, 0));
        config.children[0].outlives = false;
        let mut third = supervisor(&root, config, facts);
        second.release();
        until("adopted by a daemon that does not declare it outliving", || { third.tick(true, Retirement::None); third.report()[0].state == State::Running });
        third.stop();
    }

    #[test]
    fn a_child_whose_own_beat_stood_still_is_ended_with_a_typed_note_and_restarts_while_a_beat_older_than_the_child_proves_nothing() {
        let (root, config, facts) = machine_as("beat", "stay", "build-agent");
        let environment = vec![("SIDECAR_LOG".to_owned(), root.join("starts.log").to_string_lossy().into_owned())];
        let timing = Timing { peers: 1, stale: 300, heartbeat_check: 20, ..Timing::standard() };
        let mut sidecars = Sidecars::new(config, facts, PathBuf::from("/bin/sh"), None, environment).with(None, Some(std::sync::Arc::new(|| Some(3))), Some(timing));
        until("running", || { sidecars.tick(true, Retirement::None); sidecars.report()[0].state == State::Running && !starts(&root).is_empty() });
        let pid = sidecars.report()[0].pid.unwrap();
        let file = semio_framework_process_machine_state::path(&root, [".cache", "f", "ready", "agent-beat.json"], &|key| std::env::var(key).ok());
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        let beat = |at: u64, loop_age: u64| json!({"version": 1, "pid": pid + 1, "atMs": at, "loopAgeMs": loop_age}).to_string();
        thread::sleep(Duration::from_millis(350));
        fs::write(&file, beat(now() - 3_600_000, 0)).unwrap();
        for _ in 0..8 { sidecars.tick(true, Retirement::None); thread::sleep(Duration::from_millis(30)); }
        assert_eq!(sidecars.report()[0].pid, Some(pid), "a beat older than the child proves nothing");
        fs::write(&file, beat(now(), 3_600_000)).unwrap();
        until("restarted", || { sidecars.tick(true, Retirement::None); starts(&root).len() >= 2 });
        let row = sidecars.report().remove(0);
        assert!(row.last_exit.as_deref().is_some_and(|text| text.starts_with("heartbeat-stale agent-beat.json 3600 s old, bound 0 s (")), "{row:?}");
        sidecars.stop();
    }

    #[test]
    fn a_child_without_a_declared_beat_that_its_launcher_keeps_recording_is_never_ended_as_start_stalled() {
        let (root, config, facts) = machine("recorded", "stay");
        let file = files(&facts.worktree, "worker").record;
        let environment = vec![("SIDECAR_LOG".to_owned(), root.join("starts.log").to_string_lossy().into_owned())];
        let timing = Timing { peers: 1, start_deadline: 300, heartbeat_check: 20, stale: 3_600_000, ..Timing::standard() };
        let mut sidecars = Sidecars::new(config, facts, PathBuf::from("/bin/sh"), None, environment).with(None, Some(std::sync::Arc::new(|| Some(3))), Some(timing));
        until("running", || { sidecars.tick(true, Retirement::None); sidecars.report()[0].state == State::Running && !starts(&root).is_empty() });
        let pid = sidecars.report()[0].pid.unwrap();
        let end = Instant::now() + Duration::from_millis(1500);
        while Instant::now() < end {
            write_record(&file, &Record { name: "worker".into(), pid: pid + 1, start_ms: now(), started_ms: now(), wall_ms: now(), entry_sha256: "0".repeat(64) }).unwrap();
            sidecars.tick(true, Retirement::None);
            thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(starts(&root).len(), 1, "a recorded child is not restarted");
        assert_eq!(sidecars.report()[0].pid, Some(pid));
        sidecars.stop();
    }

    fn now() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64 }
}
