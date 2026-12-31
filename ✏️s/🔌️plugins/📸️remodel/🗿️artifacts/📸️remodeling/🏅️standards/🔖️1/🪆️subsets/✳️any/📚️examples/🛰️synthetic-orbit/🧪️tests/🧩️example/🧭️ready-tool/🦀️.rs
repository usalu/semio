// 🧭️ The Run body of the real editor, whose app declares two run tools.

//#region 🧭️ReadyTool
use super::*;

/// 🔎️ The node keyed `key` in a projected body.
fn keyed<'a>(node: &'a serde_json::Value, key: &str) -> Option<&'a serde_json::Value> {
    if node["key"].as_str() == Some(key) {
        return Some(node);
    }
    match node {
        serde_json::Value::Object(object) => object.values().find_map(|child| keyed(child, key)),
        serde_json::Value::Array(children) => children.iter().find_map(|child| keyed(child, key)),
        _ => None,
    }
}

/// ⚖️ LAW: with no tool selected the Run body of a fresh capture with photos offers an enabled Start for the reconstruction, in
/// every mode, and a start that names no tool starts it.
#[semio_framework_async_macros::async_test]
async fn a_fresh_capture_with_photos_offers_to_start_the_reconstruction() {
    let mut app = app_with_registry().await;
    for (index, (_, bytes)) in frames().enumerate().take(2) {
        dispatch(&mut app, RemodelingCommand::ImportFramePayload(ImportFramePayload { payload: frame_payload(*bytes), name: format!("frame-{index:02}.png"), index: index as u32, total: 2 })).await;
        settle(&mut app, "the frame import").await;
    }
    for mode in [None, Some("capture"), Some("model"), Some("analyze")] {
        let view = semio_plugin::ViewModel { active_mode_id: mode.map(Into::into), ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
        let body = semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, semio_plugin::FRAMEWORK_TOOL_RUN_BODY_KEY, &view, app.1.cx()).await.expect("the Run body renders");
        let body: serde_json::Value = serde_json::from_str(&body).expect("projection parses");
        let start = keyed(&body, "framework.toolRun.ready.toolRunStart").unwrap_or_else(|| panic!("{mode:?}: the Run body offers no Start: {body}"));
        assert_ne!(start["disabled"], serde_json::Value::Bool(true), "{mode:?}: the Start is disabled: {body}");
        assert!(start.to_string().contains("reconstruction"), "{mode:?}: the Start is for the reconstruction: {start}");
    }
    let output = run_action(&mut app, semio_framework_tool_run::TOOL_RUN_START_ACTION_ID, Vec::new()).await;
    assert_eq!(output.get("toolRun").and_then(semio_plugin::DslValue::as_str), Some("spawnJob"), "a start without a tool id starts it");
    let arguments = run_arguments(&mut app).await;
    run_action(&mut app, semio_framework_tool_run::TOOL_RUN_ABORT_ACTION_ID, arguments).await;
    pump_run(&mut app, "the abort settles", |run| run.state.wire_name() == "aborted").await;
    settle(&mut app, "the aborted run").await;
    close(app);
}
//#endregion 🧭️ReadyTool
