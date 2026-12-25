//! 🧪️ Hex parsing and the document palette against the independent Pillow oracle's cases (`🔣️.json`).

use super::*;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("🔣️.json")).unwrap()
}

fn rgb(value: &serde_json::Value) -> [u8; 3] {
    std::array::from_fn(|channel| value[channel].as_u64().unwrap() as u8)
}

#[test]
fn hex_codes_match_the_oracle() {
    let cases = fixture();
    for case in cases["hex"].as_array().unwrap() {
        let [r, g, b] = rgb(&case["rgb"]);
        assert_eq!(parse_hex_color(case["text"].as_str().unwrap()), Some([r, g, b, 255]), "{case}");
    }
    for text in cases["refusedHex"].as_array().unwrap() {
        assert_eq!(parse_hex_color(text.as_str().unwrap()), None, "{text}");
    }
}

#[test]
fn document_colors_match_the_oracle() {
    for case in fixture()["used"].as_array().unwrap() {
        let pictures: Vec<(Vec<u8>, usize)> = case["pictures"].as_array().unwrap().iter().map(|picture| {
            let side = picture["side"].as_u64().unwrap() as usize;
            let mut pixels = Vec::with_capacity(side * side * 4);
            for run in picture["runs"].as_array().unwrap() {
                let [r, g, b] = rgb(&run["rgb"]);
                pixels.extend([r, g, b, 255].repeat(run["count"].as_u64().unwrap() as usize));
            }
            (pixels, side)
        }).collect();
        let held = used_paint_colors(pictures.iter().map(|(pixels, side)| (pixels.as_slice(), *side)), case["limit"].as_u64().unwrap() as usize);
        let expected: Vec<[u8; 3]> = case["expected"].as_array().unwrap().iter().map(rgb).collect();
        assert_eq!(held, expected, "{}", case["id"]);
    }
}
