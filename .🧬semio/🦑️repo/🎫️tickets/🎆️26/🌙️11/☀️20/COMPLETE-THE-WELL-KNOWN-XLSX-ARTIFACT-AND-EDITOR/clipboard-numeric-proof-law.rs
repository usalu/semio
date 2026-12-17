//! 🧪️ Exact native SetNumericCells ownership and retained proof-source projections.
use super::*;
use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_framework_value_clone_source_testing::FixtureSource;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{clear_cells::{ClearCell, ClearCells}, set_numeric_cells::NumericCellLexeme};

fn address(law: &serde_json::Value) -> XlsxWorksheetAddress { let item = &law["worksheet"]; XlsxWorksheetAddress { part_path: item["partPath"].as_str().unwrap().into(), node_path: item["nodePath"].as_array().unwrap().iter().map(|n| n.as_u64().unwrap() as usize).collect(), namespace_uri: item["namespaceUri"].as_str().unwrap().into(), local_name: item["localName"].as_str().unwrap().into(), revision: item["revision"].as_str().unwrap().into() } }

#[test]
fn paid_native_numeric_source_preserves_original_lexemes_and_coordinates() {
 let law: serde_json::Value = serde_json::from_str(include_str!("clipboard-command-chunks.json")).unwrap();
 let numeric: Vec<_> = law["numeric"].as_array().unwrap().iter().map(|cell| NumericCellLexeme { row: cell["row"].as_u64().unwrap() as u32, column: cell["column"].as_u64().unwrap() as u32, lexeme: cell["lexeme"].as_str().unwrap().into() }).collect();
 let pointer = numeric[0].lexeme.as_ptr(); let sheet = address(&law); let sheet_pointer = sheet.part_path.as_ptr();
 let mut input = Some(XlsxMutation::SetNumericCells(SetNumericCells { worksheet: sheet, cells: numeric })); let mut output = None;
 let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 65536, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 64 }; let mut wallet = AuthoringWallet::new(grant, 1 << 20);
 let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant }; let turn = wallet.run(denied, 2, |effect| NumericBatch::admit(&mut input, &mut output, effect)).unwrap().unwrap().output; assert_eq!(turn.work, 0); assert!(input.is_some() && output.is_none());
 let turn = wallet.run(grant, 2, |effect| NumericBatch::admit(&mut input, &mut output, effect)).unwrap().unwrap().output; assert!(turn.result.unwrap().unwrap().fits(grant)); assert!(input.is_none());
 let adapter = output.take().unwrap(); assert_eq!(adapter.coordinate_count(), 2); assert_eq!(adapter.numeric_coordinate(0), Some((1, 1))); assert_eq!(adapter.numeric_coordinate(1), Some((2, 2))); assert_eq!(adapter.numeric_coordinate(2), None);
 assert_eq!(adapter.numeric_lexeme(0), Some("1.5")); assert_eq!(adapter.numeric_lexeme(0).unwrap().as_ptr(), pointer); assert_eq!(adapter.worksheet_address().part_path.as_ptr(), sheet_pointer);
 let source = FixtureSource::from_owner(adapter); let original = source.borrow(); assert_eq!(original.get().numeric_lexeme(0).unwrap().as_ptr(), pointer); assert!(matches!(original.get().command(), XlsxMutation::SetNumericCells(_))); drop(source);
 let mut wrong = Some(XlsxMutation::ClearCells(ClearCells { worksheet: address(&law), cells: vec![ClearCell { row: 1, column: 0 }], restore: None })); let mut recipient = None;
 let turn = wallet.run(grant, 2, |effect| NumericBatch::admit(&mut wrong, &mut recipient, effect)).unwrap().unwrap().output; assert!(turn.result.is_err()); assert!(wrong.is_some() && recipient.is_none());
 let mut close = ControlledRetirement::new(wrong.take().unwrap()).unwrap_or_else(|_| panic!("mutation retirement")); for _ in 0..100000 { if close.terminal_is_empty() { break; } let (turn, _) = wallet.run_settled(grant, 1024, |effect| close.step(grant.maximum_copy_bytes, effect)).unwrap().unwrap(); turn.result.unwrap(); } assert!(close.terminal_is_empty());
}

fn source_turn<T>(bank: &mut semio_framework_value_testing_effect_bank::EffectBank, stock: semio_framework_value::RetainedCloneGrant, work: u64, call: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<T, ValueError>, progress: impl FnOnce(&T) -> RetainedCloneProgress) -> Result<T, ValueError> {
 use semio_framework_value::RetainedWorkPoll;
 let grant = bank.wallet().within(stock); let ((poll, actual), heap) = semio_framework_value_testing_allocator::observe_retirement_allocations(|| bank.run(grant, work, |effect| RetainedWorkPoll::Complete(call(effect))));
 let RetainedWorkPoll::Complete(turn) = poll else { panic!("native proof turn pending") };
 let paid = match &turn.result { Ok(value) => progress(value), Err(error) => error.retained_progress() }; if let Some(actual) = actual { assert_eq!(actual, heap.0); } assert_eq!(heap, (paid.retained_capacity_bytes, paid.released_bytes)); assert!(paid.fits(grant)); assert_ne!(bank.take_admitted(), Some(false)); bank.post(paid, grant, heap); turn.result
}

