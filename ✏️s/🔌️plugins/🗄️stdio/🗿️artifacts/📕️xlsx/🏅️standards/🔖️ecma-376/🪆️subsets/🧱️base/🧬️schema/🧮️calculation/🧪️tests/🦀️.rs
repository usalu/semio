use semio_s_artifact_stdio_xlsx_base_calculation::{XlsxArrayFormulaRange, affected_array_formulas, evaluate_array_formula_after_edit,
    recalculate_after_edit_with_arrays, recalculate_after_edit_with_refreshed_arrays};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxCell, XlsxCellValue, XlsxSheet, XlsxWorkbook};

fn fixture() -> XlsxWorkbook {
    let cell = |row, col, value| XlsxCell { row, col, value };
    let formula = |expr: &str, cached| XlsxCellValue::Formula { expr: expr.into(), cached: Some(Box::new(XlsxCellValue::Number(cached))) };
    XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: vec![cell(2, 0, XlsxCellValue::Number(1.0)), cell(3, 0, XlsxCellValue::Number(2.0)), cell(4, 0, XlsxCellValue::Number(3.0)), cell(2, 1, formula("A2:A4*2", 2.0)), cell(3, 1, XlsxCellValue::Number(4.0)), cell(4, 1, XlsxCellValue::Number(6.0)), cell(2, 2, formula("B3+1", 5.0))] }], shared_strings: vec![] }
}

fn group() -> XlsxArrayFormulaRange {
    XlsxArrayFormulaRange { sheet: "Sheet1".into(), first_row: 2, first_col: 1, last_row: 4, last_col: 1, unchanged: true, dynamic: false }
}

#[test]
fn unrelated_edit_preserves_array_and_dependent_caches() {
    let before = fixture();
    let mut after = before.clone();
    after.sheets[0].cells.push(XlsxCell { row: 1, col: 5, value: XlsxCellValue::Number(8.0) });
    assert!(affected_array_formulas(&before, &after, &[], &[], &[group()]).is_empty());
    let (updates, affected, incomplete) = recalculate_after_edit_with_arrays(&before, &after, &[], &[], &[group()]);
    assert!(updates.is_empty());
    assert!(affected.is_empty());
    assert!(!incomplete);
}

#[test]
fn input_edit_invalidates_group_and_dependent_without_scalar_result() {
    let before = fixture();
    let mut after = before.clone();
    after.sheets[0].cells[1].value = XlsxCellValue::Number(5.0);
    assert_eq!(affected_array_formulas(&before, &after, &[], &[], &[group()]), vec![0]);
    let (updates, affected, incomplete) = recalculate_after_edit_with_arrays(&before, &after, &[], &[], &[group()]);
    assert_eq!(affected, vec![0]);
    assert!(incomplete);
    assert_eq!(updates.len(), 1);
    assert_eq!((updates[0].row, updates[0].col, &updates[0].cached), (2, 2, &None));
}

#[test]
fn scalar_evaluable_array_anchor_is_not_overwritten() {
    let mut before = fixture();
    before.sheets[0].cells[3].value = XlsxCellValue::Formula { expr: "A2*2".into(), cached: Some(Box::new(XlsxCellValue::Number(99.0))) };
    before.sheets[0].cells[6].value = XlsxCellValue::Formula { expr: "B2+1".into(), cached: Some(Box::new(XlsxCellValue::Number(100.0))) };
    let mut after = before.clone();
    after.sheets[0].cells.push(XlsxCell { row: 1, col: 5, value: XlsxCellValue::Number(8.0) });
    let (updates, affected, incomplete) = recalculate_after_edit_with_arrays(&before, &after, &[], &[], &[group()]);
    assert!(updates.is_empty());
    assert!(affected.is_empty());
    assert!(!incomplete);
}

#[test]
fn cleared_array_cache_invalidates_dependents() {
    let before = fixture();
    let mut after = before.clone();
    if let XlsxCellValue::Formula { cached, .. } = &mut after.sheets[0].cells[3].value { *cached = None; }
    let (updates, affected, incomplete) = recalculate_after_edit_with_arrays(&before, &after, &[], &[], &[group()]);
    assert_eq!(affected, vec![0]);
    assert!(incomplete);
    assert_eq!((updates[0].row, updates[0].col, &updates[0].cached), (2, 2, &None));
}

#[test]
fn sparse_array_range_dependency_is_preserved_or_invalidated_as_a_unit() {
    let mut before = fixture();
    before.sheets[0].cells[6].value = XlsxCellValue::Formula { expr: "SUM(B4:B5)".into(), cached: Some(Box::new(XlsxCellValue::Number(6.0))) };
    let mut sparse = group();
    sparse.last_row = 5;
    let mut unrelated = before.clone();
    unrelated.sheets[0].cells.push(XlsxCell { row: 1, col: 5, value: XlsxCellValue::Number(8.0) });
    let (updates, affected, incomplete) = recalculate_after_edit_with_arrays(&before, &unrelated, &[], &[], &[sparse.clone()]);
    assert!(updates.is_empty() && affected.is_empty() && !incomplete);
    let mut edited = before.clone();
    edited.sheets[0].cells[1].value = XlsxCellValue::Number(5.0);
    let (updates, affected, incomplete) = recalculate_after_edit_with_arrays(&before, &edited, &[], &[], &[sparse]);
    assert_eq!(affected, vec![0]);
    assert!(incomplete);
    assert_eq!((updates[0].row, updates[0].col, &updates[0].cached), (2, 2, &None));
}

