use super::*;
use serde_json::json;

const CONTINUATION: &str = include_str!("../../🧪️tests/🧫️fixtures/📥️continuation.json");
const COMMAND: &str = include_str!("../../🎛️command/🧪️tests/🔣️.json");
const OPERATION: &str = include_str!("../../📥️operation/🧪️tests/🔣️.json");
const RECEIVER: &str = include_str!("../../📥️receiver/🧪️tests/🔣️.json");

fn rows(text: &str) -> Vec<Value> { serde_json::from_str::<Value>(text).unwrap()["cases"].as_array().unwrap().clone() }

fn oracle() -> Value {
    let mut at = std::env::current_dir().unwrap();
    let base = "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup";
    while !at.join(base).exists() { assert!(at.pop(), "workspace root not found"); }
    let base = at.join(base);
    let output = std::process::Command::new("python3").args(["-I", &base.join("📋️state/🧪️tests/🐍️.py").to_string_lossy(), &base.join("🧪️tests/🧫️fixtures/📥️continuation.json").to_string_lossy()]).output().expect("python3 is required by the independent oracle");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn every_continuation_schedule_projects_its_authored_trace_and_the_sqlite_relational_trace() {
    let answers = oracle();
    for row in rows(CONTINUATION) {
        let schedule: Vec<&str> = row["schedule"].as_array().unwrap().iter().map(|event| event.as_str().unwrap()).collect();
        let id = row["id"].as_str().unwrap();
        let ours = trace(&schedule).unwrap();
        let expected = &row["expected"];
        assert_eq!(ours.deactivation_attempts as u64, expected["deactivationAttempts"].as_u64().unwrap(), "{id}");
        assert_eq!((ours.guard_release, ours.settlement), (expected["guardRelease"].as_str().unwrap(), expected["settlement"].as_str().unwrap()), "{id}");
        assert_eq!(json!(ours.failures), expected["failures"], "{id}");
        let independent = &answers[id];
        assert_eq!(json!({"deactivationAttempts": ours.deactivation_attempts, "guardRelease": ours.guard_release, "settlement": ours.settlement, "failures": ours.failures}), *independent, "{id} against the SQLite relational trace");
    }
}

#[test]
fn funding_subtracts_its_reserve_and_the_terminal_deadline_never_renews_the_bound() {
    let value = json!({"version": 1, "acceptedAtMilliseconds": 1000, "wholeDeadlineMilliseconds": 61000, "reserveMilliseconds": 10000});
    let funded = funding(&value).unwrap();
    assert_eq!(funded.body_deadline, 51000);
    assert_eq!(terminal_deadline(&funded, 2000).unwrap(), 12000);
    assert_eq!(terminal_deadline(&funded, 60000).unwrap(), 61000);
    assert!(terminal_deadline(&funded, 61000).unwrap_err().contains("exhausted"));
    assert!(terminal_deadline(&funded, 500).is_err());
    for bad in [json!({"version": 1, "acceptedAtMilliseconds": 1000, "wholeDeadlineMilliseconds": 11000, "reserveMilliseconds": 10000}), json!({"version": 1, "acceptedAtMilliseconds": 1000, "wholeDeadlineMilliseconds": null, "reserveMilliseconds": 10000}), json!({"version": 1, "acceptedAtMilliseconds": 1000, "wholeDeadlineMilliseconds": 61000, "reserveMilliseconds": 10000, "control": {}})] { assert!(funding(&bad).is_err(), "{bad}"); }
}

#[test]
fn body_cancellation_closes_creation_and_a_refused_state_is_never_renewed() {
    let mut current = state();
    for event in ["receive-original", "enroll-funded-cleanup", "create-owned-backing", "cancel-body"] { current = transition(&current, event).unwrap(); }
    assert!(transition(&current, "submit-activation").is_err() && transition(&current, "publish-body-progress").is_err() && transition(&current, "submit-body-work").is_err());
    assert!(transition(&state(), "unknown-event").is_err());
    let refused = transition(&state(), "present-copied-grant").unwrap();
    assert!(transition(&refused, "receive-original").is_err());
    assert_eq!(result(&refused).settlement, "refused");
}

#[test]
fn the_operation_admission_table_equals_the_authored_cases() {
    for row in rows(OPERATION) {
        let pending = (row["accepted"].as_u64().unwrap() - row["completed"].as_u64().unwrap()) as usize;
        let admission = operation_admission(pending, row["topOpen"].as_bool().unwrap(), row["nestedLive"].as_bool().unwrap()).unwrap();
        let expected = &row["expected"];
        assert_eq!((admission.accepts, admission.waits, admission.must_drain), (expected["accepts"].as_bool().unwrap(), expected["waits"].as_bool().unwrap(), expected["mustDrain"].as_bool().unwrap()), "{}", row["id"]);
    }
    assert!(operation_admission(33, true, true).is_err());
}

#[test]
fn the_command_and_receiver_decisions_equal_the_authored_cases() {
    for row in rows(COMMAND) { assert_eq!(action(&row["input"]).unwrap(), row["expected"].as_str().unwrap(), "{}", row["id"]); }
    for row in rows(RECEIVER) { assert_eq!(receiver(&row["input"]).unwrap(), row["expected"].as_str().unwrap(), "{}", row["id"]); }
    assert!(action(&json!({"version": 1})).is_err() && receiver(&json!({"version": 1, "role": "other"})).is_err());
}

#[test]
fn preparation_and_successful_retirement_are_closed_pure_obligations() {
    let prepare = |failed, commands, operations, acknowledged, open| json!({"version": 1, "failed": failed, "pendingCommands": commands, "pendingOperations": operations, "acknowledged": acknowledged, "bodyOpen": open});
    assert_eq!(preparation(&prepare(true, 1, 0, false, true)).unwrap(), "drain");
    assert_eq!(preparation(&prepare(true, 0, 0, false, true)).unwrap(), "settle-failure");
    assert_eq!(preparation(&prepare(false, 0, 0, true, false)).unwrap(), "handoff");
    assert_eq!(preparation(&prepare(false, 0, 0, true, true)).unwrap(), "retain");
    assert!(preparation(&prepare(false, 2, 0, true, true)).is_err());
    let mut done = json!({"version": 1, "known": true, "committed": true, "parentRetained": true, "childExclusive": true, "readersClosed": true, "requestBound": true, "physicalRemoved": true, "claimRemoved": true, "metadataSynced": true, "kernelClosed": true, "phase": "cleanup"});
    assert!(successful_child_retirement(&done).unwrap());
    done["claimRemoved"] = json!(false);
    assert!(!successful_child_retirement(&done).unwrap());
    done["phase"] = json!("other");
    assert!(successful_child_retirement(&done).is_err());
}

#[test]
fn a_superseded_child_is_released_without_physical_removal_only_when_every_obligation_holds() {
    let mut done = json!({"version": 1, "known": true, "committed": true, "parentRetained": true, "childForeign": true, "claimQuarantined": true, "readersClosed": true, "requestBound": true, "metadataSynced": true, "kernelClosed": true, "phase": "cleanup"});
    assert!(superseded_child_retirement(&done).unwrap());
    done["claimQuarantined"] = json!(false);
    assert!(!superseded_child_retirement(&done).unwrap());
    done["claimQuarantined"] = json!(true);
    done["childForeign"] = json!(false);
    assert!(!superseded_child_retirement(&done).unwrap());
    done["childForeign"] = json!(true);
    done["physicalRemoved"] = json!(true);
    assert!(superseded_child_retirement(&done).is_err());
}

#[test]
fn the_terminal_close_runs_after_the_body_and_keeps_the_first_failure() {
    let order = std::cell::RefCell::new(Vec::new());
    assert_eq!(with_terminal_close(|| { order.borrow_mut().push("body"); Ok(1) }, || { order.borrow_mut().push("close"); Ok(()) }).unwrap(), 1);
    assert_eq!(*order.borrow(), ["body", "close"]);
    assert_eq!(with_terminal_close::<()>(|| Err("body".to_owned()), || Err("close".to_owned())).unwrap_err(), "body");
    assert_eq!(with_terminal_close(|| Ok(()), || Err("close".to_owned())).unwrap_err(), "close");
}
