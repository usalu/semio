//! 🧪️ Pool and session lock interleavings preserve original selection and authority.
use super::*;

struct Empty;
impl UnitSource for Empty {
    type Document = i32;
    fn units(_: &i32) -> Vec<CheckUnit<i32>> { Vec::new() }
}

#[test]
fn reservation_busy_and_stale_issuer_preserve_serial_and_selection() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("reservation-lock.json")).unwrap();
    let pool = SessionPool::<Empty>::new();
    let session = pool.session_of("window:lock-law", || 0);
    let source = EvaluationSource { app_instance_id: 1, generation: 2, canonical_revision: [3; 32] };
    assert!(session.lock().bind_source(&0, source));
    let (serial, generation) = { let held = session.lock(); (held.serial, held.handle.generation()) };
    let selected = vec!["unit".to_owned()]; let pointer = selected.as_ptr();
    let held = pool.lock();
    let (reason, selected) = match pool.reserve_window("lock-law", source, Some(selected), &|| panic!("busy pool called issuer")) { Err(value) => value, Ok(_) => panic!("busy pool admitted") };
    assert_eq!(reason, ReservationPoll::Busy); assert_eq!(fixture["poolBusy"], "busy"); drop(held);
    let held = session.lock();
    let (reason, selected) = match pool.reserve_window("lock-law", source, selected, &|| panic!("busy session called issuer")) { Err(value) => value, Ok(_) => panic!("busy session admitted") };
    assert_eq!(reason, ReservationPoll::Busy); assert_eq!(fixture["sessionBusy"], "busy"); drop(held);
    let (reason, selected) = match pool.reserve_window("lock-law", source, selected, &|| false) { Err(value) => value, Ok(_) => panic!("stale issuer admitted") };
    assert_eq!(reason, ReservationPoll::Superseded); assert_eq!(fixture["staleIssuer"], "superseded");
    let held = session.lock();
    assert_eq!(held.serial == serial, fixture["serialUnchanged"].as_bool().unwrap());
    assert_eq!(held.handle.generation() == generation, fixture["cancellationUnchanged"].as_bool().unwrap()); drop(held);
    assert_eq!(selected.unwrap().as_ptr() == pointer, fixture["selectionPreserved"].as_bool().unwrap());
}