#[test]
fn sheet_reorder_invalidates_array_and_dependent_caches() {
    let mut before = fixture();
    before.sheets.push(XlsxSheet { name: "Other".into(), cells: vec![] });
    let mut after = before.clone();
    after.sheets.swap(0, 1);
    let (updates, affected, incomplete) = recalculate_after_edit_with_arrays(&before, &after, &[], &[], &[group()]);
    assert_eq!(affected, vec![0]);
    assert!(incomplete);
    assert_eq!((updates[0].row, updates[0].col, &updates[0].cached), (2, 2, &None));
}

#[test]
fn vector_array_formulas_match_the_independent_fixture() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🧮️array-evaluation/🔣️.json")).unwrap();
    let before = fixture();
    for case in cases["cases"].as_array().unwrap() {
        let mut after = before.clone();
        after.sheets[0].cells[1].value = XlsxCellValue::Number(5.0);
        if let XlsxCellValue::Formula { expr, .. } = &mut after.sheets[0].cells[3].value { *expr = case["formula"].as_str().unwrap().into(); }
        let result = evaluate_array_formula_after_edit(&before, &after, &[], &[], &[group()], 0).unwrap();
        let expected: Vec<_> = case["expected"].as_array().unwrap().iter().map(|value| if let Some(flag) = value.as_bool() { XlsxCellValue::Boolean(flag) } else if let Some(error) = value.as_str() { XlsxCellValue::Error(error.into()) } else { XlsxCellValue::Number(value.as_f64().unwrap()) }).collect();
        assert_eq!(result, expected, "{}", case["id"]);
    }
}


#[test]
fn vector_errors_are_per_cell_but_unresolved_inputs_refuse_the_group() {
    let before = fixture();
    let mut after = before.clone();
    if let XlsxCellValue::Formula { expr, .. } = &mut after.sheets[0].cells[3].value { *expr = "A2:A4/(A2:A4-1)".into(); }
    let result = evaluate_array_formula_after_edit(&before, &after, &[], &[], &[group()], 0).unwrap();
    assert_eq!(result, vec![XlsxCellValue::Error("#DIV/0!".into()), XlsxCellValue::Number(2.0), XlsxCellValue::Number(1.5)]);
    if let XlsxCellValue::Formula { expr, .. } = &mut after.sheets[0].cells[3].value { *expr = "A2:A4/C2:C4".into(); }
    let stale = XlsxArrayFormulaRange { sheet: "Sheet1".into(), first_row: 2, first_col: 2, last_row: 4, last_col: 2, unchanged: false, dynamic: false };
    assert!(evaluate_array_formula_after_edit(&before, &after, &[], &[], &[group(), stale.clone()], 0).is_none());
    if let XlsxCellValue::Formula { expr, .. } = &mut after.sheets[0].cells[3].value { *expr = "A2:A4/0+C2:C4".into(); }
    assert!(evaluate_array_formula_after_edit(&before, &after, &[], &[], &[group(), stale], 0).is_none());
}


#[test]
fn refreshed_group_drives_scalar_dependents_without_full_calculation() {
    let before = fixture();
    let mut after = before.clone();
    after.sheets[0].cells[1].value = XlsxCellValue::Number(5.0);
    after.sheets[0].cells[4].value = XlsxCellValue::Number(10.0);
    let (updates, affected, incomplete) = recalculate_after_edit_with_refreshed_arrays(&before, &after, &[], &[], &[group()], &[0], None);
    assert!(affected.is_empty());
    assert!(!incomplete);
    assert_eq!(updates.len(), 1);
    assert_eq!((updates[0].row, updates[0].col, &updates[0].cached), (2, 2, &Some(XlsxCellValue::Number(11.0))));
    let (stale, affected, incomplete) = recalculate_after_edit_with_refreshed_arrays(&before, &after, &[], &[], &[group()], &[], None);
    assert_eq!(affected, vec![0]);
    assert!(incomplete);
    assert_eq!(stale[0].cached, None);
}

