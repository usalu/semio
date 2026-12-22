//! 🧪️ Spatial identity text retains exact original bytes through short grants and cancellation.
use super::*;
use semio_framework_job::{Generation, OperationId};
use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
use semio_framework_value::{RetainedWorkPoll, retirement::controlled::ControlledRetirement};

fn clock() -> Option<u64> { Some(1) }

#[test]
fn identity_copy_preserves_fixture_text_and_closes_partial_owners() {
    let value: semio_framework_value::DslValue = semio_framework_pack_json::from_json_str(include_str!("../../🧪️tests/🧫️fixtures/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let source = value.get("models").unwrap().as_array().unwrap()[0].get("childId").unwrap().as_str().unwrap();
    let grant = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 };
    for cutoff in [Some(0), Some(1), None] {
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(945), Generation(1), grant, clock, 100_000_000, 10_000_000);
        caller.retain_dispatch().unwrap();
        let mut decoder = caller.receipted_decoder(grant);
        let mut copy = caller.turn_with_decoder(grant, &mut decoder, |cx| SpatialTextCopy::new(source, cx)).unwrap();
        let mut output = None;
        let short = RetainedCloneGrant { maximum_items: 0, ..grant };
        assert!(!caller.turn_with_decoder(short, &mut decoder, |cx| copy.advance(source, &mut output, cx)).unwrap());
        for at in 0..100_000 { if cutoff == Some(at) { break; } if caller.turn_with_decoder(grant, &mut decoder, |cx| copy.advance(source, &mut output, cx)).unwrap() { break; } assert!(at < 99_999); }
        if cutoff.is_none() {
            let value = output.take().unwrap(); assert_eq!(value, source);
            let mut close = ControlledRetirement::new(value).unwrap_or_else(|_| panic!("spatial identity must retire"));
            for at in 0..100_000 { if close.terminal_is_empty() { break; } let demand = close.next_demand(grant.maximum_copy_bytes).unwrap(); caller.retirement_turn_with_decoder(grant, &mut decoder, |cx| { close_original_effect_step(cx, demand, |effect| -> RetainedWorkPoll<_, _> { close.step(effect.grant().maximum_copy_bytes, effect) })?; Ok(()) }).unwrap(); assert!(at < 99_999); }
            assert!(close.terminal_is_empty());
        }
        caller.cancel().cancel_now();
        for at in 0..100_000 { if caller.retirement_turn_with_decoder(grant, &mut decoder, |cx| copy.close_step(cx)).unwrap() { break; } assert!(at < 99_999); }
        caller.close_decoder(&mut decoder, grant); caller.retire(grant);
    }
}
