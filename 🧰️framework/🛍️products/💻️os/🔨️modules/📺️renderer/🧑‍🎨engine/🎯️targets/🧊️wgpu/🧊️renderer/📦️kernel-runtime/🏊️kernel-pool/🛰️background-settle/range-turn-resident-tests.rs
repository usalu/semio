use super::*;
use semio_framework::kernel::{CommandIngressStatus, RequestId};
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::RetainedCloneGrant;

fn clock() -> Option<u64> { Some(1) }
fn stock() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 8 * 1024 * 1024, maximum_capacity_bytes: 8 * 1024 * 1024, maximum_release_bytes: 8 * 1024 * 1024, maximum_depth: 64 } }
fn fixture() -> OriginalJobFixtureCaller { let mut caller = OriginalJobFixtureCaller::admit(OperationId(71), Generation(3), stock(), clock, 1_000_000, 1_000_000); caller.retain_dispatch().unwrap(); caller }
fn outcome() -> ExchangeOutcome {
    ExchangeOutcome { frames: Vec::new(), surfaces: Default::default(), effects: vec![
        Effect::CurrentByteRange { req: RequestId(7), operation: 9, generation: 3, revision: [1; 32], url: format!("semio-blob:{}:4b", "ab".repeat(32)), offset: 0, length: 4 },
        Effect::BlobLoad { req: RequestId(8), hash: "kept".into() },
    ], command_ingress: CommandIngressStatus::Idle, typed_results: Vec::new() }
}

fn check(owner: &ResidentRangeTurn, expected: &serde_json::Value) {
    assert_eq!(owner.has_source(), expected["source"].as_bool().unwrap());
    assert_eq!(owner.record().is_some(), expected["record"].as_bool().unwrap());
    assert_eq!(owner.is_closed(), expected["closed"].as_bool().unwrap());
}

#[test]
fn actual_source_loan_keeps_original_turn_and_stable_candidate_until_paid_close() {
    let law: serde_json::Value = serde_json::from_str(include_str!("range-resident-law.json")).unwrap();
    let mut caller = fixture();
    let mut foreign = fixture();
    let source = outcome();
    let original_effects = source.effects.clone();
    let mut donor = Some(source);
    let mut owner = caller.turn(stock(), |cx| Ok(ResidentRangeTurn::new(7, donor.take().unwrap(), 0, cx))).unwrap();
    assert!(!caller.turn(stock(), |cx| owner.admit_step(cx)).unwrap());
    check(&owner, &law["phases"]["afterLoan"]);
    assert!(foreign.turn(stock(), |cx| owner.admit_step(cx)).is_err());
    for short in [RetainedCloneGrant { maximum_items: 0, ..stock() }, RetainedCloneGrant { maximum_copy_bytes: 0, ..stock() }, RetainedCloneGrant { maximum_depth: 0, ..stock() }] {
        assert!(!caller.turn(short, |cx| owner.admit_step(cx)).unwrap());
        check(&owner, &law["phases"]["afterDenial"]);
    }
    assert!(caller.turn(stock(), |cx| owner.admit_step(cx)).unwrap());
    check(&owner, &law["phases"]["afterAdmission"]);
    assert_eq!(owner.record().unwrap().effect(), Some(&original_effects[0]));
    let mut returned = Some(outcome());
    owner.begin_close();
    for _ in 0..4096 {
        if !owner.has_candidate() { break; }
        caller.retirement_turn(stock(), |cx| owner.close_step(cx, &mut returned)).unwrap();
    }
    assert!(!owner.has_candidate());
    assert!(caller.retirement_turn(stock(), |cx| owner.close_step(cx, &mut returned)).is_err());
    assert!(owner.has_turn() && owner.has_source());
    drop(returned.take());
    for _ in 0..4096 {
        if owner.is_closed() { break; }
        caller.retirement_turn(stock(), |cx| owner.close_step(cx, &mut returned)).unwrap();
    }
    check(&owner, &law["phases"]["afterClose"]);
    assert_eq!(returned.unwrap().effects, original_effects[1..]);
    drop(owner);
    caller.retire(stock());
    foreign.retire(stock());
}


#[test]
fn cancellation_before_admission_returns_the_original_turn() {
    let mut caller = fixture();
    let source = outcome();
    let expected = source.effects.clone();
    let mut donor = Some(source);
    let mut owner = caller.turn(stock(), |cx| Ok(ResidentRangeTurn::new(7, donor.take().unwrap(), 0, cx))).unwrap();
    owner.begin_close();
    let mut returned = None;
    for _ in 0..4096 {
        if owner.is_closed() { break; }
        caller.retirement_turn(stock(), |cx| owner.close_step(cx, &mut returned)).unwrap();
    }
    assert!(owner.is_closed());
    assert_eq!(returned.unwrap().effects, expected);
    drop(owner);
    caller.retire(stock());
}
