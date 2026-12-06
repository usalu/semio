use super::*;
use serde_json::Value;
use std::{io::{BufRead, BufReader, Read, Write}, process::{Command, Stdio}};

#[test]
fn child_fixture() {
    if std::env::var_os("SEMIO_PROCESS_OBSERVATION_FIXTURE").is_some() {
        println!("observation-ready");
        std::io::stdout().flush().unwrap();
        let _ = std::io::stdin().read(&mut [0;1]);
    }
}

#[test]
fn kernel_observations_follow_process_lifetime() {
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let check = |name: &str, pid: u64| {
        let owner = observe(pid);
        assert_eq!(if owner.is_some() { "observed" } else { "unknown" }, fixture[name]);
        if let Some(owner) = owner {
            assert_eq!(owner.pid, pid);
            assert!(owner.boot_at_ms <= owner.start_ms && owner.start_ms <= owner.now_ms);
            assert_eq!(Some(owner.start_ms), process_start(pid));
        }
    };
    check("own", u64::from(std::process::id()));
    check("zero", 0);
    check("outsideProcessRange", u64::MAX);
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact","tests::child_fixture","--nocapture"])
        .env("SEMIO_PROCESS_OBSERVATION_FIXTURE","1")
        .stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    assert!(lines.any(|line| line.unwrap().contains("observation-ready")));
    let pid = u64::from(child.id());
    check("childRunning", pid);
    drop(child.stdin.take());
    assert!(child.wait().unwrap().success());
    check("childReaped", pid);
}

#[test]
fn positive_parent_witness_rejects_self_and_unknown_processes() {
    use std::process::Command;
    const PARENT: &str = "SEMIO_TEST_LIVE_ANCESTOR";
    let pid = u64::from(std::process::id());
    assert!(observe_ancestor(pid).is_none());
    assert!(observe_ancestor(0).is_none());
    if let Some(expected) = std::env::var_os(PARENT) {
        let expected = expected.to_str().unwrap().parse::<u64>().unwrap();
        let ancestor = observe_ancestor(expected).expect("same physical parent from native kernel");
        assert!(ancestor.direct);
        assert_eq!(ancestor.owner.pid, expected);
        assert_eq!(Some(ancestor.owner.start_ms), process_start(expected));
        return;
    }
    let status = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "tests::positive_parent_witness_rejects_self_and_unknown_processes"])
        .env(PARENT, pid.to_string()).status().unwrap();
    assert!(status.success());
}
