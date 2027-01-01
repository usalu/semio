//! 🧪️ A completed worker can close before the actor accepts its private result.
use super::*;
use semio_plugin::artifact_app_laws::OriginalWorkFixture;

#[test]
fn ready_worker_acknowledges_without_discarding_its_actor_result() {
    let job = TAG | 1;
    let instance = 91;
    let frontier = VisibleCandidate { snapshot: 7, row: 11, generation: 4, revision: [5; 32], incarnation: 6 };
    SLOTS.with(|registry| {
        let mut registry = registry.borrow_mut();
        assert!(registry.slots[0].is_none());
        registry.slots[0] = Some(Slot {
            instance, job, frontier, owner: None, validator: None, work: None, read: None,
            candidate: None, text: UiText::try_from_str("private result"), effects: None,
            phase: Phase::Ready, acknowledged: false, retirement: Default::default(),
        });
    });

    assert!(job_is_closed(0, job));
    job_release_ack(0, job + 1);
    assert!(!with_slot(0, job, |slot| slot.unwrap().acknowledged));
    job_release_ack(0, job);
    assert!(with_slot(0, job, |slot| { let slot = slot.unwrap(); slot.acknowledged && slot.phase == Phase::Ready && slot.text.is_some() }));
    assert!(!maintenance_pending(instance));
    assert!(!terminal_is_empty(instance));

    let mut caller = OriginalWorkFixture::new();
    let grant = OriginalWorkFixture::stock();
    for _ in 0..10_000 {
        caller.turn(grant, |cx| { retire(instance, cx, true).unwrap(); Ok(()) }).unwrap();
        if terminal_is_empty(instance) { break; }
    }
    assert!(terminal_is_empty(instance));
    caller.finish();
}
