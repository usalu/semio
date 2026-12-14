use super::*;
use semio_framework::kernel::{ActorInstanceLifetime, PluginInstanceId};
use semio_framework_job::{logical_now_us, Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::RetainedCloneGrant;

fn grant() -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 65536, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 64 }
}

/// 🧪️ A refused admission preserves both original allocations until paid close.
#[test]
fn control_event_capture_and_cancellation_preserve_original_custody() {
    let state = Box::pin(ReactorTurnState::new());
    let close = instance_lifetime::NativeCloseKey { lifetime: ActorInstanceLifetime { activation_generation: 1, instance_id: 7, guest_lifetime: 1 }, allocation: 1 };
    let wrong = instance_lifetime::NativeCloseKey { allocation: 2, ..close };
    let mut event = Some(Event::Message { source: MessageEndpoint::Shell { instance: PluginInstanceId("7".to_owned()) }, payload: vec![4, 5, 6] });
    let Some(Event::Message { source: MessageEndpoint::Shell { instance }, payload }) = event.as_ref() else { unreachable!() };
    let pointers = (instance.0.as_ptr(), payload.as_ptr());
    let g = grant();
    let stock = RetainedCloneGrant { maximum_items: 1000 * g.maximum_items, maximum_copy_bytes: 1000 * g.maximum_copy_bytes, maximum_capacity_bytes: 1000 * g.maximum_capacity_bytes, maximum_release_bytes: 1000 * g.maximum_release_bytes, ..g };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(7), Generation(1), stock, logical_now_us, u64::MAX, 1 << 16);
    caller.retain_dispatch().unwrap();
    let denied = RetainedCloneGrant { maximum_items: 0, ..g };
    caller.turn(denied, |cx| { assert!(!state.as_ref().capture_control_event(&mut event, Some(close), false, cx)?); Ok(()) }).unwrap();
    let Some(Event::Message { source: MessageEndpoint::Shell { instance }, payload }) = event.as_ref() else { panic!("refused event moved") };
    assert_eq!((instance.0.as_ptr(), payload.as_ptr()), pointers);
    caller.turn(g, |cx| { assert!(state.as_ref().capture_control_event(&mut event, Some(close), false, cx)?); Ok(()) }).unwrap();
    assert!(event.is_none());
    assert_eq!(state.as_ref().inspect_control_event(|instance, payload| (instance.as_ptr(), payload.as_ptr())).unwrap(), Some(pointers));
    assert!(state.as_ref().control_event_matches(close).unwrap());
    assert!(!state.as_ref().control_event_matches(wrong).unwrap());
    caller.turn(denied, |cx| { assert!(!state.as_ref().close_control_event(cx)?); Ok(()) }).unwrap();
    assert!(!state.as_ref().control_event_empty());
    for _ in 0..100 {
        if caller.turn(g, |cx| state.as_ref().close_control_event(cx)).unwrap() { break }
    }
    assert!(state.as_ref().terminal_is_empty());
    caller.retire(g);
}
