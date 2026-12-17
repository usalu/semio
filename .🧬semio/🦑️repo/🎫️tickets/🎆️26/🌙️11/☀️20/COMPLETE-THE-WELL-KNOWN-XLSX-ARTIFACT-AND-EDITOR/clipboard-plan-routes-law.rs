//! 🧪️ Paid mutation routing fixture and original-owner retirement law.
use super::*;
use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};
use semio_framework_value::retirement::controlled::ControlledRetirement;

fn tag(name: &str) -> CellTag { match name { "empty" => CellTag::Empty, "number" => CellTag::Number, "shared" => CellTag::Shared, _ => CellTag::Other } }
fn route(name: &str) -> Route { match name { "skip" => Route::Skip, "clear" => Route::Clear, "numeric" => Route::Numeric, "replace" => Route::Replace, "insert" => Route::Insert, "individual" => Route::Individual, "array" => Route::Array, _ => panic!("unknown route") } }

#[test]
fn paid_mixed_routes_match_neutral_fixture_and_retire() {
 let fixture: serde_json::Value = serde_json::from_str(include_str!("clipboard-plan-routes.json")).unwrap();
 let cases = fixture["cases"].as_array().unwrap();
 let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
 let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant }; let mut wallet = AuthoringWallet::new(grant, 1 << 30); let mut index = RouteIndex::new(17);
 let mut expected = [Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new()];
 for (ordinal, item) in cases.iter().enumerate() {
  let old = item["old"].as_str().unwrap(); let current = if old == "vacant" { Current::Vacant } else { Current::Present { tag: tag(old), equal: item["same"].as_bool().unwrap() } };
  let entry = Entry { ordinal, row: 1, column: ordinal as u32, next: tag(item["next"].as_str().unwrap()), current, array: item["array"].as_bool().unwrap() };
  let selected = route(item["lane"].as_str().unwrap()); assert_eq!(classify(entry), selected); let lane = match selected { Route::Skip => None, Route::Clear => Some(0), Route::Numeric => Some(1), Route::Replace => Some(2), Route::Insert => Some(3), Route::Individual => Some(4), Route::Array => Some(5) }; if let Some(lane) = lane { expected[lane].push(ordinal); }
  let turn = wallet.run(denied, 1024, |effect| index.offer(17, entry, effect)).unwrap().unwrap().output; assert_eq!(turn.work, 0); assert_eq!(turn.result.unwrap(), RetainedCloneProgress::default());
  let turn = wallet.run(grant, 1, |effect| index.offer(18, entry, effect)).unwrap().unwrap().output; assert!(turn.result.is_err()); assert_eq!(turn.work, 0);
  let turn = wallet.run(grant, 1, |effect| index.offer(17, entry, effect)).unwrap().unwrap().output; assert!(turn.result.unwrap().fits(grant));
  for _ in 0..100 {
   if !index.has_pending() { break; }
   let turn = wallet.run(denied, 1024, |effect| index.advance(17, effect)).unwrap().unwrap().output; assert_eq!(turn.work, 0); assert_eq!(turn.result.unwrap().progress(), RetainedCloneProgress::default());
   let (_, work) = index.pending_demand().unwrap(); let turn = wallet.run(grant, work, |effect| index.advance(17, effect)).unwrap().unwrap().output; assert!(turn.result.unwrap().progress().fits(grant));
  }
  assert!(!index.has_pending());
 }
 let turn = wallet.run(denied, 1, |effect| index.seal(17, cases.len(), effect)).unwrap().unwrap().output; assert!(turn.result.unwrap().is_none());
 let turn = wallet.run(grant, 1, |effect| index.seal(17, cases.len(), effect)).unwrap().unwrap().output; assert!(turn.result.unwrap().unwrap().fits(grant));
 for (lane, selected) in [Route::Clear, Route::Numeric, Route::Replace, Route::Insert, Route::Individual, Route::Array].into_iter().enumerate() { assert_eq!(index.lane(selected).unwrap().iter().copied().collect::<Vec<_>>(), expected[lane]); }
 for (selected, result) in [(Route::Clear, Publication::Individual), (Route::Numeric, Publication::Aggregate), (Route::Replace, Publication::Aggregate), (Route::Insert, Publication::Aggregate), (Route::Individual, Publication::Individual), (Route::Array, Publication::Array)] { assert_eq!(index.publication(selected, Some(false)), Some(result)); }
 assert_eq!(index.publication(Route::Replace, None), Some(Publication::AwaitClearance));
 assert_eq!(index.publication(Route::Insert, Some(true)), Some(Publication::Individual));
 let turn = wallet.run(denied, 1, |effect| BatchCursor::begin(17, &index, Route::Insert, 0, 1, effect)).unwrap().unwrap().output; assert!(turn.result.unwrap().is_none());
 let turn = wallet.run(grant, 1, |effect| BatchCursor::begin(17, &index, Route::Insert, 0, 1, effect)).unwrap().unwrap().output; let (mut batch, progress) = turn.result.unwrap().unwrap(); assert!(progress.fits(grant)); assert_eq!(batch.next_lane_position(), None);
 for accept in [false, true] {
  let (_, work) = batch.demand(17, &index).unwrap().unwrap();
  wallet.run(grant, work, |effect| {
   let BatchStep::Preview(preview) = batch.preview(17, &index, effect).result.unwrap() else { panic!("batch preview") };
   assert_eq!(preview.ordinal(), expected[3][0]); assert!(preview.progress().fits(grant)); if accept { preview.accept(); }
  }).unwrap().unwrap();
 }
 assert_eq!(batch.next_lane_position(), Some(1));
 let turn = wallet.run(grant, 1, |effect| batch.preview(17, &index, effect)).unwrap().unwrap(); assert!(matches!(turn.output.result.unwrap(), BatchStep::Complete));
 let mut close = ControlledRetirement::new(index).unwrap_or_else(|_| panic!("retirement supported"));
 for _ in 0..100000 { if close.terminal_is_empty() { break; } let (turn, _) = wallet.run_settled(grant, 1024, |effect| close.step(grant.maximum_copy_bytes, effect)).unwrap().unwrap(); turn.result.unwrap(); }
 assert!(close.terminal_is_empty());
}

#[test]
fn cancellation_retires_each_partial_route_frontier() {
 let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
 let mut wallet = AuthoringWallet::new(grant, 1 << 30);
 for cut in 0..12 {
  let mut index = RouteIndex::new(1); let entry = Entry { ordinal: 0, row: 1, column: 0, next: CellTag::Other, current: Current::Vacant, array: false };
  if cut > 0 { wallet.run(grant, 1, |effect| index.offer(1, entry, effect)).unwrap().unwrap().output.result.unwrap(); }
  for _ in 1..cut { if !index.has_pending() { break; } let (_, work) = index.pending_demand().unwrap(); wallet.run(grant, work, |effect| index.advance(1, effect)).unwrap().unwrap().output.result.unwrap(); }
  let mut close = ControlledRetirement::new(index).unwrap_or_else(|_| panic!("retirement supported"));
  for _ in 0..100000 { if close.terminal_is_empty() { break; } let (turn, _) = wallet.run_settled(grant, 1024, |effect| close.step(grant.maximum_copy_bytes, effect)).unwrap().unwrap(); turn.result.unwrap(); }
  assert!(close.terminal_is_empty(), "cut {cut}");
 }
}