#[test]
fn rectangular_vector_results_are_row_major() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🧮️array-evaluation/🔣️.json")).unwrap();
    for case in fixture["matrixCases"].as_array().unwrap() {
        let mut cells = Vec::new();
        for (row, values) in case["input"].as_array().unwrap().iter().enumerate() {
            for (col, value) in values.as_array().unwrap().iter().enumerate() {
                cells.push(XlsxCell { row: row as u32 + 2, col: col as u32, value: XlsxCellValue::Number(value.as_f64().unwrap()) });
            }
        }
        cells.push(XlsxCell { row: 2, col: 3, value: XlsxCellValue::Formula { expr: case["formula"].as_str().unwrap().into(), cached: None } });
        let book = XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "Input".into(), cells }], shared_strings: vec![] };
        let group = XlsxArrayFormulaRange { sheet: "Input".into(), first_row: 2, first_col: 3, last_row: 3, last_col: 4, unchanged: false, dynamic: false };
        let actual = evaluate_array_formula_after_edit(&book, &book, &[], &[], &[group], 0).unwrap();
        let expected = case["expected"].as_array().unwrap().iter().map(|value| XlsxCellValue::Number(value.as_f64().unwrap())).collect::<Vec<_>>();
        assert_eq!(actual, expected, "{}", case["id"]);
    }
}


#[test]
fn draft_preview_uses_overlay_and_detects_cycles() {
    use semio_s_artifact_stdio_xlsx_base_calculation::{XlsxCalculationIndex, XlsxDraftPreview, preview_draft};
    let mut book = fixture();
    book.sheets[0].cells.push(XlsxCell { row: 2, col: 2, value: XlsxCellValue::Formula { expr: "B2+1".into(), cached: None } });
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🧮️draft-preview/🔣️.json")).unwrap();
    for case in cases["cases"].as_array().unwrap() {
        let mut index = XlsxCalculationIndex::new(&book, &book);
        while !index.is_complete() { index.advance(); }
        let result = preview_draft(&index, &[], &[], "Sheet1", 2, 1, case["formula"].as_str().unwrap());
        let expected = case["expected"].as_f64().map(|n| XlsxDraftPreview::Value(XlsxCellValue::Number(n))).unwrap_or(XlsxDraftPreview::Unresolved);
        assert_eq!(result, expected, "{}", case["id"]);
    }
}

#[test]
fn draft_wire_is_closed_and_checks_coordinates() {
    use semio_s_artifact_stdio_xlsx_base_calculation::write_literal_draft_answer;

    let good = br#"{"owner":"a","window":"w","revision":"7","sequence":1,"sheet":"Sheet1","row":1,"column":0,"formula":"=1+2"}"#;
    let mut output = [0; 512];
    let len = write_literal_draft_answer(good, 7, &mut output).unwrap();
    let answer: serde_json::Value = serde_json::from_slice(&output[..len]).unwrap();
    assert_eq!(answer["owner"], "a");
    assert_eq!(answer["sequence"], 1);
    assert_eq!(answer["status"], "value");
    assert_eq!(answer["value"], "3");
    let text = std::str::from_utf8(good).unwrap();
    for invalid in [
        text.replace("\"row\":1", "\"row\":0"),
        text.replace("\"row\":1", "\"row\":1,\"extra\":true"),
        text.replace("\"row\":1", "\"row\":1,\"row\":2"),
    ] {
        assert!(write_literal_draft_answer(invalid.as_bytes(), 7, &mut output).is_none());
    }
}

#[test]
fn filter_sort_unique_fixture_evaluates_bounded_array_owners() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/🧮️filter-sort-unique.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let expected = case["result"].as_array().unwrap();
        let width = expected[0].as_array().unwrap().len();
        let mut cells = Vec::new();
        for (row, values) in [[1.0, 2.0], [3.0, 4.0], [5.0, 6.0]].into_iter().enumerate() {
            for (col, value) in values.into_iter().enumerate() { cells.push(XlsxCell { row: row as u32 + 1, col: col as u32, value: XlsxCellValue::Number(value) }); }
        }
        cells.push(XlsxCell { row: 1, col: 3, value: XlsxCellValue::Formula { expr: case["formula"].as_str().unwrap().into(), cached: None } });
        let workbook = XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "S".into(), cells }], shared_strings: vec![] };
        let group = XlsxArrayFormulaRange { sheet: "S".into(), first_row: 1, first_col: 3, last_row: expected.len() as u32, last_col: 3 + width as u32 - 1, unchanged: false, dynamic: false };
        let actual = evaluate_array_formula_after_edit(&workbook, &workbook, &[], &[], &[group], 0).unwrap_or_else(|| panic!("{} unresolved", case["formula"]));
        let values: Vec<_> = expected.iter().flat_map(|row| row.as_array().unwrap().iter()).map(|value| XlsxCellValue::Number(value.as_f64().unwrap())).collect();
        assert_eq!(actual, values, "{}", case["formula"]);
    }
}

