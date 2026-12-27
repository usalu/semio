//! 🧪️ Alt distances against the shared cases.
use super::*;

#[test]
fn distances_match_the_shared_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let box4 = |value: &serde_json::Value| -> [f64; 4] { std::array::from_fn(|at| value[at].as_f64().unwrap()) };
    let point = |value: &serde_json::Value| [value[0].as_f64().unwrap(), value[1].as_f64().unwrap()];
    for row in fixture["boxes"].as_array().unwrap() {
        let expected: Vec<Distance> = row["lines"].as_array().unwrap().iter().map(|line| Distance { from: point(&line["from"]), to: point(&line["to"]), length: line["length"].as_f64().unwrap() }).collect();
        assert_eq!(box_distances(box4(&row["selection"]), box4(&row["target"])), expected, "{row}");
    }
    for row in fixture["outlines"].as_array().unwrap() {
        let outline: Vec<[f64; 2]> = row["outline"].as_array().unwrap().iter().map(point).collect();
        let line = outline_distance(point(&row["point"]), &outline);
        assert_eq!(line.map(|line| line.length), row["length"].as_f64(), "{row}");
        assert_eq!(line.map(|line| line.to), row["to"].as_array().map(|_| point(&row["to"])), "{row}");
    }
}

#[test]
fn spans_match_the_shared_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["spans"].as_array().unwrap() {
        let point = |key: &str| [row[key][0].as_f64().unwrap(), row[key][1].as_f64().unwrap()];
        let measured = span(point("from"), point("to"));
        let rounded = [measured.length, measured.angle, measured.width, measured.height].map(|value| (value * 100.0).round() / 100.0);
        assert_eq!(rounded, ["length", "angle", "width", "height"].map(|key| row[key].as_f64().unwrap()), "{row}");
    }
}