#[test]
fn real_numeric_command_drives_original_coordinate_and_value_proofs() {
 use semio_framework_value::{AuthoringWallet, RetainedCloneGrant, retirement::arc_custody::ArcLease};
 use semio_framework_value_testing_effect_bank::{EffectBank, Wallet};
 use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::{WorksheetAddressCursor, WorksheetAddressStatus};
 use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{construction::build_minimal_xlsx, snapshot::{XlsxCell, XlsxCellValue, XlsxSheet, XlsxWorkbook}};
 use semio_s_artifact_stdio_xlsx_base_numeric_semantic::{coordinate::batch::BatchCoordinateStatus, worksheet_address::{WorksheetMatchSources, WorksheetMatchStatus}};
 use std::sync::Arc;
 let stock = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 26, maximum_capacity_bytes: 1 << 26, maximum_release_bytes: 1 << 26, maximum_depth: 128 };
 let snapshot = Arc::new(build_minimal_xlsx(XlsxWorkbook { sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: vec![XlsxCell { row: 1, col: 1, value: XlsxCellValue::Number(7.0) }, XlsxCell { row: 2, col: 2, value: XlsxCellValue::Number(8.0) }] }], ..Default::default() }));
 let mut selector = WorksheetAddressCursor::for_snapshot(&snapshot); loop { let (_, _, step) = selector.advance(&snapshot, "Sheet1", usize::MAX, usize::MAX).unwrap(); if step == WorksheetAddressStatus::Complete { break; } selector.reserve(step).unwrap(); }
 let authority = selector.finish_authority(&snapshot).unwrap(); let (worksheet, part) = authority.bound_parts(&snapshot).unwrap();
 let source = FixtureSource::from_owner(ArcLease::new(Arc::clone(&snapshot))); let original = source.borrow().project(0, |lease| lease.0.as_deref().unwrap()); let root = original.project(part, |book| book.xml_parts[part].document.root.as_ref().unwrap());
 let mut command = Some(XlsxMutation::SetNumericCells(SetNumericCells { worksheet: worksheet.clone(), cells: vec![NumericCellLexeme { row: 1, column: 1, lexeme: "1.5".into() }, NumericCellLexeme { row: 2, column: 2, lexeme: "8".into() }] }));
 let mut adapter = None; let mut wallet = AuthoringWallet::new(stock, 1 << 20); wallet.run(stock, 2, |effect| NumericBatch::admit(&mut command, &mut adapter, effect)).unwrap().unwrap().output.result.unwrap().unwrap();
 let authored = FixtureSource::from_owner(adapter.take().unwrap()); let mutation = authored.borrow();
 let sources = NumericWorksheetSources { mutation, snapshot: original, root, authority: &authority }; let worksheet = WorksheetMatchSources { authored: mutation.project(0, NumericCoordinateSource::worksheet_address), snapshot: original, authority: &authority };
 let mut bank = EffectBank::new(Wallet::new(stock, 1 << 24)); let mut matched = None;
 source_turn(&mut bank, stock, 1, |effect| OriginalWorksheetMatch::receive(&worksheet, &mut matched, effect), |p| p.unwrap_or_default()).unwrap().unwrap();
 let matched = matched.as_mut().unwrap(); for _ in 0..4096 { if matched.status() != WorksheetMatchStatus::Pending { break; } source_turn(&mut bank, stock, 1, |effect| matched.advance(&worksheet, effect), |p| p.unwrap_or_default()).unwrap(); } assert!(matched.status() == WorksheetMatchStatus::Matched);
 let mut selection = None; source_turn(&mut bank, stock, 3, |effect| begin_coordinates(&sources, matched, &mut selection, effect), |p| p.unwrap_or_default()).unwrap().unwrap(); let mut selection = selection.unwrap(); let mut seen = 0; let mut values = Vec::new(); let mut paths = Vec::new();
 for _ in 0..4096 {
  if selection.status().is_terminal() { break; } let mut position = None; let work = selection.advance_work(17); let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..stock };
  assert!(source_turn(&mut bank, denied, work, |effect| selection.advance(mutation, original, root, 17, &mut position, effect), |p| p.unwrap_or_default()).unwrap().is_none()); assert!(position.is_none());
  source_turn(&mut bank, stock, work, |effect| selection.advance(mutation, original, root, 17, &mut position, effect), |p| p.unwrap_or_default()).unwrap();
  let Some(position) = position else { continue }; let mut cursor = None; source_turn(&mut bank, stock, 10, |effect| begin_value(&sources, &position, &mut cursor, effect), |p| p.unwrap_or_default()).unwrap().unwrap();
  let mut cursor = cursor.unwrap(); let mut value = None; for _ in 0..512 { if cursor.is_terminal() { break; } let work = cursor.advance_work(17); let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..stock }; assert!(source_turn(&mut bank, denied, work, |effect| cursor.advance(&sources, 17, &mut value, effect), |p| p.unwrap_or_default()).unwrap().is_none()); assert!(value.is_none()); source_turn(&mut bank, stock, work, |effect| cursor.advance(&sources, 17, &mut value, effect), |p| p.unwrap_or_default()).unwrap(); }
  let proof = value.expect("original finite numeric cell"); let mut observed = None;
  source_turn(&mut bank, stock, OriginalNumericValue::INSPECT_WORK, |effect| proof.inspect(&sources, &mut observed, effect), |p| p.unwrap_or_default()).unwrap().unwrap();
  let (index, path, text) = observed.unwrap(); assert_eq!(index, seen); assert_eq!(text, ["7", "8"][seen]); paths.push(path); values.push(proof); seen += 1;
 }
 assert_eq!(seen, 2); assert!(selection.status() == BatchCoordinateStatus::Complete);
 use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::xml_edits::replacements_leaf;
 use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::rectangle_overlap::growth::OverlapGrowth;
 use semio_s_artifact_stdio_xlsx_base_numeric_semantic::{array_coverage::OriginalArrayExclusion, sparse_text::{OriginalSparseTextPatch, SparseTextSites, SparseTextStatus}, patch_coverage::NumericPatchDecision};
 use semio_s_artifact_stdio_xml::schema::{diff::diff_at_path, snapshot::XmlNode};
 use crate::clipboard_numeric_diff_author::{SingleNumericAuthor, AuthoredNumeric};
 let mut exclusion = None; source_turn(&mut bank, stock, 10, |effect| OriginalArrayExclusion::receive(&sources, &selection, &mut exclusion, effect), |p| p.unwrap_or_default()).unwrap().unwrap();
 let mut exclusion = exclusion.unwrap(); let mut growth: Option<OverlapGrowth> = None;
 for _ in 0..4096 {
  if exclusion.is_complete() { break; }
  if exclusion.needs_growth() {
   if let Some(job) = growth.as_mut() {
    if job.is_complete() { source_turn(&mut bank, stock, 6, |effect| exclusion.finish_growth(&sources, &mut growth, effect), |p| p.unwrap_or_default()).unwrap(); }
    else { source_turn(&mut bank, stock, 256, |effect| exclusion.advance_growth(&sources, job, effect), |step| step.progress()).unwrap(); }
   } else { source_turn(&mut bank, stock, 6, |effect| exclusion.receive_growth(&sources, &mut growth, effect), |p| p.unwrap_or_default()).unwrap(); }
  } else { let work = OriginalArrayExclusion::scan_work(19); let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..stock }; assert!(source_turn(&mut bank, denied, work, |effect| exclusion.scan(&sources, 19, effect), |p| p.unwrap_or_default()).unwrap().is_none()); source_turn(&mut bank, stock, work, |effect| exclusion.scan(&sources, 19, effect), |p| p.unwrap_or_default()).unwrap(); }
 }
 assert!(exclusion.is_complete()); loop { if exclusion.release_demand().release_bytes == 0 { break; } source_turn(&mut bank, stock, 1, |effect| exclusion.release(effect), |p| p.unwrap_or_default()).unwrap(); }
 let mut exclusion_proof = None; source_turn(&mut bank, stock, 6, |effect| exclusion.proof(&sources, &mut exclusion_proof, effect), |p| p.unwrap_or_default()).unwrap().unwrap(); let exclusion_proof = exclusion_proof.unwrap();
 for cut in [0,1,2,3,4,7,12,17] {
  let mut pending=None; source_turn(&mut bank,stock,SingleNumericAuthor::birth_work(),|effect|SingleNumericAuthor::receive(&sources,&values[0],&mut pending,effect),|p|p.unwrap_or_default()).unwrap().unwrap(); let mut pending=pending.unwrap(); let mut output=None;
  for _ in 0..cut { if output.is_some(){break;} let (_,work)=pending.demand().unwrap();source_turn(&mut bank,stock,work,|effect|pending.advance(&sources,&mut output,effect),|p|p.unwrap_or_default()).unwrap().unwrap(); }
  if let Some(output)=output { let mut retirement=ControlledRetirement::new(output).unwrap_or_else(|_|panic!("numeric authored output"));let mut wallet=AuthoringWallet::new(stock,1<<20);for _ in 0..100000 {if retirement.terminal_is_empty(){break;}let(turn,_)=wallet.run_settled(stock,1024,|effect|retirement.step(stock.maximum_copy_bytes,effect)).unwrap().unwrap();turn.result.unwrap();}assert!(retirement.terminal_is_empty()); } else {
   source_turn(&mut bank,stock,2,|effect|pending.begin_close(&sources,effect),|p|p.unwrap_or_default()).unwrap().unwrap();for _ in 0..16 {if pending.terminal_is_empty(){break;}let mut residue=None;source_turn(&mut bank,stock,2,|effect|pending.close_step(&sources,&mut residue,effect),|p|p.unwrap_or_default()).unwrap().unwrap();if let Some(residue)=residue {let mut retirement=ControlledRetirement::new(residue).unwrap_or_else(|_|panic!("numeric author residue"));let mut wallet=AuthoringWallet::new(stock,1<<20);for _ in 0..100000 {if retirement.terminal_is_empty(){break;}let(turn,_)=wallet.run_settled(stock,1024,|effect|retirement.step(stock.maximum_copy_bytes,effect)).unwrap().unwrap();turn.result.unwrap();}assert!(retirement.terminal_is_empty());}}assert!(pending.terminal_is_empty());
  }
 }
 let mut author = None; let work = SingleNumericAuthor::birth_work();
 source_turn(&mut bank, stock, work, |effect| SingleNumericAuthor::receive(&sources, &values[0], &mut author, effect), |p| p.unwrap_or_default()).unwrap().unwrap();
 let mut author = author.unwrap(); let mut authored = None;
 for _ in 0..512 { if authored.is_some() { break; } let (_, work) = author.demand().unwrap(); let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..stock }; let progress = source_turn(&mut bank, denied, work, |effect| author.advance(&sources, &mut authored, effect), |p| p.unwrap_or_default()).unwrap(); assert!(progress.is_none()); source_turn(&mut bank, stock, work, |effect| author.advance(&sources, &mut authored, effect), |p| p.unwrap_or_default()).unwrap().unwrap(); }
 assert!(author.terminal_is_empty()); let AuthoredNumeric::Patch(document) = authored.expect("paid numeric patch") else { panic!("changed numeric input") };
 let expected = diff_at_path(&[], replacements_leaf(vec![(paths[0].as_slice(), XmlNode::Text { text: "1.5".into() })])); assert_eq!(document, expected);
 let authored_diff = FixtureSource::from_owner(document); let patch = SparseTextSites { original: root, diff: authored_diff.borrow() };
 let mut scanned = None; source_turn(&mut bank, stock, 2, |effect| OriginalSparseTextPatch::receive(&patch, &mut scanned, effect), |p| p.unwrap_or_default()).unwrap().unwrap(); let mut scanned = scanned.unwrap(); let mut leaves = Vec::new();
 for _ in 0..512 { if scanned.status() != SparseTextStatus::Pending { break; } let mut leaf = None; let work = scanned.advance_work(&patch); let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..stock }; assert!(source_turn(&mut bank, denied, work, |effect| scanned.advance(&patch, &mut leaf, effect), |p| p.unwrap_or_default()).unwrap().is_none()); assert!(leaf.is_none()); source_turn(&mut bank, stock, work, |effect| scanned.advance(&patch, &mut leaf, effect), |p| p.unwrap_or_default()).unwrap(); if let Some(leaf) = leaf { leaves.push(leaf); } }
 assert_eq!(scanned.status(), SparseTextStatus::Complete); assert_eq!(leaves.len(), 1);
 let mut coverage = None; source_turn(&mut bank, stock, 6, |effect| begin_coverage(&sources, &patch, &mut coverage, effect), |p| p.unwrap_or_default()).unwrap().unwrap(); let mut coverage = coverage.unwrap();
 for (index, value) in values.iter().enumerate() { let mut decision = None; source_turn(&mut bank, stock, OriginalNumericPatchCoverage::OBSERVE_WORK, |effect| observe_coverage(&mut coverage, &sources, &patch, value, leaves.get(index), &mut decision, effect), |p| p.unwrap_or_default()).unwrap().unwrap(); assert_eq!(decision, Some(if index == 0 { NumericPatchDecision::Replace } else { NumericPatchDecision::Keep })); }
 let mut receipt = None; source_turn(&mut bank, stock, 10, |effect| finish_coverage(&coverage, &sources, &patch, &selection, &scanned, &exclusion_proof, &mut receipt, effect), |p| p.unwrap_or_default()).unwrap().unwrap();
 let receipt = receipt.unwrap(); let mut changed = None; source_turn(&mut bank, stock, 6, |effect| receipt.check(&sources, &patch, &mut changed, effect), |p| p.unwrap_or_default()).unwrap().unwrap(); assert_eq!(changed, Some(1));
 let lexeme_pointer = mutation.get().numeric_lexeme(1).unwrap().as_ptr();
 let wrong_edits: Vec<_> = paths.iter().zip(["1.5", "123"]).map(|(path, text)| (path.as_slice(), XmlNode::Text { text: text.into() })).collect();
 let wrong_diff = FixtureSource::from_owner(diff_at_path(&[], replacements_leaf(wrong_edits))); let wrong_patch = SparseTextSites { original: root, diff: wrong_diff.borrow() };
 let mut wrong_scan = None; source_turn(&mut bank, stock, 2, |effect| OriginalSparseTextPatch::receive(&wrong_patch, &mut wrong_scan, effect), |p| p.unwrap_or_default()).unwrap().unwrap(); let mut wrong_scan = wrong_scan.unwrap(); let mut wrong_leaves = Vec::new();
 for _ in 0..512 { if wrong_scan.status() != SparseTextStatus::Pending { break; } let mut leaf = None; let work = wrong_scan.advance_work(&wrong_patch); source_turn(&mut bank, stock, work, |effect| wrong_scan.advance(&wrong_patch, &mut leaf, effect), |p| p.unwrap_or_default()).unwrap(); if let Some(leaf) = leaf { wrong_leaves.push(leaf); } }
 assert_eq!(wrong_scan.status(), SparseTextStatus::Complete); assert_eq!(wrong_leaves.len(), 2);
 let mut wrong_coverage = None; source_turn(&mut bank, stock, 6, |effect| begin_coverage(&sources, &wrong_patch, &mut wrong_coverage, effect), |p| p.unwrap_or_default()).unwrap().unwrap(); let mut wrong_coverage = wrong_coverage.unwrap();
 let mut first = None; source_turn(&mut bank, stock, OriginalNumericPatchCoverage::OBSERVE_WORK, |effect| observe_coverage(&mut wrong_coverage, &sources, &wrong_patch, &values[0], Some(&wrong_leaves[0]), &mut first, effect), |p| p.unwrap_or_default()).unwrap().unwrap(); assert_eq!(first, Some(NumericPatchDecision::Replace));
 let mut rejected = None; let result = source_turn(&mut bank, stock, OriginalNumericPatchCoverage::OBSERVE_WORK, |effect| observe_coverage(&mut wrong_coverage, &sources, &wrong_patch, &values[1], Some(&wrong_leaves[1]), &mut rejected, effect), |p| p.unwrap_or_default());
 assert!(result.is_err()); assert!(rejected.is_none()); assert_eq!(mutation.get().numeric_lexeme(1), Some("8")); assert_eq!(mutation.get().numeric_lexeme(1).unwrap().as_ptr(), lexeme_pointer);
 let mut rejected_receipt = None; let result = source_turn(&mut bank, stock, 10, |effect| finish_coverage(&wrong_coverage, &sources, &wrong_patch, &selection, &wrong_scan, &exclusion_proof, &mut rejected_receipt, effect), |p| p.unwrap_or_default()); assert!(result.is_err()); assert!(rejected_receipt.is_none());
}