#[test]
fn unique_case_folding_and_filter_error_preservation() {
    let cells = vec![
        XlsxCell { row: 1, col: 0, value: XlsxCellValue::InlineString("Apple".into()) },
        XlsxCell { row: 2, col: 0, value: XlsxCellValue::InlineString("APPLE".into()) },
        XlsxCell { row: 3, col: 0, value: XlsxCellValue::Error("#N/A".into()) },
        XlsxCell { row: 4, col: 0, value: XlsxCellValue::Number(2.0) },
        XlsxCell { row: 1, col: 1, value: XlsxCellValue::Boolean(true) },
        XlsxCell { row: 2, col: 1, value: XlsxCellValue::Error("#DIV/0!".into()) },
        XlsxCell { row: 1, col: 3, value: XlsxCellValue::Formula { expr: "UNIQUE(A1:A4)".into(), cached: None } },
    ];
    let mut workbook = XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "S".into(), cells }], shared_strings: vec![] };
    let group = XlsxArrayFormulaRange { sheet: "S".into(), first_row: 1, first_col: 3, last_row: 3, last_col: 3, unchanged: false, dynamic: false };
    let expected = vec![XlsxCellValue::InlineString("Apple".into()), XlsxCellValue::Error("#N/A".into()), XlsxCellValue::Number(2.0)];
    assert_eq!(evaluate_array_formula_after_edit(&workbook, &workbook, &[], &[], &[group.clone()], 0), Some(expected));
    workbook.sheets[0].cells.last_mut().unwrap().value = XlsxCellValue::Formula { expr: "FILTER(A1:A4,B1:B4)".into(), cached: None };
    assert_eq!(evaluate_array_formula_after_edit(&workbook, &workbook, &[], &[], &[group], 0), Some(vec![XlsxCellValue::Error("#DIV/0!".into()); 3]));
}

#[test]
fn spill_planner_finds_shapes_and_vacancy() {
    use semio_s_artifact_stdio_xlsx_base_calculation::{plan_spill, XlsxSpillPlan};
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/🧮️spill-planning.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let mut cells = Vec::new();
        for (row, values) in [[1.0, 2.0], [3.0, 4.0], [5.0, 6.0]].into_iter().enumerate() {
            for (col, value) in values.into_iter().enumerate() { cells.push(XlsxCell { row: row as u32 + 1, col: col as u32, value: XlsxCellValue::Number(value) }); }
        }
        if let Some(occupied) = case.get("occupied") { cells.push(XlsxCell { row: occupied["row"].as_u64().unwrap() as u32, col: occupied["col"].as_u64().unwrap() as u32, value: XlsxCellValue::Number(99.0) }); }
        let workbook = XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "S".into(), cells }], shared_strings: vec![] };
        let plan = plan_spill(&workbook, &[], &[], "S", case["row"].as_u64().unwrap() as u32, case["col"].as_u64().unwrap() as u32, case["formula"].as_str().unwrap());
        match case["result"].as_str().unwrap() {
            "ready" => match plan {
                XlsxSpillPlan::Ready { rows, cols, values } => {
                    assert_eq!((rows, cols), (case["rows"].as_u64().unwrap() as u32, case["cols"].as_u64().unwrap() as u32));
                    let expected: Vec<_> = case["values"].as_array().unwrap().iter().map(|value| XlsxCellValue::Number(value.as_f64().unwrap())).collect();
                    assert_eq!(values, expected);
                }
                other => panic!("{}: {other:?}", case["id"]),
            },
            "blocked" => match plan { XlsxSpillPlan::Blocked { cell } => {
                if case.get("blockedRow").is_some() { assert_eq!(cell, Some((case["blockedRow"].as_u64().unwrap() as u32, case["blockedCol"].as_u64().unwrap() as u32))); }
            }, other => panic!("{}: {other:?}", case["id"]) },
            "error" => assert_eq!(plan, XlsxSpillPlan::Error(case["error"].as_str().unwrap().into())),
            "not-array" => assert_eq!(plan, XlsxSpillPlan::NotArray),
            _ => panic!("invalid fixture"),
        }
    }
}

#[test]
fn spill_planner_rejects_array_ownership_and_self_reference() {
    use semio_s_artifact_stdio_xlsx_base_calculation::{plan_spill, XlsxSpillPlan};
    let book = fixture();
    let group = group();
    assert_eq!(plan_spill(&book, &[], &[group], "Sheet1", 2, 1, "SEQUENCE(2)"), XlsxSpillPlan::Blocked { cell: Some((2, 1)) });
    assert_eq!(plan_spill(&book, &[], &[], "Sheet1", 2, 0, "FILTER(A2:A4,A2:A4>0)"), XlsxSpillPlan::Unsupported);
    let mut indirect = book.clone();
    indirect.sheets[0].cells.extend([XlsxCell { row: 3, col: 3, value: XlsxCellValue::Boolean(true) }, XlsxCell { row: 4, col: 3, value: XlsxCellValue::Boolean(true) }, XlsxCell { row: 5, col: 3, value: XlsxCellValue::Boolean(false) }]);
    assert_eq!(plan_spill(&indirect, &[], &[], "Sheet1", 2, 3, "FILTER(A2:A4,D3:D5)"), XlsxSpillPlan::Unsupported);
}

