use super::*;
use serde_json::json;

#[test]
fn cargo_phase_timelines_match_the_cross_language_contract() {
    let vectors: Value = serde_json::from_str(include_str!("../../🧪️tests/cargo-phase-vectors.json")).unwrap();
    let ms = |value| Duration::from_millis(value);
    let finish = "{\"reason\":\"build-finished\",\"success\":true}\n";
    let oversized = format!("{}{finish}", " ".repeat(65537));
    for row in vectors["timelines"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let mut phases = Phases::new(ms(100), ms(50)).unwrap();
        for event in row["events"].as_array().unwrap() {
            let elapsed = ms(event[0].as_u64().unwrap());
            let text = match event[1].as_str().unwrap() {
                "artifact" => "{\"reason\":\"compiler-artifact\"}\n",
                "finish" => finish,
                "failed" => "{\"reason\":\"build-finished\",\"success\":false}\n",
                "invalid" => "{\"reason\":\"build-finished\",\"success\":\"true\"}\n",
                "partial" => finish.trim_end(),
                "oversized" => &oversized,
                _ => panic!("unknown event in {name}"),
            };
            let (head, tail) = text.as_bytes().split_at(7);
            phases.write(elapsed, head);
            phases.write(elapsed, tail);
        }
        assert_eq!(phases.started, row["started"].as_bool().unwrap(), "{name}");
        let status = phases.finish(ms(row["settle"].as_u64().unwrap()), 0);
        let diagnostic = port()["phaseErrors"].get(status.to_string()).and_then(Value::as_str);
        assert_eq!(diagnostic, row["error"].as_str(), "{name}");
    }
}

#[test]
fn cargo_worker_only_accepts_a_closed_admitted_test() {
    let root = std::env::current_dir().unwrap().canonicalize().unwrap();
    let arguments = ["cargo", "--store=shared", "--configuration=prototype", "--", "test",
        "-p", "semio-sample", "--lib", "--message-format=json-render-diagnostics"];
    let wire = json!({"version":1,"arguments":arguments,"preparationMs":100,"executionMs":50,"verdict":"counts.json"});
    let mut unowned = wire.clone();
    unowned.as_object_mut().unwrap().remove("verdict");
    assert!(Request::open(&unowned.to_string()).is_none());
    let input = |wire: &Value| Request::open(&wire.to_string());
    let request = input(&wire).unwrap();
    let mut launch = vec!["repo"];
    launch.extend(arguments);
    let original = json!({"version":1,"policy":{"owner":"test-file","maximumElapsedMilliseconds":0},
        "deadlineEpochMilliseconds":null,"capabilities":{"workspaceRoot":root,"launches":[launch]}});
    assert!(request.admitted(&original, &root));
    let mut forged = original.clone();
    forged["capabilities"]["launches"][0][7] = json!("unadmitted-package");
    assert!(!request.admitted(&forged, &root));
    let mut altered = wire.clone();
    altered["arguments"][7] = json!("--workspace");
    assert!(input(&altered).is_none());
    let mut unbounded = wire;
    unbounded["executionMs"] = json!(0);
    assert!(input(&unbounded).is_none());
}

#[test]
fn cargo_selections_match_the_language_neutral_contract() {
    let vectors: Value = serde_json::from_str(include_str!("../../🧪️tests/cargo-selection-vectors.json")).unwrap();
    let root = std::env::current_dir().unwrap().canonicalize().unwrap();
    for row in vectors["selections"].as_array().unwrap() {
        let mut arguments = crate::direct_test_file::cargo_test_ingress_arguments().map(str::to_owned).collect::<Vec<_>>();
        arguments.extend(row["arguments"].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_owned()));
        let wire = json!({"version":1,"arguments":arguments,"preparationMs":100,"executionMs":50,"verdict":"counts.json"});
        let request = Request::open(&wire.to_string());
        assert_eq!(request.is_some(), row["accepted"].as_bool().unwrap(), "{}", row["name"]);
        if let Some(request) = request {
            let mut launch = vec!["repo".to_owned()];
            launch.extend(arguments.clone());
            let mut original = json!({"version":1,"policy":{"owner":"test-file","maximumElapsedMilliseconds":0},
                "deadlineEpochMilliseconds":null,"capabilities":{"workspaceRoot":root,"launches":[launch]}});
            assert!(request.admitted(&original, &root));
            original["capabilities"]["launches"][0][1] = json!("different");
            assert!(!request.admitted(&original, &root));
        }
    }
}