#[test]
fn ordered_numeric_frontier_preserves_retry_and_prefix_oracle() {
 use crate::clipboard_numeric_frontier_candidate::{NumericPathFrontier, FrontierEvent};
 use semio_framework_value_testing_effect_bank::{EffectBank, Wallet};
 let fixture: serde_json::Value = serde_json::from_str(include_str!("clipboard-numeric-frontier.json")).unwrap();
 let paths: Vec<[usize; 5]> = fixture["paths"].as_array().unwrap().iter().map(|p| std::array::from_fn(|i| p[i].as_u64().unwrap() as usize)).collect();
 let expected = fixture["transitions"].as_array().unwrap();
 let stock = RetainedCloneGrant { maximum_items: 32, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 16 };
 let mut bank = EffectBank::new(Wallet::new(stock, 1 << 20)); let mut frontier = None;
 source_turn(&mut bank, stock, 1, |effect| { let before = effect.performed_work(); let result = (|| { let issuer = effect.work_source_turn().unwrap().issuer(); assert!(effect.performed(1)?); frontier = Some(NumericPathFrontier::new(77, issuer)); Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Option<NumericPathFrontier>>(), ..Default::default() })) })(); RetainedWorkOutcome { result, work: effect.performed_work() - before } }, |p| p.unwrap_or_default()).unwrap().unwrap();
 let mut frontier = frontier.unwrap();
 for (i, path) in paths.iter().copied().map(Some).chain(std::iter::once(None)).enumerate() {
  let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..stock };
  assert!(source_turn(&mut bank, denied, 12, |effect| frontier.offer(77, path, effect), |p| p.unwrap_or_default()).unwrap().is_none());
  source_turn(&mut bank, stock, 12, |effect| frontier.offer(77, path, effect), |p| p.unwrap_or_default()).unwrap().unwrap();
  let mut event = None; source_turn(&mut bank, stock, 1, |effect| frontier.handoff(77, &mut event, effect), |p| p.unwrap_or_default()).unwrap().unwrap();
  let value = event.unwrap(); assert_eq!([value.common, value.close, value.open], std::array::from_fn(|n| expected[i][n].as_u64().unwrap() as usize)); assert_eq!(value.path, path);
  let mut forged = Some(FrontierEvent { open: value.open + 1, ..value }); assert!(source_turn(&mut bank, stock, 1, |effect| frontier.acknowledge(77, &mut forged, effect), |p| p.unwrap_or_default()).is_err()); assert!(forged.is_some());
  assert!(source_turn(&mut bank, denied, 1, |effect| frontier.acknowledge(77, &mut event, effect), |p| p.unwrap_or_default()).unwrap().is_none());
  source_turn(&mut bank, stock, 1, |effect| frontier.acknowledge(77, &mut event, effect), |p| p.unwrap_or_default()).unwrap().unwrap();
  if let Some(path) = path { assert!(source_turn(&mut bank, stock, 12, |effect| frontier.offer(77, Some(path), effect), |p| p.unwrap_or_default()).is_err()); }
 }
 assert!(frontier.is_done());
}

