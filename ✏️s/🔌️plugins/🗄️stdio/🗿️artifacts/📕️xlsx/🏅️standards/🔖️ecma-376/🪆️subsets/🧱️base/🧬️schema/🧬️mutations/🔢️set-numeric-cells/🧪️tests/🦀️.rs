//! 🔢 Numeric batch mutation laws.
use super::*;

#[test]
fn numeric_batch_preserves_lexemes_and_exact_inverse() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("numeric-batch.json")).unwrap();
    let base = construction::build_minimal_xlsx(XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::Number(1.0) }, XlsxCell { row: 1, col: 1, value: XlsxCellValue::Number(2.0) }] }], shared_strings: vec![] });
    let worksheet = cell_address::xlsx_worksheet_address(&base, "Sheet1").unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let text = case["lexeme"].as_str().unwrap();
        let mutation = XlsxMutation::SetNumericCells(set_numeric_cells::SetNumericCells { worksheet: worksheet.clone(), cells: vec![set_numeric_cells::NumericCellLexeme { row: 1, column: 0, lexeme: text.into() }] });
        let mut after = base.clone();
        let result = apply_xlsx_mutation(&mut after, &mutation);
        assert_eq!(result.messages().is_empty(), case["accepted"].as_bool().unwrap(), "{}", case["id"]);
        if case["accepted"].as_bool().unwrap() {
            let address = cell_address::xlsx_cell_address(&after, "Sheet1", 1, 0).unwrap();
            let cell = cell_address::resolve_xlsx_cell_address(&after, &address).unwrap().node;
            assert!(format!("{cell:?}").contains(text));
            assert_eq!(workbook(&after).sheets[0].cells[0].value, XlsxCellValue::Number(case["value"].as_f64().unwrap()));
            for inverse in ColdMutation::inverse(&mutation, &base).unwrap() { assert!(apply_xlsx_mutation(&mut after, &inverse).messages().is_empty()); }
            assert_eq!(after, base);
        } else { assert_eq!(after, base); }
    }
    let cell = |row, column, lexeme: &str| set_numeric_cells::NumericCellLexeme { row, column, lexeme: lexeme.into() };
    for cells in [vec![cell(1, 0, "3"), cell(1, 0, "4")], vec![cell(1, 0, "3"), cell(5, 0, "4")]] {
        let mutation = XlsxMutation::SetNumericCells(set_numeric_cells::SetNumericCells { worksheet: worksheet.clone(), cells });
        let mut after = base.clone();
        assert!(!apply_xlsx_mutation(&mut after, &mutation).messages().is_empty());
        assert_eq!(after, base);
    }
    let empty = XlsxMutation::SetNumericCells(set_numeric_cells::SetNumericCells { worksheet: worksheet.clone(), cells: vec![] });
    let mut unchanged = base.clone();
    assert!(apply_xlsx_mutation(&mut unchanged, &empty).messages().is_empty());
    assert!(ColdMutation::inverse(&empty, &base).unwrap().is_empty());
    assert_eq!(unchanged, base);
    let mut stale = worksheet.clone();
    stale.revision = "0000000000000000".into();
    let mutation = XlsxMutation::SetNumericCells(set_numeric_cells::SetNumericCells { worksheet: stale, cells: vec![cell(1, 0, "3")] });
    assert!(!apply_xlsx_mutation(&mut unchanged, &mutation).messages().is_empty());
    assert_eq!(unchanged, base);
    let formula = construction::build_minimal_xlsx(XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::Formula { expr: "1+1".into(), cached: Some(Box::new(XlsxCellValue::Number(2.0))) } }] }], shared_strings: vec![] });
    let mutation = XlsxMutation::SetNumericCells(set_numeric_cells::SetNumericCells { worksheet: cell_address::xlsx_worksheet_address(&formula, "Sheet1").unwrap(), cells: vec![cell(1, 0, "3")] });
    let mut unchanged_formula = formula.clone();
    assert!(!apply_xlsx_mutation(&mut unchanged_formula, &mutation).messages().is_empty());
    assert_eq!(unchanged_formula, formula);
    let text = construction::build_minimal_xlsx(XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::InlineString("2".into()) }] }], shared_strings: vec![] });
    let mutation = XlsxMutation::SetNumericCells(set_numeric_cells::SetNumericCells { worksheet: cell_address::xlsx_worksheet_address(&text, "Sheet1").unwrap(), cells: vec![cell(1, 0, "3")] });
    let mut unchanged_text = text.clone();
    assert!(!apply_xlsx_mutation(&mut unchanged_text, &mutation).messages().is_empty());
    assert_eq!(unchanged_text, text);
    let mut array = construction::build_minimal_xlsx(XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: vec![] }], shared_strings: vec![] });
    let creation = XlsxMutation::CreateArrayFormula(create_array_formula::CreateArrayFormula { dynamic: false, worksheet: cell_address::xlsx_worksheet_address(&array, "Sheet1").unwrap(), first_row: 1, first_col: 0, last_row: 1, last_col: 0, formula: "1".into() });
    assert!(apply_xlsx_mutation(&mut array, &creation).messages().is_empty());
    let mutation = XlsxMutation::SetNumericCells(set_numeric_cells::SetNumericCells { worksheet: cell_address::xlsx_worksheet_address(&array, "Sheet1").unwrap(), cells: vec![cell(1, 0, "3")] });
    let mut unchanged_array = array.clone();
    assert!(!apply_xlsx_mutation(&mut unchanged_array, &mutation).messages().is_empty());
    assert_eq!(unchanged_array, array);
    let mutation = XlsxMutation::SetNumericCells(set_numeric_cells::SetNumericCells { worksheet, cells: vec![cell(1, 0, "3.00"), cell(1, 1, "4e0")] });
    let mut after = base.clone();
    assert!(apply_xlsx_mutation(&mut after, &mutation).messages().is_empty());
    for inverse in ColdMutation::inverse(&mutation, &base).unwrap() { assert!(apply_xlsx_mutation(&mut after, &inverse).messages().is_empty()); }
    assert_eq!(after, base);
}
