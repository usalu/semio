//! 🧪️ The native reader and renderer use the shared oracle vectors.

use super::{blocker, last_causes, read, report, select_origin};
use serde_json::{Value, json};
use std::{fs, time::{Duration, UNIX_EPOCH}};

#[test]
fn scheduler_registration_matches_the_neutral_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("../🧪️cases.json")).unwrap();
    for row in fixture["schedulerObservations"].as_array().unwrap() {
        let origin = row["origin"].as_str().unwrap();
        let mut workers = [blocker(origin, 1000, &json!({"credential":true,"ready":{"ready":true,"updatedMs":999}})),
            blocker("g1-retired", 1000, &json!({"retired":{"retired":true}}))];
        let roster = row["workers"].as_array().map(|records| {
            Value::Array(records.iter().map(|record| {
                let values = [("OSFamily", "os"), ("Arch", "arch")].into_iter().flat_map(|(name, key)| {
                    record[key].as_array().unwrap().iter().map(move |value| json!({"name":name,"value":value}))
                }).collect::<Vec<_>>();
                json!({"origin":record["origin"],"properties":values,"concurrency":1,"running":0})
            }).collect())
        }).ok_or("unavailable");
        super::observe_scheduler(&mut workers, || roster, || 1001);
        assert_eq!(json!(workers[0].observation.scheduler), json!({"state":row["state"],"atMs":1001}), "{}", row["name"]);
        assert_eq!(workers[1].kind, "retired");
        assert!(workers[1].observation.scheduler.is_none());
        assert_eq!(super::exit_code(&workers[..1]), row["exit"].as_i64().unwrap() as i32);
    }
    let mut blocked = [blocker("g1-retired", 1000, &json!({"retired":{"retired":true}}))];
    super::observe_scheduler(&mut blocked, || panic!("a setup blocker already decides"), || 1001);
}

#[test]
fn bilingual_blockers_match_the_python_vectors() {
    let fixture: Value = serde_json::from_str(include_str!("../🧪️cases.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let evidence = &row["evidence"];
        let actual = blocker(evidence["origin"].as_str().unwrap(), evidence["nowMs"].as_u64().unwrap(), evidence);
        assert_eq!(actual.kind, row["expected"]["kind"], "{}", row["name"]);
        assert_eq!(actual.en, row["expected"]["en"], "{}", row["name"]);
        assert_eq!(actual.de, row["expected"]["de"], "{}", row["name"]);
        if !row["binary"].is_null() { assert_eq!(serde_json::to_value(&actual.binary).unwrap(), row["binary"], "{}", row["name"]); }
    }
}

#[test]
fn the_store_reports_the_sealed_fallback_and_compares_repo_generations_with_the_server() {
    let root = std::env::temp_dir().join(format!("blocker-binary-{}", std::process::id()));
    struct Fixture(std::path::PathBuf);
    impl Drop for Fixture {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }
    let fixture = Fixture(root);
    let (fresh, old) = ("c".repeat(64), "d".repeat(64));
    let origin = |name: &str, ready: Value| {
        let folder = fixture.0.join("v1/origins").join(name);
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("fleet-auth.json"), b"{}").unwrap();
        let mut record = json!({"version":1,"origin":name,"state":"ready","platform":"linux","ready":true,"stage":null,"stageIndex":0,"stageCount":5,"updatedMs":999999});
        record.as_object_mut().unwrap().extend(ready.as_object().unwrap().clone());
        fs::write(folder.join("ready.json"), record.to_string()).unwrap();
    };
    origin("g1-server", json!({"state":"server","generation":fresh}));
    origin("g1-m01", json!({"generation":fresh}));
    origin("g1-m02", json!({"generation":old}));
    origin("g1-m03", json!({}));
    origin("g1-m04", json!({"generation":fresh,"fallback":{"version":1,"digest":"a".repeat(64),"reason":"Cannot find module"}}));
    let rows = serde_json::to_value(read(&fixture.0, None, || 1000000).unwrap()).unwrap();
    let seen: Vec<(String, String, String)> = rows.as_array().unwrap().iter()
        .map(|row| (row["origin"].as_str().unwrap().into(), row["kind"].as_str().unwrap().into(), row["binary"]["state"].as_str().unwrap().into())).collect();
    assert_eq!(seen, [("g1-m01","ready","current"),("g1-m02","binary-behind","behind"),("g1-m03","ready","unreported"),("g1-m04","sealed-fallback","current")]
        .map(|(a, b, c)| (a.to_string(), b.to_string(), c.to_string())));
    assert!(rows[3]["en"].as_str().unwrap().contains("Cannot find module"));
}

