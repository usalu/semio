use super::*;
use semio_s_artifact_stdio_xlsx_base_numeric_semantic::numeric_value::{OriginalNumericValue, OriginalNumericValueCursor};

/// 🧮️ Verifies exact ordinary numeric XML, bounded Work, and same-source reborrowing.
#[test]
fn original_numeric_values_resolve_plain_finite_lexemes() {
    let law: serde_json::Value = serde_json::from_str(include_str!("numeric-value.json")).unwrap();
    let mut snapshot = build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet { name: "Sheet".into(), cells: Vec::new() }], ..Default::default()
    });
    let path = snapshot.worksheet_part_paths().remove(0);
    snapshot.xml_part_mut(&path).unwrap().document = xml_document_from_text(law["worksheetXml"].as_str().unwrap()).unwrap();
    let snapshot = Arc::new(snapshot);
    let mut address = WorksheetAddressCursor::for_snapshot(&snapshot);
    loop {
        let (_, _, step) = address.advance(&snapshot, "Sheet", usize::MAX, usize::MAX).unwrap();
        if step == WorksheetAddressStatus::Complete { break; }
        address.reserve(step).unwrap();
    }
    let authority = address.finish_authority(&snapshot).unwrap();
    let (worksheet, part) = authority.bound_parts(&snapshot).unwrap();
    let source = FixtureSource::from_owner(ArcLease::new(Arc::clone(&snapshot)));
    let foreign = FixtureSource::from_owner(ArcLease::new(Arc::new(snapshot.as_ref().clone())));
    let original = source.borrow().project(0, |lease| lease.0.as_deref().unwrap());
    let foreign = foreign.borrow().project(0, |lease| lease.0.as_deref().unwrap());
    let root = original.project(part, |book| book.xml_parts[part].document.root.as_ref().unwrap());
    let other_root = foreign.project(part, |book| book.xml_parts[part].document.root.as_ref().unwrap());
    let cells = law["cells"].as_array().unwrap();
    let author = FixtureSource::from_owner(Coordinate {
        worksheet: worksheet.clone(),
        cells: cells.iter().map(|cell| (1, cell["column"].as_u64().unwrap() as u32)).collect(),
    });
    let mutation = author.borrow();
    let worksheet = WorksheetMatchSources { authored: mutation.project(0, NumericCoordinateSource::worksheet_address), snapshot: original, authority: &authority };
    let sources = NumericWorksheetSources { mutation, snapshot: original, root, authority: &authority };
    let wrong = NumericWorksheetSources { mutation, snapshot: foreign, root: other_root, authority: &authority };
    let mut observer = |_| true;
    let mut recipient = NativeDecodeRetirementRecipient::new();
    let mut native = NativeDecodeControl::new(1 << 24, &mut observer);
    native.install_retirement_recipient(&mut recipient).unwrap();
    let stock = serde_json::json!({"items": 1 << 20, "copyBytes": 1 << 26, "capacityBytes": 1 << 26, "releaseBytes": 1 << 26, "depth": 128, "fuel": 1 << 24});
    let mut bank = Bank::from_stock(&stock, false);
    let mut matched = None;
    let demand = OriginalWorksheetMatch::demand();
    turn(&mut bank, &mut native, demand, 1, |effect| OriginalWorksheetMatch::receive(&worksheet, &mut matched, effect).result.map(Option::unwrap_or_default));
    let matched = matched.as_mut().unwrap();
    for _ in 0..4096 {
        if matched.status() != WorksheetMatchStatus::Pending { break; }
        turn(&mut bank, &mut native, demand, 1, |effect| matched.advance(&worksheet, effect).result.map(Option::unwrap_or_default));
    }
    assert!(matched.status() == WorksheetMatchStatus::Matched);
    let mut batch = None;
    turn(&mut bank, &mut native, OriginalBatchCoordinateSelection::receive_demand(), 3, |effect| OriginalBatchCoordinateSelection::receive(&sources, matched, &mut batch, effect).result.map(Option::unwrap_or_default));
    let mut batch = batch.unwrap();
    let mut selected = 0;
    for _ in 0..4096 {
        if batch.status().is_terminal() { break; }
        let mut position = None;
        turn(&mut bank, &mut native, OriginalBatchCoordinateSelection::advance_demand(), batch.advance_work(17), |effect| {
            batch.advance(mutation, original, root, 17, &mut position, effect).result.map(Option::unwrap_or_default)
        });
        let Some(position) = position else { continue; };
        let row = &cells[selected];
        let mut value = None;
        turn(&mut bank, &mut native, OriginalNumericValueCursor::receive_demand(), 10, |effect| {
            OriginalNumericValueCursor::receive(&sources, &position, &mut value, effect).result.map(Option::unwrap_or_default)
        });
        let mut cursor = value.unwrap();
        let mut proof = None;
        let demand = OriginalNumericValueCursor::advance_demand();
        let denied = turn(&mut bank, &mut native, demand, cursor.advance_work(7) - 1, |effect| {
            cursor.advance(&sources, 7, &mut proof, effect).result.map(Option::unwrap_or_default)
        });
        assert_eq!(denied, RetainedCloneProgress::default());
        for _ in 0..256 {
            if cursor.is_terminal() { break; }
            turn(&mut bank, &mut native, demand, cursor.advance_work(7), |effect| {
                match cursor.advance(&sources, 7, &mut proof, effect).result {
                    Ok(step) => Ok(step.unwrap_or_default()),
                    Err(error) => {
                        assert!(row["text"].is_null(), "{row}");
                        Ok(error.retained_progress())
                    }
                }
            });
        }
        assert!(cursor.is_terminal());
        assert_eq!(proof.is_some(), row["text"].is_string());
        if let Some(proof) = proof {
            let demand = OriginalNumericValue::inspect_demand();
            let work = OriginalNumericValue::INSPECT_WORK;
            let mut observed = None;
            turn(&mut bank, &mut native, demand, work, |effect| {
                assert!(proof.inspect(&wrong, &mut observed, effect).result.is_err());
                Ok(RetainedCloneProgress::default())
            });
            assert!(observed.is_none());
            turn(&mut bank, &mut native, demand, work, |effect| proof.inspect(&sources, &mut observed, effect).result.map(Option::unwrap_or_default));
            let (index, path, text) = observed.unwrap();
            assert_eq!(index, selected);
            assert_eq!(serde_json::to_value(path).unwrap(), row["path"]);
            assert_eq!(text, row["text"].as_str().unwrap());
        }
        selected += 1;
    }
    assert_eq!(batch.status(), BatchCoordinateStatus::Complete);
    assert_eq!(selected, cells.len());
    check_coverage_cases(&law, original, root, &authority, &mut bank, &mut native);
}

