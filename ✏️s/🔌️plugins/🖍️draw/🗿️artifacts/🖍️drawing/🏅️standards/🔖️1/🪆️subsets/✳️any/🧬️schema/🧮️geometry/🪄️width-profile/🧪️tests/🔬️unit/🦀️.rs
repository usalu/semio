//! 🧪️ Width profiles against the shared cases.
use super::*;
use serde_json::Value;

fn number(value: &Value) -> f64 { value.as_f64().unwrap() }
fn point(value: &Value) -> [f64; 2] { [number(&value[0]), number(&value[1])] }
fn points(value: &Value) -> Vec<[f64; 2]> { value.as_array().unwrap().iter().map(point).collect() }
fn stops(value: &Value) -> Vec<WidthStop> { value.as_array().unwrap().iter().map(|stop| WidthStop { at: number(&stop["at"]), left: number(&stop["left"]), right: number(&stop["right"]) }).collect() }
fn rows(value: &Value) -> Vec<WidthStop> { value.as_array().unwrap().iter().map(|stop| WidthStop { at: number(&stop[0]), left: number(&stop[1]), right: number(&stop[2]) }).collect() }
fn even(count: usize) -> Vec<WidthStop> { (0..count).map(|k| WidthStop { at: k as f64 / count as f64, left: 1.0, right: 1.0 }).collect() }
fn fixture() -> Value { serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap() }

fn winding(rings: &[Vec<[f64; 2]>], p: [f64; 2]) -> i32 {
    rings.iter().map(|ring| (0..ring.len()).map(|k| {
        let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
        let side = (b[0] - a[0]) * (p[1] - a[1]) - (p[0] - a[0]) * (b[1] - a[1]);
        if a[1] <= p[1] && b[1] > p[1] && side > 0.0 { 1 } else if a[1] > p[1] && b[1] <= p[1] && side < 0.0 { -1 } else { 0 }
    }).sum::<i32>()).sum()
}

#[test]
fn validation_matches_the_shared_cases() {
    for row in fixture()["validation"].as_array().unwrap() {
        let list = row["count"].as_u64().map_or_else(|| stops(&row["stops"]), |count| even(count as usize));
        assert_eq!(validate_width_stops(&list).is_ok(), row["valid"].as_bool().unwrap(), "{row}");
    }
    assert!(validate_width_stops(&[WidthStop { at: f64::NAN, left: 1.0, right: 1.0 }]).is_err());
    assert!(validate_width_stops(&[WidthStop { at: 0.0, left: f64::INFINITY, right: 1.0 }]).is_err());
}

#[test]
fn samples_match_the_shared_cases() {
    for row in fixture()["samples"].as_array().unwrap() {
        let list = stops(&row["stops"]);
        for (at, expected) in row["at"].as_array().unwrap().iter().zip(row["widths"].as_array().unwrap()) {
            let [left, right] = sample_width(&list, number(at));
            assert!((left - number(&expected[0])).abs() < 1e-9 && (right - number(&expected[1])).abs() < 1e-9, "{row}: {left} {right}");
        }
    }
}

#[test]
fn outlines_match_the_shared_cases() {
    for row in fixture()["outlines"].as_array().unwrap() {
        let style = ProfileStyle { width: number(&row["width"]), cap: StrokeCap::parse(row["cap"].as_str().unwrap()).unwrap(), join: StrokeJoin::parse(row["join"].as_str().unwrap()).unwrap(), miter_limit: 4.0, dash: &[], dash_offset: 0.0 };
        let rings = profile_outline(&points(&row["points"]), row["closed"].as_bool().unwrap(), &stops(&row["stops"]), &style, 0.001).unwrap();
        assert_eq!(rings.len() as u64, row["rings"].as_u64().unwrap(), "{row}");
        if let Some(area) = row["area"].as_f64() {
            let own: f64 = rings.iter().map(|ring| (0..ring.len()).map(|k| { let (a, b) = (ring[k], ring[(k + 1) % ring.len()]); a[0] * b[1] - b[0] * a[1] }).sum::<f64>() / 2.0).sum();
            assert!((own.abs() - area).abs() < 0.01, "{row}: {own}");
        }
        for p in points(&row["inside"]) { assert_ne!(winding(&rings, p), 0, "{row}: {p:?}"); }
        for p in points(&row["outside"]) { assert_eq!(winding(&rings, p), 0, "{row}: {p:?}"); }
    }
}

