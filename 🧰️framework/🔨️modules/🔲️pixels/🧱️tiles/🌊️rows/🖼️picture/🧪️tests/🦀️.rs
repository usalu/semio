//! 🧪️ The header forms of the picture fixture.
use super::*;
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("fixture")
}

fn bytes(row: &Value) -> Vec<u8> {
    const DIGITS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let (mut bits, mut count, mut out) = (0u32, 0u32, Vec::new());
    for digit in row["base64"].as_str().expect("base64").chars().filter(|digit| *digit != '=') {
        bits = bits << 6 | DIGITS.find(digit).expect("digit") as u32;
        count += 6;
        if count >= 8 {
            count -= 8;
            out.push((bits >> count) as u8);
        }
    }
    out
}

#[test]
fn headers_name_the_decoding_form() {
    for row in fixture()["cases"].as_array().expect("cases") {
        let layout = picture_layout(&bytes(row)).expect("layout");
        assert_eq!(layout.media_type, row["mediaType"].as_str().expect("type"));
        assert_eq!(u64::from(layout.width), row["width"].as_u64().expect("width"));
        assert_eq!(u64::from(layout.height), row["height"].as_u64().expect("height"));
        assert_eq!(layout.whole.map(PictureWholeReason::name), row["whole"].as_str());
    }
}
