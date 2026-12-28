//! 🧪️ The slider mapping and its pixels against the shared cases.

use super::*;
use crate::{apply_effect, Rect};
use serde_json::Value;

fn adjustments(value: &Value) -> ImageAdjustments {
    let whole = |name: &str| value[name].as_i64().unwrap() as i32;
    ImageAdjustments { brightness: whole("brightness"), contrast: whole("contrast"), saturation: whole("saturation"), hue: whole("hue"), warmth: whole("warmth"), invert: value["invert"].as_bool().unwrap() }
}

fn bytes(value: &Value) -> Vec<u8> {
    value.as_array().unwrap().iter().map(|byte| byte.as_u64().unwrap() as u8).collect()
}

fn kind(effect: &Effect) -> &'static str {
    match effect {
        Effect::Curves { .. } => "curves",
        Effect::HueSaturation { .. } => "hueSaturation",
        Effect::ColorBalance { .. } => "colorBalance",
        _ => "other",
    }
}

fn painted(adjust: &ImageAdjustments, rgb: &[u8]) -> Vec<u8> {
    let rect = Rect { x: 0, y: 0, width: rgb.len() as u32 / 3, height: 1 };
    let start: Vec<u8> = rgb.chunks_exact(3).flat_map(|pixel| [pixel[0], pixel[1], pixel[2], 255]).collect();
    let done = adjustment_effects(adjust).unwrap().iter().fold(start, |pixels, effect| apply_effect(effect, rect, pixels, None).unwrap());
    done.chunks_exact(4).flat_map(|pixel| [pixel[0], pixel[1], pixel[2]]).collect()
}

#[test]
fn image_adjustments_match_the_shared_cases() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let rgb = bytes(&fixture["rgb"]);
    for row in fixture["cases"].as_array().unwrap() {
        let adjust = adjustments(&row["adjust"]);
        assert_eq!(adjustment_cache_key(&adjust), row["key"].as_str().unwrap(), "{row}");
        assert_eq!(adjustment_effects(&adjust).unwrap().len(), row["effects"].as_array().unwrap().len(), "{row}");
        let tolerance = row["tolerance"].as_u64().unwrap() as u8;
        for (actual, expected) in painted(&adjust, &rgb).into_iter().zip(bytes(&row["pixels"])) {
            assert!(actual.abs_diff(expected) <= tolerance, "{row}: {actual} != {expected}");
        }
    }
    let order = adjustments(&fixture["order"]["adjust"]);
    let kinds: Vec<&str> = fixture["order"]["kinds"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect();
    assert_eq!(adjustment_effects(&order).unwrap().iter().map(kind).collect::<Vec<_>>(), kinds);
    for row in fixture["refusals"].as_array().unwrap() {
        let refused = adjustment_effects(&adjustments(&row["adjust"])).unwrap_err();
        assert_eq!(refused.0, row["field"].as_str().unwrap(), "{row}");
    }
}
