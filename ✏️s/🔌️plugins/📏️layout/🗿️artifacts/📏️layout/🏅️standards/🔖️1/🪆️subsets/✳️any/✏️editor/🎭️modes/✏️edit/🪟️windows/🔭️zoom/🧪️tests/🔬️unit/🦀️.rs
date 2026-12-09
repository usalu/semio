//! 🔭️ Window-scoped zoom and routing laws, driven by the neutral fixture that the independent oracle recomputes.

use semio_framework_test_fixtures::fixture_text;
use semio_plugin::{ViewModel, ViewWindowInstance, WindowConfigOwner};
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::config::*;
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::config_record::LayoutFraming;
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::preview::{config::LayoutPreviewWindowConfig, LAYOUT_PLAY_WINDOW_PREVIEW};
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::zoom;
use semio_s_artifact_layout_layout_model::LayoutCamera;

fn fixture() -> serde_json::Value {
    serde_json::from_str(fixture_text!("../../../../../🎭️modes/✏️edit/🪟️windows/🔭️zoom/🧪️tests/🔬️unit/🔣️.json")).unwrap()
}

fn document() -> semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot {
    semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document()
}

fn view() -> ViewModel {
    ViewModel {
        window_instances: vec![
            ViewWindowInstance { id: "layout-left".into(), window_kind_id: LayoutBlueprintWindowConfigOwner::WINDOW_KIND_ID.into() },
            ViewWindowInstance { id: "layout-preview".into(), window_kind_id: LAYOUT_PLAY_WINDOW_PREVIEW.into() },
        ],
        ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    }
}

fn close(left: f64, right: f64) -> bool {
    (left - right).abs() < 1e-9
}

fn selection(row: &serde_json::Value) -> Vec<String> {
    row["selection"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().into()).collect()
}

#[test]
fn zoom_actions_request_the_exact_world_bounds_with_the_next_revision() {
    let fixture = fixture();
    let doc = document();
    for row in fixture["framingCases"].as_array().unwrap() {
        let page = row["page"].as_str().unwrap();
        let revision = row["expected"]["revision"].as_u64().unwrap() as u32;
        let framing = match row["kind"].as_str().unwrap() {
            "page" => zoom::zoom_to_page(&doc, page, revision),
            _ => zoom::zoom_to_selection(&doc, page, &selection(row), revision),
        }
        .unwrap();
        let expected = &row["expected"];
        let bounds: Vec<f64> = expected["bounds"].as_array().unwrap().iter().map(|value| value.as_f64().unwrap()).collect();
        assert_eq!(framing.revision as u64, expected["revision"].as_u64().unwrap(), "{}", row["name"]);
        assert_eq!([framing.min_x, framing.min_y, framing.max_x, framing.max_y].to_vec(), bounds, "{}", row["name"]);
        assert!(close(framing.padding, expected["padding"].as_f64().unwrap()), "{}", row["name"]);
        assert!(framing.scene().is_some());
    }
    assert!(LayoutFraming::default().scene().is_none());
    for row in fixture["refusals"].as_array().unwrap() {
        let fault = zoom::zoom_to_selection(&doc, row["page"].as_str().unwrap(), &selection(row), 1).unwrap_err();
        assert!(format!("{fault:?}").contains(row["code"].as_str().unwrap()), "{}", row["name"]);
    }
}

#[test]
fn host_framing_fits_the_measured_viewport_as_the_fixture_states() {
    for row in fixture()["viewportCases"].as_array().unwrap() {
        let bounds: Vec<f64> = row["bounds"].as_array().unwrap().iter().map(|value| value.as_f64().unwrap()).collect();
        let framing = semio_plugin::Canvas2dFraming { revision: 1, bounds: [bounds[0], bounds[1], bounds[2], bounds[3]], padding: 24.0 };
        let camera = framing.fit(row["viewport"][0].as_f64().unwrap(), row["viewport"][1].as_f64().unwrap()).unwrap();
        let expected = &row["expected"];
        assert!(close(camera.x, expected["x"].as_f64().unwrap()) && close(camera.y, expected["y"].as_f64().unwrap()) && close(camera.zoom, expected["zoom"].as_f64().unwrap()), "{}: {camera:?}", row["name"]);
    }
}

