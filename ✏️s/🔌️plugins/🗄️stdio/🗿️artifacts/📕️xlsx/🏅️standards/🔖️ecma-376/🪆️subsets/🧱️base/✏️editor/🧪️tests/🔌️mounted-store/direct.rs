//! 🧪 Mounted typed replacements retain the implicit cell, style, and exact undo history.

use super::{XlsxEditor, XlsxMutation, XlsxSnapshot, install_mounted_row, mounted_dispatch, mounted_edits, mounted_history_action, mounted_laws, mounted_load_workbook_with, mounted_settle, mounted_xlsx};
use calamine::{Data, Reader};
use semio_plugin::{ArtifactEditor, app::TypedOperationResultLane};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCellValue;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::xlsx_cell_address;
use serde_json::Value;
use std::io::{Cursor, Read};

fn typed(value: &Value) -> XlsxCellValue {
    match value {
        Value::Bool(flag) => XlsxCellValue::Boolean(*flag),
        Value::Null => XlsxCellValue::Empty,
        Value::Number(number) => XlsxCellValue::Number(number.as_f64().unwrap()),
        _ => panic!("invalid direct-cell fixture"),
    }
}

fn check_saved(snapshot: &XlsxSnapshot, sheet: &str, part: &str, expected_row: &str, value: &Value) {
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let bytes = XlsxEditor::encode_natural_file(snapshot).unwrap();
    let mut members = zip::ZipArchive::new(Cursor::new(&bytes)).unwrap();
    let mut raw = String::new();
    members.by_name(part).unwrap().read_to_string(&mut raw).unwrap();
    let expected = xml_document_from_text(expected_row).unwrap().root;
    let Some(XmlNode::Element { children, .. }) = xml_document_from_text(&raw).unwrap().root else { panic!("missing worksheet") };
    assert!(children.iter().any(|node| matches!(node, XmlNode::Element { name, children, .. }
        if name == "sheetData" && children.iter().any(|row| Some(row) == expected.as_ref()))), "missing {expected_row} in {raw}");
    let mut workbook: calamine::Xlsx<_> = calamine::open_workbook_from_rs(Cursor::new(&bytes)).unwrap();
    let cells = workbook.worksheet_range(sheet).unwrap();
    assert_eq!(cells.get_value((0, 0)), Some(&Data::Float(11.0)));
    let found = cells.get_value((0, 1));
    match typed(value) {
        XlsxCellValue::Boolean(flag) => assert_eq!(found, Some(&Data::Bool(flag))),
        XlsxCellValue::Number(number) => assert_eq!(found, Some(&Data::Float(number))),
        XlsxCellValue::Empty => assert!(matches!(found, None | Some(Data::Empty))),
        _ => unreachable!(),
    }
}

/// 🔄 Round-trips number, Boolean and styled Empty through the registered editor history.
#[semio_framework_async_macros::async_test]
async fn mounted_xlsx_replaces_boolean_and_styled_empty() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/📊️mounted-workbook/🔣️.json")).unwrap();
    let sheet = fixture["targetSheet"].as_str().unwrap();
    let cases = fixture["directReplacements"].as_array().unwrap();
    let mut app = mounted_xlsx().await;
    mounted_load_workbook_with(&mut app, &fixture, |snapshot| {
        install_mounted_row(snapshot, sheet, cases[0]["originalRowXml"].as_str().unwrap());
    }).await;
    for case in cases {
        let before = app.0.snapshot().unwrap();
        let address = xlsx_cell_address(&before, sheet, 1, 1).unwrap();
        let edits = mounted_edits(&mut app).await;
        check_saved(&before, sheet, &address.part_path, case["originalRowXml"].as_str().unwrap(), &case["before"]);
        mounted_dispatch(&mut app, "set-cell", serde_json::json!({
            "sheetName": sheet, "row": 1, "column": 1, "revision": &address.revision,
            "value": case["command"].as_str().unwrap(), "locale": "en"
        })).await;
        let receipt = mounted_settle(&mut app).await;
        assert!(!receipt.lanes.contains(&TypedOperationResultLane::Fault));
        assert_eq!(mounted_edits(&mut app).await, edits + 1);
        let after = app.0.snapshot().unwrap();
        let revised = xlsx_cell_address(&after, sheet, 1, 1).unwrap();
        assert_eq!(revised.node_path, address.node_path);
        {
            let (forwards, inverses, _) = app.0.stores.store.edit_mutations().expect("applied replacement");
            let XlsxMutation::SetCell(forward) = forwards.last().unwrap() else { panic!("expected direct replacement") };
            let inverse_index = inverses.len().checked_sub(1).expect("inverse row");
            let XlsxMutation::SetCell(inverse) = inverses.get(inverse_index).unwrap() else { panic!("expected exact replacement inverse") };
            assert_eq!(forward.address, address);
            assert_eq!(forward.value, typed(&case["after"]));
            assert_eq!(inverse.address, revised);
            assert_eq!(inverse.value, typed(&case["before"]));
        }
        check_saved(&after, sheet, &address.part_path, case["editedRowXml"].as_str().unwrap(), &case["after"]);
        for (verb, edited) in [("undo", false), ("redo", true)] {
            mounted_history_action(&mut app, verb).await;
            assert_eq!(&app.0.snapshot().unwrap(), if edited { &after } else { &before });
            assert_eq!(mounted_edits(&mut app).await, edits + usize::from(edited));
        }
    }

    let after = app.0.snapshot().unwrap();
    let edits = mounted_edits(&mut app).await;
    let archive = app.0.stores.store.snapshot_pack().await.expect("save mounted history");
    drop(app);
    let mut reopened = mounted_xlsx().await;
    mounted_laws::load_document(&mut reopened.0, &archive, &mut mounted_laws::fixture_identity(), reopened.1.cx())
        .await.expect("reopen mounted history");
    assert_eq!(reopened.0.snapshot().unwrap(), after);
    assert_eq!(mounted_edits(&mut reopened).await, edits);
    mounted_history_action(&mut reopened, "undo").await;
    let current = reopened.0.snapshot().unwrap();
    let address = xlsx_cell_address(&current, sheet, 1, 1).unwrap();
    let last = cases.last().unwrap();
    check_saved(&current, sheet, &address.part_path, last["originalRowXml"].as_str().unwrap(), &last["before"]);
    mounted_history_action(&mut reopened, "redo").await;
    assert_eq!(reopened.0.snapshot().unwrap(), after);
}
