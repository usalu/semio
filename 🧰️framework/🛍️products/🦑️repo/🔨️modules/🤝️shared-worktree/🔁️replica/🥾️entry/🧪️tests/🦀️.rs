//! 🧪️ Plays the language-agnostic fixture of the entry (`🧫️fixtures/🔣️.json`, also played by `🟦️.ts` and `🐍️.py`) and the state file, the manifest and the maintenance of the boot program over a fake runtime.

use super::*;
use semio_framework_hash::sha256_hex;

fn fixture() -> Value { serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap() }

fn scratch(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("replica-entry-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    root
}

#[test]
fn directories_hashes_decisions_and_reloads_get_the_verdict_of_the_fixture() {
    let fixture = fixture();
    let mut root = ROOT.clone();
    root["$ref"] = json!("#/definitions/Fixture");
    OwnedJsonSchemaValidator::compile(&root.to_string()).unwrap().validate_json(&fixture.to_string()).unwrap();
    for case in fixture["directories"].as_array().unwrap() {
        let environment = |name: &str| case["env"][name].as_str().map(str::to_owned);
        assert_eq!(directory(&environment, case["platform"].as_str().unwrap(), case["home"].as_str().unwrap()), case["expected"].as_str().unwrap());
    }
    for case in fixture["hashes"].as_array().unwrap() { assert_eq!(sha256_hex(case["text"].as_str().unwrap().as_bytes()), case["sha256"].as_str().unwrap()); }
    for case in fixture["decisions"].as_array().unwrap() { assert_eq!(decide(case["installed"].as_u64(), case["source"].as_u64().unwrap(), case["identical"].as_bool().unwrap(), case["damaged"].as_bool().unwrap(), case["selfTestBroken"].as_bool().unwrap()), case["expected"].as_str().unwrap(), "{}", case["name"]); }
    for case in fixture["reloads"].as_array().unwrap() {
        let (pid, token) = (4242u64, "0123456789abcdef0123456789abcdef");
        let mut receipt = json!({"pid": if case["pid"] == "matching" { pid } else { pid + 1 }, "waiting": false});
        match case["token"].as_str().unwrap() { "matching" => receipt["reloadToken"] = json!(token), "different" => receipt["reloadToken"] = json!("f".repeat(32)), _ => {} }
        assert_eq!(graceful_reload(&receipt, pid, token), case["pid"] == "matching" && case["token"] == "matching", "{}", case["name"]);
    }
    assert!(!graceful_reload(&json!({"pid": 1, "waiting": false, "reloadToken": "t", "extra": 1}), 1, "t"));
    for case in fixture["channel"].as_array().unwrap() {
        let input = ChannelInput { pinned: case["pinned"].as_str(), complete: case["complete"].as_bool().unwrap(), snapshot_boot: case["snapshotBoot"].as_u64(), installed_boot: case["installedBoot"].as_u64().unwrap(), state_digest: case["stateDigest"].as_str(), attempts: case["attempts"].as_u64().unwrap(), next_ms: case["nextMs"].as_u64().unwrap(), now_ms: case["nowMs"].as_u64().unwrap() };
        assert_eq!(channel_verdict(&input), (case["expected"]["action"].as_str().unwrap(), case["expected"]["reason"].as_str().unwrap()), "{}", case["name"]);
    }
    for case in fixture["channelPick"].as_array().unwrap() {
        let pins: Vec<&str> = case["pins"].as_array().unwrap().iter().map(|pin| pin.as_str().unwrap()).collect();
        let rows: Vec<(&str, u64, bool)> = case["snapshots"].as_array().unwrap().iter().map(|row| (row["digest"].as_str().unwrap(), row["createdMs"].as_u64().unwrap(), row["complete"].as_bool().unwrap())).collect();
        assert_eq!(channel_pick(&pins, &rows), case["expected"].as_str(), "{}", case["name"]);
    }
    for case in fixture["deadRecovery"].as_array().unwrap() {
        assert_eq!(dead_recovery_verdict(case["state"].as_str().unwrap(), case["atMs"].as_u64().unwrap(), case["deadlineMs"].as_u64(), case["nowMs"].as_u64().unwrap(), case["nativeSealedRun"].as_bool().unwrap()), case["expected"].as_str().unwrap(), "{}", case["name"]);
    }
    for case in fixture["channelBackoff"].as_array().unwrap() { assert_eq!(channel_backoff(case["attempts"].as_u64().unwrap()), case["expectedMs"].as_u64().unwrap()); }
}

#[test]
fn the_state_file_keeps_the_last_eight_attempts_and_is_closed() {
    let entry = scratch("state");
    assert!(read_state(&entry).is_none());
    let mut state = StateFile::start(&entry, 7, 100, 9, 100);
    state.set(&[("phase", json!("running")), ("source", json!("worktree")), ("base", json!("/w"))], 200);
    for index in 0..10 { state.attempt("worktree", None, &format!("exit {index}"), 300 + index); }
    let read = read_state(&entry).unwrap();
    assert_eq!((read["phase"].as_str(), read["bootVersion"].as_u64(), read["attempts"].as_array().unwrap().len(), read["attempts"][0]["outcome"].as_str()), (Some("running"), Some(9), 8, Some("exit 2")));
    assert_eq!(read, *state.get());
    fs::write(entry.join("state.json"), "{\"version\":1}").unwrap();
    assert!(read_state(&entry).is_none());
}

#[test]
fn the_manifest_is_read_only_when_closed_and_the_live_shape_is_accepted() {
    let entry = scratch("manifest");
    assert!(read_manifest(&entry).is_none());
    let file = json!({"sha256": "a".repeat(64), "bytes": 3});
    let manifest = json!({"version": 1, "bootVersion": 9, "files": {"boot.sh": file, "boot.ps1": file, "boot.mjs": file, "💽️statfs/🟨️.mjs": file, "🧩️gate-closure/🟨️.mjs": file}, "previous": {"sha256": "b".repeat(64)}, "worktree": "/w", "module": "m", "store": null, "installedMs": 1});
    fs::write(entry.join("entry.json"), manifest.to_string()).unwrap();
    assert_eq!(read_manifest(&entry), Some(manifest));
    fs::write(entry.join("entry.json"), "{}").unwrap();
    assert!(read_manifest(&entry).is_none());
}

#[cfg(unix)]
#[test]
fn maintenance_runs_the_install_command_and_turns_every_failure_into_a_refusal() {
    let root = scratch("maintain");
    let (worktree, module) = (root.join("w"), root.join("w").join("m"));
    let source = module.join("🔁️replica").join("🥾️entry");
    fs::create_dir_all(&source).unwrap();
    let cancelled = || false;
    fs::write(source.join("boot.mjs"), "").unwrap();
    assert_eq!(maintain(&worktree, &module, None, None, Path::new("/bin/sh"), Duration::from_secs(5), &cancelled)["action"], "refused-selftest");
    fs::write(source.join("boot.mjs"), "echo noise\necho '{\"action\":\"installed\",\"version\":9}'\n").unwrap();
    let installed = maintain(&worktree, &module, Some(&root.join("store")), Some(&root.join("entry")), Path::new("/bin/sh"), Duration::from_secs(5), &cancelled);
    assert_eq!(installed, json!({"action": "installed", "version": 9}));
    fs::write(source.join("boot.mjs"), "echo '{\"action\":\"nonsense\",\"version\":1}'\n").unwrap();
    assert_eq!(maintain(&worktree, &module, None, None, Path::new("/bin/sh"), Duration::from_secs(5), &cancelled)["action"], "refused-selftest");
    fs::write(source.join("boot.mjs"), "sleep 30\n").unwrap();
    let timed = maintain(&worktree, &module, None, None, Path::new("/bin/sh"), Duration::from_millis(200), &cancelled);
    assert_eq!(timed["reason"], "the install command timed out");
    assert_eq!(maintain(&worktree, &root.join("none"), None, None, Path::new("/bin/sh"), Duration::from_secs(1), &cancelled)["action"], "refused-incomplete");
    assert_eq!(maintain(&worktree, &module, None, None, Path::new("/nonexistent/runtime"), Duration::from_secs(1), &cancelled)["action"], "refused-selftest");
}

#[test]
fn maintain_runs_the_install_through_its_port() {
    let root = scratch("port");
    let (worktree, module) = (root.clone(), root.join("m"));
    let source = module.join("🔁️replica").join("🥾️entry");
    fs::create_dir_all(&source).unwrap();
    fs::write(source.join("boot.mjs"), "").unwrap();
    let calls = std::cell::RefCell::new(Vec::<(PathBuf, Vec<String>, Option<PathBuf>)>::new());
    let answering = |text: &'static str| {
        let calls = &calls;
        move |request: &InstallRequest, _cancelled: &dyn Fn() -> bool| -> Result<(String, String), String> {
            calls.borrow_mut().push((request.program.clone(), request.args.iter().map(|argument| argument.to_string_lossy().into_owned()).collect(), request.entry.clone()));
            Ok((text.to_owned(), String::new()))
        }
    };
    let never = || false;
    let done = maintain_with(&worktree, &module, Some(Path::new("/store")), Some(Path::new("/entry")), Path::new("/runtime"), Duration::from_secs(5), &never, &answering("noise\n{\"action\":\"installed\",\"version\":3}\n"));
    assert_eq!(done, json!({"action": "installed", "version": 3}));
    let rows = calls.borrow().clone();
    assert_eq!(rows, vec![(PathBuf::from("/runtime"), vec![source.join("boot.mjs").to_string_lossy().into_owned(), "install".into(), "--worktree".into(), worktree.to_string_lossy().into_owned(), "--module".into(), "m".into(), "--store".into(), "/store".into()], Some(PathBuf::from("/entry")))]);
    let failing = |_: &InstallRequest, _: &dyn Fn() -> bool| -> Result<(String, String), String> { Err("no such program".to_owned()) };
    assert_eq!(maintain_with(&worktree, &module, None, None, Path::new("/runtime"), Duration::from_secs(5), &never, &failing)["reason"], "no such program");
    let garbled = |_: &InstallRequest, _: &dyn Fn() -> bool| -> Result<(String, String), String> { Ok((String::new(), "boom".to_owned())) };
    assert_eq!(maintain_with(&worktree, &module, None, None, Path::new("/runtime"), Duration::from_secs(5), &never, &garbled)["reason"], "boom");
    let _ = fs::remove_dir_all(&root);
}
