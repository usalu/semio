//! 🧪️ Paid ordinal-to-native-command handoff with denied-grant retry.
use super::*;
use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{cell_address::XlsxWorksheetAddress, clear_cells::ClearCell, XlsxMutation};

fn retire<T: semio_framework_value::retirement::RetireOwned>(owner: T, wallet: &mut AuthoringWallet, grant: RetainedCloneGrant) { let mut close = ControlledRetirement::new(owner).unwrap_or_else(|_| panic!("retirement supported")); for _ in 0..100000 { if close.terminal_is_empty() { break; } let (turn, _) = wallet.run_settled(grant, 1024, |effect| close.step(grant.maximum_copy_bytes, effect)).unwrap().unwrap(); turn.result.unwrap(); } assert!(close.terminal_is_empty()); }

#[test]
fn denied_command_destination_retries_the_same_original_ordinal() {
 let fixture: serde_json::Value = serde_json::from_str(include_str!("clipboard-command-chunks.json")).unwrap();
 let grant = RetainedCloneGrant { maximum_items: 4, maximum_copy_bytes: 65536, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 64 }; let mut wallet = AuthoringWallet::new(grant, 1 << 30); let mut index = RouteIndex::new(9);
 for (ordinal, point) in fixture["clear"].as_array().unwrap().iter().enumerate() {
  let entry = Entry { ordinal, row: point[0].as_u64().unwrap() as u32, column: point[1].as_u64().unwrap() as u32, next: CellTag::Empty, current: Current::Present { tag: CellTag::Other, equal: false }, array: false };
  wallet.run(grant, 1, |effect| index.offer(9, entry, effect)).unwrap().unwrap().output.result.unwrap();
  while index.has_pending() { let (_, work) = index.pending_demand().unwrap(); wallet.run(grant, work, |effect| index.advance(9, effect)).unwrap().unwrap().output.result.unwrap(); }
 }
 wallet.run(grant, 1, |effect| index.seal(9, 2, effect)).unwrap().unwrap().output.result.unwrap().unwrap();
 assert_eq!(index.publication(Route::Clear, None), Some(Publication::Aggregate));
 let turn = wallet.run(grant, 1, |effect| BatchCursor::begin(9, &index, Route::Clear, 0, 2, effect)).unwrap().unwrap().output; let (mut cursor, _) = turn.result.unwrap().unwrap();
 let mut slot = None; wallet.run(grant, 1, |effect| Chunk::<ClearCell>::birth(9, ChunkKind::Clear, 2, &mut slot, effect)).unwrap().unwrap().output.result.unwrap(); let mut chunk = slot.take().unwrap();
 wallet.run(grant, 1, |effect| chunk.reserve(9, effect)).unwrap().unwrap().output.result.unwrap();
 let item = &fixture["worksheet"]; let mut address = Some(XlsxWorksheetAddress { part_path: item["partPath"].as_str().unwrap().into(), node_path: item["nodePath"].as_array().unwrap().iter().map(|n| n.as_u64().unwrap() as usize).collect(), namespace_uri: item["namespaceUri"].as_str().unwrap().into(), local_name: item["localName"].as_str().unwrap().into(), revision: item["revision"].as_str().unwrap().into() });
 wallet.run(grant, 1, |effect| chunk.bind(9, &mut address, effect)).unwrap().unwrap().output.result.unwrap(); assert!(address.is_none());
 for (ordinal, point) in fixture["clear"].as_array().unwrap().iter().enumerate() {
  let mut member = Some(ClearCell { row: point[0].as_u64().unwrap() as u32, column: point[1].as_u64().unwrap() as u32 }); let (_, work) = cursor.demand(9, &index).unwrap().unwrap();
  let denied = RetainedCloneGrant { maximum_items: 1, ..grant };
  wallet.run(denied, work + 1, |effect| {
   let BatchStep::Preview(preview) = cursor.preview(9, &index, effect).result.unwrap() else { panic!("batch preview") };
   assert_eq!(preview.ordinal(), ordinal); let turn = join::place(9, ordinal, &mut member, &mut chunk, preview, effect); assert!(!turn.result.unwrap().0);
  }).unwrap().unwrap(); assert!(member.is_some());
  wallet.run(grant, work + 1, |effect| {
   let BatchStep::Preview(preview) = cursor.preview(9, &index, effect).result.unwrap() else { panic!("batch retry") };
   assert_eq!(preview.ordinal(), ordinal); let turn = join::place(9, ordinal, &mut member, &mut chunk, preview, effect); let (placed, progress) = turn.result.unwrap(); assert!(placed && progress.fits(grant));
  }).unwrap().unwrap(); assert!(member.is_none());
 }
 assert_eq!(cursor.next_lane_position(), Some(2)); let mut command = None; wallet.run(grant, 1, |effect| chunk.take_clear(9, &mut command, effect)).unwrap().unwrap().output.result.unwrap();
 match command.as_ref().unwrap() { XlsxMutation::ClearCells(clear) => { assert_eq!(clear.cells.len(), 2); assert_eq!(clear.worksheet.revision, "revision-1"); }, _ => panic!("clear command") }
 retire(command.take().unwrap(), &mut wallet, grant); retire(chunk, &mut wallet, grant); retire(index, &mut wallet, grant);
}
