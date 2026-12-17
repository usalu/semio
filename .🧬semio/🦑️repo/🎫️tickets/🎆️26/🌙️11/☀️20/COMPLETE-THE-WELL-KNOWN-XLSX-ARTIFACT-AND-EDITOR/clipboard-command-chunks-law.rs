//! 🧪️ Real XLSX command chunk construction and original ownership laws.
use super::*;
use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};
use semio_framework_value::retirement::controlled::ControlledRetirement;

fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 65536, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 64 } }
fn address(law: &serde_json::Value) -> XlsxWorksheetAddress { let item = &law["worksheet"]; XlsxWorksheetAddress { part_path: item["partPath"].as_str().unwrap().into(), node_path: item["nodePath"].as_array().unwrap().iter().map(|n| n.as_u64().unwrap() as usize).collect(), namespace_uri: item["namespaceUri"].as_str().unwrap().into(), local_name: item["localName"].as_str().unwrap().into(), revision: item["revision"].as_str().unwrap().into() } }
fn retire<T: RetireOwned>(owner: T, wallet: &mut AuthoringWallet) { let mut close = ControlledRetirement::new(owner).unwrap_or_else(|_| panic!("retirement supported")); for _ in 0..100000 { if close.terminal_is_empty() { break; } let (turn, _) = wallet.run_settled(grant(), 1024, |effect| close.step(grant().maximum_copy_bytes, effect)).unwrap().unwrap(); turn.result.unwrap(); } assert!(close.terminal_is_empty()); }
fn born<T: RetireOwned + Coordinate>(kind: ChunkKind, count: usize, wallet: &mut AuthoringWallet) -> Chunk<T> {
 let mut slot = None; let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant() };
 let turn = wallet.run(denied, 1, |effect| Chunk::<T>::birth(7, kind, count, &mut slot, effect)).unwrap().unwrap().output; assert_eq!(turn.work, 0); assert!(slot.is_none());
 let turn = wallet.run(grant(), 1, |effect| Chunk::<T>::birth(7, kind, count, &mut slot, effect)).unwrap().unwrap().output; assert!(turn.result.unwrap().fits(grant())); slot.unwrap()
}
fn prepare<T: RetireOwned + Coordinate>(kind: ChunkKind, values: Vec<T>, worksheet: XlsxWorksheetAddress, wallet: &mut AuthoringWallet) -> Chunk<T> {
 let mut chunk = born(kind, values.len(), wallet); let denied = RetainedCloneGrant { maximum_capacity_bytes: 0, ..grant() };
 let turn = wallet.run(denied, 1, |effect| chunk.reserve(7, effect)).unwrap().unwrap().output; assert_eq!(turn.work, 0); assert_eq!(turn.result.unwrap(), RetainedCloneProgress::default());
 let turn = wallet.run(grant(), 1, |effect| chunk.reserve(7, effect)).unwrap().unwrap().output; assert!(turn.result.unwrap().fits(grant()));
 let mut sheet = Some(worksheet); let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant() };
 let turn = wallet.run(denied, 1, |effect| chunk.bind(7, &mut sheet, effect)).unwrap().unwrap().output; assert_eq!(turn.work, 0); assert!(sheet.is_some());
 let turn = wallet.run(grant(), 1, |effect| chunk.bind(7, &mut sheet, effect)).unwrap().unwrap().output; assert!(turn.result.unwrap().fits(grant())); assert!(sheet.is_none());
 for (ordinal, value) in values.into_iter().enumerate() { let mut value = Some(value);
  let turn = wallet.run(denied, 1, |effect| chunk.push(7, ordinal, &mut value, effect)).unwrap().unwrap().output; assert_eq!(turn.work, 0); assert!(value.is_some());
  let turn = wallet.run(grant(), 1, |effect| chunk.push(8, ordinal, &mut value, effect)).unwrap().unwrap().output; assert!(turn.result.is_err()); assert!(value.is_some());
  let turn = wallet.run(grant(), 1, |effect| chunk.push(7, ordinal, &mut value, effect)).unwrap().unwrap().output; assert!(turn.result.unwrap().fits(grant())); assert!(value.is_none());
 }
 chunk
}
fn cell(item: &serde_json::Value) -> XlsxCell {
 let value = match item["kind"].as_str().unwrap() { "text" => XlsxCellValue::InlineString(item["value"].as_str().unwrap().into()), "formula" => XlsxCellValue::Formula { expr: item["value"].as_str().unwrap().into(), cached: None }, "boolean" => XlsxCellValue::Boolean(item["value"].as_bool().unwrap()), "shared" => XlsxCellValue::SharedString(item["value"].as_u64().unwrap() as usize), _ => panic!("unknown cell kind") };
 XlsxCell { row: item["row"].as_u64().unwrap() as u32, col: item["column"].as_u64().unwrap() as u32, value }
}

