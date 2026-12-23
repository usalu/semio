//! ✋️ The native provisional marks against the cases the React marks are placed by.

use super::*;

#[test]
fn marks_match_the_shared_cases() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧫️fixtures/✋️provisional/🔣️.json")).expect("shared provisional fixture");
    let number = |value: &Value| value.as_f64().expect("number");
    let ids = provisional_nodes(Some(&fixture["capabilities"].to_string()));
    let camera = (number(&fixture["camera"]["x"]), number(&fixture["camera"]["y"]), number(&fixture["camera"]["zoom"]));
    let size = (number(&fixture["size"]["w"]), number(&fixture["size"]["h"]));
    let marks = provisional_marks(&ids, fixture["labels"].as_array().expect("labels"), camera, size, |id| fixture["layout"].get(id).map(|at| (number(&at["x"]), number(&at["y"]))));
    let found: Vec<(String, &str, f64, f64, f64, f64)> = marks.into_iter().map(|mark| (mark.key, match mark.shape { ProvisionalShape::Frame => "frame", ProvisionalShape::Rule => "rule", ProvisionalShape::Dot => "dot" }, mark.left, mark.top, mark.width, mark.height)).collect();
    let expected: Vec<(String, &str, f64, f64, f64, f64)> = fixture["marks"].as_array().expect("marks").iter().map(|mark| (mark["key"].as_str().expect("key").to_string(), mark["shape"].as_str().expect("shape"), number(&mark["left"]), number(&mark["top"]), number(&mark["width"]), number(&mark["height"]))).collect();
    assert_eq!(found, expected);
    assert!(provisional_nodes(None).is_empty());
}