#[test]
fn dashed_outlines_match_the_shared_cases() {
    for row in fixture()["dashes"].as_array().unwrap() {
        let dash: Vec<f64> = row["dash"].as_array().unwrap().iter().map(number).collect();
        let style = ProfileStyle { width: number(&row["width"]), cap: StrokeCap::parse(row["cap"].as_str().unwrap()).unwrap(), join: StrokeJoin::parse(row["join"].as_str().unwrap()).unwrap(), miter_limit: 4.0, dash: &dash, dash_offset: number(&row["offset"]) };
        let result = profile_outline(&points(&row["points"]), row["closed"].as_bool().unwrap(), &stops(&row["stops"]), &style, 0.001);
        if let Some(error) = row["error"].as_str() { assert_eq!(result.unwrap_err(), error, "{row}"); continue; }
        let rings = result.unwrap();
        assert_eq!(rings.len() as u64, row["rings"].as_u64().unwrap(), "{row}");
        if let Some(area) = row["area"].as_f64() {
            let own: f64 = rings.iter().map(|ring| (0..ring.len()).map(|k| { let (a, b) = (ring[k], ring[(k + 1) % ring.len()]); a[0] * b[1] - b[0] * a[1] }).sum::<f64>() / 2.0).sum();
            assert!((own.abs() - area).abs() < row["areaTolerance"].as_f64().unwrap_or(0.01), "{row}: {own}");
        }
        for p in points(&row["inside"]) { assert_ne!(winding(&rings, p), 0, "{row}: {p:?}"); }
        for p in points(&row["outside"]) { assert_eq!(winding(&rings, p), 0, "{row}: {p:?}"); }
    }
}

fn area(ring: &[[f64; 2]]) -> f64 { (0..ring.len()).map(|k| { let (a, b) = (ring[k], ring[(k + 1) % ring.len()]); a[0] * b[1] - b[0] * a[1] }).sum::<f64>().abs() / 2.0 }

#[test]
fn the_shared_consumer_row_is_the_kernel_outline() {
    let row = &fixture()["consumers"];
    let profile: Vec<WidthStop> = stops(&row["stroke"]["widthProfile"]);
    let style = ProfileStyle { width: number(&row["stroke"]["width"]), cap: StrokeCap::Butt, join: StrokeJoin::Miter, miter_limit: 4.0, dash: &[], dash_offset: 0.0 };
    let rings = profile_outline(&[[0.0, 0.0], [10.0, 0.0]], false, &profile, &style, 0.01).unwrap();
    assert!((rings.iter().map(|ring| area(ring)).sum::<f64>() - number(&row["area"])).abs() < 1e-9);
    for p in points(&row["inside"]) { assert_ne!(winding(&rings, p), 0, "{p:?}"); }
    for p in points(&row["outside"]) { assert_eq!(winding(&rings, p), 0, "{p:?}"); }
    for step in row["ladder"].as_array().unwrap() {
        let line: Vec<[f64; 2]> = (0..step["count"].as_u64().unwrap()).map(|k| [k as f64 * number(&step["spacing"]), 0.0]).collect();
        let dash: Vec<f64> = step["dash"].as_array().unwrap().iter().map(number).collect();
        let tolerance = number(&row["tolerance"]);
        let plan = profile_plan(&line, false, &profile, &ProfileStyle { dash: &dash, ..style }, tolerance);
        let taken = match plan { None => "plain", Some((_, used)) if used == tolerance => "fine", Some(_) => "coarse" };
        assert_eq!(Some(taken), step["step"].as_str(), "{step}");
    }
}

