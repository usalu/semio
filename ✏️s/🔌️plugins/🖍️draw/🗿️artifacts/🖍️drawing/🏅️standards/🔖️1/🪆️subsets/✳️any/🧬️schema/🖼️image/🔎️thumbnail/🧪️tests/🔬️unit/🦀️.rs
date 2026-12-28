//! 🧪️ Previews against the shared cases.
use super::*;

fn bytes(value: &serde_json::Value) -> Vec<u8> {
    value.as_array().unwrap().iter().map(|entry| entry.as_u64().unwrap() as u8).collect()
}

#[test]
fn thumbnails_match_the_shared_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let number = |value: &serde_json::Value| value.as_u64().unwrap() as u32;
    for row in fixture["images"].as_array().unwrap().iter().chain(fixture["alpha"].as_array().unwrap()) {
        let source = bytes(&row["source"]);
        let (_, _, pixels) = thumbnail(number(&row["width"]), number(&row["height"]), number(&row["edge"]), |index| [source[index * 4], source[index * 4 + 1], source[index * 4 + 2], source[index * 4 + 3]]).unwrap();
        assert_eq!(pixels, bytes(&row["pixels"]));
    }
    for row in fixture["sizes"].as_array().unwrap() {
        let expected = row["size"].as_array().map(|size| (number(&size[0]), number(&size[1])));
        assert_eq!(thumbnail_size(number(&row["width"]), number(&row["height"]), number(&row["edge"])), expected);
    }
}
