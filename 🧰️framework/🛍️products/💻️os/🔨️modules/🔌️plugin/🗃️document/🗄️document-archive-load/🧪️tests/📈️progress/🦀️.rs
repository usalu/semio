//! 📈️ Completed work of an archive load never runs backwards.

use super::document_archive_load_completed;

/// 📊️ LAW: every part of the load adds to `completed` and none can lower it, so one load's progress only moves forward.
#[test]
fn completed_adds_fold_stage_and_member_passes_and_never_decreases() {
    assert_eq!(document_archive_load_completed(1, 127, 0, 0, 0, 0), 128);
    let walk = [(1, 127, 3, 0, 0, 0), (1, 127, 4, 2, 0, 0), (1, 127, 4, 5, 9, 0), (1, 127, 4, 5, 90_000, 7), (1, 127, 8, 8, 90_000, 7)].map(|(a, b, c, d, e, f)| document_archive_load_completed(a, b, c, d, e, f));
    assert!(walk.windows(2).all(|pair| pair[0] <= pair[1]), "{walk:?}");
    assert_eq!(document_archive_load_completed(u64::MAX, 1, 1, 1, 1, 1), u64::MAX);
}

/// 📊️ LAW: hydration steps after the fold (admission, cursors, retirement) move `completed` and `total` together while the fold counter is frozen, so a status poll never reads a slow hydration as a stall.
#[test]
fn hydration_steps_advance_completed_while_the_fold_counter_is_frozen() {
    let steps = (0..40).map(|work| document_archive_load_completed(0, 1, 0, 0, 0, work)).collect::<Vec<_>>();
    assert!(steps.windows(2).all(|pair| pair[0] < pair[1]), "{steps:?}");
}
