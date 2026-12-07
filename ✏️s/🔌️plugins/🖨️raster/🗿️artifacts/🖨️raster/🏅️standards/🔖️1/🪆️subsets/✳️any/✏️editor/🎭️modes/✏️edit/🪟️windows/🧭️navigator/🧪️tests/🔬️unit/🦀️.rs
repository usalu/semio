use super::*;

#[semio_framework_async_macros::async_test]
async fn definition_declares_the_paint2d_surface_and_body_key() {
    let definition = definition();
    assert_eq!(definition.body_key, RASTER_PLAY_BODY_NAVIGATOR);
    assert!(matches!(definition.surface_kind, SurfaceKind::Paint2d));
}

#[test]
fn navigator_links_focused_base_then_stable_composite() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../fixture.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
        view.window_instances = fixture["windows"].as_array().unwrap().iter().map(|row| semio_plugin::ViewWindowInstance { id: row[0].as_str().unwrap().into(), window_kind_id: row[1].as_str().unwrap().into() }).collect();
        view.focused_window_id = case["focus"].as_str().map(str::to_string);
        if case["base"].as_bool().unwrap() { view.window_instances.push(semio_plugin::ViewWindowInstance { id: "raster-composite".into(), window_kind_id: "raster-composite".into() }); }
        if let Some(closed) = case["closed"].as_array() {
            view.window_instances.retain(|window| !closed.iter().any(|id| id.as_str() == Some(window.id.as_str())));
        }
        assert_eq!(linked_composite(&view), case["expected"].as_str());
    }
}
