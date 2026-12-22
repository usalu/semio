//! ✖️ SUMPRODUCT cache and history through the registered editor.

use super::{mounted_dispatch, mounted_history_action, mounted_load_workbook_with, mounted_settle, mounted_xlsx, ArtifactEditor as _, XlsxEditor, XlsxSheet, XlsxWorkbook};
use calamine::Reader;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{
    construction::build_minimal_xlsx, snapshot::{XlsxCell, XlsxCellValue}, vocabulary::column_index,
};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::xlsx_cell_address;
use serde_json::{json, Value};

#[semio_framework_async_macros::async_test]
async fn mounted_sumproduct_recalculates_an_addressed_edit_and_undoes_it() {
    let fixture: Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/✖️sumproduct/🔣️.json")).unwrap();
    let case = fixture["cases"].as_array().unwrap().iter().find(|case| case["name"] == "whole-column").unwrap();
    let expression = case["formula"].as_str().unwrap();
    let cached = case["expected"].as_f64().unwrap();
    let edit = &fixture["edit"];
    let sheet = edit["sheet"].as_str().unwrap();
    let coordinate = |reference: &str| {
        let letters = reference.trim_end_matches(|character: char| character.is_ascii_digit());
        (reference[letters.len()..].parse::<u32>().unwrap(), column_index(letters).unwrap())
    };
    let sales = fixture["sheets"][sheet].as_object().unwrap().iter().filter_map(|(reference, value)| {
        let (row, col) = coordinate(reference);
        if col > 1 { return None; }
        let value = match value {
            Value::Number(number) => XlsxCellValue::Number(number.as_f64().unwrap()),
            Value::Bool(flag) => XlsxCellValue::Boolean(*flag),
            Value::String(text) => XlsxCellValue::InlineString(text.clone()),
            _ => panic!("unexpected sales data"),
        };
        Some(XlsxCell { row, col, value })
    }).collect();
    let mut app = mounted_xlsx().await;
    mounted_load_workbook_with(&mut app, &json!({"sheetCount":2}), |snapshot| {
        *snapshot = build_minimal_xlsx(XlsxWorkbook { date_1904: false,
            sheets: vec![
                XlsxSheet { name: sheet.into(), cells: sales },
                XlsxSheet { name: "Summary".into(), cells: vec![XlsxCell {
                    row: 1, col: 0,
                    value: XlsxCellValue::Formula { expr: expression.into(), cached: Some(Box::new(XlsxCellValue::Number(cached))) },
                }] },
            ],
            shared_strings: Vec::new(),
        });
    }).await;
    let before = app.0.snapshot().unwrap();
    let (row, column) = coordinate(edit["address"].as_str().unwrap());
    let address = xlsx_cell_address(&before, sheet, row, column).unwrap();
    mounted_dispatch(&mut app, "set-cell", json!({
        "sheetName": sheet, "row": row, "column": column, "revision": address.revision,
        "value": edit["value"].to_string(), "locale": "en"
    })).await;
    let result = mounted_settle(&mut app).await;
    assert!(!result.lanes.contains(&super::TypedOperationResultLane::Fault));
    let after = app.0.snapshot().unwrap();
    let exported = XlsxEditor::encode_natural_file(&after).unwrap();
    let mut workbook = calamine::open_workbook_from_rs::<calamine::Xlsx<_>, _>(std::io::Cursor::new(exported)).unwrap();
    let cache = edit["expected"]["whole-column"].as_f64().unwrap();
    assert_eq!(workbook.worksheet_range("Summary").unwrap().get_value((0, 0)), Some(&calamine::Data::Float(cache)));
    assert_eq!(workbook.worksheet_formula("Summary").unwrap().get_value((0, 0)).map(String::as_str), Some(expression));
    mounted_history_action(&mut app, "undo").await;
    assert_eq!(app.0.snapshot().unwrap(), before);
    mounted_history_action(&mut app, "redo").await;
    assert_eq!(app.0.snapshot().unwrap(), after);
}
