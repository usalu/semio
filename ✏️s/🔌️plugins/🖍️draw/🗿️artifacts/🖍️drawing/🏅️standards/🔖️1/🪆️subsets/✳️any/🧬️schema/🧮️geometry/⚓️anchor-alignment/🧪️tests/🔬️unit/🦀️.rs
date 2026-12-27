//! 🧪️ Anchor moves against the shared cases.
use super::*;

#[test]
fn anchor_moves_match_the_shared_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let points = |value: &serde_json::Value| value.as_array().unwrap().iter().map(|point| [point[0].as_f64().unwrap(), point[1].as_f64().unwrap()]).collect::<Vec<_>>();
    let anchors = points(&fixture["anchors"]);
    for row in fixture["cases"].as_array().unwrap() {
        let axes = match row["axes"].as_str().unwrap() { "x" => Axes::X, "y" => Axes::Y, _ => Axes::Both };
        let target = match row["target"].as_str().unwrap() { "lowest" => Target::Lowest, "highest" => Target::Highest, "spread" => Target::Spread, _ => Target::Average };
        assert_eq!(anchor_moves(&anchors, axes, target), points(&row["moves"]), "{row}");
    }
    assert_eq!(anchor_moves(&[[3.0, 3.0]], Axes::Both, Target::Average), vec![[0.0, 0.0]]);
}
