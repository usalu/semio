//! 🧪️ Indexed optional field clones retain the original Store issuer until paid close.
use super::*;
use crate::{SnapshotReadRegistryHandle, SnapshotRead};
use semio_framework_value::{ErasedSnapshotRetirement, RetainedCloneGrant};
use semio_framework_value::retained_clone::RetainedNativeIndexedFieldProjection;
use semio_framework_value_clone_source_testing::drive::{drive, drive_reply};
use semio_framework_value_testing_presence_retirement::with_effect;
use std::sync::Arc;

type Root = (Vec<Option<String>>, u64);
type Work = SnapshotReadFieldClone<Root, Option<String>>;
fn selected(root: &Root, index: usize) -> Option<&Option<String>> { root.0.get(index) }
fn grant(d: RetirementDemand) -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth } }
fn turn(work: &mut Work, grant: RetainedCloneGrant) -> RetainedWorkOutcome<Option<Option<String>>, OriginalRetirementFailure> {
 let progress = std::cell::Cell::new(RetainedCloneProgress::default());
 drive_reply(grant, 1024, |_| progress.get(), |effect, reply, recover| { assert!(!recover); let turn = work.advance(effect); progress.set(work.step_progress()); Ok(reply.complete(turn.result)) })
}
#[test]
fn indexed_optional_field_preserves_selection_and_paid_retirement() {
 let law: serde_json::Value = serde_json::from_str(include_str!("indexed.json")).unwrap();
 for case in law["cases"].as_array().unwrap() {
  let rows: Vec<Option<String>> = serde_json::from_value(law["rows"].clone()).unwrap();
  let root = Arc::new((rows, 73));
  let registry = SnapshotReadRegistryHandle::new();
  let revision = [11; 32]; let generation = 7;
  assert!(registry.publish_authority(generation, revision));
  let lease = registry.try_issue(Arc::clone(&root)).unwrap_or_else(|_| panic!("captured read required"));
  let read = SnapshotRead::new_captured(root, lease, generation, revision);
  let witness = unsafe { RetainedNativeIndexedFieldProjection::new(selected, case["index"].as_u64().unwrap() as usize, 2) };
  let read = match Work::new_captured_indexed(read, witness, [12; 32]) { Err((_, read)) => read, Ok(_) => panic!("foreign full revision must refuse without losing the original read") };
  let witness = unsafe { RetainedNativeIndexedFieldProjection::new(selected, case["index"].as_u64().unwrap() as usize, 2) };
  let mut work = Work::new_captured_indexed(read, witness, revision).unwrap_or_else(|_| panic!("current captured read must admit indexed field"));
  let mut output = None; let mut missing = false; let mut cancelled = false; let mut stale = false;
  for step in 0..10000 {
   if case["cancelAfter"].as_u64() == Some(step) { break; }
   let demand = work.next_demands(4, 1024).unwrap();
   let denied = RetainedCloneGrant { maximum_items: 0, ..grant(demand) };
   let refused = turn(&mut work, denied); assert!(refused.result.unwrap().is_none()); assert_eq!(refused.work, 0);
   match turn(&mut work, grant(demand)).result { Ok(Some(value)) => { output = Some(value); break; }, Ok(None) => {
    if work.step_progress().retained_capacity_bytes > 0 {
     if case["cancelOnCapacity"] == true { cancelled = true; break; }
     if case["staleOnCapacity"] == true {
      assert!(registry.publish_authority(generation + 1, revision));
      assert!(work.validate_current().is_err());
      let generous = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 4096 };
      assert!(turn(&mut work, generous).result.is_err()); stale = true; break;
     }
    }
   }, Err(_) => { missing = true; break; } }
  }
  if case["cancelOnCapacity"] == true { assert!(cancelled); assert!(output.is_none()); }
  else if case["staleOnCapacity"] == true { assert!(stale); assert!(output.is_none()); }
  else if let Some(expected) = case["expected"].as_str() { assert_eq!(output.as_ref().and_then(Option::as_deref), Some(expected)); }
  else if case["cancelAfter"].is_null() { if case["index"].as_u64() == Some(0) { assert_eq!(output, Some(None)); } else { assert!(missing); } }
  if let Some(value) = output { work.restore_output(value); }
  if !stale { assert!(registry.publish_authority(generation + 1, [0; 32])); } assert!(work.validate_current().is_err());
  work.begin_close();
  for _ in 0..10000 { if work.terminal_is_empty() { break; } let g = grant(work.next_close_demands(4).unwrap()); let step = drive(g, 1024, |effect| work.close_step(effect)).result.unwrap(); assert!(step.progress().fits(g)); }
  assert!(work.terminal_is_empty()); drop(work);
  let mut active: Option<Box<dyn ErasedSnapshotRetirement>> = None;
  for _ in 0..10000 { if active.is_some() { super::laws::finish_box(&mut active); } if !registry.has_returned() { break; }
   let g = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 4096 };
   let turn = with_effect(g, 1 << 20, &mut None, |effect| registry.try_admit_one_returned::<Root, _>(effect, |root, effect| crate::presence_test_retirement::admit_returned_arc(root, effect)));
   active = turn.result.unwrap_or_else(|_| panic!("returned captured read must retire")).0;
  }
  super::laws::finish_box(&mut active); assert!(!registry.has_returned()); super::laws::finish_registry(registry);
 }
}