#[test]
fn real_mutation_chunks_keep_exact_values_and_revision() {
 let law: serde_json::Value = serde_json::from_str(include_str!("clipboard-command-chunks.json")).unwrap(); let mut wallet = AuthoringWallet::new(grant(), 1 << 30); let mut output = None;
 let cells = law["clear"].as_array().unwrap().iter().map(|p| ClearCell { row: p[0].as_u64().unwrap() as u32, column: p[1].as_u64().unwrap() as u32 }).collect();
 let mut clear = prepare(ChunkKind::Clear, cells, address(&law), &mut wallet);
 let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant() }; let turn = wallet.run(denied, 1, |effect| clear.take_clear(7, &mut output, effect)).unwrap().unwrap().output; assert_eq!(turn.work, 0); assert!(output.is_none());
 wallet.run(grant(), 1, |effect| clear.take_clear(7, &mut output, effect)).unwrap().unwrap().output.result.unwrap();
 match output.as_ref().unwrap() { XlsxMutation::ClearCells(value) => { assert_eq!(value.cells.len(), 2); assert_eq!(value.worksheet.revision, "revision-1"); assert!(value.restore.is_none()); }, _ => panic!("clear variant") }
 retire(output.take().unwrap(), &mut wallet); retire(clear, &mut wallet);
 let numeric = law["numeric"].as_array().unwrap().iter().map(|v| NumericCellLexeme { row: v["row"].as_u64().unwrap() as u32, column: v["column"].as_u64().unwrap() as u32, lexeme: v["lexeme"].as_str().unwrap().into() }).collect();
 let mut chunk = prepare(ChunkKind::Numeric, numeric, address(&law), &mut wallet); wallet.run(grant(), 1, |effect| chunk.take_numeric(7, &mut output, effect)).unwrap().unwrap().output.result.unwrap();
 match output.as_ref().unwrap() { XlsxMutation::SetNumericCells(value) => { assert_eq!(value.cells[0].lexeme, "1.5"); assert_eq!(value.cells[1].lexeme, "-0"); assert_eq!(value.worksheet.revision, "revision-1"); }, _ => panic!("numeric variant") }
 retire(output.take().unwrap(), &mut wallet); retire(chunk, &mut wallet);
 for (kind, key) in [(ChunkKind::Insert, "insert"), (ChunkKind::Replace, "replace")] {
  let expected: Vec<_> = law[key].as_array().unwrap().iter().map(cell).collect(); let mut chunk = prepare(kind, expected.clone(), address(&law), &mut wallet);
  wallet.run(grant(), 1, |effect| if kind == ChunkKind::Insert { chunk.take_insert(7, &mut output, effect) } else { chunk.take_replace(7, &mut output, effect) }).unwrap().unwrap().output.result.unwrap();
  match output.as_ref().unwrap() { XlsxMutation::InsertCells(value) => { assert_eq!(value.cells, expected); assert!(value.restore.is_none()); }, XlsxMutation::ReplaceCells(value) => { assert_eq!(value.cells, expected); assert!(value.restore.is_none()); }, _ => panic!("cell batch variant") }
  retire(output.take().unwrap(), &mut wallet); retire(chunk, &mut wallet);
 }
}

#[test]
fn shared_replacement_is_refused_without_losing_its_owner() {
 let law: serde_json::Value = serde_json::from_str(include_str!("clipboard-command-chunks.json")).unwrap(); let mut wallet = AuthoringWallet::new(grant(), 1 << 20);
 let mut chunk = born::<XlsxCell>(ChunkKind::Replace, 1, &mut wallet);
 wallet.run(grant(), 1, |effect| chunk.reserve(7, effect)).unwrap().unwrap().output.result.unwrap();
 let mut sheet = Some(address(&law)); wallet.run(grant(), 1, |effect| chunk.bind(7, &mut sheet, effect)).unwrap().unwrap().output.result.unwrap();
 let mut member = Some(XlsxCell { row: 1, col: 0, value: XlsxCellValue::SharedString(3) });
 let turn = wallet.run(grant(), 1, |effect| chunk.push(7, 0, &mut member, effect)).unwrap().unwrap().output; assert!(turn.result.is_err()); assert_eq!(turn.work, 0); assert!(member.is_some());
 retire(member.take().unwrap(), &mut wallet); retire(chunk, &mut wallet);
}

#[test]
fn cancellation_retires_each_native_chunk_frontier() {
 let law: serde_json::Value = serde_json::from_str(include_str!("clipboard-command-chunks.json")).unwrap(); let mut wallet = AuthoringWallet::new(grant(), 1 << 20);
 for cut in 0..4 {
  let mut chunk = born::<ClearCell>(ChunkKind::Clear, 1, &mut wallet);
  if cut >= 1 { wallet.run(grant(), 1, |effect| chunk.reserve(7, effect)).unwrap().unwrap().output.result.unwrap(); }
  if cut >= 2 { let mut sheet = Some(address(&law)); wallet.run(grant(), 1, |effect| chunk.bind(7, &mut sheet, effect)).unwrap().unwrap().output.result.unwrap(); assert!(sheet.is_none()); }
  if cut >= 3 { let mut entry = Some(ClearCell { row: 1, column: 0 }); wallet.run(grant(), 1, |effect| chunk.push(7, 0, &mut entry, effect)).unwrap().unwrap().output.result.unwrap(); assert!(entry.is_none()); }
  retire(chunk, &mut wallet);
 }
}
