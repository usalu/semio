//! 🧪️ Original JSON Source to accepted Energy classification.
use semio_framework_job::{Generation, OperationId, OriginalTurnFailure, StepContext};
use semio_framework_job_native_decode::{OriginalNativeDecodeOutcome, OriginalNativeDecodePolicy};
use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
use semio_framework_pack_json::{JsonMemberPolicy, JsonPaidGrammarReceiver, JsonPaidGrammarSession, JsonReadLimits};
use semio_framework_pack_json_output_receiving::{OriginalJsonOutputClose, OriginalJsonOutputSource, OriginalJsonStagedSource};
use semio_framework_value::{DslValue, RetainedCloneGrant, RetainedCloneStep, retirement::{RetireOwned, controlled::ControlledRetirement}};
use crate::{classification::EnergyJsonFormat, original_classification::EnergyOriginalClassification};

#[derive(semio_framework_value::NativeReceive, semio_framework_value::RetireOwned)]
#[value(crate="::semio_framework_value")]
struct Projection { field: String }

fn retire<U: RetireOwned>(reader: &mut OriginalJsonOutputSource<Projection>, caller: &mut OriginalJobFixtureCaller, grant: RetainedCloneGrant, value: U) {
    let mut held = ControlledRetirement::retain(value);
    for _ in 0..100000 {
        if held.terminal_is_empty() { break; }
        if let Some(outcome) = caller.turn(grant, |cx| reader.close_owned_step(&mut held, cx)).unwrap() {
            assert!(outcome.receiving_refusal.is_none());
            outcome.value.unwrap();
        }
    }
    assert!(held.terminal_is_empty());
}

