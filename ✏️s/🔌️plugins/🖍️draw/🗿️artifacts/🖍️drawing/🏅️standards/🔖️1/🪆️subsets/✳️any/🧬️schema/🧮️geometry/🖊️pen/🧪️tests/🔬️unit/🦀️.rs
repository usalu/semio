//! 🧪️ The pen geometry fixture, asserted by Rust and by its TypeScript twin.
use super::*;
use serde_json::Value;

const CASES: &str = include_str!("../../../../../🧪️tests/🧫️fixtures/🧮️geometry/🖊️pen/🔣️.json");

fn point(value: &Value) -> [f64; 2] {
    [value[0].as_f64().unwrap(), value[1].as_f64().unwrap()]
}

fn anchor(value: &Value) -> PenAnchor {
    PenAnchor { point: point(&value["point"]), incoming: point(&value["incoming"]), outgoing: point(&value["outgoing"]) }
}

fn anchors(value: &Value) -> Vec<PenAnchor> {
    value.as_array().unwrap().iter().map(anchor).collect()
}

fn segments(value: &Value) -> Vec<PathSegment> {
    serde_json::from_value(value.clone()).unwrap()
}

fn close(actual: [f64; 2], expected: [f64; 2]) {
    assert!((actual[0] - expected[0]).abs() < 1e-9 && (actual[1] - expected[1]).abs() < 1e-9, "{actual:?} != {expected:?}");
}

#[test]
fn pen_fixture() {
    let cases: Value = serde_json::from_str(CASES).unwrap();
    for case in cases["constrain"].as_array().unwrap() {
        close(constrain_angle(point(&case["origin"]), point(&case["to"])), point(&case["expected"]));
    }
    for case in cases["pull"].as_array().unwrap() {
        let pull = match case["pull"].as_str().unwrap() {
            "close" => PenPull::Close,
            "continue" => PenPull::Continue,
            _ => PenPull::Place,
        };
        assert_eq!(pull_handles(anchor(&case["anchor"]), point(&case["pointer"]), pull, case["broken"].as_bool().unwrap()), anchor(&case["expected"]), "{}", case["name"]);
    }
    for case in cases["segments"].as_array().unwrap() {
        assert_eq!(pen_segments(&anchors(&case["anchors"]), case["closed"].as_bool().unwrap()), segments(&case["expected"]), "{}", case["name"]);
    }
    for case in cases["continue"].as_array().unwrap() {
        let actual = continue_path(&segments(&case["source"]), case["fromStart"].as_bool().unwrap(), &anchors(&case["anchors"]), case["closed"].as_bool().unwrap()).unwrap();
        assert_eq!(actual, segments(&case["expected"]), "{}", case["name"]);
    }
}

fn target(value: &Value) -> PenTarget {
    let index = value["index"].as_u64().unwrap() as usize;
    match value["kind"].as_str().unwrap() {
        "anchor" => PenTarget::Anchor { index, at: point(&value["at"]) },
        _ => PenTarget::Segment { index, t: value["t"].as_f64().unwrap(), at: point(&value["at"]) },
    }
}

fn near(actual: &[PathSegment], expected: &[PathSegment], name: &Value) {
    let round = |path: &[PathSegment]| serde_json::to_value(path).unwrap().to_string();
    let numbers = |text: String| text.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).filter_map(|part| part.parse::<f64>().ok()).collect::<Vec<_>>();
    let (actual, expected) = (numbers(round(actual)), numbers(round(expected)));
    assert!(actual.len() == expected.len() && actual.iter().zip(&expected).all(|(a, b)| (a - b).abs() < 1e-6), "{name}: {actual:?} != {expected:?}");
}

#[test]
fn pen_target_and_edit_fixture() {
    let cases: Value = serde_json::from_str(CASES).unwrap();
    for case in cases["target"].as_array().unwrap() {
        let actual = pen_target(&segments(&case["source"]), point(&case["point"]), case["tolerance"].as_f64().unwrap());
        match (actual, case["expected"].is_null()) {
            (None, true) => {}
            (Some(PenTarget::Anchor { index, at }), false) => {
                assert_eq!(PenTarget::Anchor { index, at }, target(&case["expected"]), "{}", case["name"]);
            }
            (Some(PenTarget::Segment { index, t, at }), false) => {
                let PenTarget::Segment { index: expected, t: parameter, at: position } = target(&case["expected"]) else { panic!("{}", case["name"]) };
                assert!(index == expected && (t - parameter).abs() < 1e-6 && (at[0] - position[0]).hypot(at[1] - position[1]) < 1e-6, "{}", case["name"]);
            }
            _ => panic!("{}", case["name"]),
        }
    }
    for case in cases["edit"].as_array().unwrap() {
        let actual = pen_path_edit(&segments(&case["source"]), target(&case["target"]), case["convert"].as_bool().unwrap()).unwrap();
        near(&actual, &segments(&case["expected"]), &case["name"]);
    }
}

#[test]
fn pen_index_fixture() {
    let cases: Value = serde_json::from_str(CASES).unwrap();
    for case in cases["index"].as_array().unwrap() {
        let mut index = PenIndex::default();
        for path in case["paths"].as_array().unwrap() {
            index.open_path(serde_json::from_value(path["matrix"].clone()).unwrap());
            segments(&path["segments"]).into_iter().for_each(|segment| index.push(segment));
        }
        let (path, found) = index.nearest(point(&case["point"]), case["tolerance"].as_f64().unwrap()).unwrap();
        let expected = &case["expected"];
        assert_eq!(path as u64, expected["path"].as_u64().unwrap(), "{}", case["name"]);
        let (PenTarget::Segment { index, t, at }, PenTarget::Segment { index: wanted, t: parameter, at: position }) = (found, target(&expected["target"])) else { panic!("{}", case["name"]) };
        assert!(index == wanted && (t - parameter).abs() < 1e-6 && (at[0] - position[0]).hypot(at[1] - position[1]) < 1e-6, "{}", case["name"]);
    }
}
