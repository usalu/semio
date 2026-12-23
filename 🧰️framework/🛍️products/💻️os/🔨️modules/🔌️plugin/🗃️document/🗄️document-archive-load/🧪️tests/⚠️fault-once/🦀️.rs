//! ⚠️ A faulted archive load reports its fault exactly once.

use super::{reported_fault, ActiveDocumentArchiveLoadState as State};

fn state(name: &str) -> State {
    match name { "Pending" => State::Pending, "Running" => State::Running, "Ready" => State::Ready, "Cancelled" => State::Cancelled, "Fault" => State::Fault, other => panic!("unknown state {other}") }
}

/// 🛑️ LAW (vectors `🛑️fault-once`): a status carries the encoded fault only in the terminal `Fault` state, so a faulted load that still retires what it held emits it once, not with every host poll.
#[test]
fn the_failure_is_reported_once_with_the_terminal_status_and_never_while_the_load_still_retires() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🔬️plugin-runtime-runtime-close-budget/🧫️fixtures/🛑️fault-once/🔣️.json")).unwrap();
    let fault: Vec<u8> = fixture["fault"].as_array().unwrap().iter().map(|byte| byte.as_u64().unwrap() as u8).collect();
    for (name, reports) in fixture["states"].as_object().unwrap() {
        assert_eq!(reported_fault(state(name), &fault), if reports.as_bool().unwrap() { fault.clone() } else { Vec::new() }, "{name}");
    }
    for row in fixture["polls"].as_array().unwrap() {
        let reported = row["states"].as_array().unwrap().iter().filter(|name| !reported_fault(state(name.as_str().unwrap()), &fault).is_empty()).count();
        assert_eq!(reported as u64, row["reportedPolls"].as_u64().unwrap(), "{}", row["id"]);
    }
}
