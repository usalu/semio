//! 🧪️ Plays the language-agnostic ensure fixture (also played by `🟦️.ts` and `🐍️.py`) and runs the step end to end against a temporary store with a stub runtime: the notice texts, the stamp, the bounded retry and the hash check of the source snapshot.

use super::*;

fn fixture() -> Value { serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🛰️ensure.json")).unwrap() }

#[test]
fn the_ensure_rules_give_the_verdicts_of_the_fixture() {
    let (fixture, policy) = (fixture(), policy());
    for case in fixture["gateVersion"].as_array().unwrap() { assert_eq!(gate_version(case["text"].as_str().unwrap(), policy), case["expected"].as_i64().unwrap(), "{}", case["text"]); }
    for case in fixture["decision"].as_array().unwrap() { assert_eq!(decision(&case["facts"], policy), case["expected"].as_str().unwrap(), "{}", case["name"]); }
    for case in fixture["pick"].as_array().unwrap() { assert_eq!(pick(case["candidates"].as_array().unwrap(), policy), case["expected"].as_str().map(String::from), "{}", case["name"]); }
}

#[test]
fn the_sha256_of_the_hash_crate_is_the_published_vector() {
    assert_eq!(sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
}

#[test]
fn retry_observes_process_liveness_only_when_eligible_to_enrol() {
    for row in fixture()["decision"].as_array().unwrap() {
        let Some(expected_probe) = row["retryProbe"].as_bool() else { continue };
        let mut facts = row["facts"].clone();
        let live = facts["stamp"]["alive"].as_bool().unwrap();
        facts["stamp"]["alive"] = json!(false);
        let mut observed = false;
        let retry = retry_liveness(&mut facts, policy(), || { observed = true; live });
        assert_eq!(observed, expected_probe, "{}", row["name"]);
        assert_eq!(retry, (row["expected"] == "run").then_some(live), "{}", row["name"]);
    }
}

#[test]
fn snapshot_discovery_retains_only_the_newest_entries_in_stable_order() {
    for row in fixture()["snapshotWindow"].as_array().unwrap() {
        let entries = row["times"].as_array().unwrap().iter().enumerate().map(|(index, time)| {
            (UNIX_EPOCH + Duration::from_secs(time.as_u64().unwrap()), PathBuf::from(index.to_string()))
        });
        let selected = newest_snapshots(entries, row["limit"].as_u64().unwrap() as usize);
        let expected = row["expected"].as_array().unwrap().iter().map(|index| PathBuf::from(index.to_string())).collect::<Vec<_>>();
        assert_eq!(selected, expected, "{}", row["name"]);
    }
}

#[test]
fn snapshot_file_budget_probes_at_most_one_byte_past_the_limit() {
    for row in fixture()["fileBudget"].as_array().unwrap() {
        let mut bytes = std::io::Cursor::new(row["bytes"].as_str().unwrap().as_bytes());
        assert_eq!(read_bounded(&mut bytes, row["limit"].as_u64().unwrap()).is_some(), row["accepted"] == true, "{}", row["name"]);
        assert_eq!(bytes.position(), row["read"].as_u64().unwrap(), "{}", row["name"]);
    }
}

#[test]
fn every_notice_has_both_languages_and_no_open_placeholder() {
    for key in ["mesh.ensure-started", "mesh.ensure-no-source", "mesh.ensure-no-runtime", "mesh.ensure-failed"] {
        let value = notice(key, &[("origin", "g1-m11".into()), ("digest", "d".into()), ("runtime", "r".into()), ("log", "l".into()), ("store", "s".into()), ("minutes", "10".into()), ("candidates", "c".into()), ("error", "e".into())]);
        for language in ["en", "de"] { let text = value[language].as_str().unwrap(); assert!(text.contains("g1-m11") && !text.contains('{'), "{key} {language}"); }
        assert_ne!(value["en"], value["de"]);
    }
}

#[cfg(unix)]
#[test]
fn a_machine_without_a_mesh_starts_the_enrolment_from_the_verified_snapshot_once_per_interval() {
    use std::os::unix::fs::PermissionsExt;
    let base = std::env::temp_dir().join(format!("semio-ensure-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let (home, store, root) = (base.join("home"), base.join("store"), base.join("worktree"));
    let rule = &policy()["ensure"];
    let (program, statfs) = (rule["program"].as_str().unwrap().to_string(), format!("{}x.mjs", rule["required"][1].as_str().unwrap()));
    let digest = "a".repeat(64);
    let snapshot = store.join("v1/bootstrap/code").join(&digest);
    let rows: Vec<Value> = [(&program, "program"), (&statfs, "statfs")].iter().map(|(path, body)| {
        let file = join(&snapshot.join("files"), &path.split('/').map(String::from).collect::<Vec<_>>());
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, body).unwrap();
        json!({"path": path, "sha256": sha256_hex(body.as_bytes()), "bytes": body.len()})
    }).collect();
    fs::write(snapshot.join("sealed.json"), json!({"version": 1, "digest": digest, "createdMs": 1, "moduleRoot": "m", "files": rows}).to_string()).unwrap();
    fs::create_dir_all(root.join(".cache/f")).unwrap();
    fs::write(root.join(".cache/f/machine.json"), json!({"originId": "g1-test", "storeRoot": store.display().to_string()}).to_string()).unwrap();
    fs::create_dir_all(home.join(".bun/bin")).unwrap();
    let stub = home.join(".bun/bin/bun");
    fs::write(&stub, "#!/bin/sh\necho \"$@\" > \"$HOME/stub-arguments\"\n").unwrap();
    fs::set_permissions(&stub, fs::Permissions::from_mode(0o755)).unwrap();
    std::env::set_var("HOME", &home);
    std::env::set_var("SEMIO_FLEET_MESH_DIR", home.join("fleet/mesh"));
    let flight = &fixture()["enrolmentFlight"];
    fs::create_dir_all(home.join("fleet")).unwrap();
    let lock = fs::File::create(home.join("fleet/ensure.lock")).unwrap();
    lock.try_lock().unwrap();
    assert_eq!(ensure_now(&root).is_some(), flight["enrolWhileHeld"] == true);
    assert!(!home.join("fleet/ensure.json").exists(), "a follower cannot publish a stamp");
    lock.unlock().unwrap();
    let blocked_stamp = home.join("fleet/ensure.json");
    fs::create_dir(&blocked_stamp).unwrap();
    assert_eq!(ensure_now(&root).is_some(), flight["enrolWithBlockedStamp"] == true);
    assert!(!home.join("fleet/ensure.log").exists(), "a launch requires a published attempt stamp");
    fs::remove_dir(blocked_stamp).unwrap();
    let mut first = ensure_now(&root).expect("started");
    for _ in 0..40 { if first["key"] != "mesh.ensure-failed" { break; } std::thread::sleep(Duration::from_millis(50)); let _ = fs::remove_file(home.join("fleet/ensure.json")); first = ensure_now(&root).expect("started"); }
    assert_eq!(first["key"], "mesh.ensure-started");
    assert_eq!(first["key"] == "mesh.ensure-started", flight["enrolAfterRelease"] == true);
    assert!(first["de"].as_str().unwrap().contains("Store-Schnappschuss"));
    for _ in 0..50 { if home.join("stub-arguments").exists() { break; } std::thread::sleep(Duration::from_millis(100)); }
    let arguments = fs::read_to_string(home.join("stub-arguments")).unwrap();
    assert!(arguments.contains("enrol --origin g1-test --store") && arguments.contains(&format!("--worktree {}", root.display())) && arguments.contains(&digest));
    assert!(ensure_now(&root).is_none(), "the stamp bounds the next try");
    let stamp: Value = serde_json::from_str(&fs::read_to_string(home.join("fleet/ensure.json")).unwrap()).unwrap();
    assert_eq!(stamp["digest"], json!(digest));
    fs::write(snapshot.join("files").join(&program), "tampered").unwrap();
    fs::remove_file(home.join("fleet/ensure.json")).unwrap();
    assert_eq!(ensure_now(&root).unwrap()["key"], "mesh.ensure-no-source", "a changed file disqualifies the snapshot");
    assert!(fs::read_to_string(home.join("fleet/ensure.log")).unwrap().contains("mesh.ensure-no-source"));
    let _ = fs::remove_dir_all(&base);
}

#[cfg(unix)]
#[test]
fn a_store_that_never_answers_is_named_within_the_deadline_and_counts_as_closed() {
    let root = std::env::temp_dir().join(format!("mesh-silent-{}-{}", std::process::id(), now_ms()));
    fs::create_dir_all(root.join(".cache").join("f")).unwrap();
    fs::write(root.join(".cache").join("f").join("machine.json"), json!({"originId": "m", "storeRoot": root.join("never-there")}).to_string()).unwrap();
    let hangs = |_: &Path| { let mut command = Command::new("sleep"); command.arg("30"); command };
    let started = std::time::Instant::now();
    assert_eq!(ensure_through(&root, hangs).unwrap()["key"], "mesh.ensure-store-silent");
    assert!(started.elapsed() >= Duration::from_millis(policy()["ensure"]["storeDeadlineMilliseconds"].as_u64().unwrap()) && started.elapsed() < Duration::from_secs(5));
    let again = std::time::Instant::now();
    assert_eq!(ensure_through(&root, |_| panic!("a closed store is not asked again")).unwrap()["key"], "mesh.ensure-store-silent");
    assert!(again.elapsed() < Duration::from_millis(100));
    fs::remove_file(join(&root, &text_list(&policy()["ensure"]["closedFile"]))).unwrap();
    let answers = |answered: &Path| { let mut command = Command::new("touch"); command.arg(answered); command };
    assert!(ensure_through(&root, answers).is_none(), "a store that answers is not named");
    let _ = fs::remove_dir_all(root);
}
