//! 📋️ Verifies the neutral paste workload through the mounted clipboard and Store routes.

use super::{mounted_history_action, mounted_laws, mounted_load_workbook_with, mounted_settle, mounted_xlsx, MountedXlsx, XlsxEditor, XlsxSheet, XlsxWorkbook, ArtifactEditor as _};
use calamine::Reader;
use semio_plugin::{kernel::ClipboardFragment, MediaClass, MediaForm, MediaType};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{
    construction::build_minimal_xlsx, snapshot::{XlsxCell, XlsxCellValue},
};
use serde_json::{json, Value};
use std::time::Instant;

async fn dispatch_text_paste(app: &mut MountedXlsx, text: String, first: u32) -> std::time::Duration {
    let fragment = ClipboardFragment {
        schema: "text/plain".into(), media_type: MediaType { class: MediaClass::Data, form: MediaForm::Value },
        dsl_text: text, pack_bytes: None, source_app: "system".into(), label: "Paste workload".into(),
    };
    let args = semio_framework_value::DslValue::from(&json!({"fragment":fragment,"anchor":"original","position":[0,first,0]}));
    let policy = mounted_laws::fixture_mounted_policy();
    let started = Instant::now();
    let admission = mounted_laws::dispatch_fixture_action(&mut app.0, "paste", Some(args), &mounted_laws::meta("local"), &mut mounted_laws::fixture_identity(), app.1.cx(), policy.close).await.expect("mounted system paste");
    mounted_laws::settle_framework_reserved_admission(&mut app.0, admission, app.1.cx()).await.expect("mounted paste publication");
    let finished = mounted_settle(app).await;
    assert!(!finished.lanes.contains(&super::TypedOperationResultLane::Fault));
    started.elapsed()

}

async fn paste_workload(vacant: bool, rows: &str) {
    let fixture: Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/📋️paste-workload/🔣️.json")).unwrap();
    let first = fixture["firstRow"].as_u64().unwrap() as u32;
    let height = fixture[rows].as_u64().unwrap() as u32;
    let columns = fixture["columns"].as_array().unwrap();
    let width = columns.len() as u32;
    let original = fixture["originalStart"].as_u64().unwrap() as u32;
    let replacement = fixture["replacementStart"].as_u64().unwrap() as u32;
    let expected_sum = (replacement..replacement + height * width).sum::<u32>();
    let formula = format!("SUM({}{first}:{}{})", columns[0].as_str().unwrap(), columns.last().unwrap().as_str().unwrap(), first + height - 1);
    let initial_sum = if vacant { 0 } else { (original..original + height * width).sum::<u32>() };
    let cell = |row, col, value| XlsxCell { row, col, value };
    let mut cells = vec![cell(1, 0, XlsxCellValue::Formula { expr: formula.clone(), cached: Some(Box::new(XlsxCellValue::Number(initial_sum.into()))) })];
    if !vacant {
        cells.extend((0..height).flat_map(|row| (0..width).map(move |col| cell(first + row, col, XlsxCellValue::Number((original + row * width + col).into())))));
    }
    let books = XlsxWorkbook { sheets: vec![XlsxSheet { name: "Calc".into(), cells }], ..Default::default() };
    let mut app = mounted_xlsx().await;
    mounted_load_workbook_with(&mut app, &json!({"sheetCount":1}), |snapshot| *snapshot = build_minimal_xlsx(books)).await;
    let before = app.0.snapshot().unwrap();
    let text = (0..height).map(|row| (0..width).map(|col| (replacement + row * width + col).to_string()).collect::<Vec<_>>().join("\t")).collect::<Vec<_>>().join("\n");
    let paste_elapsed = dispatch_text_paste(&mut app, text, first).await;
    let after = app.0.snapshot().unwrap();
    let bytes = XlsxEditor::encode_natural_file(&after).unwrap();
    let mut workbook = calamine::open_workbook_from_rs::<calamine::Xlsx<_>, _>(std::io::Cursor::new(bytes)).unwrap();
    let values = workbook.worksheet_range("Calc").unwrap();
    assert_eq!(values.get_value((0, 0)), Some(&calamine::Data::Float(expected_sum.into())));
    for row in 0..height {
        for col in 0..width {
            assert_eq!(values.get_value((first + row - 1, col)), Some(&calamine::Data::Float((replacement + row * width + col).into())), "pasted cell at {row},{col}");
        }
    }
    assert_eq!(workbook.worksheet_formula("Calc").unwrap().get_value((0, 0)), Some(&formula));
    let started = Instant::now();
    mounted_history_action(&mut app, "undo").await;
    let undo_elapsed = started.elapsed();
    assert_eq!(app.0.snapshot().unwrap(), before);
    let started = Instant::now();
    mounted_history_action(&mut app, "redo").await;
    let redo_elapsed = started.elapsed();
    assert_eq!(app.0.snapshot().unwrap(), after);
    println!("{} pasted cells, vacant={vacant}: dispatch and settle {paste_elapsed:?}, undo {undo_elapsed:?}, redo {redo_elapsed:?}", height * width);
    if rows == "expandedRows" {
        let archive = app.0.stores.store.snapshot_pack().await.expect("archive published paste");
        let mut reopened = mounted_xlsx().await;
        mounted_laws::load_document(&mut reopened.0, &archive, &mut mounted_laws::fixture_identity(), reopened.1.cx()).await.expect("reopen published paste");
        assert_eq!(reopened.0.snapshot().unwrap(), after);
        mounted_history_action(&mut reopened, "undo").await;
        assert_eq!(reopened.0.snapshot().unwrap(), before);
        mounted_history_action(&mut reopened, "redo").await;
        assert_eq!(reopened.0.snapshot().unwrap(), after);
    }
}

