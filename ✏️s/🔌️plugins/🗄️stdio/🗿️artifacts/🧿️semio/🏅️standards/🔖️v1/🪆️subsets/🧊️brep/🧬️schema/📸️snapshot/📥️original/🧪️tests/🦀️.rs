//! 🧪️ The original Pack receiver reads and retires under the mounted native Source.

use super::*;
use crate::schema::snapshot::demo_brep_snapshot;
use pack::snapshot::ArtifactPack;
use semio_framework_job::{Generation, OperationId, OriginalJobDecodeOwner, OriginalJobFixtureCaller};
use semio_framework_value::retirement::controlled::ControlledRetirement;

fn grant() -> RetainedCloneGrant {
    RetainedCloneGrant {
        maximum_items: 4096, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20,
        maximum_release_bytes: 1 << 20, maximum_depth: 128,
    }
}

#[test]
fn original_brep_keeps_its_source_through_admission_decode_and_cancel() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let expected = demo_brep_snapshot();
    let original = expected.encode_pack();
    let relocated = original.clone();
    let pack_limit = fixture["packLimit"].as_u64().unwrap();
    let maximum_turn_work = fixture["maximumTurnWork"].as_u64().unwrap();
    let turn_limit = fixture["turnLimit"].as_u64().unwrap();
    let offered = grant();
    let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..offered };

    for case in fixture["cases"].as_array().unwrap() {
        let mut caller = OriginalJobFixtureCaller::admit(
            OperationId(921), Generation(1), offered, semio_framework_job::default_now_us, u64::MAX, 1 << 24,
        );
        let mut decoder = OriginalJobDecodeOwner::empty();
        for _ in 0..16 {
            if caller.turn(offered, |cx| Ok(decoder.admit_step(cx)?)).unwrap() { break; }
        }
        assert!(decoder.source_loan_admitted());
        let mut admission = OriginalConstructionAdmission::default();
        let mut receiver = None;
        let mut limits = pack::PackLimits::default();
        limits.max_file_len = pack_limit;
        limits.max_segment_len = pack_limit;
        limits.max_items = 4096;
        limits.max_symbols = 4096;
        caller.turn_with_decoder(denied, &mut decoder, |cx| {
            assert!(!OriginalBrepReceiving::admit(&original, limits.clone(), &mut admission, &mut receiver, cx)?);
            Ok(())
        }).unwrap();
        assert!(receiver.is_none());

        let mut admitted = false;
        for _ in 0..32 {
            admitted = caller.turn_with_decoder(offered, &mut decoder, |cx| {
                OriginalBrepReceiving::admit(&original, limits.clone(), &mut admission, &mut receiver, cx)
            }).unwrap();
            if admitted { break; }
        }
        assert!(admitted && admission.terminal_is_empty());
        let mut receiver = receiver.unwrap();
        assert!(caller.turn_with_decoder(offered, &mut decoder, |cx| receiver.advance(&relocated, cx)).is_err());

        let mut foreign = OriginalJobFixtureCaller::admit(
            OperationId(921), Generation(1), offered, semio_framework_job::default_now_us, u64::MAX, 1 << 24,
        );
        assert!(foreign.turn(offered, |cx| receiver.advance(&original, cx)).is_err());
        foreign.retire(offered);

        let cancel_after = case["cancelAfter"].as_u64();
        for step in 0..cancel_after.unwrap_or(turn_limit) {
            if receiver.is_ready() { break; }
            caller.turn_with_decoder(offered, &mut decoder, |cx| {
                cx.with_original_work_loan(maximum_turn_work, cx.deadline_us(), |cx| receiver.advance(&original, cx))
            }).unwrap_or_else(|_| panic!("native Pack decode failed at turn {step}"));
        }
        let mut output = None;
        if cancel_after.is_none() {
            assert_eq!(case["expected"], "complete");
            assert!(receiver.is_ready());
            assert!(!caller.turn_with_decoder(denied, &mut decoder, |cx| receiver.take(&mut output, cx)).unwrap());
            assert!(output.is_none());
            assert!(caller.turn_with_decoder(offered, &mut decoder, |cx| receiver.take(&mut output, cx)).unwrap());
            assert_eq!(output.as_ref(), Some(&expected));
            let mut duplicate_output = None;
            assert!(caller.turn_with_decoder(offered, &mut decoder, |cx| receiver.take(&mut duplicate_output, cx)).is_err());
            assert!(duplicate_output.is_none());
        } else {
            assert_eq!(case["expected"], "closed");
            assert!(!receiver.is_ready());
            caller.cancel().cancel_now();
        }
        for _ in 0..turn_limit {
            if receiver.terminal_is_empty() { break; }
            caller.turn_with_decoder(offered, &mut decoder, |cx| {
                cx.with_original_retirement(|cx| receiver.close_step(cx).map(|_| ()))
            }).unwrap();
        }
        assert!(receiver.terminal_is_empty());
        if let Some(snapshot) = output.take() {
            let mut retirement = ControlledRetirement::retain(snapshot);
            for _ in 0..turn_limit {
                if retirement.terminal_is_empty() { break; }
                caller.turn_with_decoder(offered, &mut decoder, |cx| cx.with_original_retirement(|cx| {
                    let body = cx.retained_grant().maximum_copy_bytes;
                    let demand = retirement.next_demand(body)?;
                    close_original_effect_step(cx, demand, |effect| retirement.step(body, effect)).map(|_| ())
                })).unwrap();
            }
            assert!(retirement.terminal_is_empty());
        }
        for _ in 0..turn_limit {
            if decoder.terminal_is_empty() { break; }
            caller.turn(offered, |cx| cx.with_original_retirement(|cx| decoder.close_on_source(cx).map(|_| ()))).unwrap();
        }
        assert!(decoder.terminal_is_empty());
        caller.retire(offered);
    }
}
