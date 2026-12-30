//! 🧪️ Drawing input resolution across app and window ownership.

use super::*;

#[test]
fn drawing_input_scope_matches_fixtures() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("input-scope.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let mut view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
        for id in ["left", "right"] { view.window_instances.push(semio_plugin::ViewWindowInstance { id: id.into(), window_kind_id: "drawing-canvas".into() }); }
        view.window_id = row["window"].as_str().map(str::to_string);
        view.active_utility_id = row["projected"].as_str().map(str::to_string);
        view.active_tool_id = row["tool"].as_str().map(str::to_string);
        for (id, value) in row["selection"].as_object().unwrap() { view.active_utility_by_window_id.insert(id.clone(), value.as_str().map(str::to_string)); }
        assert_eq!(drawing_active_utility(&view), row["expected"].as_str().unwrap(), "{row}");
        std::mem::take(&mut view.active_utility_by_window_id).retire_cold();
    }
}