#[semio_framework_async_macros::async_test]
async fn mounted_paste_workload_replaces_existing_numeric_cells() { paste_workload(false, "rows").await; }

#[semio_framework_async_macros::async_test]
async fn mounted_paste_workload_creates_vacant_numeric_cells() { paste_workload(true, "rows").await; }

#[semio_framework_async_macros::async_test]
async fn mounted_paste_workload_replaces_expanded_numeric_cells() { paste_workload(false, "expandedRows").await; }

#[semio_framework_async_macros::async_test]
async fn mounted_paste_workload_creates_expanded_numeric_cells() { paste_workload(true, "expandedRows").await; }

#[semio_framework_async_macros::async_test]
async fn mounted_paste_replaces_numeric_cells_at_clipboard_capacity() { paste_workload(false, "capacityRows").await; }

#[semio_framework_async_macros::async_test]
async fn mounted_paste_creates_numeric_cells_at_clipboard_capacity() { paste_workload(true, "capacityRows").await; }

async fn literal_paste_workload(rows: &str) {
    let fixture: Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/📋️paste-workload/🔣️.json")).unwrap();
    let first = fixture["firstRow"].as_u64().unwrap() as u32;
    let height = fixture[rows].as_u64().unwrap() as u32;
    let columns = fixture["columns"].as_array().unwrap();
    let width = columns.len() as u32;
    let prefix = fixture["replacementTextPrefix"].as_str().unwrap();
    let formula = format!("COUNTIF({}{first}:{}{},\"{prefix}*\")", columns[0].as_str().unwrap(), columns.last().unwrap().as_str().unwrap(), first + height - 1);
    let mut cells = vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::Formula { expr: formula.clone(), cached: Some(Box::new(XlsxCellValue::Number(0.0))) } }];
    let original = (0..height * width).map(|index| format!("Original {index}")).collect();
    cells.extend((0..height).flat_map(|row| (0..width).map(move |col| XlsxCell {
        row: first + row, col, value: XlsxCellValue::SharedString((row * width + col) as usize),
    })));
    let workbook = XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "Calc".into(), cells }], shared_strings: original };
    let mut app = mounted_xlsx().await;
    mounted_load_workbook_with(&mut app, &json!({"sheetCount":1}), |snapshot| *snapshot = build_minimal_xlsx(workbook)).await;
    let before = app.0.snapshot().unwrap();
    let value = |row, col| format!("{prefix}{}", row * width + col);
    let text = (0..height).map(|row| (0..width).map(|col| value(row, col)).collect::<Vec<_>>().join("\t")).collect::<Vec<_>>().join("\n");
    let elapsed = dispatch_text_paste(&mut app, text, first).await;
    println!("{} replaced shared-string cells: dispatch and settle {elapsed:?}", height * width);
    let after = app.0.snapshot().unwrap();
    let bytes = XlsxEditor::encode_natural_file(&after).unwrap();
    let mut oracle: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
    let grid = oracle.worksheet_range("Calc").unwrap();
    assert_eq!(grid.get_value((0, 0)), Some(&calamine::Data::Float(f64::from(height * width))));
    assert_eq!(oracle.worksheet_formula("Calc").unwrap().get_value((0, 0)), Some(&formula));
    for row in 0..height {
        for col in 0..width {
            assert_eq!(grid.get_value((first + row - 1, col)), Some(&calamine::Data::String(value(row, col))));
        }
    }
    mounted_history_action(&mut app, "undo").await;
    assert_eq!(app.0.snapshot().unwrap(), before);
    mounted_history_action(&mut app, "redo").await;
    assert_eq!(app.0.snapshot().unwrap(), after);
    let archive = app.0.stores.store.snapshot_pack().await.expect("archive published literal paste");
    let mut reopened = mounted_xlsx().await;
    let reopen_started = Instant::now();
    super::mounted_load_archive(&mut reopened, &archive).await;
    println!("{} shared-string cells: archive reopened in {:?}", height * width, reopen_started.elapsed());
    assert_eq!(reopened.0.snapshot().unwrap(), after);
    mounted_history_action(&mut reopened, "undo").await;
    assert_eq!(reopened.0.snapshot().unwrap(), before);
    mounted_history_action(&mut reopened, "redo").await;
    assert_eq!(reopened.0.snapshot().unwrap(), after);
}

