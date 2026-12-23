//! 🧪️ The preset fixture through the Rust law.
use super::*;
use serde_json::Value;

fn brush(value: &Value) -> BrushPreset {
    let number = |key: &str| value[key].as_f64().unwrap();
    BrushPreset::new(value["name"].as_str().unwrap(), number("size"), number("hardness"), number("opacity"), value["pressureSize"].as_bool().unwrap(), value["pressureOpacity"].as_bool().unwrap())
}

fn fixture() -> Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()
}

#[test]
fn saving_and_deleting_give_the_fixtures_texts() {
    let mut text = String::new();
    for step in fixture()["steps"].as_array().unwrap() {
        let next = if step["do"] == "save" { save_brush_preset(&text, &brush(&step["brush"])) } else { delete_brush_preset(&text, step["name"].as_str().unwrap()) };
        assert_eq!(next.as_deref(), step["text"].as_str(), "{step}");
        text = next.unwrap_or(text);
    }
}

#[test]
fn stepping_refusal_and_automatic_names_follow_the_fixture() {
    let fixture = fixture();
    for row in fixture["stepping"].as_array().unwrap() {
        let presets = all_brush_presets(row["text"].as_str().unwrap());
        assert_eq!(stepped_brush_preset(&presets, &brush(&row["current"]), row["forward"].as_bool().unwrap()).unwrap().name, row["expect"].as_str().unwrap());
    }
    for text in fixture["refused"].as_array().unwrap() {
        assert!(parse_brush_presets(text.as_str().unwrap()).is_none(), "{text}");
    }
    assert_eq!(automatic_preset_name(&brush(&fixture["automaticName"]["brush"])), fixture["automaticName"]["expect"].as_str().unwrap());
}
