//! 🪟️ Model-window camera ownership and explicit projection source.

extern crate semio_os_kernel as protocol;
#[path = "../🧰️support/🦀️.rs"]
mod context;

use context::{act_in_view, app, LowpolyApp};
use semio_plugin::{ActionMeta, PluginApp, ViewModel, ViewWindowInstance, WindowMeasure};
use serde_json::{json, Value};

fn fixture() -> Value { serde_json::from_str(include_str!("fixture.json")).unwrap() }

fn view(window: &str) -> ActionMeta {
    let mut meta = semio_plugin::artifact_app_laws::meta("local");
    meta.view_state = Some(std::sync::Arc::new(ViewModel {
        window_id: Some(window.into()),
        window_instances: vec![
            ViewWindowInstance { id: "lowpoly-main".into(), window_kind_id: "lowpoly-main".into() },
            ViewWindowInstance { id: "model-second".into(), window_kind_id: "lowpoly-main".into() },
            ViewWindowInstance { id: "lowpoly-uv".into(), window_kind_id: "lowpoly-uv".into() },
        ],
        ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    }));
    meta
}

async fn render_model(app: &mut LowpolyApp, meta: &ActionMeta) -> String {
    let view = meta.view_state.as_ref().unwrap().clone();
    semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, "lowpoly.play.main", &view, app.1.cx()).await.expect("model render")
}

async fn camera(app: &mut LowpolyApp, pane: &str, pose: &Value) {
    act_in_view(app, "setCamera", json!({ "position": pose["position"], "target": pose["target"], "fov": pose["fov"] }), &view(pane)).await;
}

#[semio_framework_async_macros::async_test]
async fn sibling_model_windows_keep_independent_cameras() {
    let mut app = app().await;
    let fixture = fixture();
    let first = view("lowpoly-main");
    let second = view("model-second");
    camera(&mut app, "model-second", &fixture["second"]).await;
    let second_before = render_model(&mut app, &second).await;
    camera(&mut app, "lowpoly-main", &fixture["first"]).await;
    let first_before = render_model(&mut app, &first).await;
    assert_eq!(render_model(&mut app, &second).await, second_before);
    act_in_view(&mut app, "cameraView", json!({ "view": "front" }), &first).await;
    assert_ne!(render_model(&mut app, &first).await, first_before);
    assert_eq!(render_model(&mut app, &second).await, second_before);
}

#[semio_framework_async_macros::async_test]
async fn uv_projection_uses_the_explicit_model_window() {
    let mut app = app().await;
    let fixture = fixture();
    camera(&mut app, "lowpoly-main", &fixture["first"]).await;
    camera(&mut app, "model-second", &fixture["second"]).await;
    let uv = view("lowpoly-uv");
    let targets = json!([{ "granularity": "face", "id": fixture["faceId"] }]);
    act_in_view(&mut app, "interactionSelect", json!({ "domainId": "mesh", "targets": targets.to_string(), "merge": "replace", "method": "pick" }), &view("lowpoly-main")).await;
    let mut projected = Vec::new();
    for id in ["lowpoly-main", "model-second"] {
        let args = semio_framework_value::DslValue::from(&json!({ "kind": "view", "modelWindowId": id }));
        semio_plugin::artifact_app_laws::dispatch_fixture_app_command(&mut app.0, "projectUv", Some(args), &uv, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("projection command");
        context::settle(&mut app, "projectUv").await;
        projected.push(app.0.snapshot().unwrap().objects[0].mesh_state.clone());
        act_in_view(&mut app, "undo", json!({}), &uv).await;
    }
    assert_ne!(projected[0], projected[1], "each projection uses its named model camera");
}


#[semio_framework_async_macros::async_test]
async fn uv_projection_controls_choose_the_exact_model_source() {
    let mut app = app().await;
    let uv = view("lowpoly-uv");
    act_in_view(&mut app, "setUtilityParam", json!({ "key": "uvModelWindowId", "value": "model-second" }), &uv).await;
    let measures = app.window_measures(uv.view_state.as_ref().unwrap()).await;
    let pane = measures.get("lowpoly-uv").expect("UV measures");
    let children = pane.iter().find_map(|measure| match measure { WindowMeasure::Group { id, children, .. } if id == "lowpoly-measure-uv-projection" => Some(children), _ => None }).unwrap();
    assert!(children.iter().any(|measure| matches!(measure, WindowMeasure::Select { id, value, .. } if id == "lowpoly-measure-uv-model-source" && value == "model-second")));
    let args = children.iter().find_map(|measure| match measure { WindowMeasure::Toggle { id, on_change, .. } if id == "lowpoly-measure-uv-project-camera" => on_change.args.as_ref(), _ => None }).unwrap();
    assert!(args.as_object().unwrap().iter().any(|(key, value)| key == "modelWindowId" && value.as_str() == Some("model-second")));
}
