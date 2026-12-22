//! 🧪️ Exact fixture identities survive bounded reference preparation and cancellation.
use super::*;
use semio_framework_artifact_reference::{StandardId, SubsetId};
use semio_framework_job::{Generation, OperationId};
use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
use semio_framework_value::{RetainedCloneGrant, RetainedWorkPoll};

fn clock() -> Option<u64> { Some(1) }

#[test]
fn exact_artifact_reference_preserves_fixture_identity_and_partial_close() {
    let value: semio_framework_value::DslValue = semio_framework_pack_json::from_json_str(include_str!("../../🧪️tests/🧫️fixtures/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let id = value.get("models").unwrap().as_array().unwrap()[0].get("childId").unwrap().as_str().unwrap();
    let dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("model") };
    let grant = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 };
    for cutoff in [Some(0), Some(1), Some(20), None] {
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(946), Generation(1), grant, clock, 100_000_000, 10_000_000);
        caller.retain_dispatch().unwrap(); let mut decoder = caller.receipted_decoder(grant);
        let mut stage = caller.turn_with_decoder(grant, &mut decoder, |cx| SpatialArtifactRefPreparation::new(id, dialect, cx)).unwrap(); let mut output = None;
        let short = RetainedCloneGrant { maximum_items: 0, ..grant };
        assert!(!caller.turn_with_decoder(short, &mut decoder, |cx| stage.advance(id, &mut output, cx)).unwrap());
        for at in 0..100_000 { if cutoff == Some(at) { break; } if caller.turn_with_decoder(grant, &mut decoder, |cx| stage.advance(id, &mut output, cx)).unwrap() { break; } assert!(at < 99_999); }
        if cutoff.is_none() {
            let result = output.take().unwrap(); assert_eq!(result.artifact_id, id); assert_eq!(result.dialect.artifact_kind, dialect.artifact_kind); assert_eq!(result.dialect.standard, dialect.standard.0); assert_eq!(result.dialect.subset, dialect.subset.0);
            let mut close = ControlledRetirement::new(result).unwrap_or_else(|_| panic!("spatial reference must retire"));
            for at in 0..100_000 { if close.terminal_is_empty() { break; } let demand = close.next_demand(grant.maximum_copy_bytes).unwrap(); caller.retirement_turn_with_decoder(grant, &mut decoder, |cx| { close_original_effect_step(cx, demand, |effect| -> RetainedWorkPoll<_, _> { close.step(effect.grant().maximum_copy_bytes, effect) })?; Ok(()) }).unwrap(); assert!(at < 99_999); } assert!(close.terminal_is_empty());
        }
        caller.cancel().cancel_now();
        for at in 0..100_000 { if caller.retirement_turn_with_decoder(grant, &mut decoder, |cx| stage.close_step(cx)).unwrap() { break; } assert!(at < 99_999); }
        caller.close_decoder(&mut decoder, grant); caller.retire(grant);
    }
}

#[test]
fn borrowed_owned_reference_preserves_dynamic_dialect() {
    let value: semio_framework_value::DslValue = semio_framework_pack_json::from_json_str(include_str!("../../🧪️tests/🧫️fixtures/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let id = value.get("models").unwrap().as_array().unwrap()[0].get("childId").unwrap().as_str().unwrap();
    let original = ArtifactRef { artifact_id: id.into(), dialect: ArtifactDialect { artifact_kind: "s.stdio.semio".into(), standard: "v1".into(), subset: "model".into() } };
    let grant = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(947), Generation(1), grant, clock, 100_000_000, 10_000_000);
    caller.retain_dispatch().unwrap(); let mut decoder = caller.receipted_decoder(grant);
    let mut stage = caller.turn_with_decoder(grant, &mut decoder, |cx| SpatialArtifactRefPreparation::new_borrowed(&original, cx)).unwrap(); let mut output = None;
    for at in 0..100_000 { if caller.turn_with_decoder(grant, &mut decoder, |cx| stage.advance_borrowed(&original, &mut output, cx)).unwrap() { break; } assert!(at < 99_999); }
    let copied = output.take().unwrap(); assert_eq!(copied, original);
    let mut close = ControlledRetirement::new(copied).unwrap_or_else(|_| panic!("spatial reference must retire"));
    for at in 0..100_000 { if close.terminal_is_empty() { break; } let demand = close.next_demand(grant.maximum_copy_bytes).unwrap(); caller.retirement_turn_with_decoder(grant, &mut decoder, |cx| { close_original_effect_step(cx, demand, |effect| -> RetainedWorkPoll<_, _> { close.step(effect.grant().maximum_copy_bytes, effect) })?; Ok(()) }).unwrap(); assert!(at < 99_999); }
    for at in 0..100_000 { if caller.retirement_turn_with_decoder(grant, &mut decoder, |cx| stage.close_step(cx)).unwrap() { break; } assert!(at < 99_999); }
    caller.close_decoder(&mut decoder, grant); caller.retire(grant);
}