fn numbers_normalised(value: serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Number(number) => serde_json::json!(number.as_f64().unwrap()),
        serde_json::Value::Array(items) => items.into_iter().map(numbers_normalised).collect(),
        serde_json::Value::Object(members) => members.into_iter().map(|(key, member)| (key, numbers_normalised(member))).collect(),
        other => other,
    }
}

fn state_json(config: &LayoutPreviewWindowConfig) -> serde_json::Value {
    serde_json::json!({
        "page": config.active_page_id,
        "camera": { "x": config.camera.x, "y": config.camera.y, "zoom": config.camera.zoom },
        "framingRevision": config.framing.revision,
        "framingBounds": [config.framing.min_x, config.framing.min_y, config.framing.max_x, config.framing.max_y],
    })
}

#[test]
fn routing_writes_only_the_addressed_window() {
    let fixture = fixture();
    let doc = document();
    let view = view();
    let mut states = std::collections::BTreeMap::from([("blueprint", LayoutPreviewWindowConfig::default()), ("preview", LayoutPreviewWindowConfig::default())]);
    let windows = [("blueprint", "layout-left", LayoutBlueprintWindowConfigOwner::WINDOW_KIND_ID), ("preview", "layout-preview", LAYOUT_PLAY_WINDOW_PREVIEW)];
    for row in fixture["routing"].as_array().unwrap() {
        let name = row["window"].as_str().unwrap();
        let (_, id, kind) = windows.iter().find(|(key, _, _)| *key == name).unwrap();
        let state = states.get_mut(name).unwrap();
        let set = match row["command"].as_str().unwrap() {
            "setCamera" => {
                let camera = &row["args"]["camera"];
                LayoutWindowSet::camera(LayoutCamera { x: camera["x"].as_f64().unwrap(), y: camera["y"].as_f64().unwrap(), zoom: camera["zoom"].as_f64().unwrap() })
            }
            "setActivePage" => LayoutWindowSet::page(row["args"]["page_id"].as_str().unwrap()),
            _ => LayoutWindowSet::framing(zoom::zoom_to_page(&doc, &state.active_page_id, state.framing.revision + 1).unwrap()),
        };
        let mutation = addressed_set(&view.for_window_instance(id).unwrap(), set.clone()).unwrap();
        assert_eq!((mutation.window_id(), mutation.window_kind_id()), (*id, *kind), "{}", row["name"]);
        if let Some(page) = set.active_page_id { state.active_page_id = page; }
        if let Some(camera) = set.camera { state.camera = camera; }
        if let Some(framing) = set.framing { state.framing = framing; }
        let expected = &row["expected"];
        for (key, config) in &states {
            assert_eq!(numbers_normalised(state_json(config)), numbers_normalised(expected[*key].clone()), "{} ({key})", row["name"]);
        }
    }
}

