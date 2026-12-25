//! 🧪️ Resampling against the independent Pillow oracle's cases (`🔣️.json`), compared premultiplied: a nearly transparent
//! texel's colour carries no precision.

use super::*;

fn decoded(value: &serde_json::Value) -> Vec<u8> {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.decode(value.as_str().unwrap()).unwrap()
}

fn premultiplied(pixels: &[u8]) -> Vec<u8> {
    pixels.chunks_exact(4).flat_map(|texel| { let alpha = u32::from(texel[3]); [0, 1, 2].map(|channel| ((u32::from(texel[channel]) * alpha + 127) / 255) as u8).into_iter().chain([texel[3]]).collect::<Vec<_>>() }).collect()
}

#[test]
fn placing_a_picture_matches_the_oracle() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for case in fixture["place"].as_array().unwrap() {
        let number = |key: &str| case[key].as_u64().unwrap() as usize;
        let held = place_picture(&decoded(&case["source"]), number("width"), number("height"), number("side"));
        assert_eq!(held, decoded(&case["expected"]), "{}", case["id"]);
    }
}

#[test]
fn resampling_matches_the_oracle() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for case in fixture["resample"].as_array().unwrap() {
        let (from, to) = (case["from"].as_u64().unwrap() as usize, case["to"].as_u64().unwrap() as usize);
        let smooth = case["smooth"].as_bool().unwrap();
        let held = premultiplied(&resample_paint(&decoded(&case["source"]), from, to, smooth));
        let expected = premultiplied(&decoded(&case["expected"]));
        assert_eq!(held.len(), expected.len(), "{}", case["id"]);
        let worst = held.iter().zip(&expected).map(|(left, right)| left.abs_diff(*right)).max().unwrap_or(0);
        assert!(worst <= if smooth { 2 } else { 0 }, "{}: off by {worst}", case["id"]);
    }
}