#[test]
fn pointer_queries_match_the_shared_cases() {
    let fixture = fixture();
    for row in fixture["locate"].as_array().unwrap() {
        let found = locate(&points(&row["points"]), row["closed"].as_bool().unwrap(), point(&row["pointer"])).unwrap();
        assert!((found.at - number(&row["at"])).abs() < 1e-9 && (found.distance - number(&row["distance"])).abs() < 1e-9 && found.side == number(&row["side"]), "{row}: {found:?}");
    }
    let list = [0.0, 0.5, 1.0].map(|at| WidthStop { at, left: 1.0, right: 1.0 });
    for row in fixture["nearest"].as_array().unwrap() {
        assert_eq!(nearest_stop(&list, number(&row["at"]), number(&row["reach"])), row["index"].as_u64().map(|index| index as usize), "{row}");
    }
    assert_eq!(width_handles(&[[0.0, 0.0], [10.0, 0.0]], false, 2.0, &[WidthStop { at: 0.5, left: 2.0, right: 1.0 }]), vec![[[5.0, 0.0], [5.0, -2.0], [5.0, 1.0]]]);
}

#[test]
fn a_stop_is_found_and_dragged_in_a_rotated_zoomed_view() {
    let row = &fixture()["view"];
    let view: [f64; 6] = std::array::from_fn(|k| number(&row["matrix"][k]));
    let inverse = crate::inverse(view).unwrap();
    let map = |m: [f64; 6], p: [f64; 2]| [m[0] * p[0] + m[2] * p[1] + m[4], m[1] * p[0] + m[3] * p[1] + m[5]];
    let (contour, width, list) = (points(&row["points"]), number(&row["width"]), rows(&row["stops"]));
    let press = locate(&contour, false, map(inverse, point(&row["press"]))).unwrap();
    let scale = (view[0] * view[3] - view[1] * view[2]).abs().sqrt();
    let index = nearest_stop(&list, press.at, number(&row["reachPixels"]) / scale / 10.0).unwrap();
    assert_eq!(index as u64, row["index"].as_u64().unwrap());
    let release = locate(&contour, false, map(inverse, point(&row["release"]))).unwrap();
    let factor = release.distance / (width / 2.0);
    let result = resize_width_stop(&move_width_stop(&list, index, release.at), index, factor, factor);
    for (own, expected) in result.iter().zip(rows(&row["result"])) {
        assert!((own.at - expected.at).abs() < 1e-9 && (own.left - expected.left).abs() < 1e-9 && (own.right - expected.right).abs() < 1e-9, "{result:?}");
    }
    for (own, expected) in width_handles(&contour, false, width, &list)[index].iter().zip(points(&row["handles"])) {
        assert!(span(map(view, *own), expected) < 1e-9, "{own:?}");
    }
}

#[test]
fn edits_match_the_shared_cases() {
    for row in fixture()["edits"].as_array().unwrap() {
        let list = rows(&row["stops"]);
        let index = row["index"].as_u64().map(|index| index as usize);
        let result = match row["edit"].as_str().unwrap() {
            "add" => { let (result, at) = add_width_stop(&list, number(&row["at"])).unwrap(); assert_eq!(Some(at), index, "{row}"); result }
            "move" => move_width_stop(&list, index.unwrap(), number(&row["at"])),
            "resize" => resize_width_stop(&list, index.unwrap(), number(&row["left"]), number(&row["right"])),
            _ => remove_width_stop(&list, index.unwrap()),
        };
        let expected = rows(&row["result"]);
        assert_eq!(result.len(), expected.len(), "{row}");
        for (own, other) in result.iter().zip(&expected) {
            assert!((own.at - other.at).abs() < 1e-9 && (own.left - other.left).abs() < 1e-9 && (own.right - other.right).abs() < 1e-9, "{row}: {result:?}");
        }
    }
    assert!(add_width_stop(&even(64), 0.999).is_none());
}
