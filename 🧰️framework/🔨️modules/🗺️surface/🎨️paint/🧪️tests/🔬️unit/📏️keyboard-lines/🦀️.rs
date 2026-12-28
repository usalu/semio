//! 🧪️ The straight line of the pixel keyboard over the neutral cases `🧫️fixtures/📏️keyboard-lines/🔣️.json`, shared with React.

use super::super::{PixelKeyInput, PixelKeyOutcome, RasterHost};

fn host(fixture: &serde_json::Value, utility: &str) -> RasterHost {
    let document = &fixture["document"];
    let id = document["layerId"].as_str().unwrap();
    let json = serde_json::json!({"schema":"raster.document","id":"lines","camera":{"x":0,"y":0,"zoom":1},"layers":[{"kind":"pixel","id":id,"name":id,"visible":true,"opacity":1,"blendMode":"normal","transform":{"x":0.0,"y":0.0,"a":1.0,"b":0.0,"c":0.0,"d":1.0},"width":document["width"],"height":document["height"]}]});
    let mut host = RasterHost::new();
    host.set_size(400, 400, 1.0);
    host.sync_document_json(&json.to_string()).unwrap();
    host.sync_interaction(&[id.into()], None);
    host.set_active_utility(utility);
    host
}

fn input(press: &serde_json::Value, line: bool) -> PixelKeyInput<'_> {
    let held = |name: &str| press[name].as_bool().unwrap_or(false);
    PixelKeyInput { key: press["key"].as_str().unwrap(), shift: held("shift"), alt: held("alt"), ctrl: held("ctrl"), repeat: held("repeat"), line, ..Default::default() }
}

#[test]
fn shift_enter_paints_one_stroke_from_the_last_dab_to_the_cursor() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/📏️keyboard-lines/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let mut host = host(&fixture, case["utility"].as_str().unwrap());
        let mut presses = std::collections::HashSet::new();
        for step in case["steps"].as_array().unwrap() {
            if step["source"].as_bool() == Some(true) {
                assert_eq!(host.pixel_key_down(&input(&fixture["source"]["native"], false), "en", true), PixelKeyOutcome::Consumed, "{name}");
                continue;
            }
            let outcome = host.pixel_key_down(&input(&step["press"], step["line"].as_bool().unwrap_or(false)), "en", true);
            let Some(expected) = step.get("stroke") else {
                assert_eq!(outcome, PixelKeyOutcome::Consumed, "{name}");
                assert!(host.take_paint_edit().is_none(), "{name}");
                continue;
            };
            assert_eq!(outcome, PixelKeyOutcome::Edit, "{name}");
            let edit = host.take_paint_edit().expect(name);
            assert_eq!((edit.tool, edit.phase), (case["tool"].as_str().unwrap(), None), "{name}");
            assert!(presses.insert(edit.press.clone()), "{name}: every stroke is its own undo step");
            let mut points = edit.points.clone();
            points.dedup();
            assert_eq!(points, serde_json::from_value::<Vec<[f64; 2]>>(expected.clone()).unwrap(), "{name}");
        }
    }
}

#[test]
fn a_selection_tool_reads_the_same_press_as_before() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/📏️keyboard-lines/🔣️.json")).unwrap();
    let mut host = host(&fixture, "selectMarquee");
    let press = serde_json::json!({"key":"Enter","shift":true});
    assert!(matches!(host.pixel_key_down(&input(&press, true), "en", true), PixelKeyOutcome::Select { method: "rectangle", .. }));
}

/// 🖥️ Where the layer pixel `at` of the selected layer shows on screen.
fn screen(host: &RasterHost, at: &serde_json::Value) -> (f64, f64) {
    let (placement, _) = super::super::gesture::target(host, &host.document.layers, &host.selected_ids[0], super::super::Affine::IDENTITY, true).unwrap();
    let world = placement * super::super::Point::new(at[0].as_f64().unwrap(), at[1].as_f64().unwrap());
    host.world_to_screen_point(world.x, world.y)
}

fn pointer(host: &mut RasterHost, pointer: &serde_json::Value) {
    let held = |name: &str| pointer[name].as_bool().unwrap_or(false);
    host.set_pointer_modifiers(held("shift"), false, held("alt"));
    let (mut x, mut y) = screen(host, &pointer["down"]);
    host.pointer_down_screen(x, y, 0);
    for at in pointer["drag"].as_array().unwrap() {
        (x, y) = screen(host, at);
        host.pointer_move_screen(x, y);
    }
    host.pointer_up_screen(x, y);
}

