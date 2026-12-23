use super::tiles;
use semio_framework_pixels_tiles::Rect;

fn rects(value: &serde_json::Value) -> Vec<Rect> {
    let number = |value: &serde_json::Value| value.as_u64().unwrap() as u32;
    value.as_array().unwrap().iter().map(|row| Rect { x: number(&row[0]), y: number(&row[1]), width: number(&row[2]), height: number(&row[3]) }).collect()
}

#[test]
fn covers_the_fixture_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let (width, height) = (case["width"].as_u64().unwrap() as u32, case["height"].as_u64().unwrap() as u32);
        assert_eq!(tiles(rects(&case["rects"]), width, height), rects(&case["tiles"]));
    }
}
