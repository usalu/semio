use super::relay_observed;
use std::{io::{self, Write}, process::Command, sync::Mutex, time::{Duration, Instant}};

#[test]
fn supplies_separate_live_streams() {
    if std::env::var_os("SEMIO_TEST_RELAY_OBSERVED_CHILD").is_none() { return; }
    if let Some(path) = std::env::var_os("SEMIO_TEST_RELAY_PUBLISH_PID") {
        std::fs::write(path, std::process::id().to_string()).unwrap();
    }
    io::stderr().write_all(b"relay-fixture-diagnostic\n").unwrap();
    io::stdout().write_all(b"relay-fixture-build-finished\n").unwrap();
    std::thread::sleep(Duration::from_secs(30));
}

#[test]
fn observed_only_stdout_and_settled_an_interrupted_child() {
    let mut command = Command::new(std::env::current_exe().unwrap());
    command.args(["--exact", "relay_observed_tests::supplies_separate_live_streams", "--nocapture"])
        .env("SEMIO_TEST_RELAY_OBSERVED_CHILD", "1").env_remove("SEMIO_TEST_RELAY_PUBLISH_PID");
    let observed = Mutex::new(Vec::new());
    let started = Instant::now();
    let boundary = b"relay-fixture-build-finished";
    let cancelled = || observed.lock().unwrap().windows(boundary.len()).any(|part| part == boundary)
        || started.elapsed() > Duration::from_secs(10);
    let capture = |bytes: &[u8]| observed.lock().unwrap().extend_from_slice(bytes);
    assert_eq!(relay_observed(command, &cancelled, &capture).unwrap(), 130);
    let output = String::from_utf8(observed.into_inner().unwrap()).unwrap();
    assert!(output.contains("relay-fixture-build-finished"));
    assert!(!output.contains("relay-fixture-diagnostic"));
}
