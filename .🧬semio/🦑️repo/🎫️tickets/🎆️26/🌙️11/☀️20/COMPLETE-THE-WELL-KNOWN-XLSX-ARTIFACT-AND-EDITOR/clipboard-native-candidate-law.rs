//! 🧪️ Real mutation batch classification before native worksheet slot admission.
use super::*;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxCell, XlsxCellValue};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{cell_address::XlsxWorksheetAddress, clear_cells::{ClearCell, ClearCells}, insert_cells::InsertCells, replace_cells::ReplaceCells, set_numeric_cells::{NumericCellLexeme, SetNumericCells}};
use semio_s_artifact_stdio_xlsx_base_retained_store::XlsxMutationDispatch;
use semio_framework_value::ValueRefusalKind;

fn address(law: &serde_json::Value) -> XlsxWorksheetAddress { let item = &law["worksheet"]; XlsxWorksheetAddress { part_path: item["partPath"].as_str().unwrap().into(), node_path: item["nodePath"].as_array().unwrap().iter().map(|n| n.as_u64().unwrap() as usize).collect(), namespace_uri: item["namespaceUri"].as_str().unwrap().into(), local_name: item["localName"].as_str().unwrap().into(), revision: item["revision"].as_str().unwrap().into() } }

#[test]
fn real_forward_batches_are_bound_without_fabricating_preview_support() {
 let fixture: serde_json::Value = serde_json::from_str(include_str!("clipboard-command-chunks.json")).unwrap();
 let mutations = [
  XlsxMutation::ClearCells(ClearCells { worksheet: address(&fixture), cells: vec![ClearCell { row: 1, column: 0 }], restore: None }),
  XlsxMutation::SetNumericCells(SetNumericCells { worksheet: address(&fixture), cells: vec![NumericCellLexeme { row: 1, column: 1, lexeme: "1.5".into() }] }),
  XlsxMutation::InsertCells(InsertCells { worksheet: address(&fixture), cells: vec![XlsxCell { row: 2, col: 0, value: XlsxCellValue::InlineString("long original text".into()) }], restore: None }),
  XlsxMutation::ReplaceCells(ReplaceCells { worksheet: address(&fixture), cells: vec![XlsxCell { row: 3, col: 0, value: XlsxCellValue::Formula { expr: "SUM(A1:A2)".into(), cached: None } }], restore: None }),
 ];
 for (mutation, kind) in mutations.iter().zip([BatchKind::Clear, BatchKind::Numeric, BatchKind::Insert, BatchKind::Replace]) {
  assert_eq!(batch_shape(mutation), Some((kind, 1)));
  assert_eq!(mutation.retained_route().err().unwrap().kind, ValueRefusalKind::UnsupportedOwner);
 }
 let XlsxMutation::InsertCells(insert) = &mutations[2] else { panic!("insert") };
 let XlsxCellValue::InlineString(text) = &insert.cells[0].value else { panic!("text") }; let ptr = text.as_ptr();
 assert_eq!(batch_shape(&mutations[2]), Some((BatchKind::Insert, 1))); assert_eq!(text.as_ptr(), ptr);
 let undo = XlsxMutation::ReplaceCells(ReplaceCells { worksheet: address(&fixture), cells: vec![], restore: Some(vec![]) });
 assert_eq!(batch_shape(&undo), None);
}

fn native_turn<T>(bank: &mut semio_framework_value_testing_effect_bank::EffectBank, grant: semio_framework_value::RetainedCloneGrant, work: u64, call: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<T, ValueError>, progress: impl FnOnce(&T) -> RetainedCloneProgress) -> Result<T, ValueError> {
 use semio_framework_value::RetainedWorkPoll;
 let grant = bank.wallet().within(grant);
 let ((poll, actual), heap) = semio_framework_value_testing_allocator::observe_retirement_allocations(|| bank.run(grant, work, |effect| RetainedWorkPoll::Complete(call(effect))));
 let RetainedWorkPoll::Complete(turn) = poll else { panic!("native action pending") };
 let paid = match &turn.result { Ok(value) => progress(value), Err(error) => error.retained_progress() };
 if let Some(actual) = actual { assert_eq!(actual, heap.0); }
 assert_eq!(heap, (paid.retained_capacity_bytes, paid.released_bytes)); assert!(paid.fits(grant)); assert_ne!(bank.take_admitted(), Some(false)); bank.post(paid, grant, heap);
 turn.result
}

