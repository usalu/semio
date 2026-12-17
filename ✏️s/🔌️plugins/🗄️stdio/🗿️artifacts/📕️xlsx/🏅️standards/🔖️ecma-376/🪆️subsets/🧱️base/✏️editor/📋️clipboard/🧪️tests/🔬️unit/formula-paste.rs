use super::*;

#[test]
fn occupied_formulas_and_literals_batch_with_exact_undo() {
    use calamine::{Data, Reader};
    let case: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/formula-paste.json")).unwrap();
    let before = build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: vec![
            cell(1, 0, formula("1+1", 2.0)), cell(1, 1, XlsxCellValue::Number(2.0)),
            cell(2, 0, formula("3+1", 4.0)), cell(2, 1, XlsxCellValue::Number(9.0)),
            cell(3, 0, formula("A1+B1+A2+B2", 17.0)),
        ] }], ..Default::default()
    });
    let operations = paste(&before, &text_fragment(case["input"].as_str().unwrap()), &at(0, 1, 0), PREFIX, None).unwrap();
    assert!(matches!(operations.first(), Some(XlsxMutation::ReplaceCells(batch)) if batch.cells.len() == 4));
    let after = applied(&before, &operations);
    let restored = undone(&before, &operations);
    assert_eq!(restored, before);
    assert_eq!(applied(&restored, &operations), after);
    let bytes = encode_xlsx(&after).unwrap();
    let mut oracle: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
    let values = oracle.worksheet_range("Sheet1").unwrap();
    for (index, expected) in case["values"].as_array().unwrap().iter().enumerate() {
        assert_eq!(values.get_value(((index / 2) as u32, (index % 2) as u32)), Some(&Data::Float(expected.as_f64().unwrap())));
    }
    assert_eq!(values.get_value((2, 0)), Some(&Data::Float(case["dependent"].as_f64().unwrap())));
    let formulas = oracle.worksheet_formula("Sheet1").unwrap();
    for (row, col, index) in [(0, 0, 0), (0, 1, 1), (1, 1, 2)] {
        assert_eq!(formulas.get_value((row, col)).map(String::as_str), case["formulas"][index].as_str());
    }
}

#[test]
fn native_formulas_shift_into_occupied_cells_in_one_batch() {
    let case: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/formula-paste.json")).unwrap();
    let source = |index: usize| case["native"][index]["formula"].as_str().unwrap().trim_start_matches('=');
    let translated = |index: usize| case["native"][index]["translated"].as_str().unwrap().trim_start_matches('=');
    let before = build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: vec![
            cell(1, 0, formula(source(0), 4.0)), cell(1, 1, formula(source(1), 3.0)), cell(1, 2, XlsxCellValue::Number(2.0)),
            cell(3, 0, formula("1+1", 2.0)), cell(3, 1, XlsxCellValue::Number(4.0)), cell(3, 2, XlsxCellValue::Number(5.0)),
        ] }], ..Default::default()
    });
    let fragment = copy(&before, &ids(&["rId1!A1", "rId1!B1"]), "test", None).unwrap();
    let operations = paste(&before, &fragment, &at(0, 3, 0), PREFIX, None).unwrap();
    assert!(matches!(operations.first(), Some(XlsxMutation::ReplaceCells(batch)) if batch.cells.len() == 2));
    let after = applied(&before, &operations);
    assert_eq!(value(&after, "Sheet1", 3, 0), Some(formula(translated(0), 7.0)));
    assert_eq!(value(&after, "Sheet1", 3, 1), Some(formula(translated(1), 6.0)));
    assert_eq!(undone(&before, &operations), before);
}

#[test]
fn special_formula_xml_uses_scalar_fallback() {
    use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlNode};
    fn mark(node: &mut XmlNode) -> bool {
        if let XmlNode::Element { name, attrs, children } = node {
            if name == "f" { attrs.push(XmlAttr { name: "aca".into(), value: "1".into() }); return true; }
            for child in children { if mark(child) { return true; } }
        }
        false
    }
    let mut before = build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: vec![cell(1, 0, formula("1+1", 2.0)), cell(1, 1, XlsxCellValue::Number(3.0))] }], ..Default::default()
    });
    assert!(mark(before.xml_parts.iter_mut().find(|part| part.path.ends_with("/sheet1.xml")).unwrap().document.root.as_mut().unwrap()));
    let operations = paste(&before, &text_fragment("=2+2\t=3+3"), &at(0, 1, 0), PREFIX, None).unwrap();
    assert!(!operations.iter().any(|operation| matches!(operation, XlsxMutation::ReplaceCells(_))));
    assert_eq!(undone(&before, &operations), before);
}

#[test]
fn unchanged_formula_keeps_its_cache_and_xml() {
    let before = build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: vec![
            cell(1, 0, formula("1+1", 2.0)), cell(1, 1, XlsxCellValue::Number(3.0)), cell(1, 2, XlsxCellValue::Number(4.0)),
        ] }], ..Default::default()
    });
    let operations = paste(&before, &text_fragment("=1+1\t=2+2\t=3+3"), &at(0, 1, 0), PREFIX, None).unwrap();
    assert!(matches!(operations.first(), Some(XlsxMutation::ReplaceCells(batch)) if batch.cells.len() == 2 && batch.cells[0].col == 1));
    assert_eq!(undone(&before, &operations), before);
}
