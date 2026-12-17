use super::*;
use calamine::Reader;
use semio_plugin::kernel::{ClipboardFragment, PasteAnchor, PastePlacement};
use semio_plugin::{MediaClass, MediaForm, MediaType};
use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::clipboard::paste;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{construction::build_minimal_xlsx, snapshot::{XlsxCell, XlsxCellValue}};
use serde_json::json;

#[semio_framework_async_macros::async_test]
async fn mounted_formula_paste_batches_occupied_cells_and_reopens() {
    let mut cells = vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::Formula { expr: "SUM(A2:D17)".into(), cached: Some(Box::new(XlsxCellValue::Number(128.0))) } }];
    cells.extend((2..18).flat_map(|row| (0..4).map(move |col| XlsxCell { row, col, value: XlsxCellValue::Formula { expr: "1+1".into(), cached: Some(Box::new(XlsxCellValue::Number(2.0))) } })));
    let workbook = XlsxWorkbook { sheets: vec![XlsxSheet { name: "Calc".into(), cells }], ..Default::default() };
    let mut app = mounted_xlsx().await;
    mounted_load_workbook_with(&mut app, &json!({"sheetCount":1}), |snapshot| *snapshot = build_minimal_xlsx(workbook)).await;
    let before = app.0.snapshot().unwrap();
    let text = (0..16).map(|_| ["=2+3"; 4].join("\t")).collect::<Vec<_>>().join("\n");
    let fragment = ClipboardFragment { schema: "text/plain".into(), media_type: MediaType { class: MediaClass::Data, form: MediaForm::Value }, dsl_text: text, pack_bytes: None, source_app: "system".into(), label: "Formula paste".into() };
    let placement = PastePlacement { anchor: PasteAnchor::Original, position: Some([0.0, 2.0, 0.0]) };
    let operations = paste(&before, &fragment, &placement, "stdio.xlsx", None).unwrap();
    assert!(matches!(operations.first(), Some(XlsxMutation::ReplaceCells(batch)) if batch.cells.len() == 64));
    let args = semio_framework_value::DslValue::from(&json!({"fragment":fragment,"anchor":"original","position":[0,2,0]}));
    let policy = mounted_laws::fixture_mounted_policy();
    let admission = mounted_laws::dispatch_fixture_action(&mut app.0, "paste", Some(args), &mounted_laws::meta("local"), &mut mounted_laws::fixture_identity(), app.1.cx(), policy.close).await.unwrap();
    mounted_laws::settle_framework_reserved_admission(&mut app.0, admission, app.1.cx()).await.unwrap();
    assert!(!mounted_settle(&mut app).await.lanes.contains(&TypedOperationResultLane::Fault));
    let after = app.0.snapshot().unwrap();
    let bytes = XlsxEditor::encode_natural_file(&after).unwrap();
    let mut oracle: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
    assert_eq!(oracle.worksheet_range("Calc").unwrap().get_value((0, 0)), Some(&calamine::Data::Float(320.0)));
    mounted_history_action(&mut app, "undo").await;
    assert_eq!(app.0.snapshot().unwrap(), before);
    mounted_history_action(&mut app, "redo").await;
    assert_eq!(app.0.snapshot().unwrap(), after);
    let archive = app.0.stores.store.snapshot_pack().await.unwrap();
    let mut reopened = mounted_xlsx().await;
    mounted_load_archive(&mut reopened, &archive).await;
    assert_eq!(reopened.0.snapshot().unwrap(), after);
}
