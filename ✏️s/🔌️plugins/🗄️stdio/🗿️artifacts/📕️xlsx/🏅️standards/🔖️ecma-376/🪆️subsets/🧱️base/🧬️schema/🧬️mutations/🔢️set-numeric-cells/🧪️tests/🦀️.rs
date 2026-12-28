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

#[test]
fn numeric_batch_handles_sparse_rows_and_unordered_targets_atomically() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("numeric-batch.json")).unwrap();
    let coordinates = |location: &serde_json::Value| {
        (location[0].as_u64().unwrap() as u32, location[1].as_u64().unwrap() as u32)
    };
    for case in fixture["batchCases"].as_array().unwrap() {
        use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::column_letter;
        use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;

        let mut base = construction::build_minimal_xlsx(XlsxWorkbook {
            date_1904: false,
            sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: vec![] }],
            shared_strings: vec![],
        });
        let path = cell_address::xlsx_worksheet_address(&base, "Sheet1").unwrap().part_path;
        let mut rows = std::collections::BTreeMap::<u32, String>::new();
        for location in case["input"].as_array().unwrap() {
            let (row, column) = coordinates(location);
            let name = column_letter(column);
            let number = location[2].as_str().unwrap();
            rows.entry(row).or_default().push_str(&format!(r#"<c r="{name}{row}"><v>{number}</v></c>"#));
        }
        let rows: String = rows.iter().map(|(row, cells)| format!(r#"<row r="{row}">{cells}</row>"#)).collect();
        let xml = format!(r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData>{rows}</sheetData></worksheet>"#);
        base.xml_part_mut(&path).unwrap().document = xml_document_from_text(&xml).unwrap();
        let worksheet = cell_address::xlsx_worksheet_address(&base, "Sheet1").unwrap();
        let cells = case["edits"].as_array().unwrap().iter().map(|edit| {
            let (row, column) = coordinates(edit);
            set_numeric_cells::NumericCellLexeme { row, column, lexeme: edit[2].as_str().unwrap().into() }
        }).collect();
        let mutation = XlsxMutation::SetNumericCells(set_numeric_cells::SetNumericCells { worksheet, cells });
        let mut after = base.clone();
        let result = apply_xlsx_mutation(&mut after, &mutation);
        let accepted = case["accepted"].as_bool().unwrap();
        assert_eq!(result.messages().is_empty(), accepted, "{}", case["id"]);
        for expected in case["expected"].as_array().unwrap() {
            let (row, column) = coordinates(expected);
            let address = cell_address::xlsx_cell_address(&after, "Sheet1", row, column).unwrap();
            let cell = cell_address::resolve_xlsx_cell_address(&after, &address).unwrap().node;
            let XmlNode::Element { children, .. } = cell else { panic!("expected numeric cell") };
            let XmlNode::Element { children, .. } = &children[0] else { panic!("expected numeric value") };
            assert_eq!(children, &[XmlNode::Text { text: expected[2].as_str().unwrap().into() }], "{}", case["id"]);
        }
        let inverse = ColdMutation::inverse(&mutation, &base).unwrap();
        if !accepted || case["id"] == "same-lexeme" {
            assert!(inverse.is_empty(), "{}", case["id"]);
        }
        for mutation in inverse { assert!(apply_xlsx_mutation(&mut after, &mutation).messages().is_empty()); }
        assert_eq!(after, base, "{}", case["id"]);
    }
}