#[test]
fn literal_preview_uses_canonical_arithmetic_without_a_workbook() {
    use semio_s_artifact_stdio_xlsx_base_calculation::{evaluate_literal_draft, XlsxLiteralDraft};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🧮️draft-preview/🔣️.json")).unwrap();
    for case in fixture["literalCases"].as_array().unwrap() {
        assert_eq!(evaluate_literal_draft(case["formula"].as_str().unwrap()), XlsxLiteralDraft::Number(case["expected"].as_f64().unwrap()));
    }
    for case in fixture["errorCases"].as_array().unwrap() {
        let actual = evaluate_literal_draft(case["formula"].as_str().unwrap());
        if let Some(error) = case["expected"].as_str() { assert!(matches!(actual, XlsxLiteralDraft::ExcelError(actual) if actual == error), "{}", case["formula"]); }
        else { assert_eq!(actual, XlsxLiteralDraft::Unsupported); }
    }
    assert_eq!(evaluate_literal_draft("=1/0"), XlsxLiteralDraft::ExcelError("#DIV/0!"));
    assert_eq!(evaluate_literal_draft("=A1+1"), XlsxLiteralDraft::Unsupported);
}


#[test]
fn literal_wire_writes_only_into_caller_buffer() {
    use semio_s_artifact_stdio_xlsx_base_calculation::write_literal_draft_answer;
    let input = br#"{"owner":"a","window":"w","revision":"7","sequence":1,"sheet":"Sheet1","row":1,"column":0,"formula":"=SUM(1,2,3)"}"#;
    let mut buffer = [0u8; 2048];
    let used = write_literal_draft_answer(input, 7, &mut buffer).unwrap();
    let answer: serde_json::Value = serde_json::from_slice(&buffer[..used]).unwrap();
    assert_eq!(answer["value"], "6");
    let used = write_literal_draft_answer(input, 8, &mut buffer).unwrap();
    let answer: serde_json::Value = serde_json::from_slice(&buffer[..used]).unwrap();
    assert_eq!(answer["status"], "unsupported");
    assert!(write_literal_draft_answer(input, 7, &mut [0u8; 4]).is_none());
}

#[test]
fn rectangular_literal_arrays_match_the_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/🧱️array-literals.json")).unwrap();
    for case in fixture["arrays"].as_array().unwrap() {
        let result = case["result"].as_array().unwrap();
        let width = result[0].as_array().unwrap().len();
        let cell = XlsxCell { row: 1, col: 3, value: XlsxCellValue::Formula { expr: case["formula"].as_str().unwrap().into(), cached: None } };
        let book = XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "S".into(), cells: vec![cell] }], shared_strings: vec![] };
        let group = XlsxArrayFormulaRange { sheet: "S".into(), first_row: 1, first_col: 3, last_row: result.len() as u32, last_col: 3 + width as u32 - 1, unchanged: false, dynamic: false };
        let actual = evaluate_array_formula_after_edit(&book, &book, &[], &[], &[group], 0).unwrap_or_else(|| panic!("{}", case["formula"]));
        let expected = result.iter().flat_map(|row| row.as_array().unwrap().iter()).map(|value| match value {
            serde_json::Value::Number(number) => XlsxCellValue::Number(number.as_f64().unwrap()),
            serde_json::Value::String(text) => XlsxCellValue::InlineString(text.clone()),
            serde_json::Value::Bool(flag) => XlsxCellValue::Boolean(*flag),
            _ => XlsxCellValue::Error(value["error"].as_str().unwrap().into()),
        }).collect::<Vec<_>>();
        assert_eq!(actual, expected, "{}", case["formula"]);
    }
}

#[test]
fn matrix_arrays_match_the_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/📐️matrix.json")).unwrap();
    for case in fixture["arrays"].as_array().unwrap() {
        let result = case["result"].as_array().unwrap();
        let width = result[0].as_array().unwrap().len();
        let cell = XlsxCell { row: 1, col: 3, value: XlsxCellValue::Formula { expr: case["formula"].as_str().unwrap().into(), cached: None } };
        let book = XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "S".into(), cells: vec![cell] }], shared_strings: vec![] };
        let group = XlsxArrayFormulaRange { sheet: "S".into(), first_row: 1, first_col: 3, last_row: result.len() as u32, last_col: 3 + width as u32 - 1, unchanged: false, dynamic: false };
        let actual = evaluate_array_formula_after_edit(&book, &book, &[], &[], &[group], 0).unwrap_or_else(|| panic!("{}", case["formula"]));
        let expected = result.iter().flat_map(|row| row.as_array().unwrap().iter()).map(|value| match value {
            serde_json::Value::Number(number) => XlsxCellValue::Number(number.as_f64().unwrap()),
            serde_json::Value::String(text) => XlsxCellValue::InlineString(text.clone()),
            serde_json::Value::Bool(flag) => XlsxCellValue::Boolean(*flag),
            _ => XlsxCellValue::Error(value["error"].as_str().unwrap().into()),
        }).collect::<Vec<_>>();
        for (left, right) in actual.iter().zip(&expected) {
            match (left, right) {
                (XlsxCellValue::Number(a), XlsxCellValue::Number(b)) => assert!((a - b).abs() <= 1e-9 * b.abs().max(1.0), "{}: {a} != {b}", case["formula"]),
                _ => assert_eq!(left, right, "{}", case["formula"]),
            }
        }
    }
}

