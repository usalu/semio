use serde_json::Value;

use super::resume::snapshot;
use super::scope::{index, list, problem};
use super::*;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🚪️restore-refusal/🔣️.json")).expect("fixture")
}

fn source() -> (WfcJob<GraphTopology>, Vec<u8>) {
    let inputs = problem(&fixture()["problem"]);
    let operation = Operation::new(allocate_operation_id(), RevisionId(3), Generation(5), 7);
    let mut job = WfcJob::new(operation, inputs.model, inputs.topology, WfcJobConfig::default(), inputs.domains, inputs.pins).with_scope(inputs.scope);
    let pulse = (0..100_000).map(|_| job.advance_one()).find(|pulse| matches!(pulse, SearchPulse::Solved | SearchPulse::Unsatisfiable));
    assert_eq!(pulse, Some(SearchPulse::Solved));
    let bytes = snapshot(&mut job);
    (job, bytes)
}

fn restore_of(source: &WfcJob<GraphTopology>, case: &Value, bytes: Vec<u8>) -> WfcRestore<GraphTopology> {
    let mut merged = fixture()["problem"].clone();
    for (key, value) in case["inputs"].as_object().expect("inputs") {
        merged[key.as_str()] = value.clone();
    }
    let inputs = problem(&merged);
    let restore = WfcRestore::new(source.operation, inputs.model, inputs.topology, source.config, inputs.domains, inputs.pins, bytes).expect("admitted checkpoint");
    match case.get("declare") {
        Some(declared) => restore.with_scope(declared.as_array().map(|nodes| nodes.iter().map(|node| NodeId::from_index(index(node))).collect())),
        None => restore,
    }
}

#[test]
fn a_restore_refuses_a_checkpoint_of_other_inputs_with_a_typed_error() {
    let (source, bytes) = source();
    for case in list(&fixture()["cases"]) {
        let mut restore = restore_of(&source, case, bytes.clone());
        let result = (0..100_000)
            .find_map(|_| match restore.decode_one() {
                Err(error) => Some(Err(error)),
                Ok(()) => restore.take_job().map(Ok),
            })
            .expect("restore ends");
        match case["refusal"].as_str() {
            None => {
                let restored = result.unwrap_or_else(|error| panic!("{}: {error}", case["id"]));
                assert_eq!(restore.refusal(), None, "{}", case["id"]);
                assert_eq!(restored.scope(), source.scope(), "{}", case["id"]);
                assert_eq!(restored.partial_assignment(), source.partial_assignment(), "{}", case["id"]);
            }
            Some(kind) => {
                let code = format!("wfc-checkpoint-{kind}-mismatch");
                assert_eq!(result.err(), Some(code.clone()), "{}", case["id"]);
                assert_eq!(restore.refusal().map(WfcRestoreRefusal::code), Some(code.as_str()), "{}", case["id"]);
                assert_eq!(WfcRestoreRefusal::from_code(code.as_bytes()), restore.refusal(), "{}", case["id"]);
            }
        }
    }
}

#[test]
fn a_refused_restore_publishes_the_refusal_as_its_fault() {
    let (source, bytes) = source();
    let case = list(&fixture()["cases"]).iter().find(|case| case["id"] == "missing-pin").expect("case").clone();
    let mut restore = restore_of(&source, &case, bytes);
    let mut driver = TestJobDriver::new(restore.operation.operation, restore.operation.generation);
    let outcome = (0..100_000).map(|_| run_step(&mut restore, &mut driver, 1)).find(Seen::is_terminal).expect("terminal outcome");
    assert_fault(outcome, b"wfc-checkpoint-pins-mismatch");
    assert_eq!(restore.refusal(), Some(WfcRestoreRefusal::Pins));
    close_job(&mut restore, &mut driver);
}
