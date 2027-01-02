//! 🧪️ Retained live replacement and gesture ordering.

use super::*;
use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};

fn decode<T: semio_framework_value::FromValue>(value: &serde_json::Value) -> T {
    from_json_str(&value.to_string(), JsonMemberPolicy::Reject).expect("fixture decodes")
}
fn base() -> Nest3dSnapshot {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🔣️drag-pin.json")).unwrap();
    decode(&fixture["base"])
}
fn start(document: &Nest3dSnapshot) -> Nest3dNestSession { Nest3dNestSession::new(Arc::new(document.clone()), &[]) }

#[test]
fn queued_holds_do_not_restart_paid_retarget_installation() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/target-preparing.json")).unwrap();
    let mut document = base();
    document.rules.objective = Objective3d::SubsetSum;
    document.rules.target_volume = Some(1_000_000.0);
    let initial = Arc::new(document.clone());
    let mut session = Nest3dNestSession::with_children_preparing(Arc::clone(&initial), &[], None);
    while session.preparation_progress().is_some() { session.step(&mut || true); }
    let mut next = document;
    next.containers[0].shape = ContainerShape3d::Box { width: fixture["widths"][0].as_f64().unwrap(), depth: 60.0, height: 40.0 };
    let next = Arc::new(next);
    session.rebind(Arc::clone(&next));
    while !session.preparing_installation() { session.step(&mut || true); }
    let mut held: Placement3d = decode(&fixture["warm"]);
    let mut previous = session.preparation_progress().unwrap().0;
    for i in 0..20 {
        held.pose.x = i as f64;
        session.hold(vec![held.clone()]);
        session.step(&mut || true);
        assert!(Arc::ptr_eq(session.base(), &initial));
        let progress = session.preparation_progress().unwrap().0;
        assert!(progress > previous, "pending holds must not restart completed priority checks");
        previous = progress;
    }
    let mut turns = 0;
    while session.has_input() { session.step(&mut || true); turns += 1; assert!(turns < 1_000_000); }
    assert!(Arc::ptr_eq(session.base(), &next));
    assert!(session.held_rows().any(|row| row == &held));
}

#[test]
fn retarget_stages_a_peer_reservation_cancelling_a_grab() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/target-preparing.json")).unwrap();
    let document = base();
    let mut synchronous = start(&document);
    let mut staged = Nest3dNestSession::with_children_preparing(Arc::new(document.clone()), &[], None);
    while staged.preparation_progress().is_some() { staged.step(&mut || true); }
    let held: Placement3d = decode(&fixture["warm"]);
    synchronous.hold(vec![held.clone()]);
    staged.hold(vec![held.clone()]);
    synchronous.step(&mut || true);
    staged.step(&mut || true);
    let mut next = document;
    next.containers[0].shape = ContainerShape3d::Box { width: fixture["widths"][0].as_f64().unwrap(), depth: 60.0, height: 40.0 };
    next.waiting_reservations.push(held.placement_key());
    let next = Arc::new(next);
    synchronous.rebind(Arc::clone(&next));
    staged.rebind(Arc::clone(&next));
    synchronous.step(&mut || true);
    while staged.has_input() { staged.step(&mut || true); }
    assert!(Arc::ptr_eq(staged.base(), &next));
    assert!(!staged.held_rows().any(|row| row.placement_key() == held.placement_key()));
    assert_eq!(staged.best_rows(), synchronous.best_rows());
    assert_eq!(staged.metrics().history, synchronous.metrics().history);
}