#[test]
fn real_candidate_slot_retires_at_every_original_frontier() {
 use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};
 use semio_framework_value::retirement::controlled::ControlledRetirement;
 use semio_framework_value_clone_source_testing::FixtureSource;
 use semio_framework_value_testing_effect_bank::{EffectBank, Wallet};
 use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{construction::build_minimal_xlsx, snapshot::{XlsxSheet, XlsxWorkbook}};
 let fixture: serde_json::Value = serde_json::from_str(include_str!("clipboard-command-chunks.json")).unwrap();
 let stock = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 24, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 24, maximum_depth: 128 };
 for cut in 0..6 {
  let snapshot = FixtureSource::from_owner(build_minimal_xlsx(XlsxWorkbook { sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: Vec::new() }], ..Default::default() }));
  let original = XlsxMutation::ClearCells(ClearCells { worksheet: address(&fixture), cells: vec![ClearCell { row: 1, column: 0 }], restore: None });
  let wrong = FixtureSource::from_owner(original.clone()); let mutation = FixtureSource::from_owner(original); let mut bank = EffectBank::new(Wallet::new(stock, 1 << 20)); let mut owner = None;
  let denied = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, ..stock };
  let result = native_turn(&mut bank, denied, 2, |effect| BatchCandidate::receive(snapshot.borrow(), mutation.borrow(), &mut owner, effect), |p| p.unwrap_or_default()).unwrap(); assert!(result.is_none()); assert!(owner.is_none());
  native_turn(&mut bank, stock, 2, |effect| BatchCandidate::receive(snapshot.borrow(), mutation.borrow(), &mut owner, effect), |p| p.unwrap_or_default()).unwrap().unwrap();
  for _ in 0..cut {
   let candidate = owner.as_mut().unwrap(); if candidate.slot_ready() { break; } let (_, work) = candidate.advance_demand().unwrap();
   let result = native_turn(&mut bank, stock, work, |effect| candidate.advance(snapshot.borrow(), wrong.borrow(), effect), |s| s.progress()); assert!(result.is_err());
   native_turn(&mut bank, stock, work, |effect| candidate.advance(snapshot.borrow(), mutation.borrow(), effect), |s| s.progress()).unwrap();
  }
  let candidate = owner.as_mut().unwrap(); native_turn(&mut bank, stock, 3, |effect| candidate.begin_close(snapshot.borrow(), mutation.borrow(), effect), |p| p.unwrap_or_default()).unwrap().unwrap();
  let mut handback = None;
  for _ in 0..1000 {
   if candidate.terminal_is_empty() { break; } let (_, work) = candidate.close_demand(None).unwrap();
   native_turn(&mut bank, stock, work, |effect| candidate.close_step(snapshot.borrow(), mutation.borrow(), None, &mut handback, effect), |s| s.progress()).unwrap();
  }
  assert!(candidate.terminal_is_empty(), "cut {cut}"); owner.take();
  if let Some(boxed) = handback { let mut wallet = AuthoringWallet::new(stock, 1 << 20); let mut close = ControlledRetirement::new(boxed).unwrap_or_else(|_| panic!("box retirement")); for _ in 0..100000 { if close.terminal_is_empty() { break; } let (turn, _) = wallet.run_settled(stock, 1024, |effect| close.step(stock.maximum_copy_bytes, effect)).unwrap().unwrap(); turn.result.unwrap(); } assert!(close.terminal_is_empty()); }
 }
}