#[test]
fn paid_native_xml_siblings_hold_inputs_on_refusal_and_emit_ordered_branch() {
 use crate::clipboard_xml_siblings_candidate::Siblings;
 use semio_framework_value_testing_effect_bank::{EffectBank, Wallet};
 use semio_s_artifact_stdio_xml::schema::{diff::{XmlChildModified, XmlChildrenDiff, XmlElementDiff, XmlNodeDiff}, snapshot::XmlNode};
 let fixture: serde_json::Value = serde_json::from_str(include_str!("🗑️generated/clipboard-xml-siblings.json")).unwrap();
 let stock = RetainedCloneGrant { maximum_items: 32, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 16 };
 let mut bank = EffectBank::new(Wallet::new(stock, 1 << 20)); let mut owner = None;
 source_turn(&mut bank, stock, 1, |effect| { let before = effect.performed_work(); let result = (|| { let issuer = effect.work_source_turn().unwrap().issuer(); assert!(effect.performed(1)?); owner = Some(Siblings::new(77, issuer, 2)?); Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Option<Siblings>>(), ..Default::default() })) })(); RetainedWorkOutcome { result, work: effect.performed_work() - before } }, |p| p.unwrap_or_default()).unwrap().unwrap();
 let denied = RetainedCloneGrant { maximum_capacity_bytes: 0, ..stock }; assert!(source_turn(&mut bank, denied, 1, |effect| owner.as_mut().unwrap().reserve(77, effect), |p| p.unwrap_or_default()).unwrap().is_none());
 source_turn(&mut bank, stock, 1, |effect| owner.as_mut().unwrap().reserve(77, effect), |p| p.unwrap_or_default()).unwrap().unwrap();
 let mk = |text: &str| XmlNodeDiff::Replace { node: Some(XmlNode::Text { text: text.into() }) };
 let first_index = fixture["indices"][0].as_u64().unwrap() as usize; let second_index = fixture["indices"][1].as_u64().unwrap() as usize;
 let mut first = Some(mk(fixture["values"][0].as_str().unwrap()));
 source_turn(&mut bank, stock, 2, |effect| owner.as_mut().unwrap().push(77, first_index, &mut first, effect), |p| p.unwrap_or_default()).unwrap().unwrap(); assert!(first.is_none());
 let mut second = Some(mk(fixture["values"][1].as_str().unwrap())); let bad = fixture["outOfOrder"].as_u64().unwrap() as usize;
 assert!(source_turn(&mut bank, stock, 2, |effect| owner.as_mut().unwrap().push(77, bad, &mut second, effect), |p| p.unwrap_or_default()).is_err()); assert!(second.is_some());
 let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..stock }; assert!(source_turn(&mut bank, denied, 2, |effect| owner.as_mut().unwrap().push(77, second_index, &mut second, effect), |p| p.unwrap_or_default()).unwrap().is_none()); assert!(second.is_some());
 source_turn(&mut bank, stock, 2, |effect| owner.as_mut().unwrap().push(77, second_index, &mut second, effect), |p| p.unwrap_or_default()).unwrap().unwrap(); assert!(second.is_none());
 let mut output = None; source_turn(&mut bank, stock, 1, |effect| Siblings::finish(&mut owner, 77, &mut output, effect), |p| p.unwrap_or_default()).unwrap().unwrap(); assert!(owner.is_none());
 let expected = XmlNodeDiff::Element(XmlElementDiff { children: Some(XmlChildrenDiff { modified: vec![XmlChildModified { index: first_index, diff: mk("one") }, XmlChildModified { index: second_index, diff: mk("two") }], ..Default::default() }), ..Default::default() }); assert_eq!(output, Some(expected.clone()));
 let mut parent = None; source_turn(&mut bank, stock, 1, |effect| { let before = effect.performed_work(); let result = (|| { let issuer = effect.work_source_turn().unwrap().issuer(); assert!(effect.performed(1)?); parent = Some(Siblings::new(77, issuer, 1)?); Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Option<Siblings>>(), ..Default::default() })) })(); RetainedWorkOutcome { result, work: effect.performed_work() - before } }, |p| p.unwrap_or_default()).unwrap().unwrap();
 source_turn(&mut bank, stock, 1, |effect| parent.as_mut().unwrap().reserve(77, effect), |p| p.unwrap_or_default()).unwrap().unwrap();
 source_turn(&mut bank, stock, 2, |effect| parent.as_mut().unwrap().push(77, 3, &mut output, effect), |p| p.unwrap_or_default()).unwrap().unwrap();
 let mut root = None; source_turn(&mut bank, stock, 1, |effect| Siblings::finish(&mut parent, 77, &mut root, effect), |p| p.unwrap_or_default()).unwrap().unwrap();
 let nested = XmlNodeDiff::Element(XmlElementDiff { children: Some(XmlChildrenDiff { modified: vec![XmlChildModified { index: 3, diff: expected }], ..Default::default() }), ..Default::default() }); assert_eq!(root, Some(nested));
 let mut cancelled = None; source_turn(&mut bank, stock, 1, |effect| { let before = effect.performed_work(); let result = (|| { let issuer = effect.work_source_turn().unwrap().issuer(); assert!(effect.performed(1)?); cancelled = Some(Siblings::new(77, issuer, 2)?); Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Option<Siblings>>(), ..Default::default() })) })(); RetainedWorkOutcome { result, work: effect.performed_work() - before } }, |p| p.unwrap_or_default()).unwrap().unwrap();
 source_turn(&mut bank, stock, 1, |effect| cancelled.as_mut().unwrap().reserve(77, effect), |p| p.unwrap_or_default()).unwrap().unwrap(); let mut child = Some(mk("held"));
 source_turn(&mut bank, stock, 2, |effect| cancelled.as_mut().unwrap().push(77, 4, &mut child, effect), |p| p.unwrap_or_default()).unwrap().unwrap();
 let mut residue = None; assert!(source_turn(&mut bank, denied, 1, |effect| Siblings::abort(&mut cancelled, 77, &mut residue, effect), |p| p.unwrap_or_default()).unwrap().is_none()); assert!(cancelled.is_some());
 source_turn(&mut bank, stock, 1, |effect| Siblings::abort(&mut cancelled, 77, &mut residue, effect), |p| p.unwrap_or_default()).unwrap().unwrap(); assert!(cancelled.is_none()); assert_eq!(residue.as_ref().unwrap().len(), 1);
 let mut retirement = ControlledRetirement::new(residue.take().unwrap()).unwrap_or_else(|_| panic!("XML sibling residue")); let mut wallet = AuthoringWallet::new(stock, 1 << 20); for _ in 0..100000 { if retirement.terminal_is_empty() { break; } let (turn, _) = wallet.run_settled(stock, 1024, |effect| retirement.step(stock.maximum_copy_bytes, effect)).unwrap().unwrap(); turn.result.unwrap(); } assert!(retirement.terminal_is_empty());
}