#[derive(semio_framework_value::RetireOwned)]
struct BatchNumbers { coordinates: Coordinate, lexemes: Vec<String> }

unsafe impl NumericCoordinateSource for BatchNumbers {
    fn worksheet_address(&self) -> &XlsxWorksheetAddress { self.coordinates.worksheet_address() }
    fn coordinate_count(&self) -> usize { self.coordinates.coordinate_count() }
    fn numeric_coordinate(&self, index: usize) -> Option<(u32, u32)> { self.coordinates.numeric_coordinate(index) }
}

unsafe impl semio_s_artifact_stdio_xlsx_base_numeric_batch::lexeme::NumericLexemeSource for BatchNumbers {
    fn numeric_lexeme(&self, index: usize) -> Option<&str> { self.lexemes.get(index).map(String::as_str) }
}

fn check_coverage_cases(
    law: &serde_json::Value,
    snapshot: semio_framework_value::retained_clone::RetainedCloneRef<'_, semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot>,
    root: semio_framework_value::retained_clone::RetainedCloneRef<'_, semio_s_artifact_stdio_xml::schema::snapshot::XmlNode>,
    authority: &semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::XlsxWorksheetAuthority,
    bank: &mut Bank,
    native: &mut NativeDecodeControl<'_>,
) {
    use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::xml_edits::replacements_leaf;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::rectangle_overlap::growth::OverlapGrowth;
    use semio_s_artifact_stdio_xlsx_base_numeric_semantic::{
        patch_coverage::{NumericPatchDecision, OriginalNumericPatchCoverage},
        array_coverage::OriginalArrayExclusion,
        sparse_text::{OriginalSparseTextPatch, SparseTextSites, SparseTextStatus},
    };
    use semio_s_artifact_stdio_xml::schema::{diff::diff_at_path, snapshot::XmlNode};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("patch-coverage.json")).unwrap();
    let (address, _) = authority.bound_parts(snapshot.get()).unwrap();
    let columns: Vec<u32> = serde_json::from_value(fixture["selected"].clone()).unwrap();
    let mutation = FixtureSource::from_owner(BatchNumbers {
        coordinates: Coordinate { worksheet: address.clone(), cells: columns.into_iter().map(|column| (1, column)).collect() },
        lexemes: serde_json::from_value(fixture["authored"].clone()).unwrap(),
    });
    let mutation = mutation.borrow();
    let sources = NumericWorksheetSources { mutation, snapshot, root, authority };
    let worksheet = WorksheetMatchSources { authored: mutation.project(0, NumericCoordinateSource::worksheet_address), snapshot, authority };
    let mut matched = None;
    let demand = OriginalWorksheetMatch::demand();
    turn(bank, native, demand, 1, |effect| OriginalWorksheetMatch::receive(&worksheet, &mut matched, effect).result.map(Option::unwrap_or_default));
    let matched = matched.as_mut().unwrap();
    for _ in 0..4096 {
        if matched.status() != WorksheetMatchStatus::Pending { break; }
        turn(bank, native, demand, 1, |effect| matched.advance(&worksheet, effect).result.map(Option::unwrap_or_default));
    }
    let mut coordinates = None;
    turn(bank, native, OriginalBatchCoordinateSelection::receive_demand(), 3, |effect| OriginalBatchCoordinateSelection::receive(&sources, matched, &mut coordinates, effect).result.map(Option::unwrap_or_default));
    let mut coordinates = coordinates.unwrap();
    let mut values = Vec::new();
    for _ in 0..4096 {
        if coordinates.status().is_terminal() { break; }
        let mut position = None;
        turn(bank, native, OriginalBatchCoordinateSelection::advance_demand(), coordinates.advance_work(17), |effect| {
            coordinates.advance(mutation, snapshot, root, 17, &mut position, effect).result.map(Option::unwrap_or_default)
        });
        let Some(position) = position else { continue; };
        let mut cursor = None;
        turn(bank, native, OriginalNumericValueCursor::receive_demand(), 10, |effect| OriginalNumericValueCursor::receive(&sources, &position, &mut cursor, effect).result.map(Option::unwrap_or_default));
        let mut cursor = cursor.unwrap();
        let mut value = None;
        for _ in 0..256 {
            if cursor.is_terminal() { break; }
            turn(bank, native, OriginalNumericValueCursor::advance_demand(), cursor.advance_work(17), |effect| cursor.advance(&sources, 17, &mut value, effect).result.map(Option::unwrap_or_default));
        }
        values.push(value.expect("original plain value"));
    }
    assert_eq!(coordinates.status(), BatchCoordinateStatus::Complete);
    let mut exclusion = None;
    turn(bank, native, OriginalArrayExclusion::receive_demand(), 10, |effect| OriginalArrayExclusion::receive(&sources, &coordinates, &mut exclusion, effect).result.map(Option::unwrap_or_default));
    let mut exclusion = exclusion.unwrap();
    let mut growth: Option<OverlapGrowth> = None;
    let mut allocated = 0;
    for _ in 0..4096 {
        if exclusion.is_complete() { break; }
        if exclusion.needs_growth() {
            if let Some(job) = growth.as_mut() {
                if job.is_complete() {
                    turn(bank, native, OriginalArrayExclusion::growth_handle_demand(), 6, |effect| exclusion.finish_growth(&sources, &mut growth, effect).result.map(Option::unwrap_or_default));
                } else {
                    let demand = exclusion.growth_demand(job).unwrap();
                    let progress = turn(bank, native, demand, 256, |effect| {
                        use semio_framework_value::RetainedCloneStep;
                        exclusion.advance_growth(&sources, job, effect).result.map(|step| match step {
                            RetainedCloneStep::Progress(progress) | RetainedCloneStep::Complete(progress) => progress,
                        })
                    });
                    allocated += progress.retained_capacity_bytes;
                }
            } else {
                turn(bank, native, OriginalArrayExclusion::growth_handle_demand(), 6, |effect| exclusion.receive_growth(&sources, &mut growth, effect).result.map(Option::unwrap_or_default));
            }
        } else {
            turn(bank, native, OriginalArrayExclusion::scan_demand(), OriginalArrayExclusion::scan_work(19), |effect| exclusion.scan(&sources, 19, effect).result.map(Option::unwrap_or_default));
        }
    }
    assert!(exclusion.is_complete());
    assert!(allocated > 0);
    let mut proof = None;
    let proof_demand = OriginalArrayExclusion::proof_demand();
    turn(bank, native, proof_demand, 6, |effect| {
        assert!(exclusion.proof(&sources, &mut proof, effect).result.is_err());
        Ok(RetainedCloneProgress::default())
    });
    let mut released = 0;
    loop {
        let demand = exclusion.release_demand();
        if demand.release_bytes == 0 { break; }
        released += turn(bank, native, demand, 1, |effect| exclusion.release(effect).result.map(Option::unwrap_or_default)).released_bytes;
    }
    assert!(released > 0);
    turn(bank, native, proof_demand, 6, |effect| exclusion.proof(&sources, &mut proof, effect).result.map(Option::unwrap_or_default));
    let proof = proof.unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let changes: Vec<([usize; 5], String)> = case["patch"].as_array().unwrap().iter().map(|change| {
            let column = change["column"].as_u64().unwrap() as usize;
            (serde_json::from_value(law["cells"][column]["path"].clone()).unwrap(), change["text"].as_str().unwrap().into())
        }).collect();
        let leaf = replacements_leaf(changes.iter().map(|(path, text)| (path.as_slice(), XmlNode::Text { text: text.clone() })).collect());
        let diff = FixtureSource::from_owner(diff_at_path(&[], leaf));
        let patch = SparseTextSites { original: root, diff: diff.borrow() };
        let mut scanned = None;
        turn(bank, native, OriginalSparseTextPatch::receive_demand(), 2, |effect| OriginalSparseTextPatch::receive(&patch, &mut scanned, effect).result.map(Option::unwrap_or_default));
        let mut scanned = scanned.unwrap();
        let mut leaves = Vec::new();
        for _ in 0..256 {
            if scanned.status() != SparseTextStatus::Pending { break; }
            let mut candidate = None;
            turn(bank, native, OriginalSparseTextPatch::advance_demand(), scanned.advance_work(&patch), |effect| scanned.advance(&patch, &mut candidate, effect).result.map(Option::unwrap_or_default));
            if let Some(candidate) = candidate { leaves.push(candidate); }
        }
        assert_eq!(scanned.status(), SparseTextStatus::Complete);
        let mut coverage = None;
        turn(bank, native, OriginalNumericPatchCoverage::receive_demand(), 6, |effect| OriginalNumericPatchCoverage::receive(&sources, &patch, &mut coverage, effect).result.map(Option::unwrap_or_default));
        let mut coverage = coverage.unwrap();
        let mut decisions = Vec::new();
        let mut consumed = 0;
        for value in &values {
            let mut decision = None;
            turn(bank, native, OriginalNumericPatchCoverage::observe_demand(), OriginalNumericPatchCoverage::OBSERVE_WORK, |effect| {
                Ok(coverage.observe(&sources, &patch, value, leaves.get(consumed), &mut decision, effect).result.unwrap_or_default().unwrap_or_default())
            });
            match decision {
                Some(NumericPatchDecision::Keep) => decisions.push("keep"),
                Some(NumericPatchDecision::Replace) => { decisions.push("replace"); consumed += 1; }
                None => break,
            }
        }
        assert_eq!(serde_json::to_value(decisions).unwrap(), case["decisions"], "{}", case["id"]);
        let mut receipt = None;
        turn(bank, native, OriginalNumericPatchCoverage::finish_demand(), 10, |effect| {
            let result = coverage.finish(&sources, &patch, &coordinates, &scanned, &proof, &mut receipt, effect).result;
            assert_eq!(result.is_ok(), case["accepted"].as_bool().unwrap(), "{}", case["id"]);
            Ok(result.unwrap_or_default().unwrap_or_default())
        });
        if let Some(receipt) = receipt {
            let mut count = None;
            let demand = semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Option<usize>>(), depth: 1, ..Default::default() };
            turn(bank, native, demand, 6, |effect| receipt.check(&sources, &patch, &mut count, effect).result.map(Option::unwrap_or_default));
            assert_eq!(count, Some(1));
        }
    }
}
