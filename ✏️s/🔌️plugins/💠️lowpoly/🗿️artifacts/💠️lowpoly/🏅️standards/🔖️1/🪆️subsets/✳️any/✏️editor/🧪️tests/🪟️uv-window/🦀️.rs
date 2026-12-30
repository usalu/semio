//! 🪟️ Mounted ownership of two independent UV camera windows.

extern crate semio_os_kernel as protocol;
#[path = "../🧰️support/🦀️.rs"]
mod context;

use context::{act_in_view, app, LowpolyApp};
use semio_plugin::{ActionMeta, PluginApp, ViewModel, ViewWindowInstance};
use serde_json::{json, Value};

fn view(window: &str) -> ActionMeta {
    let mut meta = semio_plugin::artifact_app_laws::meta("local");
    meta.view_state = Some(std::sync::Arc::new(ViewModel {
        window_id: Some(window.into()),
        window_instances: vec![
            ViewWindowInstance { id: "lowpoly-uv".into(), window_kind_id: "lowpoly-uv".into() },
            ViewWindowInstance { id: "uv-second".into(), window_kind_id: "lowpoly-uv".into() },
        ],
        active_tool_id: Some("brush".into()),
        ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    }));
    meta
}

async fn render_window(app: &mut LowpolyApp, meta: &ActionMeta) -> String {
    let view = meta.view_state.as_ref().unwrap().clone();
    semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, "lowpoly.play.uv", &view, app.1.cx()).await.expect("UV render")
}

#[semio_framework_async_macros::async_test]
async fn sibling_uv_windows_keep_independent_camera_and_fit() {
    let mut app = app().await;
    let first = view("lowpoly-uv");
    let second = view("uv-second");
    let fixture: Value = serde_json::from_str(include_str!("../🔌️mounted/uv-window.json")).unwrap();
    let second_default = render_window(&mut app, &second).await;
    act_in_view(&mut app, "setCamera", fixture["second"].clone(), &second).await;
    let second_before = render_window(&mut app, &second).await;
    assert_ne!(second_before, second_default, "the second window records its own pan");
    act_in_view(&mut app, "setCamera", fixture["first"].clone(), &first).await;
    let first_panned = render_window(&mut app, &first).await;
    assert_eq!(render_window(&mut app, &second).await, second_before, "panning the first window leaves its sibling unchanged");
    act_in_view(&mut app, "cameraView", json!({ "view": "fitUv" }), &first).await;
    assert_ne!(render_window(&mut app, &first).await, first_panned, "fitting resets the addressed camera");
    assert_eq!(render_window(&mut app, &second).await, second_before, "fitting leaves the sibling untouched");
}


#[semio_framework_async_macros::async_test]
async fn sibling_uv_windows_keep_independent_view_settings() {
    let mut app = app().await;
    let first = view("lowpoly-uv");
    let second = view("uv-second");
    let fixture: Value = serde_json::from_str(include_str!("utility.json")).unwrap();
    let before = render_window(&mut app, &second).await;
    act_in_view(&mut app, "setUtilityParam", json!({ "key": fixture["key"], "value": fixture["value"] }), &first).await;
    let layer = fixture["sceneLayer"].as_str().unwrap();
    assert!(render_window(&mut app, &first).await.contains(layer), "the addressed window displays its checker");
    assert_eq!(render_window(&mut app, &second).await, before, "the sibling window keeps its own view settings");
}


fn measure_value(value: &Value, id: &str) -> Option<f64> {
    if value.get("id").and_then(Value::as_str) == Some(id) { return value.get("value").and_then(Value::as_f64); }
    match value {
        Value::Array(values) => values.iter().find_map(|value| measure_value(value, id)),
        Value::Object(values) => values.values().find_map(|value| measure_value(value, id)),
        _ => None,
    }
}

async fn measured(app: &mut LowpolyApp, meta: &ActionMeta, id: &str) -> f64 {
    let view = meta.view_state.as_ref().unwrap();
    let measures = app.window_measures(view).await;
    let pane = measures.get(view.window_id.as_ref().unwrap()).expect("addressed window measures");
    measure_value(&serde_json::to_value(pane).unwrap(), id).expect("measure value")
}

#[semio_framework_async_macros::async_test]
async fn uv_utility_sliders_are_local_and_authoring_options_are_shared() {
    let mut app = app().await;
    let first = view("lowpoly-uv");
    let second = view("uv-second");
    let fixture: Value = serde_json::from_str(include_str!("utility.json")).unwrap();
    act_in_view(&mut app, "setUtilityParam", json!({ "key": fixture["sliderKey"], "value": fixture["sliderValue"] }), &first).await;
    assert_eq!(measured(&mut app, &first, "lowpoly-measure-uv-move-u").await, fixture["sliderValue"].as_f64().unwrap());
    assert_eq!(measured(&mut app, &second, "lowpoly-measure-uv-move-u").await, 0.0);
    act_in_view(&mut app, "setUtilityParam", json!({ "key": fixture["authorKey"], "value": fixture["authorValue"] }), &first).await;
    for pane in [&first, &second] { assert_eq!(measured(&mut app, pane, "lowpoly-measure-uv-margin").await, fixture["authorValue"].as_f64().unwrap()); }
}


#[semio_framework_async_macros::async_test]
async fn applying_uv_transform_resets_only_the_originating_pane() {
    let mut app = app().await;
    let first = view("lowpoly-uv");
    let second = view("uv-second");
    let fixture: Value = serde_json::from_str(include_str!("utility.json")).unwrap();
    for (pane, value) in [(&first, &fixture["sliderValue"]), (&second, &fixture["otherSliderValue"])] {
        act_in_view(&mut app, "setUtilityParam", json!({ "key": fixture["sliderKey"], "value": value }), pane).await;
    }
    let targets = json!([{ "granularity": "face", "id": fixture["faceId"] }]);
    act_in_view(&mut app, "interactionSelect", json!({ "domainId": "mesh", "targets": targets.to_string(), "merge": "replace", "method": "pick" }), &context::action_meta()).await;
    semio_plugin::artifact_app_laws::dispatch_fixture_app_command(&mut app.0, "transformUv", Some(semio_framework_value::DslValue::from(&json!({}))), &first, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("transform command");
    context::settle(&mut app, "transformUv").await;
    assert_eq!(measured(&mut app, &first, "lowpoly-measure-uv-move-u").await, 0.0);
    assert_eq!(measured(&mut app, &second, "lowpoly-measure-uv-move-u").await, fixture["otherSliderValue"].as_f64().unwrap());
}
