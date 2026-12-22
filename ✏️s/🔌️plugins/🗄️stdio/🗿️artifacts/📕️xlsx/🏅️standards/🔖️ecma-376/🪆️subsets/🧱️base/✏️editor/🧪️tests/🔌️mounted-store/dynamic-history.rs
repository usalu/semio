//! ↩️ Undo and redo of an automatically spilled dynamic array through the mounted Store.
use super::*;
use calamine::{Data, Reader};

fn check_saved(snapshot: &XlsxSnapshot, sheet: &str, fixture: &serde_json::Value, present: bool) {
    assert_eq!(snapshot.xml_part(fixture["metadataPart"].as_str().unwrap()).is_some(), present);
    let bytes = XlsxEditor::encode_natural_file(snapshot).unwrap();
    let mut reader: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
    assert_eq!(reader.worksheet_formula(sheet).unwrap().used_cells().count(), usize::from(present));
    let values = reader.worksheet_range(sheet).unwrap();
    for (row, cells) in fixture["values"].as_array().unwrap().iter().enumerate() {
        for (column, expected) in cells.as_array().unwrap().iter().enumerate() {
            let expected = if present { Data::Float(expected.as_f64().unwrap()) } else { Data::Empty };
            assert_eq!(values.get_value((row as u32, column as u32)).unwrap_or(&Data::Empty), &expected);
        }
    }
}

/// ↩️ Undo removes the spill and the metadata parts it created; redo and a reopened history restore both.
#[semio_framework_async_macros::async_test]
async fn mounted_dynamic_array_creation_undoes_and_redoes_with_metadata() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/↩️dynamic-array-history.json")).unwrap();
    let mut app = mounted_xlsx().await;
    mounted_load_workbook_with(&mut app, &fixture, |_| {}).await;
    let before = app.0.snapshot().unwrap();
    let sheet = before.project_workbook().unwrap().sheets[0].name.clone();
    let row = u32::try_from(fixture["anchor"]["row"].as_u64().unwrap()).unwrap();
    let column = u32::try_from(fixture["anchor"]["column"].as_u64().unwrap()).unwrap();
    let vacancy = xlsx_cell_vacancy_address(&before, &sheet, row, column).unwrap();
    let edits = mounted_edits(&mut app).await;
    mounted_dispatch(&mut app, "set-cell", serde_json::json!({
        "sheetName": sheet, "row": row, "column": column, "revision": vacancy.worksheet.revision,
        "value": fixture["formula"], "locale": "en",
    })).await;
    assert!(!mounted_settle(&mut app).await.lanes.contains(&TypedOperationResultLane::Fault));
    let after = app.0.snapshot().unwrap();
    let committed = mounted_edits(&mut app).await;
    assert!(committed > edits);
    check_saved(&after, &sheet, &fixture, true);
    for phase in fixture["history"].as_array().unwrap() {
        let verb = phase["verb"].as_str().unwrap();
        let present = phase["present"].as_bool().unwrap();
        mounted_history_action(&mut app, verb).await;
        let current = app.0.snapshot().unwrap();
        assert_eq!(&current, if present { &after } else { &before }, "snapshot after {verb}");
        assert_eq!(mounted_edits(&mut app).await, if present { committed } else { edits });
        check_saved(&current, &sheet, &fixture, present);
    }
    let archive = app.0.stores.store.snapshot_pack().await.unwrap();
    let mut reopened = mounted_xlsx().await;
    mounted_laws::load_document(&mut reopened.0, &archive, &mut mounted_laws::fixture_identity(), reopened.1.cx()).await.unwrap();
    mounted_history_action(&mut reopened, "undo").await;
    assert_eq!(reopened.0.snapshot().unwrap(), before);
    mounted_history_action(&mut reopened, "redo").await;
    assert_eq!(reopened.0.snapshot().unwrap(), after);
}