#[test]
fn cargo_worker_stops_at_idle_and_running_windows() {
    let mut phases = Phases::new(Duration::from_millis(100), Duration::from_millis(50)).unwrap();
    assert!(!phases.check(Duration::from_millis(99)));
    assert!(phases.check(Duration::from_millis(100)));
    assert_eq!(phases.finish(Duration::from_millis(101), 130), Failure::Preparation as i32);

    let mut phases = Phases::new(Duration::from_millis(100), Duration::from_millis(50)).unwrap();
    phases.write(Duration::from_millis(40), b"{\"reason\":\"build-finished\",\"success\":true}\n");
    assert!(!phases.check(Duration::from_millis(89)));
    assert!(phases.check(Duration::from_millis(90)));
    assert_eq!(phases.finish(Duration::from_millis(91), 130), Failure::Execution as i32);
}

#[test]
fn settles_counts_only_after_the_real_build_boundary() {
    let corpus: Value = serde_json::from_str(include_str!("../../🧭️runner/🧪️tests/📬️counts/🔣️.json")).unwrap();
    let mut phases = Phases::new(Duration::from_secs(2), Duration::from_secs(1)).unwrap();
    let earlier = b"test result: ok. 100 passed; 12 failed; ignored\n";
    phases.write(Duration::ZERO, earlier);
    phases.write(Duration::ZERO, b"{\"reason\":\"build-finished\",\"success\":true}\n");
    let records = corpus["records"].as_array().unwrap().iter().map(|record| record.as_str().unwrap()).collect::<Vec<_>>();
    let filler = "x".repeat(corpus["fillerLength"].as_u64().unwrap() as usize);
    let stream = format!("{}\n{filler}\n{}", records[0], records[1]);
    for part in stream.as_bytes().chunks(17) {
        phases.write(Duration::ZERO, part);
    }
    let counts = serde_json::to_value(phases.verdict()).unwrap();
    assert_eq!(counts, json!({"version":1,"counts":{"pass":corpus["pass"],"fail":corpus["fail"]}}));
}

#[test]
fn distinguishes_empty_harnesses_from_missing_harnesses() {
    let mut phases = Phases::new(Duration::from_secs(2), Duration::from_secs(1)).unwrap();
    phases.write(Duration::ZERO, b"{\"reason\":\"build-finished\",\"success\":true}\n");
    phases.write(Duration::ZERO, b"timing diagnostic\n");
    assert_eq!(serde_json::to_value(phases.verdict()).unwrap(), json!({"version":1,"counts":null}));
    phases.write(Duration::ZERO, b"test result: FAILED. 0 passed; 0 failed; 0 ignored\n");
    assert_eq!(serde_json::to_value(phases.verdict()).unwrap(), json!({"version":1,"counts":{"pass":0,"fail":0}}));
}

#[test]
fn publishes_an_owned_verdict_without_overwriting_an_existing_result() {
    const CHILD: &str = "SEMIO_CARGO_VERDICT_TEST_CHILD";
    if std::env::var_os(CHILD).is_some() {
        let status = run(Path::is_absolute, &|| false, |_, _, observe| {
            observe(b"{\"reason\":\"build-finished\",\"success\":true}\n");
            observe(b"test result: FAILED. 6 passed; 1 failed; 0 ignored\n");
            Ok(19)
        });
        std::process::exit(status);
    }

    let root = std::env::current_dir().unwrap().canonicalize().unwrap();
    let artifacts = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(Into::into).unwrap_or_else(std::env::temp_dir);
    let home = artifacts.join(format!("cv-{}", std::process::id()));
    std::fs::create_dir(&home).unwrap();
    struct Scratch(std::path::PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
    }
    let _scratch = Scratch(home.clone());
    let file = home.join("counts.json");
    let arguments = ["cargo", "--store=shared", "--configuration=prototype", "--", "test",
        "-p", "semio-sample", "--lib", "--message-format=json-render-diagnostics"];
    let request = json!({"version":1,"arguments":arguments,"preparationMs":100,"executionMs":50,"verdict":file});
    let launch = ["repo"].into_iter().chain(arguments).collect::<Vec<_>>();
    let original = json!({"version":1,"policy":{"owner":"test-file","maximumElapsedMilliseconds":0},
        "deadlineEpochMilliseconds":null,"capabilities":{"workspaceRoot":root,"launches":[launch]}});
    let executor = std::env::current_exe().unwrap();
    let mut child = Command::new(&executor);
    child.current_dir(root).args(["--exact", "cargo_execution::tests::publishes_an_owned_verdict_without_overwriting_an_existing_result"])
        .env(CHILD,"1").env(port()["environment"].as_str().unwrap(),&executor).env("SEMIO_TEST_ARTIFACT_DIR",&artifacts)
        .env(port()["request"].as_str().unwrap(),request.to_string()).env("SEMIO_SCRIPT_PROCESS_INVOCATION",original.to_string());
    assert_eq!(child.status().unwrap().code(), Some(19));
    let observed: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    assert_eq!(observed,json!({"version":1,"counts":{"pass":6,"fail":1}}));
    assert_eq!(child.status().unwrap().code(), Some(75));
    assert_eq!(serde_json::from_slice::<Value>(&std::fs::read(&file).unwrap()).unwrap(), observed);
}
