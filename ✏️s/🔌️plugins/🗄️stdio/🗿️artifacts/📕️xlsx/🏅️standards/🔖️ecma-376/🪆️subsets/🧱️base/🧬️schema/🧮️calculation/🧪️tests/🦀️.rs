use semio_s_artifact_stdio_xlsx_base_calculation::{XlsxArrayFormulaRange, affected_array_formulas, evaluate_array_formula_after_edit,
    recalculate_after_edit_with_arrays, recalculate_after_edit_with_refreshed_arrays};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxCell, XlsxCellValue, XlsxSheet, XlsxWorkbook};

fn fixture() -> XlsxWorkbook {
    let cell = |row, col, value| XlsxCell { row, col, value };
    let formula = |expr: &str, cached| XlsxCellValue::Formula { expr: expr.into(), cached: Some(Box::new(XlsxCellValue::Number(cached))) };
    XlsxWorkbook { sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: vec![cell(2, 0, XlsxCellValue::Number(1.0)), cell(3, 0, XlsxCellValue::Number(2.0)), cell(4, 0, XlsxCellValue::Number(3.0)), cell(2, 1, formula("A2:A4*2", 2.0)), cell(3, 1, XlsxCellValue::Number(4.0)), cell(4, 1, XlsxCellValue::Number(6.0)), cell(2, 2, formula("B3+1", 5.0))] }], shared_strings: vec![] }
}

fn group() -> XlsxArrayFormulaRange {
    XlsxArrayFormulaRange { sheet: "Sheet1".into(), first_row: 2, first_col: 1, last_row: 4, last_col: 1, unchanged: true }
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
    let stale = XlsxArrayFormulaRange { sheet: "Sheet1".into(), first_row: 2, first_col: 2, last_row: 4, last_col: 2, unchanged: false };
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
    let (updates, affected, incomplete) = recalculate_after_edit_with_refreshed_arrays(&before, &after, &[], &[], &[group()], &[0]);
    assert!(affected.is_empty());
    assert!(!incomplete);
    assert_eq!(updates.len(), 1);
    assert_eq!((updates[0].row, updates[0].col, &updates[0].cached), (2, 2, &Some(XlsxCellValue::Number(11.0))));
    let (stale, affected, incomplete) = recalculate_after_edit_with_refreshed_arrays(&before, &after, &[], &[], &[group()], &[]);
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
        let book = XlsxWorkbook { sheets: vec![XlsxSheet { name: "Input".into(), cells }], shared_strings: vec![] };
        let group = XlsxArrayFormulaRange { sheet: "Input".into(), first_row: 2, first_col: 3, last_row: 3, last_col: 4, unchanged: false };
        let actual = evaluate_array_formula_after_edit(&book, &book, &[], &[], &[group], 0).unwrap();
        let expected = case["expected"].as_array().unwrap().iter().map(|value| XlsxCellValue::Number(value.as_f64().unwrap())).collect::<Vec<_>>();
        assert_eq!(actual, expected, "{}", case["id"]);
    }
}