#[test]
fn the_store_names_the_switch_that_keeps_the_readiness_role_off_until_a_later_readiness_record() {
    let root = std::env::temp_dir().join(format!("blocker-roles-{}", std::process::id()));
    struct Fixture(std::path::PathBuf);
    impl Drop for Fixture {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }
    let fixture = Fixture(root);
    let origin = |name: &str, updated: u64, ready: Value| {
        let folder = fixture.0.join("v1/origins").join(name);
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("fleet-auth.json"), b"{}").unwrap();
        fs::write(folder.join("ready.json"), json!({"version":1,"origin":name,"state":"ready","platform":"linux","ready":true,"stage":null,"stageIndex":5,"stageCount":5,"updatedMs":updated}).to_string()).unwrap();
        fs::write(folder.join("roles.json"), json!({"version":1,"pid":4242,"agentVersion":"0123456789abcdef","wallMs":2000000,"roles":{"ready":ready}}).to_string()).unwrap();
    };
    origin("g1-m01", 1000000, json!({"state":"off","switch":"SEMIO_READY","atMs":2000000}));
    origin("g1-m02", 9990000, json!({"state":"off","switch":"SEMIO_READY","atMs":2000000}));
    origin("g1-m03", 1000000, json!({"state":"started","atMs":2000000}));
    origin("g1-m04", 1000000, json!({"state":"off","switch":"SEMIO_ELSEWHERE","atMs":2000000}));
    let rows = serde_json::to_value(read(&fixture.0, None, || 10000000).unwrap()).unwrap();
    let kinds: Vec<(&str, &str)> = rows.as_array().unwrap().iter().map(|row| (row["origin"].as_str().unwrap(), row["kind"].as_str().unwrap())).collect();
    assert_eq!(kinds, [("g1-m01", "roles-off"), ("g1-m02", "ready"), ("g1-m03", "unverified-record"), ("g1-m04", "unverified-record")]);
    assert_eq!(rows[0]["en"], "g1-m01: roles switched off by SEMIO_READY=off in the service environment (operator); its build agent starts no readiness role until the switch is removed and the agent is restarted.");
    assert_eq!(rows[0]["de"], "g1-m01: Rollen durch SEMIO_READY=off in der Dienstumgebung abgeschaltet (Betreiber); sein Build-Agent startet keine Bereitschaftsrolle, bis der Schalter entfernt und der Agent neu gestartet ist.");
}

#[test]
fn current_setup_requires_a_fresh_readiness_record() {
    let fixture: Value = serde_json::from_str(include_str!("../🧪️cases.json")).unwrap();
    for row in fixture["readinessObservations"].as_array().unwrap() {
        let ready = (row["hasRecord"] != false).then(|| serde_json::json!({"ready": true, "updatedMs": row["recordUpdatedMs"]}));
        let evidence = serde_json::json!({"credential": true, "ready": ready, "heartbeatUpdatedMs": row["heartbeatUpdatedMs"]});
        let worker = serde_json::to_value(blocker("g1-m03", row["atMs"].as_u64().unwrap(), &evidence)).unwrap();
        let observed_record = row["recordUpdatedMs"].as_u64().filter(|&value| value > 0);
        assert_eq!(worker["kind"], row["kind"], "{}", row["name"]);
        assert_eq!(worker["observation"], serde_json::json!({
            "atMs": row["atMs"], "recordUpdatedMs": observed_record,
            "heartbeatUpdatedMs": row["heartbeatUpdatedMs"], "freshness": row["freshness"],
        }), "{}", row["name"]);
    }
}