#[test]
fn reshape_arrays_match_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/🧭️array-reshape.json")).unwrap();
    for case in fixture["arrays"].as_array().unwrap() {
        let result = case["result"].as_array().unwrap();
        let width = result[0].as_array().unwrap().len();
        let cell = XlsxCell { row: 1, col: 3, value: XlsxCellValue::Formula { expr: case["formula"].as_str().unwrap().into(), cached: None } };
        let book = XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "S".into(), cells: vec![cell] }], shared_strings: vec![] };
        let group = XlsxArrayFormulaRange { sheet: "S".into(), first_row: 1, first_col: 3, last_row: result.len() as u32, last_col: 3 + width as u32 - 1, unchanged: false, dynamic: false };
        let actual = evaluate_array_formula_after_edit(&book, &book, &[], &[], &[group], 0).unwrap_or_else(|| panic!("{}", case["formula"]));
        let expected = result.iter().flat_map(|row| row.as_array().unwrap().iter()).map(|value| match value {
            serde_json::Value::Number(number) => XlsxCellValue::Number(number.as_f64().unwrap()),
            serde_json::Value::String(text) => XlsxCellValue::InlineString(text.clone()),
            serde_json::Value::Bool(flag) => XlsxCellValue::Boolean(*flag),
            _ => XlsxCellValue::Error(value["error"].as_str().unwrap().into()),
        }).collect::<Vec<_>>();
        assert_eq!(actual, expected, "{}", case["formula"]);
    }
}


#[test]
fn tocol_can_ignore_blank_cells_and_errors() {
    let cells = vec![
        XlsxCell { row: 1, col: 0, value: XlsxCellValue::Number(1.0) },
        XlsxCell { row: 2, col: 0, value: XlsxCellValue::Error("#N/A".into()) },
        XlsxCell { row: 2, col: 1, value: XlsxCellValue::Number(4.0) },
        XlsxCell { row: 1, col: 3, value: XlsxCellValue::Formula { expr: "TOCOL(A1:B2,3)".into(), cached: None } },
    ];
    let book = XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "S".into(), cells }], shared_strings: vec![] };
    let group = XlsxArrayFormulaRange { sheet: "S".into(), first_row: 1, first_col: 3, last_row: 2, last_col: 3, unchanged: false, dynamic: false };
    let actual = evaluate_array_formula_after_edit(&book, &book, &[], &[], &[group], 0).unwrap();
    assert_eq!(actual, vec![XlsxCellValue::Number(1.0), XlsxCellValue::Number(4.0)]);
}

#[test]
fn transform_arrays_match_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/🧩️array-transform.json")).unwrap();
    for case in fixture["arrays"].as_array().unwrap() {
        let result = case["result"].as_array().unwrap();
        let width = result[0].as_array().unwrap().len();
        let cell = XlsxCell { row: 1, col: 3, value: XlsxCellValue::Formula { expr: case["formula"].as_str().unwrap().into(), cached: None } };
        let mut cells = vec![cell];
        for (row, values) in [[1.0, 2.0], [3.0, 4.0], [5.0, 6.0]].iter().enumerate() {
            for (col, value) in values.iter().enumerate() { cells.push(XlsxCell { row: row as u32 + 1, col: col as u32, value: XlsxCellValue::Number(*value) }); }
        }
        let book = XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "S".into(), cells }], shared_strings: vec![] };
        let group = XlsxArrayFormulaRange { sheet: "S".into(), first_row: 1, first_col: 3, last_row: result.len() as u32, last_col: 3 + width as u32 - 1, unchanged: false, dynamic: false };
        let actual = evaluate_array_formula_after_edit(&book, &book, &[], &[], &[group], 0).unwrap_or_else(|| panic!("{}", case["formula"]));
        let expected = result.iter().flat_map(|row| row.as_array().unwrap().iter()).map(|value| match value {
            serde_json::Value::Number(number) => XlsxCellValue::Number(number.as_f64().unwrap()),
            serde_json::Value::String(text) => XlsxCellValue::InlineString(text.clone()),
            serde_json::Value::Bool(flag) => XlsxCellValue::Boolean(*flag),
            _ => XlsxCellValue::Error(value["error"].as_str().unwrap().into()),
        }).collect::<Vec<_>>();
        assert_eq!(actual, expected, "{}", case["formula"]);
    }
}


