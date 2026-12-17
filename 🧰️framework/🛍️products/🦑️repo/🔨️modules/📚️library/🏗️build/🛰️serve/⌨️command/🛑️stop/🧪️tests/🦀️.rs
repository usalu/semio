//! 🧪️ Tests ownership proof and escalation decisions without terminating any process.

use super::*;
use serde_json::Value;
use std::cell::Cell;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/stop.json")).unwrap()
}

fn label(outcome: Outcome) -> &'static str {
    match outcome {
        Outcome::Terminal => "terminal", Outcome::Interrupted => "interrupted",
        Outcome::Unproven => "unproven", Outcome::Terminated => "terminated",
    }
}

#[test]
fn the_private_stop_boundary_refuses_unowned_processes() {
    let contract = fixture();
    let receipt: Receipt = serde_json::from_value(contract["receipt"].clone()).unwrap();
    for row in contract["cases"].as_array().unwrap() {
        let calls = Cell::new(0);
        let cancellation_checks = Cell::new(0);
        let dispatched = Cell::new(0);
        let read = || {
            let at = calls.get();
            calls.set(at + 1);
            let phase = row[if at == 0 { "initial" } else { "latest" }].as_str().unwrap();
            (phase != "missing").then(|| Snapshot {
                name: "serve-fixture".into(), started_at_ms: if phase == "changed" { 351 } else { 350 },
                supervisor_pid: Some(41), child_pid: row["childPid"].as_u64().map(|value| value as u32),
                terminal: phase == "terminal",
            })
        };
        let cancelled = || {
            let at = cancellation_checks.get() + 1;
            cancellation_checks.set(at);
            row["cancelAt"].as_u64() == Some(at)
        };
        let sample = |pid| {
            let seen = &row[if pid == 41 { "supervisorLive" } else { "childLive" }];
            Some(OwnerObservation {
                pid: seen["pid"].as_u64()?, start_ms: seen["startMs"].as_u64()?,
                boot_at_ms: seen["bootAtMs"].as_u64()?, now_ms: 500,
            })
        };
        let relate = |_, _| match row["relation"].as_str() {
            Some("inside") => Some(ProcessTreeRelation::Inside),
            Some("disjoint") => Some(ProcessTreeRelation::Disjoint), _ => None,
        };
        let received = receipt.version == 1 && row["receipt"] == true;
        let result=with_proof(received.then_some(&receipt), read, cancelled, sample, relate, |tree| {
            assert_eq!(tree.supervisor.pid, 41);
            assert_eq!(tree.child.unwrap().pid, 42);
            dispatched.set(dispatched.get() + 1);
            Ok(())
        }).unwrap();
        assert_eq!(label(result), row["outcome"].as_str().unwrap(), "{row}");
        assert_eq!(dispatched.get(), row["signals"].as_u64().unwrap(), "{row}");
    }
}

#[test]
fn a_native_absent_process_never_reaches_the_owned_terminator() {
    let mut snapshot = Snapshot {
        name: "serve-fixture".into(), started_at_ms: 350, supervisor_pid: Some(u32::MAX),
        child_pid: None, terminal: false,
    };
    let mut wire = fixture()["receipt"].clone();
    wire["supervisor"]["pid"] = serde_json::json!(u32::MAX);
    wire.as_object_mut().unwrap().remove("child");
    let receipt = serde_json::from_value(wire).unwrap();
    assert_eq!(escalate(Some(&receipt), || Some(snapshot.clone()), || false,
        |_| panic!("unavailable identity reached the terminator")).unwrap(), Outcome::Unproven);
    snapshot.terminal = true;
    assert_eq!(escalate(Some(&receipt), || Some(snapshot.clone()), || false,
        |_| panic!("terminal journal reached the terminator")).unwrap(), Outcome::Terminal);
}
