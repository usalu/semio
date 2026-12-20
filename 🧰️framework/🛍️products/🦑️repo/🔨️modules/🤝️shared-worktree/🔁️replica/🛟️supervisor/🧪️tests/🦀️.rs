//! 🧪️ Plays the language-agnostic fixture of the supervision rules (also played by `🟦️.ts` and the Python oracle) and the shared resilience fixture (jitter, code pruning, sealed code), then the history and the sealed snapshots on disk.

use super::{code, *};
use serde_json::json;
use std::time::Duration;

fn fixture() -> Value { serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap() }

fn shared() -> Value { serde_json::from_str(include_str!("../../../🛡️resilience/🧪️tests/🧫️fixtures/🔣️.json")).unwrap() }

fn scratch(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("replica-supervisor-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    root
}

#[test]
fn limits_stall_stamp_and_the_shim_end_rule_get_the_verdict_of_the_fixture() {
    let (fixture, mut root) = (fixture(), ROOT.clone());
    root["$ref"] = json!("#/definitions/Fixture");
    OwnedJsonSchemaValidator::compile(&root.to_string()).unwrap().validate_json(&fixture.to_string()).unwrap();
    for case in fixture["limits"].as_array().unwrap() {
        let environment = |name: &str| case["env"][name].as_str().map(str::to_owned);
        let got = limits(&environment);
        let want = &case["expected"];
        assert_eq!([got.early, got.ready, got.block, got.kill, got.grace, got.beat, got.store, got.stall], ["earlyMs", "readyMs", "blockMs", "killMs", "graceMs", "beatMs", "storeMs", "stallMs"].map(|key| want[key].as_u64().unwrap()), "{}", case["env"]);
    }
    for case in fixture["stall"].as_array().unwrap() { assert_eq!(stall_due(case["phase"].as_str().unwrap(), case["progressAtMs"].as_u64().unwrap(), case["nowMs"].as_u64().unwrap(), case["stallMs"].as_u64().unwrap()), case["expected"], "{case}"); }
    for case in fixture["blockKill"].as_array().unwrap() {
        let streak = blocked_streak(case["record"].as_object().map(|_| &case["record"]), case["nowMs"].as_u64().unwrap());
        assert_eq!(streak, case["expectedStreak"].as_u64().unwrap(), "{}", case["name"]);
        assert_eq!(block_kill_limit(case["killMs"].as_u64().unwrap(), case["readyMs"].as_u64().unwrap(), streak), case["expectedLimitMs"].as_u64().unwrap(), "{}", case["name"]);
    }
    for case in fixture["stamp"].as_array().unwrap() { assert_eq!(stamp_line(case["line"].as_str().unwrap(), case["atMs"].as_u64().unwrap()), case["expected"].as_str().unwrap(), "{case}"); }
    for case in fixture["exits"].as_array().unwrap() {
        let got = match after_exit(case["code"].as_i64().unwrap() as i32, case["ranSeconds"].as_u64().unwrap(), case["stopping"].as_bool().unwrap()) { Next::Stop(_) => "stop", Next::Retry => "retry", Next::Wait => "wait" };
        assert_eq!(got, case["expected"], "{case}");
    }
}

#[test]
fn the_restart_timeline_of_every_case_is_the_one_of_the_fixture() {
    for case in fixture()["restart"].as_array().unwrap() {
        let settings = &case["rule"];
        let rule = Rule { stable: settings["stable"].as_u64().unwrap(), defer_limit: settings["deferLimit"].as_u64().unwrap_or(u64::MAX), jitter_span: settings["jitterSpan"].as_u64().unwrap(), minimum_uptime: settings["minimumUptime"].as_u64().unwrap(), return_after: settings["returnAfter"].as_u64().unwrap(), busy_cap: settings["busyCap"].as_u64().unwrap() };
        let mut watch = Watch::new(rule, case["origin"].as_str().unwrap(), case["started"].as_str().unwrap(), case["bootAt"].as_u64().unwrap());
        let mut current = String::new();
        for step in case["steps"].as_array().unwrap() {
            let now = step["now"].as_u64().unwrap();
            if let Some(digest) = step["observed"].as_str() { current = digest.to_owned(); }
            let got = match watch.tick(now, step["observed"].as_str(), step["busy"].as_bool().unwrap()) { Action::Idle => "idle", Action::Check => "check", Action::Restart => "restart" };
            assert_eq!(got, step["expected"], "{} at {now}", case["name"]);
            if got == "check" {
                let digest = current.clone();
                match step["answer"].as_str() {
                    Some("ok") => watch.answer(&digest, Some(Ok(()))),
                    Some("refuse") => watch.answer(&digest, Some(Err(("refused".to_owned(), None)))),
                    Some("retryable") => watch.answer(&digest, Some(Err(("self-check timed out".to_owned(), step["retryAt"].as_u64())))),
                    _ => watch.answer(&digest, None),
                }
            }
        }
    }
    assert!(retryable("self-check timed out after 5 s") && retryable("self-check could not start: x") && !retryable("self-check refused"));
}

#[test]
fn the_restart_jitter_the_pruning_and_the_sealed_files_match_the_resilience_fixture() {
    let shared = shared();
    for case in shared["jitter"].as_array().unwrap() { assert_eq!(restart_jitter(case["originId"].as_str().unwrap(), case["digest"].as_str().unwrap(), case["span"].as_u64().unwrap()), case["expected"].as_u64().unwrap(), "{case}"); }
    assert_eq!(restart_jitter("x", "y", 0), 0);
    for case in shared["prune"].as_array().unwrap() {
        let root = scratch("prune");
        for (name, created) in case["created"].as_object().unwrap() {
            let digest = format!("{name:0<64}");
            let directory = code_snapshot_directory(&root, &digest);
            fs::create_dir_all(&directory).unwrap();
            fs::write(directory.join("sealed.json"), json!({"version": 1, "digest": digest, "createdMs": created, "moduleRoot": "mod", "files": []}).to_string()).unwrap();
        }
        let removed = code::prune(&root, case["keep"].as_u64().unwrap() as usize);
        let kept: Vec<String> = code::list(&root).iter().map(|snapshot| snapshot.digest[..1].to_owned()).collect();
        assert_eq!(json!(kept), case["kept"], "{}", case["name"]);
        assert_eq!(removed.len() + kept.len(), case["created"].as_object().unwrap().len());
    }
    for case in shared["store"].as_array().unwrap() {
        let (root, store) = (scratch("seal"), scratch("seal-store"));
        let mut files = Vec::new();
        for file in case["files"].as_array().unwrap() {
            let path = file["path"].as_str().unwrap();
            let target = path.split('/').fold(root.join("src"), |base, part| base.join(part));
            fs::create_dir_all(target.parent().unwrap()).unwrap();
            fs::write(&target, file["text"].as_str().unwrap()).unwrap();
            #[cfg(unix)]
            { use std::os::unix::fs::PermissionsExt; fs::set_permissions(&target, fs::Permissions::from_mode(if file["executable"] == true { 0o755 } else { 0o644 })).unwrap(); }
            files.push((path.to_owned(), target));
        }
        let digest = "ab".repeat(32);
        assert_eq!(json!(code::seal_files(&files).unwrap()), case["expected"], "{}", case["name"]);
        assert!(code::seal(&root, "m", &digest, &files, 5).unwrap());
        assert!(!code::seal(&root, "m", &digest, &files, 6).unwrap());
        assert_eq!(code::verify(&code_snapshot_directory(&root, &digest)), None);
        assert_eq!(code::publish(&root, &store, &digest, "g1-m01"), Ok(true));
        assert_eq!(code::publish(&root, &store, &digest, "g1-m01"), Ok(false));
        let sealed: Value = serde_json::from_str(&fs::read_to_string(code::store_directory(&store).join(&digest).join("sealed.json")).unwrap()).unwrap();
        assert_eq!(sealed["files"], case["expected"]);
        assert_eq!(code::list_store(&store).len(), 1);
    }
}

#[test]
fn a_damaged_snapshot_is_not_published_and_the_store_keeps_the_newest_and_the_protected() {
    let (root, store) = (scratch("damage"), scratch("damage-store"));
    let source = root.join("repo");
    fs::write(&source, "binary").unwrap();
    let files = [("bin/repo".to_owned(), source)];
    for (index, name) in ['a', 'b', 'c'].into_iter().enumerate() {
        let digest = name.to_string().repeat(64);
        code::seal(&root, "m", &digest, &files, 10 + index as u64).unwrap();
        assert_eq!(code::publish(&root, &store, &digest, "o"), Ok(true));
    }
    fs::write(code_snapshot_directory(&root, &"a".repeat(64)).join("files/bin/repo"), "torn").unwrap();
    assert!(code::publish(&root, &store, &"a".repeat(64), "o").is_err_and(|reason| reason.starts_with("local snapshot: damaged")));
    fs::create_dir_all(code::store_directory(&store).join(".tmp-old")).unwrap();
    let old = std::time::SystemTime::now() - Duration::from_secs(7200);
    fs::File::open(code::store_directory(&store).join(".tmp-old")).unwrap().set_modified(old).unwrap();
    let removed = code::prune_store(&store, 1, &["a".repeat(64)], std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64);
    assert_eq!(removed, vec!["b".repeat(64)]);
    assert!(!code::store_directory(&store).join(".tmp-old").exists());
    assert_eq!(code::list_store(&store).iter().map(|snapshot| snapshot.digest[..1].to_owned()).collect::<Vec<_>>(), ["c", "a"]);
}

#[test]
fn the_history_keeps_the_first_start_of_each_digest_and_the_refusals_and_is_closed() {
    let root = scratch("history");
    assert_eq!(History::read(&root), History::default());
    let mut history = History::default();
    let (one, two) = ("1".repeat(64), "2".repeat(64));
    history.run(&one, 5);
    history.run(&one, 9);
    history.refuse(&two);
    history.refuse(&two);
    history.write(&root).unwrap();
    assert_eq!(History::read(&root), History { runs: vec![(one, 5)], refused: vec![two] });
    fs::write(code_directory(&root).join("history.json"), "{\"version\":1}").unwrap();
    assert_eq!(History::read(&root), History::default());
}

#[test]
fn an_order_file_gets_the_verdict_of_the_fixture() {
    let (fixture, mut root) = (fixture(), ROOT.clone());
    root["$ref"] = json!("#/definitions/DirectiveCase");
    let check = OwnedJsonSchemaValidator::compile(&root.to_string()).unwrap();
    for case in fixture["directive"].as_array().unwrap() {
        check.validate_json(&case.to_string()).unwrap();
        let content = case["present"].as_bool().unwrap().then(|| &case["content"]);
        let got = match directive_verdict(content, case["originId"].as_str().unwrap(), case["handled"].as_u64().unwrap()) { Directive::Idle => "idle", Directive::Due => "due", Directive::RefusedShape => "refused-shape", Directive::RefusedOrigin => "refused-origin" };
        assert_eq!(got, case["expected"].as_str().unwrap(), "{case}");
    }
}

#[test]
fn the_code_source_the_upgrade_baseline_and_the_upgrade_timer_get_the_verdict_of_the_fixture() {
    let fixture = fixture();
    let count = |value: &Value| value.as_u64().unwrap();
    for case in fixture["codeSource"].as_array().unwrap() {
        let locals: Vec<Local> = case["locals"].as_array().unwrap().iter().map(|row| Local { digest: row["digest"].as_str().unwrap().to_owned(), created_ms: count(&row["createdMs"]) }).collect();
        let offers: Vec<Offer> = case["offers"].as_array().unwrap().iter().map(|row| Offer { digest: row["digest"].as_str().unwrap().to_owned(), created_ms: count(&row["createdMs"]), healthy: count(&row["healthy"]), pinned: row["pinned"].as_bool().unwrap() }).collect();
        let want: Vec<&str> = case["expected"].as_array().unwrap().iter().map(|step| step.as_str().unwrap()).collect();
        assert_eq!(code_source_plan(&locals, &offers), want, "{}", case["name"]);
    }
    for case in fixture["upgradeBaseline"].as_array().unwrap() {
        let candidates: Vec<(String, u64)> = case["candidates"].as_array().unwrap().iter().map(|row| (row["digest"].as_str().unwrap().to_owned(), count(&row["createdMs"]))).collect();
        let got = upgrade_candidate(case["source"].as_str().unwrap(), count(&case["startedMs"]), case["runningDigest"].as_str().unwrap(), case["runningCreatedMs"].as_u64(), &candidates);
        assert_eq!(got.as_deref(), case["expected"].as_str(), "{}", case["name"]);
    }
    for case in fixture["upgradeTimer"].as_array().unwrap() { assert_eq!(upgrade_check_due(case["lastMs"].as_u64(), count(&case["nowMs"]), count(&case["intervalMs"])), case["expected"], "{case}"); }
    for case in fixture["exhaustedEscalation"].as_array().unwrap() { assert_eq!(exhausted_escalation(case["state"].as_str().unwrap(), count(&case["atMs"]), case["escalatedMs"].as_u64(), count(&case["nowMs"]), count(&case["afterMs"]), count(&case["everyMs"])), case["expected"], "{case}"); }
}

#[test]
fn the_stall_watchdog_rules_get_the_verdict_of_the_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("../🐕️activity-watchdog/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let schema: Value = serde_json::from_str(include_str!("../🐕️activity-watchdog/🧬️schema/🔣️.json")).unwrap();
    let mut root = schema.clone();
    root["$ref"] = json!("#/definitions/Fixture");
    OwnedJsonSchemaValidator::compile(&root.to_string()).unwrap().validate_json(&fixture.to_string()).unwrap();
    for case in fixture["verdict"].as_array().unwrap() { assert_eq!(watchdog::verdict(&case["record"], case["nowMs"].as_u64().unwrap(), case["spawnMs"].as_u64().unwrap(), case["stallMs"].as_u64().unwrap_or_else(|| watchdog::policy("stallMs"))), case["expected"].as_str().unwrap(), "{}", case["name"]); }
    for case in fixture["restart"].as_array().unwrap() {
        let history: Vec<u64> = case["history"].as_array().unwrap().iter().map(|at| at.as_u64().unwrap()).collect();
        assert_eq!(watchdog::restart_verdict(&history, case["nowMs"].as_u64().unwrap()), case["expected"].as_str().unwrap(), "{}", case["name"]);
    }
    for case in fixture["limits"].as_array().unwrap() { assert_eq!(watchdog::stall_limit(&|name: &str| case["env"][name].as_str().map(str::to_owned)), case["expectedStallMs"].as_u64().unwrap(), "{}", case["name"]); }
}

#[test]
fn the_ready_watchdog_rules_get_the_verdict_of_the_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("../🩺️ready-watchdog/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let schema: Value = serde_json::from_str(include_str!("../🩺️ready-watchdog/🧬️schema/🔣️.json")).unwrap();
    let mut root = schema.clone();
    root["$ref"] = json!("#/definitions/Fixture");
    OwnedJsonSchemaValidator::compile(&root.to_string()).unwrap().validate_json(&fixture.to_string()).unwrap();
    for case in fixture["verdict"].as_array().unwrap() { assert_eq!(ready_watchdog::verdict(&case["record"]["updatedMs"], &case["agent"], case["agentAlive"].as_bool().unwrap(), case["nowMs"].as_u64().unwrap(), case["spawnMs"].as_u64().unwrap()), case["expected"].as_str().unwrap(), "{}", case["name"]); }
    for case in fixture["restart"].as_array().unwrap() {
        let history: Vec<u64> = case["history"].as_array().unwrap().iter().map(|at| at.as_u64().unwrap()).collect();
        assert_eq!(ready_watchdog::restart_verdict(&history, case["nowMs"].as_u64().unwrap()), case["expected"].as_str().unwrap(), "{}", case["name"]);
    }
}

#[test]
fn the_local_snapshot_layout_is_the_short_one_of_the_resilience_schema() {
    let root = PathBuf::from("/r");
    assert_eq!(code_directory(&root), root.join(".cache").join("f").join("k"));
    assert_eq!(code_key_characters(), 12);
    let digest = "ab".repeat(32);
    assert_eq!(code_snapshot_directory(&root, &digest), root.join(".cache").join("f").join("k").join("abababababab"));
}

#[test]
fn only_files_named_by_the_specific_closed_seal_are_offered() {
    let cases: Value = serde_json::from_str(include_str!("🧫️fixtures/🔏️file.json")).unwrap();
    for (index, case) in cases.as_array().unwrap().iter().enumerate() {
        let root = scratch(&format!("sealed-file-{index}"));
        let path = case["path"].as_str().unwrap();
        let files: Vec<Value> = case["listed"].as_array().unwrap().iter().map(|name| json!({"path": name, "bytes": 0, "sha256": "b".repeat(64), "executable": true})).collect();
        let mut seal = json!({"version": 1, "digest": "a".repeat(64), "createdMs": 1, "moduleRoot": "module", "files": files});
        if case["invalidSeal"] == true { seal["extra"] = json!(true); }
        fs::write(root.join("sealed.json"), seal.to_string()).unwrap();
        if case["present"] == true && path.split('/').all(|part| !part.is_empty() && part != "." && part != "..") {
            let file = root.join("files").join(path);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, []).unwrap();
        }
        assert_eq!(code::store_file(&root, path).is_some(), case["expected"].as_bool().unwrap(), "{}", case["name"]);
        fs::remove_dir_all(root).unwrap();
    }
}
