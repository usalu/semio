//! 🧪 The neutral coordinate fixture remains correct across grant interruptions.
use super::coverage::*;
use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};
use semio_framework_value::retirement::controlled::ControlledRetirement;
#[test]
fn actual_coverage_survives_each_boundary_and_cancellation() {
 let fixture: serde_json::Value = serde_json::from_str(include_str!("clipboard-array-coverage.json")).unwrap();
 let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
 let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant };
 let mut wallet = AuthoringWallet::new(grant, 1 << 30);
 for case in fixture["cases"].as_array().unwrap() {
  let b = case["bounds"].as_array().unwrap(); let number = |x: &serde_json::Value| x.as_u64().unwrap() as u32;
  let bounds = Bounds { top: number(&b[0]), left: number(&b[1]), bottom: number(&b[2]), right: number(&b[3]) }; let entries = case["entries"].as_array().unwrap();
  for cut in 0..=entries.len() {
   let mut proof = CoverageProof::new(7, bounds, entries.len()).unwrap();
   for (ordinal, item) in entries.iter().take(cut).enumerate() {
    let row = number(&item[0]); let col = number(&item[1]); let remaining = item[2].as_bool().unwrap();
    let denied_turn = wallet.run(denied, 1, |e| proof.offer(7, ordinal, row, col, remaining, e)).unwrap().unwrap().output; assert_eq!(denied_turn.work, 0); assert_eq!(proof.verdict(), None);
    let turn = wallet.run(grant, 1, |e| proof.offer(7, ordinal, row, col, remaining, e)).unwrap().unwrap().output; assert_eq!(turn.work, 1); assert!(turn.result.unwrap().fits(grant));
   }
   if cut == entries.len() {
    let turn = wallet.run(denied, 1, |e| proof.seal(7, e)).unwrap().unwrap().output; assert_eq!(turn.result.unwrap(), None); assert_eq!(proof.verdict(), None);
    let turn = wallet.run(grant, 1, |e| proof.seal(7, e)).unwrap().unwrap().output;
    let expected = match case["want"].as_str().unwrap() { "untouched" => Coverage::Untouched, "full" => Coverage::Full, "partial" => Coverage::Partial, "singleton" => Coverage::Singleton, _ => panic!("verdict") };
    assert_eq!(turn.result.unwrap(), Some(expected), "{}", case["name"]);
   }
   let mut close = ControlledRetirement::new(proof).unwrap_or_else(|_| panic!("retirement supported"));
   for _ in 0..100 { if close.terminal_is_empty() { break; } let (turn, _) = wallet.run_settled(grant, 1024, |e| close.step(grant.maximum_copy_bytes, e)).unwrap().unwrap(); turn.result.unwrap(); }
   assert!(close.terminal_is_empty());
  }
 }
}

#[test]
fn rejects_incomplete_wrong_source_and_unordered_inputs_without_advancing() {
 let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 64 };
 let mut wallet = AuthoringWallet::new(grant, 1 << 20);
 let mut proof = CoverageProof::new(9, Bounds { top: 1, left: 0, bottom: 2, right: 1 }, 2).unwrap();
 assert!(wallet.run(grant, 1, |e| proof.seal(9, e)).unwrap().unwrap().output.result.is_err());
 assert!(wallet.run(grant, 1, |e| proof.offer(8, 0, 1, 0, true, e)).unwrap().unwrap().output.result.is_err());
 wallet.run(grant, 1, |e| proof.offer(9, 0, 1, 0, true, e)).unwrap().unwrap().output.result.unwrap();
 assert!(wallet.run(grant, 1, |e| proof.offer(9, 1, 1, 0, true, e)).unwrap().unwrap().output.result.is_err());
 wallet.run(grant, 1, |e| proof.offer(9, 1, 1, 1, true, e)).unwrap().unwrap().output.result.unwrap();
 assert_eq!(wallet.run(grant, 1, |e| proof.seal(9, e)).unwrap().unwrap().output.result.unwrap(), Some(Coverage::Partial));
}