#[test]
fn named_read_preserves_the_physical_heartbeat_without_reviving_old_setup() {
    let root = std::env::temp_dir().join(format!("blocker-observation-{}", std::process::id()));
    struct Fixture(std::path::PathBuf);
    impl Drop for Fixture {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }
    let fixture = Fixture(root);
    let worker = fixture.0.join("v1/origins/g1-m20");
    fs::create_dir_all(&worker).unwrap();
    fs::write(worker.join("ready.json"), br#"{"ready":true,"updatedMs":300000}"#).unwrap();
    fs::write(worker.join("fleet-auth.json"), b"{}").unwrap();
    fs::File::create(worker.join("head.json")).unwrap()
        .set_times(fs::FileTimes::new().set_modified(UNIX_EPOCH + Duration::from_secs(920))).unwrap();
    let observed = serde_json::to_value(read(&fixture.0, Some("m20"), || 1000000).unwrap()).unwrap();
    assert_eq!(observed[0]["kind"], "unverified-record");
    assert_eq!(observed[0]["observation"], json!({
        "atMs": 1000000, "recordUpdatedMs": 300000, "heartbeatUpdatedMs": 920000, "freshness": "stale",
    }));
    fs::write(worker.join("ready.json"), br#"{"ready":true,"updatedMs":999999,"refusal":{"code":"bootstrap-refused","en":"refused","de":"verweigert"}}"#).unwrap();
    let refused = serde_json::to_value(read(&fixture.0, Some("g1-m20"), || 1000000).unwrap()).unwrap();
    assert_eq!(refused[0]["kind"], "refusal");
    assert!(refused[0]["en"].as_str().unwrap().contains("bootstrap-refused"));
    fs::write(worker.join("ready.json"), br#"{"version":1,"origin":"different-origin","platform":"linux","state":"ready","ready":true,"updatedMs":999999}"#).unwrap();
    assert_eq!(read(&fixture.0, Some("g1-m20"), || 1000000).unwrap()[0].kind, "unverified-record");
    fs::write(worker.join("ready.json"), br#"{"version":1,"origin":"g1-m20","platform":"linux","state":"ready","ready":true,"updatedMs":999999}"#).unwrap();
    assert_eq!(read(&fixture.0, Some("g1-m20"), || 1000000).unwrap()[0].kind, "ready");
}

#[test]
fn exact_worker_reads_survive_a_capped_roster_without_hiding_omissions() {
    let root = std::env::temp_dir().join(format!("blocker-roster-{}", std::process::id()));
    struct Fixture(std::path::PathBuf);
    impl Drop for Fixture {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }
    let fixture = Fixture(root);
    let origins = fixture.0.join("v1/origins");
    let policy = &super::READINESS_SCHEMA["definitions"]["WorkerReadPolicy"]["const"];
    let maximum = policy["maximumOrigins"].as_u64().unwrap();
    fs::create_dir_all(&origins).unwrap();
    for index in 0..=maximum { fs::create_dir(origins.join(format!("fleet-peer-{index}"))).unwrap(); }
    assert!(matches!(read(&fixture.0, None, || 1000000), Err("observation-limit")));
    assert!(matches!(read(&fixture.0, Some("peer-0"), || 1000000), Err("observation-limit")));
    assert_eq!(read(&fixture.0, Some("fleet-peer-0"), || 1000000).unwrap()[0].kind, "credential");
}

#[test]
fn a_unique_short_origin_matches_without_changing_exact_names() {
    let names = ["g1-m01".to_owned(), "g1-m03".to_owned(), "g2-m01".to_owned()];
    assert_eq!(select_origin("g1-m01", &names), Some("g1-m01"));
    assert_eq!(select_origin("M03", &names), Some("g1-m03"));
    assert_eq!(select_origin("m01", &names), None);
}

#[test]
fn a_blocked_report_retains_the_machine_facing_shape() {
    let fixture: Value = serde_json::from_str(include_str!("../🧪️cases.json")).unwrap();
    let worker = blocker("g1-m03", 1, &serde_json::json!({"credential": true}));
    assert_eq!(report(&[worker], None), fixture["reports"]["blocked"]);
    assert_eq!(report(&[], Some("unknown-worker")), fixture["reports"]["unknown"]);
}

#[test]
fn a_fresh_serve_verdict_names_a_worker_that_does_not_serve_and_one_that_serves_its_previous_implementation() {
    let root = std::env::temp_dir().join(format!("blocker-serving-{}", std::process::id()));
    struct Fixture(std::path::PathBuf);
    impl Drop for Fixture {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }
    let fixture = Fixture(root);
    let fixture_cases: Value = serde_json::from_str(include_str!("../🧪️cases.json")).unwrap();
    let verdict = |name: &str| fixture_cases["cases"].as_array().unwrap().iter().find(|row| row["name"] == name).unwrap()["evidence"]["serving"].clone();
    let (promoting, previous) = (verdict("a ready worker whose new implementation is being promoted serves nothing until promoted"),
        verdict("a ready worker that serves its previous implementation while the new one is promoted is ready and says so"));
    let origin = |name: &str, serving: &Value, updated: u64| {
        let folder = fixture.0.join("v1/origins").join(name);
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("fleet-auth.json"), b"{}").unwrap();
        fs::write(folder.join("ready.json"), json!({"version":1,"origin":name,"state":"ready","platform":"linux","ready":true,"stage":null,"stageIndex":0,"stageCount":5,"updatedMs":999999}).to_string()).unwrap();
        fs::write(folder.join("serving.json"), json!({"version":1,"origin":name,"updatedMs":updated,"verdict":serving}).to_string()).unwrap();
    };
    origin("g1-m11", &promoting, 999_000);
    origin("g1-m12", &previous, 999_000);
    origin("g1-m13", &promoting, 940_000);
    let mut workers = read(&fixture.0, None, || 1_000_000).unwrap();
    let rows = serde_json::to_value(&workers).unwrap();
    let seen: Vec<(&str, &str)> = rows.as_array().unwrap().iter().map(|row| (row["origin"].as_str().unwrap(), row["kind"].as_str().unwrap())).collect();
    assert_eq!(seen, [("g1-m11", "not-serving"), ("g1-m12", "ready"), ("g1-m13", "ready")]);
    assert_eq!(rows[0]["serving"], promoting);
    assert!(rows[2].get("serving").is_none());
    assert_eq!(rows[0]["en"], "g1-m11: ready, but not serving until promoted: the new implementation has been promoting for 42 s.");
    let roster = json!(["g1-m12", "g1-m13"].map(|origin| json!({"origin":origin,"concurrency":1,"running":0,"properties":[{"name":"OSFamily","value":"linux"},{"name":"Arch","value":"amd64"}]})));
    super::observe_scheduler(&mut workers, || Ok(roster), || 1_000_001);
    assert_eq!(workers[1].en, format!("g1-m12: {}; registered with the scheduler.", previous["en"].as_str().unwrap()));
    assert_eq!(workers[1].de, format!("g1-m12: {}; beim Scheduler registriert.", previous["de"].as_str().unwrap()));
    assert_eq!(workers[2].en, "g1-m13: reports setup ready and is registered with the scheduler.");
    assert_eq!(super::exit_code(&workers), 1);
    assert_eq!(super::exit_code(&workers[1..]), 0);
}

#[test]
fn the_last_cause_of_each_stage_matches_the_shared_vectors() {
    let fixture: Value = serde_json::from_str(include_str!("../🧪️cases.json")).unwrap();
    for row in fixture["lastCauses"].as_array().unwrap() {
        assert_eq!(last_causes(&row["timings"]), row["expected"], "{}", row["name"]);
    }
}

#[test]
fn a_store_names_the_cause_of_a_supervisor_stop_and_of_a_run_without_output() {
    let root = std::env::temp_dir().join(format!("blocker-cause-{}", std::process::id()));
    struct Fixture(std::path::PathBuf);
    impl Drop for Fixture {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }
    let fixture = Fixture(root);
    let causes: Value = serde_json::from_str(include_str!("../🧪️cases.json")).unwrap();
    let vector = &causes["lastCauses"][0]["timings"]["runs"];
    let (stalled, silent) = (vector[0]["cause"].clone(), vector[1]["cause"].clone());
    let origin = |name: &str, stage: &str, runs: Value| {
        let folder = fixture.0.join("v1/origins").join(name);
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("fleet-auth.json"), b"{}").unwrap();
        fs::write(folder.join("ready.json"), json!({"version":1,"origin":name,"state":"ready","platform":"linux","ready":false,"stage":stage,"stageIndex":2,"stageCount":5,"fault":"boom","updatedMs":999999}).to_string()).unwrap();
        fs::write(folder.join("ready-timings.json"), json!({"version":1,"origin":name,"updatedMs":999000,"runs":runs}).to_string()).unwrap();
    };
    let run = |stage: &str, ended: u64, cause: &Value| json!({"stage":stage,"startedMs":1,"endedMs":ended,"seconds":1,"exit":1,"outcome":"stage-failed","peakMegabytes":null,"attempts":1,"digest":null,"cause":cause});
    origin("g1-m16", "native", json!([run("native", 960_000, &stalled)]));
    origin("g1-m17", "repo-mcp", json!([run("repo-mcp", 905_000, &silent)]));
    let rows = serde_json::to_value(read(&fixture.0, None, || 1_000_000).unwrap()).unwrap();
    assert_eq!(rows[0]["en"], format!("g1-m16: working in stage native 2/5: boom; last cause in stage native: {}", stalled["en"].as_str().unwrap()));
    assert_eq!(rows[0]["de"], format!("g1-m16: arbeitet in Stufe native 2/5: boom; letzte Ursache in Stufe native: {}", stalled["de"].as_str().unwrap()));
    assert_eq!(rows[0]["lastCause"], json!({"stage":"native","endedMs":960_000,"cause":stalled}));
    assert_eq!(rows[1]["en"], "g1-m17: working in stage repo-mcp 2/5: boom; last cause in stage repo-mcp: no output; exit 1");
    assert_eq!(rows[1]["de"], "g1-m17: arbeitet in Stufe repo-mcp 2/5: boom; letzte Ursache in Stufe repo-mcp: keine Ausgabe; Exit 1");
    assert_eq!(rows[1]["lastCause"]["cause"]["kind"], "no-output");
}

