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
