use semio_plugin::Effect;
#[allow(unused_imports)]
use crate::{editor::shooting::config::ShootingConfig, editor::shooting::config::ShootingConfigMutation};
#[allow(unused_imports)]
use crate::editor::shooting::ui_helpers_and_io::ShootingDispatchCtx;
#[allow(unused_imports)]
use crate::standards::v1::subsets::any::schema::mutations::ShootingMutation;
#[allow(unused_imports)]
use crate::standards::v1::subsets::any::io::text::snapshot::shooting_icon_render_request_json;
#[allow(unused_imports)]
use crate::{ShootingShot, ShootingSnapshot};
#[allow(unused_imports)]
use semio_plugin::{ArtifactView, ConfigView, DslValue, Emit, Fault, FaultCode, FaultOrigin, IconRenderExportItem};
#[allow(unused_imports)]
use semio_framework_value_derive::{FromValue, ToValue};
use crate::editor::shooting::commands::export::*;
use crate::editor::shooting::unit_tests::context::{dispatch, shooting_app};
use crate::editor::shooting::{ShootingCommand, ShootingPlayApp};
use semio_plugin::ArtifactEditor;

#[semio_framework_async_macros::async_test]
async fn export_active_shot_produces_one_icon_render_item() {
    let mut app = shooting_app().await;
    let result = dispatch(&mut app, ShootingCommand::ExportActiveShot(export_active_shot::ExportActiveShot {})).await;
    assert_eq!(result.requested_effects.len(), 1);
    match &result.requested_effects[0] {
        Effect::IconRenderExport { items } => {
            assert_eq!(items.len(), 1);
            assert_eq!(items[0].filename, "Overview SVG.svg");
        }
        other => panic!("expected IconRenderExport, got {other:?}"),
    }
}

#[semio_framework_async_macros::async_test]
async fn export_all_shots_produces_one_item_per_shot() {
    let mut app = shooting_app().await;
    let result = dispatch(&mut app, ShootingCommand::ExportAllShots(export_all_shots::ExportAllShots {})).await;
    match &result.requested_effects[0] {
        Effect::IconRenderExport { items } => assert_eq!(items.len(), 2),
        other => panic!("expected IconRenderExport, got {other:?}"),
    }
}

#[semio_framework_async_macros::async_test]
async fn sheet_and_clipboard_exports_match_the_shared_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🧫️export-deliveries/🔣️.json")).unwrap();
    for case in fixture.as_array().unwrap() {
        let mut app = shooting_app().await;
        let command = ShootingPlayApp::command_from_action(case["command"].as_str().unwrap(), &mut None, &mut None).unwrap();
        let result = dispatch(&mut app, command).await;
        let Effect::IconRenderExport { items } = &result.requested_effects[0] else { panic!("expected IconRenderExport") };
        let actual: Vec<serde_json::Value> = items
            .iter()
            .map(|item| {
                let request = semio_framework_pack_json::to_json_string(&item.request);
                let request: serde_json::Value = serde_json::from_str(&request).unwrap();
                serde_json::json!({ "filename": item.filename, "format": request["format"], "delivery": request["delivery"] })
            })
            .collect();
        assert_eq!(serde_json::Value::Array(actual), case["items"], "{}", case["command"]);
    }
}

#[test]
fn export_file_names_follow_the_shared_fixture() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🧫️export-file-names/🔣️.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let shots: Vec<(&str, &str, &str)> = case["shots"].as_array().unwrap().iter().map(|shot| (shot[0].as_str().unwrap(), shot[1].as_str().unwrap(), shot[2].as_str().unwrap())).collect();
        let expected: Vec<&str> = case["files"].as_array().unwrap().iter().map(|file| file.as_str().unwrap()).collect();
        assert_eq!(export_file_names(&shots), expected, "{}", case["case"]);
    }
}

#[test]
fn export_file_names_stay_short_and_valid_for_long_labels() {
    let label = "é".repeat(200);
    let names = export_file_names(&[(&label, "a", "svg"), (&label, "b", "svg")]);
    assert_eq!(names, [format!("{}.svg", "é".repeat(60)), format!("{} 2.svg", "é".repeat(60))]);
}

#[test]
fn export_active_shot_emits_an_explicit_empty_source_selection_without_assets() {
    let mut snapshot = crate::standards::v1::subsets::any::io::text::snapshot::default_snapshot();
    snapshot.assets.clear();
    snapshot.shots[0].sources = Some(vec![]);
    snapshot.active_shot_id = snapshot.shots[0].id.clone();
    let history = semio_plugin::HistoryView::empty();
    let config = ShootingConfig::default();
    let result = export_active_shot::handle(
        &export_active_shot::ExportActiveShot {}, &ArtifactView::new(&snapshot, &history),
        &ConfigView { snapshot: &config, window: None }, &mut ShootingDispatchCtx::default(),
    ).expect("blank assembly can be exported");
    let [Effect::IconRenderExport { items }] = result.effects.as_slice() else { panic!("IconRenderExport") };
    assert_eq!(items.len(), 1);
    let request: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&items[0].request)).expect("render request");
    assert_eq!(request["sources"], serde_json::json!([]));
    assert!(request.get("assetUrl").is_none());
}

#[test]
fn export_all_rejects_an_unrenderable_shot_before_emitting_any_delivery() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🧫️export-unresolved-sources/🔣️.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let mut snapshot = crate::standards::v1::subsets::any::io::text::snapshot::default_snapshot();
        snapshot.assets.clear();
        let empty = case["emptyShotIndex"].as_u64().unwrap() as usize;
        let inherited = case["inheritedShotIndex"].as_u64().unwrap() as usize;
        snapshot.shots[empty].sources = Some(vec![]);
        snapshot.shots[inherited].sources = None;
        snapshot.shots[inherited].label = "Unresolved elevation".into();
        let history = semio_plugin::HistoryView::empty();
        let config = ShootingConfig::default();
        for delivery in [super::Delivery::Files, super::Delivery::Sheets, super::Delivery::Drawings] {
            let error = match super::export(true, delivery, &ArtifactView::new(&snapshot, &history), &ConfigView { snapshot: &config, window: None }) {
                Err(error) => error,
                Ok(_) => panic!("must not emit a partial export"),
            };
            assert!(error.message.contains("Unresolved elevation"));
            assert!(error.message.contains(case["message"].as_str().unwrap()));
        }
    }
}
