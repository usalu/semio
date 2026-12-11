//! 🧪️ Paid admission of a projected Drawing child gesture.
use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::{RetainedCloneGrant, retirement::controlled::ControlledRetirement};
fn grant(items: usize) -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: items, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 } }
#[test]
fn child_command_source_is_paid_and_retired() {
 let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("gesture-admission.json")).unwrap();
 for row in rows {
  let world: [f64; 2] = serde_json::from_value(row["world"].clone()).unwrap();
  let command = DrawingChildShapeCommand::Press { world, shift: false, alt: false, ctrl: false, meta: false };
  let mut caller = OriginalJobFixtureCaller::admit(OperationId(904), Generation(1), grant(1024), semio_framework_job::default_now_us, u64::MAX, 1 << 20);
  let mut admission = ShapeCommandAdmission::empty();
  let unpaid = caller.turn(grant(0), |cx| admission.begin(command, cx)).unwrap();
  assert!(!unpaid);
  assert!(admission.source.is_none());
  assert!(caller.turn(grant(32), |cx| admission.begin(command, cx)).unwrap());
  for _ in 0..100 { if caller.turn(grant(32), |cx| admission.advance(cx)).unwrap() { break } }
  assert_eq!(*admission.source.as_ref().unwrap().try_borrow().unwrap().get(), command);
  let mut closing = ControlledRetirement::retain(admission);
  for _ in 0..1000 {
   if closing.terminal_is_empty() { break }
   caller.turn(grant(32), |cx| {
    let demand = closing.next_demand(cx.retained_grant().maximum_copy_bytes)?;
    semio_framework_job::close_original_effect_step(cx, demand, |effect| closing.step(effect.grant().maximum_copy_bytes, effect))?;
    Ok(())
   }).unwrap();
  }
  assert!(closing.terminal_is_empty());
  caller.retire(grant(1024));
 }
}
