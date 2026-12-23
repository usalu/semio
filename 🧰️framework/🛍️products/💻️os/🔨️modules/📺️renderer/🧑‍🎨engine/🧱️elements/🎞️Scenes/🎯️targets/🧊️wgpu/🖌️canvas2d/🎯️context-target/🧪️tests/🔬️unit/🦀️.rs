use super::*;
use serde_json::Value;

#[test]
fn path_records_are_picked_like_the_react_host() {
    let fixture: Value = serde_json::from_str(include_str!("../../../../../../../📐️Canvas2dHost/🎯️local-select/🧪️tests/🧫️fixtures/🧿️path-hit.json")).unwrap();
    let layers = fixture["layers"].to_string();
    for probe in fixture["probes"].as_array().unwrap() {
        let at = [probe["at"][0].as_f64().unwrap(), probe["at"][1].as_f64().unwrap()];
        let target = canvas_context_target(&layers, &Affine::IDENTITY, at, fixture["tolerance"].as_f64().unwrap());
        assert_eq!(target.hit.as_deref(), probe["hit"].as_str(), "{probe}");
    }
}

#[test]
fn a_right_click_selects_like_the_react_host() {
    let fixture: Value = serde_json::from_str(include_str!("../../../../../../../🗣️Interpreter/🖱️surface-menu/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let selected: Vec<String> = case["selected"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_string()).collect();
        let hit = case["hit"].as_str().filter(|_| case["pick"].as_bool().unwrap());
        assert_eq!(context_pick(hit, &selected), case["selects"].as_str(), "{}", case["name"]);
    }
}

#[test]
fn view_bounds_cover_all_layers_or_only_the_selected_ones() {
    let square = |id: &str, at: f64| serde_json::json!({ "id": id, "transform": [1, 0, 0, 1, at, at], "segments": [{ "kind": "move", "to": [0, 0] }, { "kind": "line", "to": [10, 0] }, { "kind": "line", "to": [10, 10] }] });
    let layers = serde_json::json!([{ "role": "meta", "selectionIds": ["b"] }, square("a", 0.0), square("b", 20.0)]).to_string();
    assert_eq!(canvas_content_bounds(&layers, false), Some([0.0, 0.0, 30.0, 30.0]));
    assert_eq!(canvas_content_bounds(&layers, true), Some([20.0, 20.0, 30.0, 30.0]));
    assert_eq!(canvas_content_bounds("[]", false), None);
}

#[test]
fn every_layer_under_the_pointer_is_listed_like_the_react_host() {
    let fixture: Value = serde_json::from_str(include_str!("../../../../../../../📐️Canvas2dHost/🎯️local-select/🧪️tests/🧫️fixtures/🗼️stack.json")).unwrap();
    let layers = fixture["layers"].to_string();
    for probe in fixture["probes"].as_array().unwrap() {
        let at = [probe["at"][0].as_f64().unwrap(), probe["at"][1].as_f64().unwrap()];
        let target = canvas_context_target(&layers, &Affine::IDENTITY, at, fixture["tolerance"].as_f64().unwrap());
        assert_eq!(serde_json::json!(target.under), probe["hits"], "{probe}");
        assert_eq!(target.hit.as_deref(), probe["hits"][0].as_str(), "{probe}");
    }
}

#[test]
fn a_secondary_press_and_its_menu_follow_the_react_host() {
    let fixture: Value = serde_json::from_str(include_str!("../../../../../../../📐️Canvas2dHost/🧪️tests/🧫️fixtures/🖱️context-pick.json")).unwrap();
    for row in fixture["rows"].as_array().unwrap() {
        let meta: Vec<Value> = row["meta"].as_array().unwrap().iter().map(|record| {
            let mut record = record.clone();
            record["role"] = "meta".into();
            record
        }).collect();
        let calls: Vec<&str> = row["calls"].as_array().unwrap().iter().map(|call| call.as_str().unwrap()).collect();
        let target = canvas_context_target(&Value::from(meta.clone()).to_string(), &Affine::IDENTITY, [0.0, 0.0], 1.0);
        if row["button"] == 2 {
            assert_eq!(canvas_secondary_press_reaches_the_app(&meta), calls.contains(&"canvasPointerDown"), "{}", row["id"]);
        }
        if row["menu"] == 2 {
            assert_eq!(target.app_picks, calls.contains(&"canvasPointerDown:context"), "{}", row["id"]);
            assert_eq!(target.gesture_takes_secondary, !calls.contains(&"menu"), "{}", row["id"]);
        }
    }
}

#[test]
fn a_click_selects_what_the_shared_pick_cases_name() {
    let fixture: Value = serde_json::from_str(include_str!("../../../../../../../📐️Canvas2dHost/🎯️local-select/🧪️tests/🧫️fixtures/👆️pick-select.json")).expect("shared pick cases");
    let layers = fixture["layers"].to_string();
    for (point, picked) in fixture["points"].as_array().expect("points").iter().zip(fixture["picked"].as_array().expect("picked")) {
        let screen = [point[0].as_f64().expect("x"), point[1].as_f64().expect("y")];
        let (domain, targets) = canvas_pick_select(&layers, &Affine::IDENTITY, screen, 0.0).expect("the host selects");
        let expected: Vec<Value> = picked.as_str().map(|id| serde_json::json!({ "granularity": "node", "id": id })).into_iter().collect();
        assert_eq!(domain, "graph");
        assert_eq!(serde_json::from_str::<Value>(&targets).expect("targets"), Value::Array(expected), "{point}");
    }
    for case in fixture["merges"].as_array().expect("merges") {
        assert_eq!(canvas_pick_merge(case["shift"] == true, case["control"] == true), case["merge"].as_str().expect("merge"));
    }
    for case in fixture["near"].as_array().expect("near picks") {
        let screen = [case["at"][0].as_f64().expect("x"), case["at"][1].as_f64().expect("y")];
        let (_, targets) = canvas_pick_select(&layers, &Affine::IDENTITY, screen, case["tolerance"].as_f64().expect("tolerance")).expect("the host selects");
        assert_eq!(serde_json::from_str::<Value>(&targets).expect("targets")[0]["id"], case["picked"], "{case}");
    }
    let plain = Value::Array(fixture["layers"].as_array().expect("layers")[1..].to_vec()).to_string();
    assert_eq!(canvas_pick_select(&plain, &Affine::IDENTITY, [2.0, 2.0], 0.0), None);
}

#[test]
fn a_viewport_anchored_layer_keeps_its_screen_position_and_is_neither_content_nor_pickable() {
    let fixture: Value = serde_json::from_str(include_str!("../../../../../../../📐️Canvas2dHost/🧪️tests/📌️viewport-anchored/🔣️.json")).unwrap();
    let number = |value: &serde_json::Value| value.as_f64().unwrap();
    let layer = &fixture["layer"];
    let baseline = [number(&layer["x"]), number(&layer["y"]) + number(&layer["text"]["size"])];
    let screen = [number(&fixture["screen"][0]), number(&fixture["screen"][1])];
    for camera in fixture["cameras"].as_array().unwrap() {
        let matrix = std::array::from_fn(|index| number(&camera["matrix"][index]));
        assert_eq!(crate::canvas2d_paint::layer_camera(true, Affine(matrix), 0.0, 0.0).apply(baseline), screen, "{}", camera["name"]);
        assert_ne!(crate::canvas2d_paint::layer_camera(false, Affine(matrix), 0.0, 0.0).apply(baseline), screen, "{}", camera["name"]);
    }
    let page = serde_json::json!({ "id": "page", "kind": "rect", "x": 0.0, "y": 0.0, "width": 10.0, "height": 10.0 });
    let mut mark = serde_json::json!({ "id": "mark", "kind": "circle", "x": 100.0, "y": 100.0, "width": 8.0, "height": 8.0, "viewportAnchored": true });
    let layers = |mark: &serde_json::Value| serde_json::json!([page, mark]).to_string();
    assert_eq!(canvas_content_bounds(&layers(&mark), false), canvas_content_bounds(&serde_json::json!([page]).to_string(), false));
    assert_eq!(canvas_context_target(&layers(&mark), &Affine::IDENTITY, [104.0, 104.0], 2.0).hit, None);
    mark["viewportAnchored"] = false.into();
    assert_eq!(canvas_context_target(&layers(&mark), &Affine::IDENTITY, [104.0, 104.0], 2.0).hit.as_deref(), Some("mark"));
}

#[test]
fn a_point_names_the_guide_axis_of_the_ruler_strip_under_it() {
    let fixture: Value = serde_json::from_str(include_str!("../../../../../../../📐️Canvas2dHost/🧪️tests/📏️rulers/🔣️.json")).expect("shared ruler cases");
    let number = |value: &Value| value.as_f64().expect("number");
    for case in fixture["cases"].as_array().expect("cases") {
        let axis = semio_renderer_wgpu_scene_state::canvas_ruler_at(number(&case["at"][0]), number(&case["at"][1]), number(&fixture["insets"]["top"]), number(&fixture["insets"]["left"]));
        assert_eq!(axis, case["ruler"].as_str(), "{case}");
    }
}
