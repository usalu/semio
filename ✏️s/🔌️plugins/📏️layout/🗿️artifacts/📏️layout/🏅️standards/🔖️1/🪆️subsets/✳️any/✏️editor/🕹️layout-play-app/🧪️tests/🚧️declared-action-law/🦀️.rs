use super::*;

/// 🚧️ No declared action of the layout editor leads nowhere.
#[semio_framework_async_macros::async_test]
async fn every_declared_action_has_a_handler() {
    semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::EditorApp<LayoutPlayApp>>(crate::create_layout_app).await;
}

#[test]
fn canvas_input_tracks_each_window_even_after_an_explicit_clear() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("canvas-mode.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let mut view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::De, semio_ui_locale::Terminology::Native);
        view.window_id = row["window"].as_str().map(str::to_owned);
        view.active_tool_id = row["tool"].as_str().map(str::to_owned);
        view.active_utility_id = row["projected"].as_str().map(str::to_owned);
        view.active_utility_by_window_id.insert("left".into(), Some("pan".into()));
        view.active_utility_by_window_id.insert("right".into(), None);
        assert_eq!(canvas_mode(&view), row["expected"].as_str().unwrap());
    }
}
