use super::*;
use crate::{apply_effect, Effect, Rect};

fn bytes(value: &serde_json::Value) -> Vec<u8> {
    value.as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u8).collect()
}

fn effect(value: &serde_json::Value) -> Effect {
    let number = |name: &str| value[name].as_i64().unwrap() as i32;
    match value["kind"].as_str().unwrap() {
        "exposure" => Effect::Exposure { exposure: number("exposure"), offset: number("offset"), gamma: number("gamma") as u32 },
        _ => Effect::Vibrance { vibrance: number("vibrance"), saturation: number("saturation") },
    }
}

#[test]
fn effects_and_cube_lookups_match_the_shared_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["effects"].as_array().unwrap() {
        let result = apply_effect(&effect(&case["effect"]), Rect { x: 0, y: 0, width: 16, height: 1 }, bytes(&fixture["input"]), None).unwrap();
        assert_eq!(result, bytes(&case["expected"]), "{}", case["effect"]);
    }
    for cube in fixture["lookups"].as_array().unwrap() {
        let parsed = parse_cube(cube["text"].as_str().unwrap()).unwrap();
        assert_eq!(parsed.table.concat(), bytes(&cube["table"]), "{}", cube["name"]);
        for sample in cube["samples"].as_array().unwrap() {
            let color: [u8; 3] = bytes(&sample["color"]).try_into().unwrap();
            assert_eq!(lookup(parsed.size, &parsed.table, color).to_vec(), bytes(&sample["expected"]));
        }
    }
    for text in fixture["refused"].as_array().unwrap() {
        assert!(parse_cube(text.as_str().unwrap()).is_err(), "{text}");
    }
}
