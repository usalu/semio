//! 🧪️ The width tool in a zoomed and rotated view; screen points and results are derived by hand.
use super::*;
use serde_json::Value;

fn number(value: &Value) -> f64 { value.as_f64().unwrap() }
fn stops(value: &Value) -> Vec<WidthStop> { value.as_array().unwrap().iter().map(|stop| WidthStop { at: number(&stop[0]), left: number(&stop[1]), right: number(&stop[2]) }).collect() }

#[test]
fn presses_and_drags_match_the_shared_cases() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let view: [f64; 6] = std::array::from_fn(|k| number(&fixture["matrix"][k]));
    let back = semio_s_artifact_draw_drawing_geometry::inverse(view).unwrap();
    let document = |value: &Value| { let p = [number(&value[0]), number(&value[1])]; [back[0] * p[0] + back[2] * p[1] + back[4], back[1] * p[0] + back[3] * p[1] + back[5]] };
    let reach = number(&fixture["reachPixels"]) / (view[0] * view[3] - view[1] * view[2]).abs().sqrt();
    let mut preparation = WidthPreparation::new(&serde_json::from_value::<Vec<PathSegment>>(fixture["path"].clone()).unwrap(), 0.01);
    while !preparation.advance() {}
    assert_eq!(preparation.progress(), (1, 1));
    let contours = preparation.finish();
    let width = number(&fixture["width"]);
    for row in fixture["cases"].as_array().unwrap() {
        let authored = stops(&row["stops"]);
        let hold = width_hold(&contours, width, &authored, document(&row["press"]), reach);
        let Some(index) = row["index"].as_u64() else { assert!(hold.is_none(), "{row}"); continue };
        let hold = hold.unwrap();
        let part = match hold.part { WidthPart::Position => "position", WidthPart::Left => "left", WidthPart::Right => "right" };
        assert!(hold.index as u64 == index && part == row["part"].as_str().unwrap(), "{row}: {hold:?}");
        let result = width_drag(&contours, width, &hold, &authored, document(&row["release"]), row["moved"].as_bool().unwrap(), row["single"].as_bool().unwrap());
        if row["result"].is_null() { assert!(result.is_none(), "{row}: {result:?}"); continue; }
        let (own, expected) = (result.unwrap(), stops(&row["result"]));
        assert_eq!(own.len(), expected.len(), "{row}");
        for (a, b) in own.iter().zip(&expected) { assert!((a.at - b.at).abs() < 1e-9 && (a.left - b.left).abs() < 1e-9 && (a.right - b.right).abs() < 1e-9, "{row}: {own:?}"); }
    }
}

#[test]
fn an_arc_is_flattened_onto_its_circle() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let row = &fixture["arc"];
    let path: Vec<semio_s_artifact_draw_drawing_model::PathSegment> = serde_json::from_value(row["path"].clone()).unwrap();
    let points = flatten_contour(&path, 0.01).points;
    let (cx, cy, radius) = (number(&row["center"][0]), number(&row["center"][1]), number(&row["radius"]));
    for p in &points { assert!(((p[0] - cx).hypot(p[1] - cy) - radius).abs() < 0.02, "{p:?}"); }
    assert!(points.iter().any(|p| p[1].abs() > radius - 0.02));
}
