
use super::*;

#[test]
fn replaceable_deadlines_match_the_shared_timer_contract() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/⏱️deadline/🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let mut scheduler = FrameScheduler::new();
        for step in row["steps"].as_array().unwrap() {
            if let Some(key) = step["key"].as_u64() {
                let deadline = step["dueMs"].as_f64().map(|due| Deadline { due: due / 1000.0, reason: InvalidationReason::INPUT_STATE });
                scheduler.replace_deadline(DeadlineKey(key), deadline);
            } else {
                assert_eq!(scheduler.should_render(step["nowMs"].as_f64().unwrap() / 1000.0).is_some(), step["fired"].as_bool().unwrap(), "{}: {step}", row["id"]);
                assert_eq!(scheduler.next_deadline().map(|deadline| deadline.due), step["nextMs"].as_f64().map(|milliseconds| milliseconds / 1000.0), "{}: {step}", row["id"]);
            }
        }
    }
}

#[test]
fn replacing_a_deadline_never_accumulates_duplicate_wakes() {
    let mut scheduler = FrameScheduler::new();
    scheduler.request_deadline(3.0, InvalidationReason::PAINT);
    for _ in 0..1000 {
        scheduler.replace_deadline(DeadlineKey(1), Some(Deadline { due: 2.0, reason: InvalidationReason::INPUT_STATE }));
    }
    assert_eq!(scheduler.keyed_deadlines.len(), 1);
    scheduler.replace_deadline(DeadlineKey(1), None);
    assert_eq!(scheduler.next_deadline().unwrap().due, 3.0);
    assert_eq!(scheduler.should_render(2.0), None);
    assert_eq!(scheduler.should_render(3.0), Some(InvalidationReason::PAINT));
}

#[test]
fn should_render_returns_none_for_a_clean_window() {
    let mut scheduler = FrameScheduler::new();
    assert_eq!(scheduler.should_render(0.0), None);
}

#[test]
fn an_invalidation_makes_the_next_should_render_call_return_it() {
    let mut scheduler = FrameScheduler::new();
    scheduler.invalidate(InvalidationReason::LAYOUT);
    let reason = scheduler.should_render(0.0).expect("dirty window must render");
    assert!(reason.contains(InvalidationReason::LAYOUT));
    assert_eq!(scheduler.should_render(0.0), None, "the dirty mask must be drained by the first should_render call");
}

#[test]
fn n_invalidations_coalesce_into_one_frame() {
    let mut scheduler = FrameScheduler::new();
    scheduler.invalidate(InvalidationReason::LAYOUT);
    scheduler.invalidate(InvalidationReason::PAINT);
    scheduler.invalidate(InvalidationReason::THEME);
    let reason = scheduler.should_render(0.0).expect("dirty window must render");
    assert!(reason.contains(InvalidationReason::LAYOUT));
    assert!(reason.contains(InvalidationReason::PAINT));
    assert!(reason.contains(InvalidationReason::THEME));
    assert_eq!(scheduler.should_render(0.0), None);
}

#[test]
fn a_deadline_fires_once_at_its_due_time() {
    let mut scheduler = FrameScheduler::new();
    scheduler.request_deadline(10.0, InvalidationReason::ANIMATION);
    assert_eq!(scheduler.should_render(5.0), None, "not due yet");
    let reason = scheduler.should_render(10.0).expect("due now");
    assert!(reason.contains(InvalidationReason::ANIMATION));
    assert_eq!(scheduler.should_render(10.0), None, "must not fire a second time");
    assert_eq!(scheduler.should_render(20.0), None, "must not fire a second time even later");
}

#[test]
fn a_hidden_window_does_not_render_but_still_tracks_deadlines() {
    let mut scheduler = FrameScheduler::new();
    scheduler.set_visible(false);
    scheduler.request_deadline(10.0, InvalidationReason::ANIMATION);
    assert_eq!(scheduler.should_render(10.0), None, "hidden window never renders");
    assert_eq!(scheduler.next_deadline(), None, "the due deadline was still tracked (folded into dirty) despite not rendering");

    scheduler.set_visible(true);
    let reason = scheduler.should_render(10.0).expect("now visible with accumulated dirt from the hidden period");
    assert!(reason.contains(InvalidationReason::ANIMATION));
}

#[test]
fn next_deadline_reports_the_soonest_pending_one() {
    let mut scheduler = FrameScheduler::new();
    scheduler.request_deadline(50.0, InvalidationReason::VIEWPORT);
    scheduler.request_deadline(10.0, InvalidationReason::ANIMATION);
    scheduler.request_deadline(30.0, InvalidationReason::THEME);
    let soonest = scheduler.next_deadline().expect("deadlines pending");
    assert_eq!(soonest.due, 10.0);
    assert_eq!(soonest.reason, InvalidationReason::ANIMATION);
}

#[test]
fn invalidation_reason_bitor_combines_flags() {
    let combined = InvalidationReason::LAYOUT | InvalidationReason::PAINT;
    assert!(combined.contains(InvalidationReason::LAYOUT));
    assert!(combined.contains(InvalidationReason::PAINT));
    assert!(!combined.contains(InvalidationReason::THEME));
}

#[test]
fn ordinary_deadline_checks_reuse_live_storage_and_fold_due_reasons_once() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/⏱️deadline/🔣️.json")).unwrap();
    let law = &fixture["ordinary"];
    let mut scheduler = FrameScheduler::new();
    for deadline in law["deadlines"].as_array().unwrap() {
        let due = deadline["dueMs"].as_f64().unwrap() / 1000.0;
        scheduler.request_deadline(due, InvalidationReason(deadline["reason"].as_u64().unwrap() as u32));
    }
    let storage = scheduler.deadlines.as_ptr();
    for step in law["steps"].as_array().unwrap() {
        scheduler.set_visible(step["visible"].as_bool().unwrap());
        let reason = scheduler.should_render(step["nowMs"].as_f64().unwrap() / 1000.0);
        assert_eq!(reason.unwrap_or_default().0, step["mask"].as_u64().unwrap() as u32);
        assert_eq!(scheduler.next_deadline().map(|deadline| deadline.due), step["nextMs"].as_f64().map(|milliseconds| milliseconds / 1000.0));
        if scheduler.deadlines.is_empty() {
            assert_eq!(scheduler.deadlines.capacity(), 0);
        } else {
            assert_eq!(scheduler.deadlines.as_ptr(), storage);
        }
    }
}
