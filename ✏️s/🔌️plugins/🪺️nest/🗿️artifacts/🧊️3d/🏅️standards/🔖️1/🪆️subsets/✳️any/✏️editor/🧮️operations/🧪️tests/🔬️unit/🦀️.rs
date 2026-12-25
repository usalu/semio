//! 🧪️ Rearranging laws on the bundled pallet: one history entry per gesture, pins honoured.

use super::*;

fn document() -> Nest3dSnapshot {
    crate::examples::mixed_carton_pallet::snapshot()
}

#[test]
fn a_drop_is_one_move_that_pins() {
    let changed = drop_by(&document(), &["carton-large#0".into()], [0.0, 0.0, 300.0], true, false);
    let [Nest3dMutation::MovePlacements(moved)] = changed.as_slice() else { panic!("expected one move") };
    assert_eq!((moved.placements[0].pose.z, moved.placements[0].pinned), (300.0, true));
}

#[test]
fn a_waiting_copy_dropped_into_a_container_gets_a_placement() {
    let document = document();
    let waiting = scene::bodies(&document, &document.placements).into_iter().find(|body| body.staged).expect("a waiting copy");
    let delta = [300.0 - waiting.centre()[0], 200.0 - waiting.centre()[1], 0.0];
    let changed = drop_by(&document, std::slice::from_ref(&waiting.id), delta, false, true);
    let [Nest3dMutation::MovePlacements(moved)] = changed.as_slice() else { panic!("expected one move") };
    assert_eq!(moved.placements[0].container_id, "euro-pallet");
}

#[test]
fn compaction_never_moves_a_pin_and_releasing_all_pins_is_one_entry() {
    assert!(compact(&document(), &[]).expect("compiles").is_empty(), "every placement is pinned");
    assert!(matches!(set_all_pinned(&document(), false).as_slice(), [Nest3dMutation::UnpinPlacements(_)]));
    assert!(clear_unpinned(&document()).is_empty());
}

#[test]
fn a_quarter_turn_keeps_the_centre() {
    let document = document();
    let ids = ["carton-large#0".to_string()];
    let centre = |document: &Nest3dSnapshot| scene::bodies(document, &document.placements).into_iter().find(|body| body.id == ids[0]).expect("placed").centre();
    let changed = turn(&document, &ids, scene::axis_angle([0.0, 0.0, 1.0], std::f64::consts::FRAC_PI_2).expect("axis"), false);
    let [Nest3dMutation::MovePlacements(moved)] = changed.as_slice() else { panic!("expected one move") };
    let mut next = document.clone();
    next.placements[0] = moved.placements[0].clone();
    assert!((0..3).all(|i| (centre(&next)[i] - centre(&document)[i]).abs() < 1e-6));
}
