//! 🧪️ Observes genuine custody of a disposable test process and the native reaper's shutdown.

use super::*;
use semio_framework_process_identity::{process_is_absent, process_start};
use serde_json::Value;
use std::{path::PathBuf, process::Stdio};

/// 🧪️ Names the disposable child test by the module path of its own crate, so every crate that includes this module re-executes exactly that test.
pub(in super::super) fn child_test_name() -> String {
    let (_, module) = module_path!().split_once("::").unwrap();
    format!("{module}::disposable_serve_custody_child")
}

/// 🧹️ A private scratch directory that is removed when dropped.
pub(in super::super) struct Scratch(pub(in super::super) PathBuf);

impl Scratch {
    pub(in super::super) fn new() -> Self {
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let parent = std::env::var_os("SEMIO_TEST_SERVE_JOURNAL_ROOT").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let path = parent.canonicalize().unwrap().join(format!("serve-scratch-{}-{nonce}", std::process::id()));
        super::journal::fixture_directory(&path).unwrap();
        Self(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

#[test]
fn disposable_serve_custody_child() {
    if let Some(mode) = std::env::var_os("SEMIO_TEST_SERVE_CUSTODY_CHILD") {
        std::thread::sleep(std::time::Duration::from_secs(if mode == "stop" { 10 } else { 2 }));
    }
}

#[test]
fn native_supervisor_mints_only_while_an_owned_child_is_alive() {
    let contract: Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/start-custody.json")).unwrap();
    let executable = std::env::current_exe().unwrap();
    for row in contract["cases"].as_array().unwrap() {
        let mode = row["mode"].as_str().unwrap();
        let name = row["name"].as_str().unwrap();
        let mut command = Command::new(&executable);
        command.arg("--exact").arg(child_test_name())
            .env("SEMIO_TEST_SERVE_CUSTODY_CHILD", "1")
            .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        let published = Cell::new(0);
        let pid = Cell::new(None);
        let outcome = run(name, command, &|| (mode == "preempt").then_some(Stop::Interrupt), |receipt, streams| {
            assert!(streams.stdout.is_none() && streams.stderr.is_none());
            published.set(published.get() + 1);
            let record = serde_json::to_value(receipt).unwrap();
            let id = record["child"]["pid"].as_u64().unwrap();
            pid.set(Some(id));
            assert_eq!(record["supervisor"]["pid"], std::process::id());
            assert_eq!(record["child"]["startMs"].as_u64(), process_start(id));
            assert_eq!(record["name"], name);
            assert!(record["bootAtMs"].as_u64().unwrap() <= record["supervisor"]["startMs"].as_u64().unwrap());
            if mode == "reject" { return Err(io::Error::other("custody sink unavailable")); }
            if let Some(path) = std::env::var_os("SEMIO_TEST_SERVE_CUSTODY_PROOF") {
                std::fs::write(path, serde_json::to_vec(&record).unwrap()).unwrap();
            }
            Ok(())
        });
        let result = match outcome {
            Ok(Observed::Reaped { reason: None, observation }) if observation.success() => "reaped",
            Ok(Observed::BeforeStart(Stop::Interrupt)) => "before-start",
            Err(error) if error.kind() == io::ErrorKind::InvalidInput => "invalid",
            Err(error) if error.to_string() == "custody sink unavailable" => "rejected",
            _ => panic!("unexpected serve custody outcome for {mode}"),
        };
        assert_eq!(result, row["outcome"].as_str().unwrap());
        assert_eq!(published.get(), row["attempts"].as_u64().unwrap());
        if let Some(pid) = pid.get() { assert!(process_is_absent(pid)); }
    }
}

#[test]
fn the_private_supervisor_publishes_journal_and_protected_custody() {
    let contract: Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/start-custody.json")).unwrap();
    let private = Scratch::new();
    let scratch = private.0.clone();
    let executable = std::env::current_exe().unwrap();
    for row in contract["journals"].as_array().unwrap() {
        let mode = row["mode"].as_str().unwrap();
        let name = row["name"].as_str().unwrap();
        let directory = scratch.join(name);
        let mut command = if mode == "missing" { Command::new(scratch.join("no-such-executable")) } else { Command::new(&executable) };
        command.arg("--exact").arg(child_test_name())
            .env("SEMIO_TEST_SERVE_CUSTODY_CHILD", "1")
            .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        let cancelled = Cell::new(mode == "preempt");
        let result = run_journaled(&directory, name, command, &||cancelled.get().then_some(Stop::Interrupt), None, |_| {
            cancelled.set(mode == "cancel");
            if mode == "reject" { Err(io::Error::other("reporter unavailable")) } else { Ok(()) }
        });
        assert_eq!(result.is_err(), matches!(mode, "missing" | "reject"), "{mode}");
        let events: Vec<Value> = std::fs::read_to_string(directory.join("events.jsonl")).unwrap()
            .lines().map(|line|serde_json::from_str(line).unwrap()).collect();
        let kinds: Vec<_> = events.iter().map(|row|row["kind"].as_str().unwrap()).collect();
        let expected: Vec<_> = row["events"].as_array().unwrap().iter().map(|kind|kind.as_str().unwrap()).collect();
        assert_eq!(kinds, expected, "{mode}");
        let current = super::super::journal::read(&directory, u64::MAX, |_| false).unwrap();
        assert_eq!(serde_json::to_value(current).unwrap()["phase"], row["phase"], "{mode}");
        let custody = directory.join("custody.json");
        assert_eq!(custody.is_file(), row["receipt"] == true, "{mode}");
        if custody.is_file() {
            let receipt: Value = serde_json::from_slice(&std::fs::read(&custody).unwrap()).unwrap();
            assert_eq!(receipt["startedAtMs"], events[0]["atMs"]);
            assert_eq!(receipt["supervisor"]["pid"], events[0]["supervisorPid"]);
            assert_eq!(receipt["child"]["pid"], events[1]["childPid"]);
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                assert_eq!(std::fs::metadata(&directory).unwrap().permissions().mode() & 0o777, 0o700);
                assert_eq!(std::fs::metadata(custody).unwrap().permissions().mode() & 0o777, 0o600);
            }
        }
        let occupied = run_journaled(&directory, name, Command::new(&executable), &||None, None, |_| panic!("existing journal was reused"));
        assert!(occupied.is_err());
    }
}

#[test]
fn the_native_stop_intent_waits_for_the_owned_childs_recorded_exit() {
    let owned = Scratch::new();
    let name = "stop-confirm";
    let directory = owned.0.join(name);
    let mut command = Command::new(std::env::current_exe().unwrap());
    command.arg("--exact").arg(child_test_name())
        .env("SEMIO_TEST_SERVE_CUSTODY_CHILD", "stop")
        .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    std::thread::scope(|scope| {
        let path = &directory;
        let supervisor = scope.spawn(move || run_journaled(path, name, command, &|| None, None, |_| Ok(())));
        let expiry = std::time::Instant::now() + std::time::Duration::from_secs(5);
        let custody = directory.join("custody.json");
        while !custody.exists() {
            assert!(std::time::Instant::now() < expiry && !supervisor.is_finished(), "native fixture did not publish custody");
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let receipt = std::fs::read(custody).unwrap();
        let held = request_stop(&directory, &|| false).unwrap();
        let marker: Value = serde_json::from_slice(&std::fs::read(directory.join("stop")).unwrap()).unwrap();
        assert_eq!(marker["receiptSha256"].as_str(), Some(semio_framework_hash::sha256_hex(&receipt).as_str()));
        let stopped = supervisor.join().unwrap().unwrap();
        assert!(matches!(stopped, Observed::Reaped { reason: Some(Stop::Terminate), .. }));
        assert_eq!(held().unwrap().phase(), super::super::journal::Phase::Stopped);
    });
}
