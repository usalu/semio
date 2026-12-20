//! 🧪️ Neutral spatial members produce canonical Packs and close every partial export.
use super::*;
use pack::snapshot::ArtifactPack;
use semio_framework_job::{close_original_effect_step, Generation, OperationId};
use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
use semio_framework_value::{retained_clone::RetainedCloneGrant, retirement::controlled::ControlledRetirement};

fn clock() -> Option<u64> { Some(1) }

#[test]
fn spatial_members_preserve_source_and_paid_cancellation() {
    let value = semio_framework_pack_json::from_json_str(include_str!("../../🧪️tests/🧫️fixtures/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let spatial = super::super::decode_modelspace(&value).unwrap();
    check_member(&spatial.models[0].model);
    check_member(&spatial.breps[0].snapshot);
}

fn check_member<T: ArtifactStoreSnapshot + ArtifactPack>(snapshot: &T) {
    let expected = T::encode_pack(snapshot);
    let grant = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 16_777_216, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 16_777_216, maximum_depth: 64 };
    for cutoff in [Some(0), Some(1), Some(20), None] {
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(942), Generation(1), grant, clock, 100_000_000, 10_000_000);
        caller.retain_dispatch().unwrap();
        let mut decoder = caller.receipted_decoder(grant);
        let mut stage = SpatialMemberPackPreparation::new(snapshot, 1, 16_777_216);
        let mut output = None;
        for at in 0..100_000 {
            if cutoff == Some(at) { break; }
            let ready = caller.turn_with_decoder(grant, &mut decoder, |cx| stage.advance(snapshot, &mut output, cx)).unwrap();
            if ready { break; }
            assert!(at < 99_999);
        }
        if cutoff.is_none() {
            let output = output.take().unwrap();
            assert_eq!(output.bytes().to_vec_owner(), expected);
            let mut copy = caller.turn_with_decoder(grant, &mut decoder, |cx| super::super::pages_copy::SpatialPagedVecPreparation::new(output.bytes(), cx)).unwrap();
            let mut flat = None;
            let narrow = RetainedCloneGrant { maximum_copy_bytes: 256, ..grant };
            for at in 0..100_000 { let offered = if at % 2 == 0 { narrow } else { grant }; if caller.turn_with_decoder(offered, &mut decoder, |cx| copy.advance(output.bytes(), &mut flat, cx)).unwrap() { break; } assert!(at < 99_999); }
            assert_eq!(flat.as_ref().unwrap(), &expected);
            assert!(caller.retirement_turn_with_decoder(grant, &mut decoder, |cx| copy.close_step(cx)).unwrap());
            let mut flat = ControlledRetirement::new(flat.take().unwrap()).unwrap_or_else(|_| panic!("spatial contiguous Pack must retire"));
            for at in 0..100_000 { if flat.terminal_is_empty() { break; } let demand = flat.next_demand(grant.maximum_copy_bytes).unwrap(); caller.retirement_turn_with_decoder(grant, &mut decoder, |cx| { close_original_effect_step(cx, demand, |effect| flat.step(effect.grant().maximum_copy_bytes, effect))?; Ok(()) }).unwrap(); assert!(at < 99_999); }
            assert!(flat.terminal_is_empty());
            let mut close = ControlledRetirement::new(output).unwrap_or_else(|_| panic!("spatial Model Pack must be retireable"));
            for at in 0..100_000 {
                if close.terminal_is_empty() { break; }
                let demand = close.next_demand(grant.maximum_copy_bytes).unwrap();
                caller.retirement_turn_with_decoder(grant, &mut decoder, |cx| { close_original_effect_step(cx, demand, |effect| close.step(effect.grant().maximum_copy_bytes, effect))?; Ok(()) }).unwrap();
                assert!(at < 99_999);
            }
            assert!(close.terminal_is_empty());
        }
        caller.cancel().cancel_now();
        for at in 0..100_000 {
            if caller.retirement_turn_with_decoder(grant, &mut decoder, |cx| stage.close_step(cx)).unwrap() { break; }
            assert!(at < 99_999);
        }
        caller.close_decoder(&mut decoder, grant);
        caller.retire(grant);
    }
}