#[test]
fn distribution_functions_match_scipy_fixture() {
    use semio_s_artifact_stdio_xlsx_base_calculation::{XlsxCalculationIndex, XlsxDraftPreview, preview_draft};
    let book = fixture();
    let mut index = XlsxCalculationIndex::new(&book, &book);
    while !index.is_complete() { index.advance(); }
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/📊️distributions.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let formula = case["formula"].as_str().unwrap();
        let expected = case["expected"].as_f64().unwrap();
        let XlsxDraftPreview::Value(XlsxCellValue::Number(actual)) = preview_draft(&index, &[], &[], "Sheet1", 1, 0, formula) else { panic!("{formula}") };
        let tolerance = expected.abs() * case["relativeTolerance"].as_f64().unwrap() + f64::MIN_POSITIVE * 1e-12;
        assert!((actual - expected).abs() <= tolerance, "{formula}: {actual} != {expected}");
    }
    for case in fixture["errors"].as_array().unwrap() {
        let result = preview_draft(&index, &[], &[], "Sheet1", 1, 0, case["formula"].as_str().unwrap());
        assert_eq!(result, XlsxDraftPreview::Value(XlsxCellValue::Error(case["expected"].as_str().unwrap().into())));
    }
    for formula in fixture["unsupported"].as_array().unwrap() {
        assert_eq!(preview_draft(&index, &[], &[], "Sheet1", 1, 0, formula.as_str().unwrap()), XlsxDraftPreview::Unsupported);
    }
}

#[test]
fn higher_order_arrays_match_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/🧑‍🔬️higher-order.json")).unwrap();
    for case in fixture["arrays"].as_array().unwrap() {
        let result = case["result"].as_array().unwrap();
        let width = result[0].as_array().unwrap().len();
        let cell = XlsxCell { row: 1, col: 3, value: XlsxCellValue::Formula { expr: case["formula"].as_str().unwrap().into(), cached: None } };
        let book = XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "S".into(), cells: vec![cell] }], shared_strings: vec![] };
        let group = XlsxArrayFormulaRange { sheet: "S".into(), first_row: 1, first_col: 3, last_row: result.len() as u32, last_col: 3 + width as u32 - 1, unchanged: false, dynamic: false };
        let actual = evaluate_array_formula_after_edit(&book, &book, &[], &[], &[group], 0).unwrap_or_else(|| panic!("{}", case["formula"]));
        let expected = result.iter().flat_map(|row| row.as_array().unwrap().iter()).map(|value| match value {
            serde_json::Value::Number(number) => XlsxCellValue::Number(number.as_f64().unwrap()),
            serde_json::Value::String(text) => XlsxCellValue::InlineString(text.clone()),
            serde_json::Value::Bool(flag) => XlsxCellValue::Boolean(*flag),
            _ => XlsxCellValue::Error(value["error"].as_str().unwrap().into()),
        }).collect::<Vec<_>>();
        assert_eq!(actual, expected, "{}", case["formula"]);
    }
}


#[test]
fn error_functions_preview_matches_distribution_fixture() {
    use semio_s_artifact_stdio_xlsx_base_calculation::{evaluate_literal_draft, XlsxLiteralDraft};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/📊️distributions.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let formula = case["formula"].as_str().unwrap();
        if !(formula.starts_with("ERF") || formula.starts_with("PHI(") || formula.starts_with("GAUSS(")) { continue; }
        let expected = case["expected"].as_f64().unwrap();
        let XlsxLiteralDraft::Number(actual) = evaluate_literal_draft(&format!("={formula}")) else { panic!("{formula}") };
        assert!((actual - expected).abs() <= expected.abs() * 2e-12 + f64::MIN_POSITIVE * 1e-12, "{formula}: {actual} != {expected}");
    }
}

#[test]
fn frequency_spills_numeric_counts_in_original_bin_order() {
    use semio_s_artifact_stdio_xlsx_base_calculation::{plan_spill, XlsxSpillPlan};
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxCell, XlsxCellValue, XlsxSheet, XlsxWorkbook};
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/🧮️frequency.json")).unwrap();
    let cells = (1..=3).flat_map(|row| (0..=1).map(move |col| XlsxCell { row, col, value: XlsxCellValue::Number(f64::from((row - 1) * 2 + col + 1)) })).collect();
    let workbook = XlsxWorkbook { sheets: vec![XlsxSheet { name: "S".into(), cells }], ..Default::default() };
    for case in cases.as_array().unwrap() {
        let expression = case["formula"].as_str().unwrap();
        let expected = case["result"].as_array().unwrap();
        let XlsxSpillPlan::Ready { rows, cols, values } = plan_spill(&workbook, &[], &[], "S", 1, 3, expression) else { panic!("{expression}") };
        assert_eq!((rows as usize, cols), (expected.len(), 1), "{expression}");
        let values: Vec<_> = values.into_iter().map(|value| match value { XlsxCellValue::Number(value) => value, other => panic!("{expression}: {other:?}") }).collect();
        assert_eq!(values, expected.iter().map(|row| row[0].as_f64().unwrap()).collect::<Vec<_>>(), "{expression}");
    }
}

