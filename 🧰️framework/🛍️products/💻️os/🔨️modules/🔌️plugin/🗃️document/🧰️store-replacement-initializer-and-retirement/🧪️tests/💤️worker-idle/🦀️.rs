//! 💤️ An idle initializer worker is told apart from a dead one.

use super::super::StallWait;
use super::{candidate_retirement_progress, store_initializer_admission_phase_moved, store_initializer_worker_idle_is_dead, RetainedCloneProgress, STORE_INITIALIZER_WORKER_IDLE_CEILING_US};

#[test]
fn candidate_retirement_charges_borrowed_owners_only_when_child_advances() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🔣️candidate-progress.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let number = |name: &str| row[name].as_u64().unwrap() as usize;
        let child = RetainedCloneProgress { copied_items: number("items"), copied_bytes: number("copy"), released_bytes: number("release"), ..Default::default() };
        assert_eq!(candidate_retirement_progress(child, number("reserved")), RetainedCloneProgress { copied_bytes: number("expectedCopy"), ..child });
    }
}

/// 🔭️ LAW: a pending admission that keeps posting metadata inside one phase is a stall the idle ceiling still faults, while every phase change restarts the clock.
#[test]
fn a_spinning_admission_is_declared_dead_but_a_moving_one_restarts_the_clock() {
    let mut seen = None;
    let mut since = StallWait::default();
    let mut dead = false;
    for tick in 0..=(STORE_INITIALIZER_WORKER_IDLE_CEILING_US / 1_000 + 1) {
        if store_initializer_admission_phase_moved(&mut seen, ("slot", "empty")) { since = StallWait::default(); }
        dead = store_initializer_worker_idle_is_dead(&mut since, Some(1 + tick * 1_000));
    }
    assert!(dead, "one phase for the whole ceiling is a stall");
    assert!(store_initializer_admission_phase_moved(&mut seen, ("frame", "empty")), "a new phase is progress");
    assert!(!store_initializer_admission_phase_moved(&mut seen, ("frame", "empty")), "the same phase is not");
}

/// 🪦️ LAW: a worker that stays `Idle` is waited for, never faulted, until its ceiling of real time; one outcome (the run resets to `None`) restarts the clock, and a lost clock never faults.
#[test]
fn an_idle_worker_is_waited_for_until_its_ceiling_and_then_declared_dead() {
    let mut since = StallWait::default();
    for tick in 0..1_024u64 {
        assert!(!store_initializer_worker_idle_is_dead(&mut since, Some(1 + tick * 1_000)));
    }
    for second in 2..STORE_INITIALIZER_WORKER_IDLE_CEILING_US / 1_000_000 {
        assert!(!store_initializer_worker_idle_is_dead(&mut since, Some(second * 1_000_000)));
    }
    assert!(!store_initializer_worker_idle_is_dead(&mut since, Some(STORE_INITIALIZER_WORKER_IDLE_CEILING_US)));
    assert!(store_initializer_worker_idle_is_dead(&mut since, Some(1 + STORE_INITIALIZER_WORKER_IDLE_CEILING_US)));
    since = StallWait::default();
    assert!(!store_initializer_worker_idle_is_dead(&mut since, Some(10 * STORE_INITIALIZER_WORKER_IDLE_CEILING_US)));
    let mut lost = StallWait::default();
    assert!(!store_initializer_worker_idle_is_dead(&mut lost, None));
    assert!(!store_initializer_worker_idle_is_dead(&mut lost, Some(10 * STORE_INITIALIZER_WORKER_IDLE_CEILING_US)), "a lost clock starts no wait");
}
