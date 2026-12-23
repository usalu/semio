//! 🧪️ The shared strokes fed one point at a time end in the released samples.
use super::*;
use crate::schema::TonalRange;
use serde_json::Value;

fn bytes(value: &Value) -> Vec<u8> {
    let hex = value.as_str().unwrap();
    (0..hex.len()).step_by(2).map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap()).collect()
}

#[test]
fn a_live_stroke_holds_the_released_samples() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let image = &fixture["image"];
    let size = (image["width"].as_u64().unwrap() as u32, image["height"].as_u64().unwrap() as u32);
    for item in fixture["strokes"].as_array().unwrap() {
        let offset = || std::array::from_fn(|axis| item["retouch"]["offset"][axis].as_i64().unwrap() as i32);
        let range = || match item["retouch"]["range"].as_str().unwrap() {
            "shadows" => TonalRange::Shadows,
            "midtones" => TonalRange::Midtones,
            "highlights" => TonalRange::Highlights,
            _ => TonalRange::All,
        };
        let retouch = match item["retouch"]["kind"].as_str().unwrap() {
            "clone" => Retouch::Clone { offset: offset() },
            "heal" => Retouch::Heal { offset: offset() },
            "dodge" => Retouch::Dodge { range: range() },
            "burn" => Retouch::Burn { range: range() },
            _ => Retouch::Smudge,
        };
        let stroke = &item["stroke"];
        let number = |key: &str| stroke[key].as_u64().unwrap() as u32;
        let brush = LiveBrush { size: number("size"), hardness: number("hardness") as u8, strength: number("strength") as u8 };
        let mut live = LiveRetouch::new(retouch, brush, size, bytes(&image["pixels"]), None).unwrap();
        for point in stroke["points"].as_array().unwrap() {
            live.extend([point[0].as_i64().unwrap() as i32, point[1].as_i64().unwrap() as i32]).unwrap();
        }
        assert_eq!(live.pixels(), bytes(&item["expected"]).as_slice(), "{}", item["name"]);
    }
}
