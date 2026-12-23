use semio_framework_test_fixtures::{fixture_path, fixture_text};
use serde_json::{from_value, Value};

fn fixture() -> Value {
    serde_json::from_str(fixture_text!("../../../../🧪️tests/🧫️fixtures/🧮️geometry/🖼️artboards/🔣️.json")).unwrap()
}

fn rows(value: &Value) -> &[Value] {
    value.as_array().unwrap()
}

#[test]
fn presets_and_gestures_match_shared_cases() {
    let fixture = fixture();
    assert_eq!(rows(&fixture["presets"]).len(), super::ARTBOARD_PRESETS.len());
    for (row, preset) in rows(&fixture["presets"]).iter().zip(super::ARTBOARD_PRESETS) {
        assert_eq!((row["id"].as_str(), row["en"].as_str(), row["de"].as_str()), (Some(preset.id), Some(preset.en), Some(preset.de)));
        assert_eq!((row["width"].as_f64(), row["height"].as_f64()), (Some(preset.width), Some(preset.height)));
    }
    for row in rows(&fixture["drag"]) {
        let actual = super::artboard_drag_frame(from_value(row["start"].clone()).unwrap(), from_value(row["end"].clone()).unwrap(), row["square"].as_bool().unwrap(), row["centred"].as_bool().unwrap());
        assert_eq!(actual, from_value::<Option<[f64; 4]>>(row["expected"].clone()).unwrap(), "{}", row["name"]);
    }
    for row in rows(&fixture["transform"]) {
        let actual = super::artboard_transformed_frame(from_value(row["frame"].clone()).unwrap(), from_value(row["matrix"].clone()).unwrap());
        assert_eq!(actual, from_value::<Option<[f64; 4]>>(row["expected"].clone()).unwrap(), "{}", row["name"]);
    }
}

#[test]
fn membership_placement_names_and_selection_match_shared_cases() {
    let fixture = fixture();
    let place = &fixture["place"];
    let frames: Vec<[f64; 4]> = from_value(place["frames"].clone()).unwrap();
    for row in rows(&place["points"]) {
        assert_eq!(super::artboard_at(&frames, from_value(row["point"].clone()).unwrap()), from_value::<Option<usize>>(row["expected"].clone()).unwrap());
    }
    for row in rows(&place["bounds"]) {
        let bounds: [f64; 4] = from_value(row["bounds"].clone()).unwrap();
        assert_eq!(super::artboard_of(&frames, bounds), from_value::<Option<usize>>(row["owner"].clone()).unwrap());
        assert_eq!(frames.iter().map(|frame| super::artboard_contains(*frame, bounds)).collect::<Vec<_>>(), from_value::<Vec<bool>>(row["inside"].clone()).unwrap());
    }
    assert_eq!(super::artboard_union(&frames), Some(from_value(place["union"].clone()).unwrap()));
    assert_eq!(super::artboard_duplicate_origin(&frames, 1), Some(from_value(place["duplicate"].clone()).unwrap()));
    for row in rows(&fixture["names"]) {
        let names: Vec<String> = from_value(row["names"].clone()).unwrap();
        assert_eq!(super::artboard_next_name(&names.iter().map(String::as_str).collect::<Vec<_>>(), row["stem"].as_str().unwrap()), row["expected"].as_str().unwrap());
    }
    for row in rows(&fixture["selection"]) {
        let ids: Vec<String> = from_value(row["ids"].clone()).unwrap();
        let requested: Vec<String> = from_value(row["requested"].clone()).unwrap();
        let actual = super::artboard_export_selection(&ids.iter().map(String::as_str).collect::<Vec<_>>(), &requested.iter().map(String::as_str).collect::<Vec<_>>());
        assert_eq!(actual, from_value::<Option<Vec<usize>>>(row["expected"].clone()).unwrap());
    }
}