#[test]
fn paged_numeric_xml_branch_matches_native_wire_and_retires_incrementally() {
 use crate::clipboard_paged_diff_candidate::{PagedNodeDiff, PagedSiblings, PagedXmlDiff};
 use semio_framework_value::ToValue;
 use semio_framework_value_testing_effect_bank::{EffectBank, Wallet};
 use semio_s_artifact_stdio_xml::schema::{diff::{XmlDiff, XmlChildModified, XmlChildrenDiff, XmlElementDiff, XmlNodeDiff},snapshot::XmlNode};
 let fixture: serde_json::Value=serde_json::from_str(include_str!("🗑️generated/clipboard-paged-diff.json")).unwrap(); let count=fixture["count"].as_u64().unwrap() as usize; let stride=fixture["indexStep"].as_u64().unwrap() as usize; let prefix=fixture["prefix"].as_str().unwrap();
 assert!(count > crate::clipboard_xml_siblings_candidate::Siblings::max_children());
 let stock=RetainedCloneGrant{maximum_items:32,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_release_bytes:4096,maximum_depth:32}; let mut bank=EffectBank::new(Wallet::new(stock,1<<26)); let mut owner=None;
 source_turn(&mut bank,stock,1,|effect|{let before=effect.performed_work();let result=(||{let issuer=effect.work_source_turn().unwrap().issuer();assert!(effect.performed(1)?);owner=Some(PagedSiblings::new(77,issuer));Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<Option<PagedSiblings>>(),..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}},|p|p.unwrap_or_default()).unwrap().unwrap();
 let mut expected=Vec::new();
 for i in 0..count { let text=format!("{prefix}{i}");let index=i*stride;expected.push(XmlChildModified{index,diff:XmlNodeDiff::Replace{node:Some(XmlNode::Text{text:text.clone()})}});let mut child=Some(PagedNodeDiff::Replace{node:Some(XmlNode::Text{text})});
  if i==1 { let (_,work)=owner.as_ref().unwrap().demand().unwrap();assert!(source_turn(&mut bank,stock,work,|effect|owner.as_mut().unwrap().advance(77,0,&mut child,effect),|step|step.progress()).is_err());assert!(child.is_some()); }
  for _ in 0..256 {if child.is_none(){break;}let (_,work)=owner.as_ref().unwrap().demand().unwrap();let denied=RetainedCloneGrant{maximum_copy_bytes:0,..stock};let step=source_turn(&mut bank,denied,work,|effect|owner.as_mut().unwrap().advance(77,index,&mut child,effect),|step|step.progress()).unwrap();assert_eq!(step.progress(),RetainedCloneProgress::default());assert!(child.is_some());source_turn(&mut bank,stock,work,|effect|owner.as_mut().unwrap().advance(77,index,&mut child,effect),|step|step.progress()).unwrap();}assert!(child.is_none());
 }
 let mut root=None;source_turn(&mut bank,stock,1,|effect|PagedSiblings::finish(&mut owner,77,&mut root,effect),|p|p.unwrap_or_default()).unwrap().unwrap();let paged=PagedXmlDiff{root};
 let native=XmlDiff{root:Some(XmlNodeDiff::Element(XmlElementDiff{children:Some(XmlChildrenDiff{modified:expected,..Default::default()}),..Default::default()})),..Default::default()};assert_eq!(paged.to_value(),native.to_value()); let oracle=serde_json::json!({"root":{"kind":"element","children":{"modified":(0..count).map(|i|serde_json::json!({"index":i*stride,"diff":{"kind":"replace","node":{"kind":"text","text":format!("{prefix}{i}")}}})).collect::<Vec<_>>()}}}); assert_eq!(paged.to_value(),semio_framework_value::DslValue::from(&oracle));
 let mut close=ControlledRetirement::new(paged).unwrap_or_else(|_|panic!("paged diff retirement"));let mut wallet=AuthoringWallet::new(stock,1<<26);let mut turns=0;for _ in 0..100000 {if close.terminal_is_empty(){break;}let(turn,_)=wallet.run_settled(stock,1024,|effect|close.step(stock.maximum_copy_bytes,effect)).unwrap().unwrap();turn.result.unwrap();turns+=1;}assert!(close.terminal_is_empty());assert!(turns>count);
}

#[test]
fn sparse_path_order_neutral_oracle() {
 let fixture: serde_json::Value=serde_json::from_str(include_str!("🗑️generated/clipboard-paged-sparse-oracle.json")).unwrap();
 let path=|value:&serde_json::Value| -> [usize;5] { std::array::from_fn(|i|value[i].as_u64().unwrap() as usize) };
 let paths:Vec<_>=fixture["orderedPaths"].as_array().unwrap().iter().map(path).collect();
 assert!(paths.windows(2).all(|pair|pair[0]<pair[1]));assert_eq!(paths[1],path(&fixture["duplicateRejected"]));assert!(paths[1]>path(&fixture["outOfOrderRejected"]));
}

#[test]
fn paid_native_xml_aggregates_wide_ordered_siblings_in_pages() {
 use crate::clipboard_native_paged_siblings::PagedSiblings;
 use semio_framework_value::ToValue;
 use semio_framework_value_testing_effect_bank::{EffectBank,Wallet};
 use semio_s_artifact_stdio_xml::schema::{diff::{XmlDiff,XmlNodeDiff},snapshot::XmlNode};
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🗑️generated/clipboard-paged-diff.json")).unwrap();let count=fixture["count"].as_u64().unwrap() as usize;let stride=fixture["indexStep"].as_u64().unwrap() as usize;let prefix=fixture["prefix"].as_str().unwrap();
 let stock=RetainedCloneGrant{maximum_items:32,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_release_bytes:4096,maximum_depth:32};let mut bank=EffectBank::new(Wallet::new(stock,1<<26));let mut owner=None;
 source_turn(&mut bank,stock,1,|effect|{let before=effect.performed_work();let result=(||{let issuer=effect.work_source_turn().unwrap().issuer();assert!(effect.performed(1)?);owner=Some(PagedSiblings::new(77,issuer));Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<Option<PagedSiblings>>(),..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}},|p|p.unwrap_or_default()).unwrap().unwrap();
 for i in 0..count{let index=i*stride;let mut child=Some(XmlNodeDiff::Replace{node:Some(XmlNode::Text{text:format!("{prefix}{i}")})});
  if i==1{let(_,work)=owner.as_ref().unwrap().demand().unwrap();assert!(source_turn(&mut bank,stock,work,|effect|owner.as_mut().unwrap().advance(77,0,&mut child,effect),|step|step.progress()).is_err());assert!(child.is_some());}
  for _ in 0..256{if child.is_none(){break;}let(_,work)=owner.as_ref().unwrap().demand().unwrap();let denied=RetainedCloneGrant{maximum_copy_bytes:0,..stock};let step=source_turn(&mut bank,denied,work,|effect|owner.as_mut().unwrap().advance(77,index,&mut child,effect),|step|step.progress()).unwrap();assert_eq!(step.progress(),RetainedCloneProgress::default());assert!(child.is_some());source_turn(&mut bank,stock,work,|effect|owner.as_mut().unwrap().advance(77,index,&mut child,effect),|step|step.progress()).unwrap();}assert!(child.is_none());
 }
 let mut root=None;source_turn(&mut bank,stock,1,|effect|PagedSiblings::finish(&mut owner,77,&mut root,effect),|p|p.unwrap_or_default()).unwrap().unwrap();let native=XmlDiff{root,..Default::default()};let oracle=serde_json::json!({"root":{"kind":"element","children":{"modified":(0..count).map(|i|serde_json::json!({"index":i*stride,"diff":{"kind":"replace","node":{"kind":"text","text":format!("{prefix}{i}")}}})).collect::<Vec<_>>()}}});assert_eq!(native.to_value(),semio_framework_value::DslValue::from(&oracle));
 let mut close=ControlledRetirement::new(native).unwrap_or_else(|_|panic!("native XML branch retirement"));let mut wallet=AuthoringWallet::new(stock,1<<26);for _ in 0..100000{if close.terminal_is_empty(){break;}let(turn,_)=wallet.run_settled(stock,1024,|effect|close.step(stock.maximum_copy_bytes,effect)).unwrap().unwrap();turn.result.unwrap();}assert!(close.terminal_is_empty());
}

#[path = "🗑️generated/clipboard-numeric-aggregate-law.rs"]
mod aggregate;

#[path = "🗑️generated/clipboard-numeric-aggregate-owner-law.rs"]
mod aggregate_owner;

#[test]
fn paged_numeric_value_matches_neutral_finite_fixture(){use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::is_finite_numeric_lexeme;let law:serde_json::Value=serde_json::from_str(include_str!("🗑️generated/clipboard-paged-numeric-value.json")).unwrap();for case in law["cases"].as_array().unwrap(){assert_eq!(is_finite_numeric_lexeme(case["text"].as_str().unwrap()),case["finite"].as_bool().unwrap());}}

#[test]
fn paged_coordinate_first_physical_neutral_oracle(){let law:serde_json::Value=serde_json::from_str(include_str!("🗑️generated/clipboard-paged-coordinate.json")).unwrap();let physical=law["physical"].as_array().unwrap();for(i,target)in law["targets"].as_array().unwrap().iter().enumerate(){let found=physical.iter().find(|p|p["row"]==target[0]&&p["column"]==target[1]).map(|p|p["path"].clone()).unwrap_or(serde_json::Value::Null);assert_eq!(found,law["expected"][i]);}}

#[path = "🗑️generated/clipboard-paged-array-law.rs"]
mod array_membership;
