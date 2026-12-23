use super::*;
use semio_plugin::ViewWindowInstance;
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("🗃️markers.json")).expect("fixture")
}

fn marker(value: &Value) -> Marker {
    let point = |value: &Value| [value[0].as_f64().expect("x"), value[1].as_f64().expect("y")];
    Marker { view: value["view"].as_str().expect("view").into(), name: value["name"].as_str().expect("name").into(), start: point(&value["start"]), end: point(&value["end"]) }
}

#[semio_framework_async_macros::async_test]
async fn a_pick_names_the_marker_within_reach() {
    let fixture = fixture();
    let markers = [marker(&fixture["marker"])];
    for case in fixture["picks"].as_array().expect("picks") {
        let at = [case["at"][0].as_f64().expect("x"), case["at"][1].as_f64().expect("y")];
        assert_eq!(marker_at(&markers, at, case["tolerance"].as_f64().expect("tolerance")), case["view"].as_str(), "{case}");
    }
}

#[semio_framework_async_macros::async_test]
async fn a_view_opens_in_the_window_of_its_kind() {
    let fixture = fixture();
    let windows: Vec<ViewWindowInstance> = fixture["windows"].as_array().expect("windows").iter().map(|window| ViewWindowInstance { id: window["id"].as_str().expect("id").into(), window_kind_id: window["kind"].as_str().expect("kind").into() }).collect();
    for case in fixture["opens"].as_array().expect("opens") {
        let view = ViewModel { window_id: case["addressed"].as_str().map(str::to_string), window_instances: windows.clone(), ..ViewModel::new(semio_plugin::Locale::En, semio_ui_locale::Terminology::Native) };
        let kind = match case["kind"].as_str().expect("kind") {
            "section" => ViewKind::Section,
            "elevation" => ViewKind::Elevation,
            "plan" => ViewKind::Plan,
            _ => ViewKind::Perspective,
        };
        assert_eq!(window_of(&view, kind), case["window"].as_str(), "{case}");
        assert_eq!(matches!(open_effect(&view, kind, "v-a"), Effect::OpenWindow { .. }), window_kind_of(kind).is_some(), "{case}");
    }
}
