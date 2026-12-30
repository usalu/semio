//! 🪟️ Worksheet pin publication through a mounted XLSX editor.

use super::*;
use semio_plugin::WindowConfigOwner;
use semio_plugin::{ViewModel, WindowMeasure};
use semio_s_artifact_stdio_xlsx_base::worksheet_pin::{config::WorksheetPinOwner, control::ACTION};

#[semio_framework_async_macros::async_test]
async fn worksheet_pin_updates_only_the_addressed_grid() {
    let source = include_str!("../../../📌️worksheet-pin/🧪️tests/🧫️fixtures/🔣️.json");
    let fixture: serde_json::Value = serde_json::from_str(source).unwrap();
    let case = &fixture["mounted"];
    let left = case["focusedGrid"].as_str().unwrap();
    let right = case["addressedGrid"].as_str().unwrap();
    let pin = format!("sheet:{}", case["pin"].as_str().unwrap());
    let mut app = mounted_xlsx().await;
    mounted_load_workbook(&mut app, case).await;
    let baseline = mounted_edits(&mut app).await;
    let mut view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    view.window_instances = serde_json::from_value(serde_json::json!([
        {"id": left, "windowKindId": WorksheetPinOwner::WINDOW_KIND_ID},
        {"id": right, "windowKindId": WorksheetPinOwner::WINDOW_KIND_ID}
    ]))
    .unwrap();
    view.focused_window_id = Some(left.into());
    view.window_id = Some(right.into());

    for choice in [pin.as_str(), "navigator"] {
        let mut meta = mounted_laws::meta("local");
        meta.view_state = Some(std::sync::Arc::new(view.clone()));
        let args = serde_json::json!({"value": choice});
        mounted_laws::dispatch_fixture_action(&mut app.0, ACTION, Some(semio_framework_value::DslValue::from(&args)), &meta, &mut mounted_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close)
            .await
            .expect("worksheet pin is admitted");
        let receipt = mounted_settle(&mut app).await;
        assert!(!receipt.lanes.contains(&TypedOperationResultLane::Fault));
        assert_eq!(mounted_edits(&mut app).await, baseline);

        let measures = app.0.window_measures(&view).await;
        for (window, expected) in [(left, "navigator"), (right, choice)] {
            let [WindowMeasure::Select { value, .. }] = measures[window].as_slice() else {
                panic!("expected the worksheet option for {window}");
            };
            assert_eq!(value, expected);
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn go_to_covered_cell_selects_its_anchor_in_the_mounted_grid() {
    use semio_plugin::kernel::Effect;
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::project_worksheet_index;
    use serde_json::json;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🔎️find/🧪️tests/🧫️fixtures/merged-navigation.json")).unwrap();
    let mut app = mounted_xlsx().await;
    let input = &fixture["mounted"];
    mounted_load_workbook_with(&mut app, &json!({"sheetCount":1}), |snapshot| {
        let path = snapshot.worksheet_part_paths()[0].clone();
        let anchor = fixture["cells"][0]["ref"].as_str().unwrap();
        let text = fixture["cells"][0]["text"].as_str().unwrap();
        let merge = fixture["range"].as_str().unwrap();
        snapshot.xml_part_mut(&path).unwrap().document = xml_document_from_text(&format!(
            r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData><row r="2"><c r="{anchor}" t="inlineStr"><is><t>{text}</t></is></c></row></sheetData><mergeCells><mergeCell ref="{merge}"/></mergeCells></worksheet>"#
        )).unwrap();
    }).await;
    let before = app.0.snapshot().unwrap();
    let sheets = project_worksheet_index(&before).unwrap();
    let (id, name) = &sheets[0];
    let mut view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let window = "worksheet-grid";
    view.window_id = Some(window.into());
    view.focused_window_id = Some(window.into());
    view.active_tool_id = Some("goToCell".into());
    view.active_window_kind_id = Some(WorksheetPinOwner::WINDOW_KIND_ID.into());
    view.window_instances = serde_json::from_value(json!([{"id":window,"windowKindId":WorksheetPinOwner::WINDOW_KIND_ID}])).unwrap();
    let mut meta = mounted_laws::meta("local");
    meta.view_state = Some(std::sync::Arc::new(view));
    let args = semio_framework_value::DslValue::from(&json!({"sheetId":id,"sheetName":name,"locale":"en","value":input["reference"]}));
    let policy = mounted_laws::fixture_mounted_policy();
    mounted_laws::dispatch_fixture_app_command(&mut app.0, "go-to-cell", Some(args), &meta, &mut mounted_laws::fixture_identity(), app.1.cx(), policy.close).await.unwrap();
    let result = mounted_settle(&mut app).await;
    assert!(!result.lanes.contains(&TypedOperationResultLane::Fault));

    let admitted = mounted_laws::dispatch_fixture_action(&mut app.0, "copy", None, &meta, &mut mounted_laws::fixture_identity(), app.1.cx(), policy.close).await.unwrap();
    let copied = mounted_laws::settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx()).await.unwrap();
    let result = mounted_settle(&mut app).await;
    let fragment = copied.requested_effects.iter().chain(result.effects.iter()).find_map(|effect| match effect {
        Effect::ClipboardWrite { fragment } => Some(fragment),
        _ => None,
    }).expect("go to publishes a copyable selection");
    assert_eq!(fragment.dsl_text, input["copied"].as_str().unwrap());
    assert_eq!(app.0.snapshot().unwrap(), before);
}