#[test]
fn shift_click_connects_the_end_of_the_last_stroke_of_the_same_tool_and_layer() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/📏️keyboard-lines/🔣️.json")).unwrap();
    for case in fixture["clicks"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let mut host = host(&fixture, case["utility"].as_str().unwrap());
        let mut tool = case["tool"].as_str().unwrap();
        for step in case["steps"].as_array().unwrap() {
            if let Some(utility) = step["utility"].as_str() {
                host.set_active_utility(utility);
                tool = step["tool"].as_str().unwrap();
                continue;
            }
            match step.get("pointer") {
                Some(at) => pointer(&mut host, at),
                None => assert_eq!(host.pixel_key_down(&input(&step["press"], true), "en", true), PixelKeyOutcome::Edit, "{name}"),
            }
            let Some(expected) = step.get("stroke") else {
                assert!(host.take_paint_edit().is_none(), "{name}");
                continue;
            };
            let edit = host.take_paint_edit().expect(name);
            assert_eq!((edit.tool, edit.phase), (tool, None), "{name}");
            let mut points = edit.points.clone();
            points.dedup();
            assert_eq!(points, serde_json::from_value::<Vec<[f64; 2]>>(expected.clone()).unwrap(), "{name}");
        }
    }
}

#[test]
fn a_held_shift_previews_the_line_to_the_hovered_pixel() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/📏️keyboard-lines/🔣️.json")).unwrap();
    let preview = &fixture["preview"];
    let mut host = host(&fixture, "paintBrush");
    pointer(&mut host, &serde_json::json!({"down": preview["end"], "drag": []}));
    let (x, y) = screen(&host, &preview["hover"]);
    host.set_pointer_modifiers(true, false, false);
    host.pointer_move_screen(x, y);
    let points: [[f64; 2]; 2] = serde_json::from_value(serde_json::json!([preview["end"], preview["hover"]])).unwrap();
    assert_eq!(host.straight_line_preview(), Some((points[0], points[1])));
    host.set_pointer_modifiers(false, false, false);
    assert_eq!(host.straight_line_preview(), None);
}

#[test]
fn a_line_across_8000_pixels_is_one_two_point_stroke() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/📏️keyboard-lines/🔣️.json")).unwrap();
    let long = &fixture["long"];
    let layer = serde_json::json!({"document": {"layerId": "p", "width": long["document"]["width"], "height": long["document"]["height"]}});
    for case in long["cases"].as_array().unwrap() {
        let mut host = host(&layer, case["utility"].as_str().unwrap());
        pointer(&mut host, &serde_json::json!({"down": long["from"], "drag": []}));
        host.take_paint_edit().unwrap();
        pointer(&mut host, &serde_json::json!({"down": long["to"], "drag": [], "shift": true}));
        let edit = host.take_paint_edit().expect(case["tool"].as_str().unwrap());
        assert_eq!((edit.tool, edit.phase), (case["tool"].as_str().unwrap(), None));
        let mut points = edit.points.clone();
        points.dedup();
        assert_eq!(points, serde_json::from_value::<Vec<[f64; 2]>>(serde_json::json!([long["from"], long["to"]])).unwrap());
    }
}

#[test]
fn a_retouch_line_past_what_one_edit_carries_is_painted_up_to_there() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/📏️keyboard-lines/🔣️.json")).unwrap();
    for row in fixture["reach"].as_array().unwrap() {
        let at = |name: &str| serde_json::from_value::<[f64; 2]>(row[name].clone()).unwrap();
        let end = super::super::gesture::straight_retouch_end(at("from"), at("to"), row["size"].as_f64().unwrap());
        assert!((end[0] - at("end")[0]).abs() < 1e-6 && (end[1] - at("end")[1]).abs() < 1e-6, "{row}: {end:?}");
    }
}

#[test]
fn a_straight_line_takes_the_pressure_its_kind_of_input_has() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/📏️keyboard-lines/🔣️.json")).unwrap();
    let pen = &fixture["pressure"];
    let mut host = host(&fixture, "paintBrush");
    pointer(&mut host, &serde_json::json!({"down": pen["from"], "drag": []}));
    host.take_paint_edit().unwrap();
    host.set_pointer_pressure(Some(pen["pen"].as_f64().unwrap() as f32));
    pointer(&mut host, &serde_json::json!({"down": pen["to"], "drag": [], "shift": true}));
    let edit = host.take_paint_edit().unwrap();
    assert!(edit.pressures.iter().all(|value| u64::from(*value) == pen["byte"].as_u64().unwrap()), "{:?}", edit.pressures);
    assert_eq!(edit.pressures.len(), edit.points.len());
    assert_eq!(host.pixel_key_down(&input(&serde_json::json!({"key": "Enter", "shift": true}), true), "en", true), PixelKeyOutcome::Edit);
    let edit = host.take_paint_edit().unwrap();
    assert!(edit.pressures.iter().all(|value| *value == 255), "{:?}", edit.pressures);
}
