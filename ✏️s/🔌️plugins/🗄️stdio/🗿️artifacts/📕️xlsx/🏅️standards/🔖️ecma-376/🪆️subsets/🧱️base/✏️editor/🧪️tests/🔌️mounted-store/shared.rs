//! 🔤 Mounted history over a shared-string cell and its original XML.
use super::*;
use calamine::{Data, Reader};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{construction::build_minimal_xlsx, snapshot::{XlsxCell, XlsxCellValue}};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::xlsx_cell_address;
use std::io::{Cursor, Read};

/// 🔄 Preserves the shared-string part and exact original cell through mounted history.
#[semio_framework_async_macros::async_test]
async fn mounted_shared_cell_replacement_undo_redo() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📊️mounted-workbook/🔣️.json")).unwrap();
    let mut app = mounted_xlsx().await;
    mounted_load_workbook_with(&mut app, &fixture, |snapshot| {
        *snapshot = build_minimal_xlsx(XlsxWorkbook {
            sheets: vec![XlsxSheet { name: "Sheet 0".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::SharedString(0) }] }],
            shared_strings: vec!["Hello shared text".into()],
        });
    }).await;
    let before = app.0.snapshot().unwrap();
    let address = xlsx_cell_address(&before, "Sheet 0", 1, 0).unwrap();
    let table = before.xml_part("xl/sharedStrings.xml").unwrap().clone();
    let saved = |snapshot: &XlsxSnapshot, text: bool| {
        let bytes = XlsxEditor::encode_natural_file(snapshot).unwrap();
        let mut archive = zip::ZipArchive::new(Cursor::new(&bytes)).unwrap();
        let mut xml = String::new();
        archive.by_name(&address.part_path).unwrap().read_to_string(&mut xml).unwrap();
        if text { assert!(xml.contains("t=\"s\"")); }
        let mut book: calamine::Xlsx<_> = calamine::open_workbook_from_rs(Cursor::new(&bytes)).unwrap();
        let cells = book.worksheet_range("Sheet 0").unwrap();
        if text { assert_eq!(cells.get_value((0,0)), Some(&Data::String("Hello shared text".into()))); }
        else { assert_eq!(cells.get_value((0,0)), Some(&Data::Float(17.0))); }
        assert_eq!(snapshot.xml_part("xl/sharedStrings.xml").unwrap(), &table);
    };
    saved(&before, true);
    mounted_dispatch(&mut app, "set-cell", serde_json::json!({"sheetName":"Sheet 0","row":1,"column":0,"revision":&address.revision,"value":"17","locale":"en"})).await;
    let receipt = mounted_settle(&mut app).await;
    assert!(!receipt.lanes.contains(&TypedOperationResultLane::Fault));
    let after = app.0.snapshot().unwrap();
    assert_ne!(after, before);
    let (_, inverses, _) = app.0.stores.store.edit_mutations().expect("replacement history");
    let XlsxMutation::SetCell(inverse) = inverses.last().expect("replacement inverse") else { panic!("replacement inverse kind changed") };
    assert_eq!(inverse.value, XlsxCellValue::SharedString(0));
    assert!(inverse.node.is_some());
    saved(&after, false);
    for (action, expected, text) in [("undo", &before, true), ("redo", &after, false)] {
        mounted_history_action(&mut app, action).await;
        let current = app.0.snapshot().unwrap();
        assert_eq!(&current, expected);
        saved(&current, text);
    }
}
