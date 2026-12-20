//! 🧪️ The neutral spatial input captures typed children and retires every cancelled prefix.
use super::*;
use semio_framework_job::{Generation, OperationId, OriginalTurnFailure, StepContext};
use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
use semio_framework_value::{retained_clone::RetainedCloneGrant, retirement::controlled::ControlledRetirement};

fn clock() -> Option<u64> { Some(1) }
fn turn<T>(caller: &mut OriginalJobFixtureCaller, grant: RetainedCloneGrant, f: impl FnOnce(&mut StepContext<'_>) -> Result<T, OriginalTurnFailure>) -> T { caller.turn(grant, f).unwrap() }

#[test]
fn original_spatial_json_can_capture_the_generic_schema_value() {
    let wire = include_bytes!("../../🧪️tests/🧫️fixtures/🔣️.json");
    let grant = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 16_777_216, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 16_777_216, maximum_depth: 64 };
    let limits = semio_framework_pack_json::JsonReadLimits { maximum_bytes: 1_048_576, maximum_allocation_bytes: grant.maximum_capacity_bytes, maximum_depth: 64, maximum_items: 100_000 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(942), Generation(1), grant, clock, 100_000_000, 10_000_000);
    caller.retain_dispatch().unwrap();
    let mut stage = SpatialJsonPreparation::<DslValue>::new(wire, OriginalNativeDecodePolicy { maximum_owned_bytes: grant.maximum_capacity_bytes }, limits);
    let mut captured = None;
    let mut outcomes = Vec::new();
    for at in 0..100_000 {
        if let Some(outcome) = turn(&mut caller, grant, |cx| stage.advance(wire, &mut captured, cx)) {
            assert!(outcome.receiving_refusal.is_none());
            assert!(outcome.value.is_ok());
            outcomes.push(ControlledRetirement::retain(outcome));
        }
        while let Some(close) = outcomes.last_mut() {
            if close.terminal_is_empty() { outcomes.pop(); continue; }
            if let Some(outcome) = turn(&mut caller, grant, |cx| stage.close_owned_step(close, cx)) { assert!(outcome.receiving_refusal.is_none()); outcome.value.unwrap(); } else { break; }
        }
        if captured.is_some() { break; }
        assert!(at < 99_999);
    }
    let value = captured.expect("generic capture completes");
    assert_eq!(value.get("schema").and_then(DslValue::as_str), Some("spatial.modelspace"));
    caller.cancel().cancel_now();
    while let Some(close) = outcomes.last_mut() {
        if close.terminal_is_empty() { outcomes.pop(); continue; }
        if let Some(outcome) = turn(&mut caller, grant, |cx| stage.close_owned_step(close, cx)) { assert!(outcome.receiving_refusal.is_none()); outcome.value.unwrap(); }
    }
    let mut close = ControlledRetirement::new(value).unwrap_or_else(|_| panic!("generic capture must be retireable"));
    for at in 0..100_000 {
        if close.terminal_is_empty() { break; }
        if let Some(outcome) = turn(&mut caller, grant, |cx| stage.close_owned_step(&mut close, cx)) { assert!(outcome.receiving_refusal.is_none()); outcome.value.unwrap(); }
        assert!(at < 99_999);
    }
    assert!(close.terminal_is_empty());
    for at in 0..100_000 {
        if stage.terminal_is_empty() { break; }
        if let OriginalJsonOutputClose::Producer(Some(outcome)) = turn(&mut caller, grant, |cx| stage.close_step(cx)) { assert!(outcome.receiving_refusal.is_none()); outcome.value.unwrap(); }
        assert!(at < 99_999);
    }
    assert!(stage.terminal_is_empty());
    caller.retire(grant);
}

#[test]
fn original_spatial_input_retains_typed_capture_and_cancelled_prefixes() {
    let wire = include_bytes!("../../🧪️tests/🧫️fixtures/🔣️.json");
    let grant = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 16_777_216, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 16_777_216, maximum_depth: 64 };
    let limits = semio_framework_pack_json::JsonReadLimits { maximum_bytes: 1_048_576, maximum_allocation_bytes: grant.maximum_capacity_bytes, maximum_depth: 64, maximum_items: 100_000 };
    for cutoff in [Some(0), Some(1), Some(20), None] {
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(941), Generation(1), grant, clock, 100_000_000, 10_000_000);
        caller.retain_dispatch().unwrap();
        let mut stage = SpatialJsonPreparation::<SpatialModelspaceWire>::new(wire, OriginalNativeDecodePolicy { maximum_owned_bytes: grant.maximum_capacity_bytes }, limits);
        let mut captured = None;
        let mut outcomes = Vec::new();
        if cutoff.is_none() {
            let foreign = wire.to_vec();
            assert!(caller.turn(grant, |cx| stage.advance(&foreign, &mut captured, cx)).is_err());
            assert!(captured.is_none());
        }
        for at in 0..100_000 {
            if cutoff == Some(at) { break; }
            if let Some(outcome) = turn(&mut caller, grant, |cx| stage.advance(wire, &mut captured, cx)) {
                assert!(outcome.receiving_refusal.is_none());
                assert!(outcome.value.is_ok());
                outcomes.push(ControlledRetirement::retain(outcome));
            }
            while let Some(close) = outcomes.last_mut() {
                if close.terminal_is_empty() { outcomes.pop(); continue; }
                if let Some(outcome) = turn(&mut caller, grant, |cx| stage.close_owned_step(close, cx)) { assert!(outcome.receiving_refusal.is_none()); outcome.value.unwrap(); } else { break; }
            }
            if captured.is_some() { break; }
            assert!(at < 99_999);
        }
        if cutoff.is_none() {
            let value = captured.as_ref().unwrap();
            assert_eq!(value.schema, "spatial.modelspace");
            assert_eq!(value.models[0].child_id, "shape-original");
            assert_eq!(value.breps[0].snapshot.vertices[0].id, "vertex-a");
        }
        caller.cancel().cancel_now();
        while let Some(close) = outcomes.last_mut() {
            if close.terminal_is_empty() { outcomes.pop(); continue; }
            if let Some(outcome) = turn(&mut caller, grant, |cx| stage.close_owned_step(close, cx)) { assert!(outcome.receiving_refusal.is_none()); outcome.value.unwrap(); }
        }
        if let Some(value) = captured {
            let mut close = ControlledRetirement::new(value).unwrap_or_else(|_| panic!("typed spatial capture must be retireable"));
            for at in 0..100_000 {
                if close.terminal_is_empty() { break; }
                if let Some(outcome) = turn(&mut caller, grant, |cx| stage.close_owned_step(&mut close, cx)) { assert!(outcome.receiving_refusal.is_none()); outcome.value.unwrap(); }
                assert!(at < 99_999);
            }
            assert!(close.terminal_is_empty());
        }
        for at in 0..100_000 {
            if stage.terminal_is_empty() { break; }
            if let OriginalJsonOutputClose::Producer(Some(outcome)) = turn(&mut caller, grant, |cx| stage.close_step(cx)) { assert!(outcome.receiving_refusal.is_none()); outcome.value.unwrap(); }
            assert!(at < 99_999);
        }
        assert!(stage.terminal_is_empty());
        caller.retire(grant);
    }
}