#[test]
fn window_actions_address_exactly_one_window_by_kind() {
    let view = view();
    let camera = LayoutCamera { x: 5.0, y: -5.0, zoom: 3.0 };
    let left = view.for_window_instance("layout-left").unwrap();
    let preview = view.for_window_instance("layout-preview").unwrap();
    let mutation = addressed_set(&left, LayoutWindowSet::camera(camera.clone())).unwrap();
    assert_eq!((mutation.window_id(), mutation.window_kind_id()), ("layout-left", LayoutBlueprintWindowConfigOwner::WINDOW_KIND_ID));
    let mutation = addressed_set(&preview, LayoutWindowSet::page_camera("page-2", camera)).unwrap();
    assert_eq!((mutation.window_id(), mutation.window_kind_id()), ("layout-preview", LAYOUT_PLAY_WINDOW_PREVIEW));
    for row in fixture()["routingRefusals"].as_array().unwrap() {
        let code = row["code"].as_str().unwrap();
        let outcome = match row["command"].as_str().unwrap() {
            "setActivePage" => zoom::validate_page(&document(), row["args"]["page_id"].as_str().unwrap()).map(|_| ()),
            "setCamera" => {
                let camera = &row["args"]["camera"];
                zoom::validate_camera(&LayoutCamera { x: camera["x"].as_f64().unwrap(), y: camera["y"].as_f64().unwrap(), zoom: camera["zoom"].as_f64().unwrap() })
            }
            _ => zoom::window_option_set(row["args"]["option"].as_str().unwrap(), false)
                .and_then(|set| addressed_set(&if row["window"] == "preview" { preview.clone() } else { left.clone() }, set).map(|_| ())),
        };
        assert!(format!("{:?}", outcome.unwrap_err()).contains(code), "{}", row["name"]);
    }
}

#[test]
fn framing_revision_is_unique_per_dispatch_and_deterministic() {
    let first = zoom::framing_revision(3, None, "zoomToPage");
    assert_eq!(first, zoom::framing_revision(3, None, "zoomToPage"));
    assert_ne!(first, zoom::framing_revision(3, None, "zoomToSelection"));
    assert!(first != 0 && first != 3);
    assert_ne!(zoom::framing_revision(0, None, ""), 0);
}

#[test]
fn window_framing_defaults_to_the_active_page_and_yields_to_an_explicit_request() {
    let doc = document();
    let first = zoom::window_framing(&doc, "page-1", &LayoutFraming::default()).unwrap();
    let page = &doc.pages[0];
    assert_eq!(first.bounds, [0.0, 0.0, page.width, page.height]);
    assert_eq!(first.padding, zoom::PADDING);
    assert_eq!(first, zoom::window_framing(&doc, "page-1", &LayoutFraming::default()).unwrap());
    assert_ne!(first.revision, 0);
    let explicit = zoom::zoom_to_page(&doc, "page-1", 9).unwrap();
    assert_eq!(zoom::window_framing(&doc, "page-1", &explicit).unwrap().revision, 9);
    let mut empty = doc.clone();
    empty.pages.clear();
    assert!(zoom::window_framing(&empty, "page-1", &LayoutFraming::default()).is_none());
}

#[test]
fn the_default_fit_keeps_the_page_inside_the_chrome_content_rect_of_every_window() {
    let doc = document();
    let cases = &fixture()["safeFitCases"];
    let page = doc.pages.iter().find(|page| page.id == cases["page"].as_str().unwrap()).unwrap();
    for window in cases["windows"].as_array().unwrap() {
        let number = |value: &serde_json::Value| value.as_f64().unwrap();
        let (width, height) = (number(&window["viewport"][0]), number(&window["viewport"][1]));
        let inset = |edge: &str| number(&window["insets"][edge]);
        let insets = semio_plugin::Canvas2dFrameInsets { top: inset("top"), right: inset("right"), bottom: inset("bottom"), left: inset("left") };
        let request = zoom::window_framing(&doc, &page.id, &LayoutFraming::default()).unwrap();
        let camera = request.fit_inset(width, height, insets).unwrap();
        let screen = |x: f64, y: f64| ((x - camera.x) * camera.zoom + width / 2.0, (y - camera.y) * camera.zoom + height / 2.0);
        let (left, top) = screen(0.0, 0.0);
        let (right, bottom) = screen(page.width, page.height);
        let name = &window["name"];
        assert!(left >= insets.left + zoom::PADDING - 1e-9 && top >= insets.top + zoom::PADDING - 1e-9, "{name}: page top-left {left},{top} hides under the chrome");
        assert!(right <= width - insets.right - zoom::PADDING + 1e-9 && bottom <= height - insets.bottom - zoom::PADDING + 1e-9, "{name}: page bottom-right {right},{bottom} leaves the content rect");
    }
}
