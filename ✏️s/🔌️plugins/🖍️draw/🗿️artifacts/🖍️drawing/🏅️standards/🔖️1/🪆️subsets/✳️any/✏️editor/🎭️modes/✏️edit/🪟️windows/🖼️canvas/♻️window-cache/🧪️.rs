//! 🪟️ Close preserves exact instance custody until all projected records retire.
use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};

#[test]
fn picture_close_is_paid_and_leaves_other_instances_live() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let closing = law["closing"].as_u64().unwrap() as u32;
    let unaffected = law["unaffected"].as_u64().unwrap() as u32;
    let first = law["windows"][0].as_str().unwrap();
    for (instance, window) in [(closing, first), (closing, law["windows"][1].as_str().unwrap()), (unaffected, first)] {
        project(instance, window, |picture| {
            picture.manifest.rebuild(vec![semio_plugin::CanvasRecordGroup {
                name: "root-layer".into(), records: format!("{{\"window\":\"{window}\"}}"), count: 1,
            }])
        }).unwrap();
    }

    let grant = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 25, maximum_capacity_bytes: 1 << 25, maximum_release_bytes: 1 << 25, maximum_depth: 64 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(u64::from(closing)), Generation(1), grant, semio_framework_job::default_now_us, u64::MAX, 1 << 20);
    let refused = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant };
    caller.turn(refused, |cx| {
        let step = close_picture_cache(closing, cx, refused, || panic!("a refused close cannot detach the instance")).unwrap();
        assert_eq!(step.and_then(|step| step.progress()), Some(Default::default()));
        Ok(())
    }).unwrap();
    project(closing, first, |picture| { assert!(picture.manifest.inline().contains(first)); Ok(()) }).unwrap();

    let mut detached = 0;
    for _ in 0..10_000 {
        if picture_cache_is_empty(closing) { break; }
        caller.turn(grant, |cx| {
            close_picture_cache(closing, cx, grant, || { detached += 1; Ok(()) }).unwrap();
            Ok(())
        }).unwrap();
        if !picture_cache_is_empty(closing) {
            assert!(project(closing, first, |_| Ok(())).is_err());
        }
    }
    assert!(picture_cache_is_empty(closing));
    assert_eq!(detached, 1);
    project(unaffected, first, |picture| { assert!(picture.manifest.inline().contains(first)); Ok(()) }).unwrap();
    for _ in 0..10_000 {
        if picture_cache_is_empty(unaffected) { break; }
        caller.turn(grant, |cx| { close_picture_cache(unaffected, cx, grant, || Ok(())).unwrap(); Ok(()) }).unwrap();
    }
    assert!(picture_cache_is_empty(unaffected));
    caller.retire_exact();
}

#[test]
fn one_window_retires_without_dropping_survivors_and_can_be_restored() {
    fn seed(instance:u32, window:&str, text:&str) {
        project(instance, window, |picture| {
            picture.manifest.rebuild(vec![semio_plugin::CanvasRecordGroup {
                name: "root-layer".into(), records: format!("{{\"window\":\"{text}\"}}"), count: 1,
            }])
        }).unwrap();
    }
    fn content(instance:u32, window:&str) -> String {
        project(instance, window, |picture| Ok(picture.manifest.inline())).unwrap()
    }

    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let row = &law["windowIntent"];
    let instance = row["instance"].as_u64().unwrap() as u32;
    let unaffected = row["unaffected"].as_u64().unwrap() as u32;
    let closed = row["closed"].as_str().unwrap();
    let live = row["stillOpen"].as_str().unwrap();
    let restored = row["restored"].as_str().unwrap();
    seed(instance, closed, closed);
    seed(instance, live, live);
    seed(unaffected, closed, closed);
    mark_picture_window(instance, closed);
    mark_picture_window(instance, closed);
    assert!(picture_cache_maintenance_pending(instance));
    assert!(content(instance, live).contains(live));
    assert!(content(unaffected, closed).contains(closed));

    let grant = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 25, maximum_capacity_bytes: 1 << 25, maximum_release_bytes: 1 << 25, maximum_depth: 64 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(u64::from(instance)), Generation(1), grant, semio_framework_job::default_now_us, u64::MAX, 1 << 20);
    let refused = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant };
    caller.turn(refused, |cx| {
        let step = maintain_picture_cache(instance, cx, refused).unwrap();
        assert_eq!(step.and_then(|step| step.progress()), Some(Default::default()));
        Ok(())
    }).unwrap();
    PICTURES.with(|pictures| assert!(pictures.borrow()[&instance].live.as_ref().unwrap()[closed].picture.is_some()));
    seed(instance, closed, restored);
    assert_eq!(content(instance, closed), "[]");

    for _ in 0..10_000 {
        if !picture_cache_maintenance_pending(instance) { break; }
        caller.turn(grant, |cx| { maintain_picture_cache(instance, cx, grant).unwrap(); Ok(()) }).unwrap();
    }
    assert!(!picture_cache_maintenance_pending(instance));
    assert!(content(instance, live).contains(live));
    assert!(content(unaffected, closed).contains(closed));
    seed(instance, closed, restored);
    assert!(content(instance, closed).contains(restored));

    let bound = &law["cacheBound"];
    let limit = bound["limit"].as_u64().unwrap() as usize;
    let prefix = bound["prefix"].as_str().unwrap();
    let name = |index: usize| format!("{prefix}{index}");
    let bounded = instance + 2;
    for index in 0..limit { seed(bounded, &name(index), &name(index)); }
    let revisited = name(bound["revisited"].as_u64().unwrap() as usize);
    assert!(content(bounded, &revisited).contains(revisited.as_str()));
    let extra = name(limit);
    seed(bounded, &extra, &extra);
    let evicted = name(bound["evicted"].as_u64().unwrap() as usize);
    PICTURES.with(|pictures| {
        let pictures = pictures.borrow();
        let windows = pictures[&bounded].live.as_ref().unwrap();
        assert_eq!(windows.len(), limit);
        assert!(windows[evicted.as_str()].marked);
        assert!(!windows.contains_key(&extra));
    });
    for _ in 0..10_000 {
        if !picture_cache_maintenance_pending(bounded) { break; }
        caller.turn(grant, |cx| { maintain_picture_cache(bounded, cx, grant).unwrap(); Ok(()) }).unwrap();
    }
    assert!(!picture_cache_maintenance_pending(bounded));
    seed(bounded, &extra, &extra);
    assert!(content(bounded, &extra).contains(extra.as_str()));
    assert!(content(bounded, &revisited).contains(revisited.as_str()));

    mark_picture_window(instance, closed);
    caller.turn(grant, |cx| { maintain_picture_cache(instance, cx, grant).unwrap(); Ok(()) }).unwrap();
    PICTURES.with(|pictures| assert!(matches!(pictures.borrow()[&instance].window.as_ref(), Some(WindowRetirement::Picture(_)))));
    assert!(content(unaffected, closed).contains(closed));

    for active in [instance, unaffected, bounded] {
        for _ in 0..10_000 {
            if picture_cache_is_empty(active) { break; }
            caller.turn(grant, |cx| { close_picture_cache(active, cx, grant, || Ok(())).unwrap(); Ok(()) }).unwrap();
        }
        assert!(picture_cache_is_empty(active));
    }
    caller.retire_exact();
}
