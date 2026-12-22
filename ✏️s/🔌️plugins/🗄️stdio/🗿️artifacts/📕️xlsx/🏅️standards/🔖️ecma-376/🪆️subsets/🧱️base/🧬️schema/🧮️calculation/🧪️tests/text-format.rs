use semio_s_artifact_stdio_xlsx_base_calculation::recalculate_workbook;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxCell, XlsxCellValue, XlsxSheet, XlsxWorkbook};

#[test]
fn canonical_text_matches_shared_oracle_cases() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("text-format-cases.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let value = case["value"].as_f64().unwrap();
        let format = case["format"].as_str().unwrap().replace('"', "\"\"");
        let formula = format!("TEXT({value},\"{format}\")");
        let workbook = XlsxWorkbook { date_1904: false, shared_strings: vec![], sheets: vec![XlsxSheet { name: "S".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::Formula { expr: formula.clone(), cached: None } }] }] };
        let result = recalculate_workbook(&workbook);
        assert_eq!(result[0].cached, XlsxCellValue::InlineString(case["expected"].as_str().unwrap().into()), "{formula}");
    }
}

#[test]
fn fixed_matches_shared_oracle_cases() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("fixed-cases.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let formula = case["formula"].as_str().unwrap();
        let workbook = XlsxWorkbook { date_1904: false, shared_strings: vec![], sheets: vec![XlsxSheet { name: "S".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::Formula { expr: formula.into(), cached: None } }] }] };
        let result = recalculate_workbook(&workbook);
        assert_eq!(result[0].cached, XlsxCellValue::InlineString(case["expected"].as_str().unwrap().into()), "{formula}");
    }
}

#[test]
fn character_codes_match_canonical_windows_1252_fixture() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("windows-1252.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let byte = case["byte"].as_u64().unwrap();
        let scalar = char::from_u32(case["unicode"].as_u64().unwrap() as u32).unwrap();
        let formula = format!("CHAR({byte})");
        let workbook = XlsxWorkbook { date_1904: false, shared_strings: vec![], sheets: vec![XlsxSheet { name: "S".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::Formula { expr: formula.clone(), cached: None } }, XlsxCell { row: 2, col: 0, value: XlsxCellValue::Formula { expr: format!("CODE({formula})"), cached: None } }] }] };
        let result = recalculate_workbook(&workbook);
        assert_eq!(result[0].cached, XlsxCellValue::InlineString(scalar.to_string()), "{formula}");
        assert_eq!(result[1].cached, XlsxCellValue::Number(byte as f64), "CODE({formula})");
    }
}

#[test]
fn character_code_rejects_out_of_range_and_uses_question_mark_for_unmappable_text() {
    for (formula, expected) in [("CHAR(0)", XlsxCellValue::Error("#VALUE!".into())), ("CHAR(256)", XlsxCellValue::Error("#VALUE!".into())), ("CODE(\"\")", XlsxCellValue::Error("#VALUE!".into())), ("CODE(\"😀\")", XlsxCellValue::Number(63.0))] {
        let workbook = XlsxWorkbook { date_1904: false, shared_strings: vec![], sheets: vec![XlsxSheet { name: "S".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::Formula { expr: formula.into(), cached: None } }] }] };
        assert_eq!(recalculate_workbook(&workbook)[0].cached, expected, "{formula}");
    }
}

#[test]
fn value_to_text_matches_neutral_scalar_fixture() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("value-to-text.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let formula = case["formula"].as_str().unwrap();
        let workbook = XlsxWorkbook { date_1904: false, shared_strings: vec![], sheets: vec![XlsxSheet { name: "S".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::Formula { expr: formula.into(), cached: None } }] }] };
        assert_eq!(recalculate_workbook(&workbook)[0].cached, XlsxCellValue::InlineString(case["expected"].as_str().unwrap().into()), "{formula}");
    }
}

#[test]
fn value_to_text_rejects_unsupported_format() {
    let workbook = XlsxWorkbook { date_1904: false, shared_strings: vec![], sheets: vec![XlsxSheet { name: "S".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::Formula { expr: "VALUETOTEXT(1,2)".into(), cached: None } }] }] };
    assert_eq!(recalculate_workbook(&workbook)[0].cached, XlsxCellValue::Error("#VALUE!".into()));
}