#[semio_framework_async_macros::async_test]
async fn mounted_paste_replaces_shared_text_with_typed_literals() { literal_paste_workload("expandedRows").await; }

#[semio_framework_async_macros::async_test]
async fn mounted_paste_replaces_shared_text_at_clipboard_capacity() { literal_paste_workload("capacityRows").await; }

#[semio_framework_async_macros::async_test]
async fn mounted_numeric_batch_publishes_all_replacements_and_undoes_as_one_edit() {
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{
        cell_address::xlsx_worksheet_address, set_numeric_cells::{NumericCellLexeme, SetNumericCells}, XlsxMutation,
    };

    let fixture: Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/📋️paste-workload/🔣️.json")).unwrap();
    let first = fixture["firstRow"].as_u64().unwrap() as u32;
    let original = fixture["originalStart"].as_u64().unwrap() as u32;
    let replacement = fixture["replacementStart"].as_u64().unwrap() as u32;
    let columns = fixture["columns"].as_array().unwrap().len() as u32;
    let numbers = (0..columns).map(|column| XlsxCell {
        row: first, col: column, value: XlsxCellValue::Number((original + column).into()),
    }).collect();
    let mut app = mounted_xlsx().await;
    mounted_load_workbook_with(&mut app, &json!({"sheetCount":1}), |snapshot| {
        *snapshot = build_minimal_xlsx(XlsxWorkbook { date_1904: false,
            sheets: vec![XlsxSheet { name: "Calc".into(), cells: numbers }],
            shared_strings: Vec::new(),
        });
    }).await;
    let before = app.0.snapshot().unwrap();
    let cells = (0..columns).map(|column| NumericCellLexeme {
        row: first, column, lexeme: (replacement + column).to_string(),
    }).collect();
    let worksheet = xlsx_worksheet_address(&before, "Calc").unwrap();
    super::publish::publish_mutation(&mut app.0.stores.store, &mut app.1, XlsxMutation::SetNumericCells(SetNumericCells { worksheet, cells }));
    let after = app.0.snapshot().unwrap();
    let bytes = XlsxEditor::encode_natural_file(&after).unwrap();
    let mut book = calamine::open_workbook_from_rs::<calamine::Xlsx<_>, _>(std::io::Cursor::new(bytes)).unwrap();
    let grid = book.worksheet_range("Calc").unwrap();
    for column in 0..columns {
        assert_eq!(grid.get_value((first - 1, column)), Some(&calamine::Data::Float((replacement + column).into())));
    }
    mounted_history_action(&mut app, "undo").await;
    assert_eq!(app.0.snapshot().unwrap(), before);
    mounted_history_action(&mut app, "redo").await;
    assert_eq!(app.0.snapshot().unwrap(), after);
}