fn turn<T>(caller: &mut OriginalJobFixtureCaller, grant: RetainedCloneGrant, run: impl FnOnce(&mut StepContext<'_>) -> Result<T, OriginalTurnFailure>) -> T {
    caller.turn(grant, run).unwrap()
}

#[test]
fn original_source_classifies_only_after_accepted_receipt_and_retires() {
    let stock = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 16_777_216, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 16_777_216, maximum_depth: 64 };
    let limits = JsonReadLimits { maximum_bytes: 1024, maximum_allocation_bytes: stock.maximum_capacity_bytes, maximum_depth: 16, maximum_items: 10000 };
    let wire = br#"{"Building":{},"schema":"energy.model"}"#;
    let oracle: serde_json::Value = serde_json::from_slice(wire).unwrap();
    assert_eq!(oracle["schema"], "energy.model");
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(9040), Generation(1), stock, || Some(1), 100000000, 1000000);
    caller.retain_dispatch().unwrap();
    let mut reader = OriginalJsonOutputSource::<Projection>::new(OriginalNativeDecodePolicy { maximum_owned_bytes: stock.maximum_capacity_bytes }, limits);
    let mut receiver = ControlledRetirement::<JsonPaidGrammarReceiver<DslValue>>::empty();
    for _ in 0..1000 {
        if receiver.original().is_some() { break; }
        if let Some(outcome) = turn(&mut caller, stock, |cx| reader.paid_receiver_step(wire.as_slice(), JsonMemberPolicy::Reject, limits, &mut receiver, cx)) {
            assert!(outcome.receiving_refusal.is_none()); assert!(outcome.value.is_ok()); retire(&mut reader, &mut caller, stock, outcome);
        }
    }
    assert!(receiver.original().is_some());
    let mut session = ControlledRetirement::<JsonPaidGrammarSession<DslValue>>::empty();
    for _ in 0..1000 {
        if session.original().is_some() { break; }
        if let Some(outcome) = turn(&mut caller, stock, |cx| reader.paid_session_step(&mut receiver, &mut session, cx)) {
            assert!(outcome.receiving_refusal.is_none()); assert!(outcome.value.is_ok()); retire(&mut reader, &mut caller, stock, outcome);
        }
    }
    assert!(receiver.terminal_is_empty()); assert!(session.original().is_some());
    for _ in 0..100000 {
        if session.original().unwrap().phase() == "ready" { break; }
        if let Some(outcome) = turn(&mut caller, stock, |cx| reader.paid_session_advance(wire.as_slice(), &mut session, cx)) {
            assert!(outcome.receiving_refusal.is_none()); assert!(outcome.value.is_ok()); retire(&mut reader, &mut caller, stock, outcome);
        }
    }
    assert_eq!(session.original().unwrap().phase(), "ready");
    let mut staged = OriginalJsonStagedSource::<DslValue>::empty();
    for _ in 0..1000 {
        if staged.is_admitted() { break; }
        if let Some(outcome) = turn(&mut caller, stock, |cx| reader.paid_session_typed_source_step(wire.as_slice(), &mut session, &mut staged, cx)) {
            assert!(outcome.receiving_refusal.is_none()); assert!(outcome.value.is_ok()); retire(&mut reader, &mut caller, stock, outcome);
        }
    }
    assert!(staged.is_admitted());
    let mut classification = EnergyOriginalClassification::new(stock.maximum_capacity_bytes);
    for _ in 0..1000 {
        if let Some(outcome) = turn(&mut caller, stock, |cx| classification.step(&staged, cx)) {
            assert!(outcome.receiving_refusal().is_none()); assert!(outcome.error().is_none()); assert!(outcome.format().is_none());
            retire(&mut reader, &mut caller, stock, outcome); break;
        }
    }
    let mut foreign = OriginalJobFixtureCaller::admit(OperationId(9040), Generation(1), stock, || Some(1), 100000000, 1000000);
    foreign.retain_dispatch().unwrap();
    assert!(foreign.turn(stock, |cx| classification.step(&staged, cx)).is_err());
    foreign.retire(stock);
    let short = RetainedCloneGrant { maximum_copy_bytes: 0, ..stock };
    if let Some(outcome) = turn(&mut caller, short, |cx| classification.step(&staged, cx)) {
        assert!(outcome.receiving_refusal().is_none()); assert!(outcome.error().is_none()); assert!(outcome.format().is_none());
        retire(&mut reader, &mut caller, stock, outcome);
    }
    let mut classified = false;
    for _ in 0..1000 {
        if let Some(outcome) = turn(&mut caller, stock, |cx| classification.step(&staged, cx)) {
            assert!(outcome.receiving_refusal().is_none()); assert!(outcome.error().is_none());
            if let Some(format) = outcome.format() { assert_eq!(*format, EnergyJsonFormat::Native); classified = true; }
            retire(&mut reader, &mut caller, stock, outcome);
            if classified { break; }
        }
    }
    assert!(classified);
    let mut cancelled = EnergyOriginalClassification::new(stock.maximum_capacity_bytes);
    for _ in 0..1000 {
        if let Some(outcome) = turn(&mut caller, stock, |cx| cancelled.step(&staged, cx)) {
            assert!(outcome.receiving_refusal().is_none()); assert!(outcome.error().is_none()); assert!(outcome.format().is_none());
            retire(&mut reader, &mut caller, stock, outcome); break;
        }
    }
    caller.cancel().cancel_now();
    assert!(turn(&mut caller, stock, |cx| cancelled.step(&staged, cx)).is_none());
    for _ in 0..65536 { if cancelled.terminal_is_empty() { break; } turn(&mut caller, stock, |cx| cx.with_original_retirement(|cx| cancelled.close_step(cx).map(|_| ()))); }
    assert!(cancelled.terminal_is_empty());
    for _ in 0..65536 { if classification.terminal_is_empty() { break; } turn(&mut caller, stock, |cx| cx.with_original_retirement(|cx| classification.close_step(cx).map(|_| ()))); }
    assert!(classification.terminal_is_empty());
    for _ in 0..65536 { if staged.terminal_is_empty() { break; } if let Some(outcome) = turn(&mut caller, stock, |cx| reader.close_staged_source_step(&mut staged, cx)) { assert!(outcome.receiving_refusal.is_none()); outcome.value.unwrap(); } }
    assert!(staged.terminal_is_empty());
    for _ in 0..65536 { if session.terminal_is_empty() { break; } if let Some(outcome) = turn(&mut caller, stock, |cx| reader.close_owned_step(&mut session, cx)) { assert!(outcome.receiving_refusal.is_none()); outcome.value.unwrap(); } }
    assert!(session.terminal_is_empty());
    for _ in 0..65536 { if reader.terminal_is_empty() { break; } if let OriginalJsonOutputClose::Producer(Some(outcome)) = turn(&mut caller, stock, |cx| reader.close_step(cx)) { retire(&mut reader, &mut caller, stock, outcome); } }
    assert!(reader.terminal_is_empty()); caller.retire(stock);
}
