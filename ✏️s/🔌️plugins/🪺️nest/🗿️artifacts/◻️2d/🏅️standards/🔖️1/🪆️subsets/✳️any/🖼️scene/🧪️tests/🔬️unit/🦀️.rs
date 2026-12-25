//! 🧪️ The shared scene fixture: figures, overlap, picking, fit and the canvas layers.

use crate::schema::snapshot::Nest2dInstanceKey;
use super::paint::{layers, Marks};
use super::*;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("scene fixture")
}

fn document() -> Nest2dSnapshot {
    semio_framework_pack_json::from_json_str(&fixture()["document"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture document")
}

#[test]
fn figures_match_the_fixture() {
    let document = document();
    let found = figures(&document);
    let expected = &fixture()["figures"];
    assert_eq!(found.placed, expected["placed"].as_u64().unwrap() as usize);
    assert_eq!(found.used_stock, expected["usedStock"].as_u64().unwrap() as usize);
    assert!((found.utilisation - expected["utilisation"].as_f64().unwrap()).abs() < 1e-9);
    assert!((found.used_length - expected["usedLength"].as_f64().unwrap()).abs() < 1e-9);
    assert_eq!(serde_json::json!(unplaced(&document).iter().map(ToString::to_string).collect::<Vec<_>>()), expected["unplaced"]);
}

#[test]
fn overlaps_are_reported_between_the_fixture_copies() {
    let found: Vec<Vec<String>> = violations(&document()).into_iter().filter(|violation| violation.kind == ViolationKind::Overlap).map(|violation| violation.keys.iter().map(ToString::to_string).collect()).collect();
    assert_eq!(serde_json::json!(found), fixture()["overlapping"]);
}

#[test]
fn picking_finds_the_smallest_copy_under_the_point() {
    let shapes = shapes(&document());
    for case in fixture()["hits"].as_array().unwrap() {
        let point = [case["point"][0].as_f64().unwrap(), case["point"][1].as_f64().unwrap()];
        assert_eq!(hit(&shapes, point).map(|key| key.to_string()), case["key"].as_str().map(str::to_string), "{point:?}");
    }
}

#[test]
fn the_canvas_fit_round_trips() {
    let fit = fit(&document());
    let back = fit.layout(fit.canvas([12.0, 7.0]));
    assert!((back[0] - 12.0).abs() < 1e-9 && (back[1] - 7.0).abs() < 1e-9);
}

#[test]
fn layers_are_json_and_name_every_state_without_colour() {
    let document = document();
    let selected: std::collections::BTreeSet<_> = [Nest2dInstanceKey { part_id: "a".into(), copy: 1 }].into();
    let marks = Marks { selected: selected.clone(), held: selected, labels: true, measure: vec![[0.0, 0.0], [3.0, 4.0]], ..Marks::default() };
    let text = layers(&document, &marks, semio_ui_locale::Locale::De);
    let parsed: Vec<serde_json::Value> = serde_json::from_str(&text).expect("layers are valid JSON");
    let ids: Vec<&str> = parsed.iter().map(|layer| layer["id"].as_str().unwrap()).collect();
    assert_eq!(ids.len(), ids.iter().collect::<std::collections::BTreeSet<_>>().len(), "layer ids are unique");
    for expected in ["part-instance:a#1:pin", "part-instance:a#1:handle:0", "part-instance:a#0:broken", "measure:label"] {
        assert!(ids.contains(&expected), "{expected} missing from {ids:?}");
    }
    assert!(text.contains("A 2 [P] [H]"), "{text}");
    assert!(text.contains("5.0 mm"));
}

#[test]
fn the_bundled_examples_convert_and_paint() {
    for document in crate::examples::documents() {
        assert_eq!(problem(&document).parts.len(), document.parts.len());
        serde_json::from_str::<Vec<serde_json::Value>>(&layers(&document, &Marks::default(), semio_ui_locale::Locale::En)).expect("layers are valid JSON");
    }
}

fn point(value: &serde_json::Value) -> [f64; 2] {
    [value[0].as_f64().unwrap(), value[1].as_f64().unwrap()]
}

#[test]
fn a_selection_has_a_rotate_handle_above_its_bounds() {
    let document = document();
    let handle = &fixture()["handle"];
    let selected = handle["selected"].as_array().unwrap().iter().filter_map(|id| id.as_str().unwrap().rsplit_once('#').and_then(|(part, copy)| Some(Nest2dInstanceKey { part_id: part.to_string(), copy: copy.parse().ok()? }))).collect();
    let scale = fit(&document).scale;
    let found = rotate_handle(&shapes(&document), &selected, scale).expect("a handle");
    assert_eq!((found.pivot, found.top), (point(&handle["pivot"]), point(&handle["top"])));
    assert!((found.knob[1] - found.top[1] - handle["knobRiseCanvas"].as_f64().unwrap() / scale).abs() < 1e-9);
    let none = std::collections::BTreeSet::new();
    assert!(rotate_handle(&shapes(&document), &none, scale).is_none());
}

#[test]
fn turn_angles_match_the_fixture() {
    for case in fixture()["turns"].as_array().unwrap() {
        let found = turn_degrees(point(&case["pivot"]), point(&case["from"]), point(&case["to"]));
        assert!((found - case["degrees"].as_f64().unwrap()).abs() < 1e-9, "{case}");
    }
}
