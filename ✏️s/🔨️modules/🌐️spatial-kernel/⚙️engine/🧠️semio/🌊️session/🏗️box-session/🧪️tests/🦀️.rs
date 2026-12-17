//! 🧪️ Original box session topology must progress and retire under its caller.
use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::RetainedCloneGrant;

fn now() -> Option<u64> { Some(1000) }
fn stock() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 65536, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 19, maximum_depth: 4096 } }

#[test]
fn paid_box_session_cancellation_retires_each_original_phase() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let values = fixture["dimensions"].as_array().unwrap();
    let dimensions = [values[0].as_f64().unwrap(), values[1].as_f64().unwrap(), values[2].as_f64().unwrap()];
    assert_eq!(fixture["expected"], "unpublished");
    for phase in fixture["cancelAt"].as_array().unwrap() {
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(10303), Generation(1), stock(), now, 1500, 1000000);
        let denied = RetainedCloneGrant { maximum_items: 0, ..stock() };
        assert!(caller.turn(denied, |cx| BoxSessionTopology::admit(&(), dimensions, cx)).unwrap().is_none());
        let mut owner = caller.turn(stock(), |cx| BoxSessionTopology::admit(&(), dimensions, cx)).unwrap().unwrap();
        let mut foreign = OriginalJobFixtureCaller::admit(OperationId(10304), Generation(1), stock(), now, 1500, 1000000);
        assert!(foreign.turn(stock(), |cx| owner.step(cx)).is_err());
        for _ in 0..100000 {
            if owner.phase() == phase.as_str().unwrap() { break; }
            let before = caller.cumulative_receipt(); let state = owner.phase();
            if owner.constructor.phase() == 9 {
                let denied_copy = RetainedCloneGrant { maximum_copy_bytes: 0, ..stock() };
                caller.turn(denied_copy, |cx| owner.step(cx)).unwrap();
                assert_eq!(caller.cumulative_receipt(), before); assert_eq!(owner.phase(), state);
            }
            caller.turn(denied, |cx| owner.step(cx)).unwrap();
            assert_eq!(caller.cumulative_receipt(), before); assert_eq!(owner.phase(), state);
            caller.turn(stock(), |cx| owner.step(cx)).unwrap();
        }
        assert_eq!(owner.phase(), phase.as_str().unwrap());
        caller.cancel().cancel_now(); owner.begin_close();
        assert!(foreign.turn(stock(), |cx| owner.close_step(cx)).is_err()); foreign.retire(stock());
        for _ in 0..100000 {
            if owner.terminal_is_empty() { break; }
            let before = caller.cumulative_receipt();
            assert!(!caller.turn(denied, |cx| owner.close_step(cx)).unwrap());
            assert_eq!(caller.cumulative_receipt(), before);
            caller.turn(stock(), |cx| owner.close_step(cx)).unwrap();
        }
        assert!(owner.terminal_is_empty()); drop(owner); caller.retire(stock());
    }
}

#[test]
fn paid_box_session_handoff_preserves_original_owners() {
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(10305), Generation(1), stock(), now, 1500, 1000000);
    let mut owner = caller.turn(stock(), |cx| BoxSessionTopology::admit(&(), [2.0, 4.0, 3.0], cx)).unwrap().unwrap();
    for _ in 0..100000 { if caller.turn(stock(), |cx| owner.step(cx)).unwrap() { break; } }
    assert_eq!(owner.phase(), "ready");
    let (mut capture, mut solid, mut source) = (None, None, None);
    let mut foreign = OriginalJobFixtureCaller::admit(OperationId(10306), Generation(1), stock(), now, 1500, 1000000);
    assert!(foreign.turn(stock(), |cx| owner.take(&mut capture, &mut solid, &mut source, cx)).is_err());
    assert!(capture.is_none() && solid.is_none() && source.is_none()); foreign.retire(stock());
    let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..stock() };
    assert!(!caller.turn(denied, |cx| owner.take(&mut capture, &mut solid, &mut source, cx)).unwrap());
    assert!(capture.is_none() && solid.is_none() && source.is_none());
    assert!(caller.turn(stock(), |cx| owner.take(&mut capture, &mut solid, &mut source, cx)).unwrap());
    assert!(owner.terminal_is_empty()); drop(owner);
    assert!(source.is_some());
    let mut foreign = OriginalJobFixtureCaller::admit(OperationId(10311), Generation(1), stock(), now, 1500, 1000000);
    assert!(foreign.turn(stock(), |cx| source.as_ref().unwrap().validate(cx)).is_err()); foreign.retire(stock());
    assert!(caller.turn(stock(), |cx| source.as_ref().unwrap().validate(cx)).is_ok()); drop(source.take());
    let mut capture = capture.unwrap(); let mut solid = solid.unwrap(); assert!(solid.topology_ready());
    assert!(capture.with_original_certified_solid(solid.handle(), |_, _, _, _| Ok(())).is_err());
    for _ in 0..100000 {
        if solid.terminal_is_empty() { break; }
        caller.turn(stock(), |cx| { let (result, work) = cx.with_original_effect(stock(), |_, effect| capture.close_solid_primitive(&mut solid, effect))?.unwrap(); cx.consume_work(work); let progress = result?.progress(); cx.consume_retained(progress)?; Ok(()) }).unwrap();
    }
    assert!(solid.terminal_is_empty()); drop(solid);
    for _ in 0..100000 {
        if capture.terminal_is_empty() { break; }
        caller.turn(stock(), |cx| { let (result, work) = cx.with_original_effect(stock(), |_, effect| capture.close_step(effect))?.unwrap(); cx.consume_work(work); let progress = result?.progress(); cx.consume_retained(progress)?; Ok(()) }).unwrap();
    }
    assert!(capture.terminal_is_empty()); drop(capture); caller.retire(stock());
}
