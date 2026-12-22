//! 🧱 Reverse-order formula chains through general expressions calculate without native recursion.

use semio_s_artifact_stdio_xlsx_base_calculation::{recalculate_after_edit, recalculate_workbook};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{snapshot::{XlsxCell, XlsxCellValue, XlsxSheet, XlsxWorkbook}, vocabulary::column_index};

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("general-chain.json")).unwrap()
}

fn formula(expr: &str) -> XlsxCellValue {
    XlsxCellValue::Formula { expr: expr.into(), cached: None }
}

fn expected(value: &serde_json::Value) -> XlsxCellValue {
    value.as_str().map_or_else(|| XlsxCellValue::Number(value.as_f64().unwrap()), |error| XlsxCellValue::Error(error.into()))
}

fn chain(case: &serde_json::Value, count: u32, seed: f64) -> XlsxWorkbook {
    let template = case["template"].as_str().unwrap();
    let mut cells = Vec::new();
    for row in 1..=count {
        cells.push(XlsxCell { row, col: 0, value: formula(&template.replace("{next}", &(row + 1).to_string()).replace("{row}", &row.to_string())) });
        if let Some(b) = case["columnB"].as_f64() { cells.push(XlsxCell { row, col: column_index("B").unwrap(), value: XlsxCellValue::Number(b) }); }
    }
    let seeded = case["seedFormula"].as_str().map_or(XlsxCellValue::Number(seed), formula);
    cells.push(XlsxCell { row: count + 1, col: 0, value: seeded });
    XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "Sheet".into(), cells }], shared_strings: Vec::new() }
}

/// 🔎 Reads the first and last chain cells from a recalculation.
fn first_and_last(values: &[semio_s_artifact_stdio_xlsx_base_calculation::XlsxRecalculatedCell], count: u32) -> (XlsxCellValue, XlsxCellValue) {
    let at = |row: u32| values.iter().find(|cell| cell.row == row && cell.col == 0).map(|cell| cell.cached.clone()).unwrap_or(XlsxCellValue::Empty);
    (at(1), at(count))
}

/// 🔗 Pins one general-chain law.
#[test]
fn general_expression_chains_calculate_without_recursive_dependency_frames() {
    let law = fixture();
    let count = law["formulas"].as_u64().unwrap() as u32;
    let seed = law["seed"].as_f64().unwrap();
    for case in law["cases"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let workbook = chain(case, count, seed);
        let values = recalculate_workbook(&workbook);
        let seeded = usize::from(case["seedFormula"].is_string());
        assert_eq!(values.len(), count as usize + seeded, "{id}");
        let (first, last) = first_and_last(&values, count);
        assert_eq!(first, expected(&case["expectedFirst"]), "{id} first");
        assert_eq!(last, expected(&case["expectedLast"]), "{id} last");
    }
}

/// 🔁 Pins one general-chain law.
#[test]
fn general_expression_chains_agree_between_cold_and_incremental_calculation() {
    let law = fixture();
    let count = law["formulas"].as_u64().unwrap() as u32;
    let (seed, increment) = (law["seed"].as_f64().unwrap(), law["increment"].as_f64().unwrap());
    for case in law["cases"].as_array().unwrap().iter().filter(|case| case["seedFormula"].is_null()) {
        let id = case["id"].as_str().unwrap();
        let before = chain(case, count, seed);
        let mut after = before.clone();
        let last = after.sheets[0].cells.iter_mut().find(|cell| cell.row == count + 1).unwrap();
        last.value = XlsxCellValue::Number(seed + 1.0);
        let cold = recalculate_workbook(&after);
        let (updates, incomplete) = recalculate_after_edit(&before, &after, &[], &[]);
        assert!(!incomplete, "{id}");
        let cold_first = cold.iter().find(|cell| cell.row == 1).map(|cell| cell.cached.clone());
        let warm_first = updates.iter().find(|cell| cell.row == 1).and_then(|cell| cell.cached.clone());
        assert_eq!(cold_first, warm_first, "{id}");
        assert_eq!(warm_first, Some(XlsxCellValue::Number(seed + 1.0 + increment * f64::from(count))), "{id}");
    }
}

/// 🌿 Pins one general-chain law.
#[test]
fn conditional_branches_evaluate_only_the_selected_dependency() {
    let law = &fixture()["lazyBranch"];
    let mut cells = Vec::new();
    for (reference, text) in law["formulas"].as_object().unwrap() {
        let letters = reference.trim_end_matches(|character: char| character.is_ascii_digit());
        let value = text.as_str().unwrap().parse::<f64>().map_or_else(|_| formula(text.as_str().unwrap()), XlsxCellValue::Number);
        cells.push(XlsxCell { row: reference[letters.len()..].parse().unwrap(), col: column_index(letters).unwrap(), value });
    }
    let workbook = XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "S".into(), cells }], shared_strings: Vec::new() };
    let values = recalculate_workbook(&workbook);
    for (reference, value) in law["expected"].as_object().unwrap() {
        let letters = reference.trim_end_matches(|character: char| character.is_ascii_digit());
        let (row, col) = (reference[letters.len()..].parse::<u32>().unwrap(), column_index(letters).unwrap());
        let found = values.iter().find(|cell| cell.row == row && cell.col == col).map(|cell| cell.cached.clone());
        assert_eq!(found, Some(expected(value)), "{reference}");
    }
}

/// 🛑 Pins one general-chain law.
#[test]
fn failed_leading_arguments_keep_later_dependencies_unevaluated() {
    let law = &fixture()["operandOrder"];
    let mut cells = Vec::new();
    for (reference, text) in law["calls"].as_object().unwrap() {
        let letters = reference.trim_end_matches(|character: char| character.is_ascii_digit());
        cells.push(XlsxCell { row: reference[letters.len()..].parse().unwrap(), col: column_index(letters).unwrap(), value: formula(text.as_str().unwrap()) });
    }
    let workbook = XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "S".into(), cells }], shared_strings: Vec::new() };
    let values = recalculate_workbook(&workbook);
    let error = XlsxCellValue::Error(law["expected"].as_str().unwrap().into());
    assert_eq!(values.len(), 2);
    assert!(values.iter().all(|cell| cell.cached == error));
}
