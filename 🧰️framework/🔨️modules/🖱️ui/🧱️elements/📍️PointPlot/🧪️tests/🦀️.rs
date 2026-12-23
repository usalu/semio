//! 🧪️ The plot law against the shared fixture and the pixel kernel's curve table.

use super::*;
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("fixture")
}

fn number(value: &Value) -> f64 {
    value.as_f64().expect("number")
}

fn point(value: &Value) -> Point {
    [number(&value[0]), number(&value[1])]
}

fn points(value: &Value) -> Vec<Point> {
    value.as_array().expect("points").iter().map(point).collect()
}

fn index(value: &Value) -> Option<usize> {
    value.as_u64().map(|value| value as usize)
}

fn spec(fixture: &Value) -> PlotSpec {
    let spec = &fixture["spec"];
    PlotSpec { x: point(&spec["domain"]["x"]), y: point(&spec["domain"]["y"]), step: number(&spec["step"]), interpolation: Interpolation::Monotone, minimum_points: index(&spec["minimumPoints"]).unwrap(), maximum_points: index(&spec["maximumPoints"]).unwrap() }
}

fn rect(fixture: &Value) -> PlotRect {
    let rect = &fixture["rect"];
    PlotRect { x: number(&rect["x"]), y: number(&rect["y"]), width: number(&rect["width"]), height: number(&rect["height"]) }
}

#[test]
fn projection_and_hit_testing_follow_the_fixture() {
    let fixture = fixture();
    let (spec, rect, stated) = (spec(&fixture), rect(&fixture), points(&fixture["points"]));
    for case in fixture["projections"].as_array().unwrap() {
        assert_eq!(spec.project(rect, point(&case["point"])), point(&case["pixel"]));
    }
    for case in fixture["unprojections"].as_array().unwrap() {
        assert_eq!(spec.unproject(rect, point(&case["pixel"])), point(&case["point"]));
    }
    for case in fixture["hits"].as_array().unwrap() {
        assert_eq!(spec.hit(rect, &stated, point(&case["pointer"]), HIT_RADIUS), index(&case["index"]));
    }
}

#[test]
fn edits_follow_the_fixture() {
    let fixture = fixture();
    let (spec, stated) = (spec(&fixture), points(&fixture["points"]));
    for case in fixture["moves"].as_array().unwrap() {
        assert_eq!(spec.moved(&stated, index(&case["index"]).unwrap(), point(&case["to"])), points(&case["expected"]));
    }
    for case in fixture["inserts"].as_array().unwrap() {
        let edit = spec.inserted(&stated, point(&case["at"]));
        assert_eq!(edit.as_ref().map(|edit| edit.selected), index(&case["selected"]));
        assert_eq!(edit.map(|edit| edit.points), case["expected"].as_array().map(|_| points(&case["expected"])));
    }
    for (name, cases) in [("keys", &fixture["keys"]), ("adds", &fixture["adds"])] {
        for case in cases.as_array().unwrap() {
            let edit = if name == "keys" {
                spec.key(&stated, index(&case["selected"]).unwrap(), case["key"].as_str().unwrap(), case["shift"].as_bool().unwrap())
            } else {
                spec.added(&points(&case["points"]), index(&case["selected"]))
            };
            assert_eq!(edit.as_ref().map(|edit| edit.selected), index(&case["after"]), "{case}");
            assert_eq!(edit.map(|edit| edit.points), case["expected"].as_array().map(|_| points(&case["expected"])), "{case}");
        }
    }
    let label = &fixture["label"];
    assert_eq!(point_label(label["template"].as_str().unwrap(), &stated, index(&label["index"]).unwrap()), label["expected"].as_str().unwrap());
}

#[test]
fn a_press_drag_and_release_is_one_edit() {
    let fixture = fixture();
    let (spec, rect, stated) = (spec(&fixture), rect(&fixture), points(&fixture["points"]));
    let expected = |value: &Value| value.as_array().map(|_| points(value));
    for case in fixture["gestures"].as_array().unwrap() {
        let mut state = PlotState::default();
        assert_eq!(state.press(&spec, rect, &stated, point(&case["press"])), expected(&case["added"]), "{case}");
        if case["drag"].is_array() {
            assert!(state.drag_to(&spec, rect, point(&case["drag"])).is_some());
        }
        assert_eq!(state.release(), expected(&case["release"]), "{case}");
        assert_eq!(state.points(&stated), expected(&case["release"]).unwrap_or_else(|| stated.clone()).as_slice(), "{case}");
        assert_eq!(state.points(&[[0.0, 0.0], [255.0, 0.0]]), [[0.0, 0.0], [255.0, 0.0]], "a new publication wins");
    }
}

#[test]
fn the_drawn_curve_is_the_curve_the_pixel_kernel_applies() {
    for case in fixture()["curves"].as_array().unwrap() {
        let stated = points(&case["points"]);
        let bytes: Vec<[u8; 2]> = stated.iter().map(|[x, y]| [*x as u8, *y as u8]).collect();
        let table = semio_framework_pixels_adjust::curve_table(&bytes).expect("a valid curve");
        for (x, applied) in table.iter().enumerate() {
            let drawn = sample(&stated, Interpolation::Monotone, x as f64).clamp(0.0, 255.0);
            assert!((drawn - f64::from(*applied)).abs() <= 1.0, "{} at {x}: {drawn} != {applied}", case["name"]);
        }
    }
}
