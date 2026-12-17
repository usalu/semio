//! ✂️ Exercises dense Cut through the registered mounted action and history.

use super::*;
use calamine::{Data, Reader};
use semio_plugin::kernel::Effect;
use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::clipboard::{cell_id, cut, CELL_GRANULARITY, CELLS_DOMAIN};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{construction::build_minimal_xlsx, snapshot::{XlsxCell, XlsxCellValue}};
use serde_json::{json, Value};

#[semio_framework_async_macros::async_test]
async fn mounted_dense_cut_copies_clears_and_restores_one_history_edit() {
    let fixture: Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/📋️paste-workload/🔣️.json")).unwrap();
    let first = fixture["firstRow"].as_u64().unwrap() as u32;
    let height = fixture["expandedRows"].as_u64().unwrap() as u32;
    let columns = fixture["columns"].as_array().unwrap();
    let width = columns.len() as u32;
    let start = fixture["originalStart"].as_u64().unwrap() as u32;
    assert_eq!(height * width, 512);
    let formula = format!("SUM({}{first}:{}{})", columns[0].as_str().unwrap(), columns.last().unwrap().as_str().unwrap(), first + height - 1);
    let total: u32 = (start..start + height * width).sum();
    let mut cells = vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::Formula { expr: formula.clone(), cached: Some(Box::new(XlsxCellValue::Number(total.into()))) } }];
    cells.extend((0..height).flat_map(|row| (0..width).map(move |col| XlsxCell { row: first + row, col, value: XlsxCellValue::Number((start + row * width + col).into()) })));
    let workbook = XlsxWorkbook { sheets: vec![XlsxSheet { name: "Calc".into(), cells }], ..Default::default() };
    let mut app = mounted_xlsx().await;
    mounted_load_workbook_with(&mut app, &json!({"sheetCount":1}), |snapshot| *snapshot = build_minimal_xlsx(workbook)).await;
    let before = app.0.snapshot().unwrap();
    let selected: Vec<_> = (0..height).flat_map(|row| (0..width).map(move |col| cell_id("rId1", first + row, col))).collect();
    let operations = cut(&before, &selected, "stdio.xlsx");
    assert!(matches!(operations.first(), Some(XlsxMutation::ClearCells(batch)) if batch.cells.len() == 512));
    let targets: Vec<_> = selected.iter().map(|id| json!({"granularity":CELL_GRANULARITY, "id":id})).collect();
    let args = semio_framework_value::DslValue::from(&json!({"domainId":CELLS_DOMAIN, "targets":serde_json::to_string(&targets).unwrap(), "merge":"replace", "method":"pick"}));
    let policy = mounted_laws::fixture_mounted_policy();
    let selected = mounted_laws::dispatch_fixture_action(&mut app.0, "interactionSelect", Some(args), &mounted_laws::meta("local"), &mut mounted_laws::fixture_identity(), app.1.cx(), policy.close).await.unwrap();
    mounted_laws::settle_framework_reserved_admission(&mut app.0, selected, app.1.cx()).await.unwrap();
    let admission = mounted_laws::dispatch_fixture_action(&mut app.0, "cut", None, &mounted_laws::meta("local"), &mut mounted_laws::fixture_identity(), app.1.cx(), policy.close).await.unwrap();
    let result = mounted_laws::settle_framework_reserved_admission(&mut app.0, admission, app.1.cx()).await.unwrap();
    let receipt = mounted_settle(&mut app).await;
    assert!(!receipt.lanes.contains(&TypedOperationResultLane::Fault));
    let fragment = result.requested_effects.iter().chain(receipt.effects.iter()).find_map(|effect| match effect { Effect::ClipboardWrite { fragment } => Some(fragment), _ => None }).expect("cut publishes its copied fragment");
    assert_eq!(fragment.dsl_text.lines().count(), height as usize);
    assert!(fragment.dsl_text.starts_with(&start.to_string()));
    let packet: Value = serde_json::from_slice(fragment.pack_bytes.as_deref().expect("native clipboard packet")).unwrap();
    assert_eq!(packet["cells"].as_array().unwrap().len(), height as usize);
    assert_eq!(packet["cells"][0].as_array().unwrap().len(), width as usize);
    assert_eq!(packet["cells"][0][0].as_f64(), Some(f64::from(start)));
    let after = app.0.snapshot().unwrap();
    let bytes = XlsxEditor::encode_natural_file(&after).unwrap();
    let mut oracle: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
    let grid = oracle.worksheet_range("Calc").unwrap();
    assert_eq!(grid.get_value((0, 0)), Some(&Data::Float(0.0)));
    for row in 0..height { for col in 0..width { assert!(matches!(grid.get_value((first + row - 1, col)), None | Some(Data::Empty))); } }
    assert_eq!(oracle.worksheet_formula("Calc").unwrap().get_value((0, 0)), Some(&formula));
    mounted_history_action(&mut app, "undo").await;
    assert_eq!(app.0.snapshot().unwrap(), before);
    mounted_history_action(&mut app, "redo").await;
    assert_eq!(app.0.snapshot().unwrap(), after);
    let archive = app.0.stores.store.snapshot_pack().await.unwrap();
    let mut reopened = mounted_xlsx().await;
    mounted_load_archive(&mut reopened, &archive).await;
    assert_eq!(reopened.0.snapshot().unwrap(), after);
    mounted_history_action(&mut reopened, "undo").await;
    assert_eq!(reopened.0.snapshot().unwrap(), before);
    mounted_history_action(&mut reopened, "redo").await;
    assert_eq!(reopened.0.snapshot().unwrap(), after);
}
