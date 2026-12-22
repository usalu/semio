use semio_os_kernel::Viewport2d;
#[allow(unused_imports)]
use semio_plugin::NoConfig;
#[allow(unused_imports)]
use semio_plugin::NoConfigMutation;
#[allow(unused_imports)]
use crate::{FlowMutation, FlowSnapshot};
#[allow(unused_imports)]
use flow::FlowEvalSession;
#[allow(unused_imports)]
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
#[allow(unused_imports)]
use semio_framework_value_derive::{FromValue, ToValue};
use crate::editor::flow::commands::node_graph_viewport::*;
use crate::editor::flow::unit_tests::context::{composed_scene, dispatch, flow_app, render, settle, settle_refusal, FlowAppFixture};
use flow::neural::ColdRetire;
use semio_framework_test_fixtures::fixture_text;
use crate::editor::flow::{FlowCommand, FLOW_PLAY_BODY_MAIN};
use serde_json::{json, Value};

async fn node_graph_scene(app: &mut FlowAppFixture) -> semio_ui_declaration::ui::NodeGraphScene {
    semio_plugin::artifact_app_laws::decode_fixture_scene_with_lanes(&render(app, FLOW_PLAY_BODY_MAIN).await).expect("rendered nodeGraph scene")
}

async fn preview_off_ids(app: &mut FlowAppFixture) -> Value {
    node_graph_scene(app).await.preview_off_json.as_deref().and_then(|raw| serde_json::from_str(raw).ok()).unwrap_or(Value::Null)
}

#[semio_framework_async_macros::async_test]
async fn set_preview_off_toggles_ids_on_and_off_the_scene() {
    use crate::editor::flow::commands::set_preview_off;
    let mut app = flow_app().await;
    dispatch(&mut app, FlowCommand::SetPreviewOff(set_preview_off::SetPreviewOff { ids: vec!["slider".into()], value: true })).await;
    settle(&mut app).await;
    assert_eq!(preview_off_ids(&mut app).await, json!(["slider"]));
    dispatch(&mut app, FlowCommand::SetPreviewOff(set_preview_off::SetPreviewOff { ids: vec!["slider".into()], value: false })).await;
    settle(&mut app).await;
    assert_eq!(preview_off_ids(&mut app).await, Value::Null, "an empty preview-off set is omitted from the scene");
}

fn capacity_fixture() -> Value {
    serde_json::from_str(fixture_text!("../../../../🧪️tests/🧫️fixtures/🧮️direct-store-capacity/🔣️.json")).expect("direct-store capacity fixture")
}

async fn widget_count(app: &FlowAppFixture) -> usize {
    let scene = composed_scene(app).await;
    let count = scene.widgets.len();
    scene.retire_cold();
    count
}

#[semio_framework_async_macros::async_test]
async fn set_preview_off_admits_a_multi_selection_and_refuses_past_its_capacity_by_name() {
    use crate::editor::flow::commands::set_preview_off;
    let fixture = capacity_fixture();
    let ids: Vec<String> = serde_json::from_value(fixture["previewOffIds"].clone()).expect("preview-off ids");
    let mut app = flow_app().await;
    dispatch(&mut app, FlowCommand::SetPreviewOff(set_preview_off::SetPreviewOff { ids: ids.clone(), value: true })).await;
    settle(&mut app).await;
    assert_eq!(preview_off_ids(&mut app).await, json!(ids));
    let over = (0..fixture["overCapacityIds"].as_u64().expect("over capacity")).map(|index| format!("w{index}")).collect();
    dispatch(&mut app, FlowCommand::SetPreviewOff(set_preview_off::SetPreviewOff { ids: over, value: true })).await;
    let fault = settle_refusal(&mut app).await;
    assert_eq!(fault.code.as_str(), fixture["overCapacityFault"].as_str().expect("fault code"));
}

#[semio_framework_async_macros::async_test]
async fn duplicate_widget_is_admitted_on_a_graph_larger_than_a_handful_of_widgets() {
    use crate::editor::flow::commands::{add_widget, duplicate_widget};
    let fixture = capacity_fixture();
    let mut app = flow_app().await;
    for index in 0..fixture["addedWidgets"].as_u64().expect("added widgets") {
        dispatch(&mut app, FlowCommand::AddWidget(add_widget::AddWidget { kind: "inputNote".into(), neuron_kind: None, x: Some(40.0 * index as f64), y: Some(400.0), label: None, action: None, format: None })).await;
        settle(&mut app).await;
    }
    let before = widget_count(&app).await;
    dispatch(&mut app, FlowCommand::DuplicateWidget(duplicate_widget::DuplicateWidget { widget_id: fixture["duplicatedWidgetId"].as_str().expect("widget id").into() })).await;
    settle(&mut app).await;
    assert_eq!(widget_count(&app).await, before + 1);
}

#[semio_framework_async_macros::async_test]
async fn node_graph_viewport_moves_the_camera() {
    let mut app = flow_app().await;
    let before = node_graph_scene(&mut app).await.viewport;
    dispatch(&mut app, FlowCommand::NodeGraphViewport(NodeGraphViewport { viewport: semio_os_kernel::Viewport2d { x: 30.0, y: -12.0, zoom: 2.0 } })).await;
    settle(&mut app).await;
    let after = node_graph_scene(&mut app).await.viewport.expect("Flow main scene publishes its authored viewport");
    assert_ne!(before, Some(after), "the retained viewport publication changes the authored camera");
    assert_eq!((after.x, after.y, after.zoom), (30.0, -12.0, 2.0));
}
