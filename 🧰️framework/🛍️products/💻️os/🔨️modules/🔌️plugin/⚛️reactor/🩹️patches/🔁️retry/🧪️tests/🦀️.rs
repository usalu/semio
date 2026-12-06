use semio_plugin_reactor_lifecycle::instance_lifetime::NativeCloseKey;
use crate::{PatchTracker, has_work};
use semio_ui_contract as ui_contract;
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};
#[doc(hidden)]
use semio_plugin_testing_caller::OriginalFixtureCaller;

#[cfg_attr(test,test)]
pub fn pending_mounted_render_survives_denied_original_retry_without_heap_or_lost_schedule(){
    let mut caller=OriginalFixtureCaller::admit().unwrap();
    let mut cx=caller.context();
    let recipient=cx.original_recipient_identity();
    let patches=PatchTracker::new();
    let key=NativeCloseKey::fixture(941,1);
    let surface = "941:original-é";
    patches.reserve_mounted(ui_contract::SurfaceId::try_from(surface).unwrap(),key).unwrap_or_else(|_|panic!("original fixed surface admission")).cancel_and_defer();
    for _ in 0..OriginalFixtureCaller::maximum_turns(){
        if patches.state.borrow().ready.iter().all(Option::is_none){break}
        patches.close_step(&mut cx).unwrap();
    }
    assert!(patches.state.borrow().ready.iter().all(Option::is_none));
    assert!(patches.has_publishable_work()&&patches.has_drivable_work()&&patches.has_work());
    let split = surface.len() - 1;
    let copied = |items, bytes| RetainedCloneProgress { copied_items: items, copied_bytes: bytes, ..Default::default() };
    for (items, bytes, depth, expected, finished) in [
        (0, split, 1, copied(0, 0), false),
        (1, split, 0, copied(0, 0), false),
        (1, 0, 1, copied(1, 0), false),
        (1, 0, 1, copied(0, 0), false),
        (1, split, 1, copied(1, split), false),
        (1, 1, 1, copied(1, 1), false),
        (1, 0, 1, copied(1, 0), true),
    ] {
        let loan = RetainedCloneGrant { maximum_items: items, maximum_copy_bytes: bytes, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: depth };
        let before = cx.retained_progress();
        let fuel = cx.fuel_remaining();
        let mut offered = None;
        let (result, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| {
            cx.with_retained_loan(loan, |same| {
                offered = patches.take_pending_render_on_original(same)?;
                Ok(())
            })
        });
        result.unwrap();
        assert_eq!(offered.as_ref().map(ui_contract::SurfaceId::as_ref), finished.then_some(surface));
        assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
        assert_eq!(cx.retained_progress(), before.checked_add(expected).unwrap());
        assert_eq!(cx.fuel_remaining(), fuel - if expected.copied_items == 0 { 0 } else { 1 });
        assert_eq!(cx.original_recipient_identity(), recipient);
        assert_eq!([patches.has_publishable_work(), patches.has_drivable_work(), patches.has_work()], [true; 3]);
        assert!(patches.has_pending_render_on_original(941));
        assert!(!patches.has_pending_render_on_original(942));
    }
    assert!(patches.pending_render_matches(941, &ui_contract::SurfaceId::try_from(surface).unwrap()));
    assert!(!patches.pending_render_matches(941, &ui_contract::SurfaceId::try_from("941:other").unwrap()));
    let grant = patches.reserve_mounted(ui_contract::SurfaceId::try_from(surface).unwrap(), key).unwrap_or_else(|_|panic!("original continuation reservation"));
    patches.claim_pending_render(surface);
    assert!(!patches.has_pending_render_on_original(941));
    grant.cancel();
    patches.reserve_close_instance(key).unwrap();patches.activate_close_instance(key).unwrap();
    for _ in 0..OriginalFixtureCaller::maximum_turns(){if patches.close_instance_complete(key).unwrap(){break}patches.close_step(&mut cx).unwrap();}
    assert!(patches.close_instance_complete(key).unwrap());patches.release_close_instance(key).unwrap();
    let fuel=cx.fuel_remaining();drop(cx);caller.retire(fuel).unwrap();
}
