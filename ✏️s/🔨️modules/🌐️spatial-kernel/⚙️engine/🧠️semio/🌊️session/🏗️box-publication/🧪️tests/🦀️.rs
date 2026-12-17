//! 🧪️ Original box publication retains keys and rolls back every cancellation phase.
use super::*;
use crate::BoxSessionTopology;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::RetainedCloneGrant;

fn now() -> Option<u64> { Some(1000) }
fn stock() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 65536, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 19, maximum_depth: 4096 } }
fn begin(caller: &mut OriginalJobFixtureCaller, xyz: [f64; 3]) -> BoxSessionPublication {
    let mut topology = caller.turn(stock(), |cx| BoxSessionTopology::admit(&(), xyz, cx)).unwrap().unwrap();
    for _ in 0..100000 { if caller.turn(stock(), |cx| topology.step(cx)).unwrap() { break; } }
    assert_eq!(topology.phase(), "ready");
    let (mut capture, mut solid, mut source) = (None, None, None);
    assert!(caller.turn(stock(), |cx| topology.take(&mut capture, &mut solid, &mut source, cx)).unwrap());
    drop(topology);
    let mut foreign = OriginalJobFixtureCaller::admit(OperationId(10309), Generation(1), stock(), now, 1500, 1000000);
    assert!(foreign.turn(stock(), |cx| BoxSessionPublication::admit(&mut capture, &mut solid, &mut source, cx)).is_err());
    assert!(capture.is_some() && solid.is_some() && source.is_some()); foreign.retire(stock());
    caller.turn(stock(), |cx| BoxSessionPublication::admit(&mut capture, &mut solid, &mut source, cx)).unwrap().unwrap()
}

#[test]
fn paid_box_publication_cancels_every_original_phase() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let a = fixture["dimensions"].as_array().unwrap();
    let xyz = [a[0].as_f64().unwrap(), a[1].as_f64().unwrap(), a[2].as_f64().unwrap()];
    for phase in fixture["cancelAt"].as_array().unwrap() {
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(10307), Generation(1), stock(), now, 1500, 1000000);
        let mut owner = begin(&mut caller, xyz);
        for _ in 0..100000 { if owner.phase() == phase.as_str().unwrap() { break; } caller.turn(stock(), |cx| owner.step(cx)).unwrap(); }
        assert_eq!(owner.phase(), phase.as_str().unwrap());
        caller.cancel().cancel_now(); owner.begin_close();
        let denied = RetainedCloneGrant { maximum_items: 0, ..stock() };
        for _ in 0..100000 {
            if owner.terminal_is_empty() { break; }
            let before = caller.cumulative_receipt(); assert!(!caller.turn(denied, |cx| owner.close_step(cx)).unwrap());
            assert_eq!(caller.cumulative_receipt(), before); caller.turn(stock(), |cx| owner.close_step(cx)).unwrap();
        }
        assert!(owner.terminal_is_empty()); drop(owner); caller.retire(stock());
    }
}

#[test]
fn paid_box_publication_hands_off_one_certified_original() {
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(10308), Generation(1), stock(), now, 1500, 1000000);
    let mut owner = begin(&mut caller, [2.0, 4.0, 3.0]);
    let denied = RetainedCloneGrant { maximum_release_bytes: 0, ..stock() };
    let before = caller.cumulative_receipt(); assert!(!caller.turn(denied, |cx| owner.step(cx)).unwrap()); assert_eq!(caller.cumulative_receipt(), before);
    for _ in 0..100000 { if caller.turn(stock(), |cx| owner.step(cx)).unwrap() { break; } }
    assert_eq!(owner.phase(), "ready");
    let (mut capture, mut key, mut source) = (None, None, None);
    let mut foreign = OriginalJobFixtureCaller::admit(OperationId(10310), Generation(1), stock(), now, 1500, 1000000);
    assert!(foreign.turn(stock(), |cx| owner.take(&mut capture, &mut key, &mut source, cx)).is_err());
    assert!(capture.is_none() && key.is_none() && source.is_none()); foreign.retire(stock());
    let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..stock() };
    assert!(!caller.turn(denied, |cx| owner.take(&mut capture, &mut key, &mut source, cx)).unwrap());
    assert!(capture.is_none() && key.is_none() && source.is_none());
    assert!(caller.turn(stock(), |cx| owner.take(&mut capture, &mut key, &mut source, cx)).unwrap());
    assert!(owner.terminal_is_empty());
    owner.keys[0] = String::with_capacity(64);
    let release = owner.keys[0].capacity();
    assert_eq!(owner.close_demand(stock().maximum_copy_bytes).unwrap().release_bytes, release);
    let denied = RetainedCloneGrant { maximum_release_bytes: 0, ..stock() };
    let before = caller.cumulative_receipt();
    assert!(!caller.turn(denied, |cx| owner.close_step(cx)).unwrap());
    assert_eq!(caller.cumulative_receipt(), before);
    for _ in 0..10 { if owner.terminal_is_empty() { break; } caller.turn(stock(), |cx| owner.close_step(cx)).unwrap(); }
    assert!(owner.terminal_is_empty()); drop(owner);
    assert!(source.is_some()); drop(source.take());
    let mut capture = capture.unwrap(); let mut key = key.unwrap();
    assert_eq!(key.len(), 64); assert!(capture.with_original_certified_solid(&key, |_, _, _, _| Ok(())).is_ok());
    caller.turn(stock(), |cx| { let (result, work) = cx.with_original_effect(stock(), |_, effect| { if !effect.performed(1)? { return Ok(RetainedCloneProgress::default()); } let released_bytes = key.capacity(); drop(std::mem::take(&mut key)); Ok::<_, semio_framework_value::ValueError>(RetainedCloneProgress { copied_items: 1, released_bytes, ..Default::default() }) })?.unwrap(); cx.consume_work(work); let progress = result?; cx.consume_retained(progress)?; Ok(()) }).unwrap();
    for _ in 0..100000 { if capture.terminal_is_empty() { break; } caller.turn(stock(), |cx| { let (result, work) = cx.with_original_effect(stock(), |_, effect| capture.close_step(effect))?.unwrap(); cx.consume_work(work); let progress = result?.progress(); cx.consume_retained(progress)?; Ok(()) }).unwrap(); }
    assert!(capture.terminal_is_empty()); drop(capture); caller.retire(stock());
}