#[test]
fn multiple_modes_spill_in_first_occurrence_order() {
    use semio_s_artifact_stdio_xlsx_base_calculation::{plan_spill, XlsxSpillPlan};
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxCellValue, XlsxSheet, XlsxWorkbook};
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/🧮️mode-multiple.json")).unwrap();
    let workbook = XlsxWorkbook { sheets: vec![XlsxSheet { name: "S".into(), cells: Vec::new() }], ..Default::default() };
    for case in cases.as_array().unwrap() {
        let expression = case["formula"].as_str().unwrap();
        let plan = plan_spill(&workbook, &[], &[], "S", 1, 0, expression);
        if let Some(error) = case["result"].as_str() {
            assert_eq!(plan, XlsxSpillPlan::Error(error.into()), "{expression}");
            continue;
        }
        let expected = case["result"].as_array().unwrap();
        let XlsxSpillPlan::Ready { rows, cols, values } = plan else { panic!("{expression}: {plan:?}") };
        assert_eq!((rows as usize, cols), (expected.len(), 1), "{expression}");
        let expected: Vec<_> = expected.iter().map(|row| XlsxCellValue::Number(row[0].as_f64().unwrap())).collect();
        assert_eq!(values, expected, "{expression}");
    }
}

#[test]
fn shaped_regression_matches_independent_matrix_fixtures() {
    use semio_s_artifact_stdio_xlsx_base_calculation::{plan_spill, XlsxSpillPlan};
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxCellValue, XlsxSheet, XlsxWorkbook};
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/regression.json")).unwrap();
    let workbook = XlsxWorkbook { sheets: vec![XlsxSheet { name: "S".into(), cells: Vec::new() }], ..Default::default() };
    for case in cases.as_array().unwrap() {
        let expression = case["formula"].as_str().unwrap();
        let plan = plan_spill(&workbook, &[], &[], "S", 1, 0, expression);
        if let Some(error) = case["result"].as_str() {
            assert_eq!(plan, XlsxSpillPlan::Error(error.into()), "{expression}");
            continue;
        }
        let expected = case["result"].as_array().unwrap();
        let XlsxSpillPlan::Ready { rows, cols, values } = plan else { panic!("{expression}: {plan:?}") };
        assert_eq!((rows as usize, cols as usize), (expected.len(), expected[0].as_array().unwrap().len()), "{expression}");
        for (actual, expected) in values.into_iter().zip(expected.iter().flat_map(|row| row.as_array().unwrap())) {
            match (actual, expected) {
                (XlsxCellValue::Number(value), row) if row.is_number() => {
                    let target = row.as_f64().unwrap();
                    assert!((value - target).abs() <= 1e-12 * target.abs().max(1.0), "{expression}: {value} != {target}");
                }
                (XlsxCellValue::Error(error), row) if row.as_str() == Some(&error) => {}
                (actual, expected) => panic!("{expression}: {actual:?} != {expected}"),
            }
        }
    }
}

#[test]
fn variance_hypothesis_tests_match_scipy_fixture() {
    use semio_s_artifact_stdio_xlsx_base_calculation::{XlsxCalculationIndex, XlsxDraftPreview, preview_draft};
    let book = fixture(); let mut index = XlsxCalculationIndex::new(&book, &book);
    while !index.is_complete() { index.advance(); }
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/📊️variance-tests.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let formula = case["formula"].as_str().unwrap(); let expected = case["expected"].as_f64().unwrap();
        let XlsxDraftPreview::Value(XlsxCellValue::Number(actual)) = preview_draft(&index, &[], &[], "Sheet1", 1, 0, formula) else { panic!("{formula}") };
        assert!((actual - expected).abs() <= expected.abs() * 2e-12 + f64::MIN_POSITIVE * 1e-12, "{formula}: {actual} != {expected}");
    }
    for case in fixture["errors"].as_array().unwrap() {
        let result = preview_draft(&index, &[], &[], "Sheet1", 1, 0, case["formula"].as_str().unwrap());
        assert_eq!(result, XlsxDraftPreview::Value(XlsxCellValue::Error(case["expected"].as_str().unwrap().into())), "{}", case["formula"]);
    }
}

#[test]
fn bessel_functions_match_scipy_fixture() {
    use semio_s_artifact_stdio_xlsx_base_calculation::{XlsxCalculationIndex, XlsxDraftPreview, preview_draft};
    let book = fixture(); let mut index = XlsxCalculationIndex::new(&book, &book);
    while !index.is_complete() { index.advance(); }
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/📊️bessel.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let formula = case["formula"].as_str().unwrap(); let expected = case["expected"].as_f64().unwrap();
        let XlsxDraftPreview::Value(XlsxCellValue::Number(actual)) = preview_draft(&index, &[], &[], "Sheet1", 1, 0, formula) else { panic!("{formula}") };
        assert!((actual - expected).abs() <= expected.abs() * 2e-12 + f64::MIN_POSITIVE * 1e-12, "{formula}: {actual} != {expected}");
    }
    for case in fixture["errors"].as_array().unwrap() {
        assert_eq!(preview_draft(&index, &[], &[], "Sheet1", 1, 0, case["formula"].as_str().unwrap()), XlsxDraftPreview::Value(XlsxCellValue::Error(case["expected"].as_str().unwrap().into())));
    }
    for formula in fixture["unsupported"].as_array().unwrap() { assert_eq!(preview_draft(&index, &[], &[], "Sheet1", 1, 0, formula.as_str().unwrap()), XlsxDraftPreview::Unsupported); }
}
