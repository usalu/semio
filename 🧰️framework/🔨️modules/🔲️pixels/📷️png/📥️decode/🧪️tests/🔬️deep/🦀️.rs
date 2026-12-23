//! 🧪️ 16-bit PNG files of the colour fixture, whose pixels come from `pngjs`.
use crate::decode_png;

fn base64(text: &str) -> Vec<u8> {
    let (mut bits, mut count, mut out) = (0u32, 0, Vec::new());
    for byte in text.bytes().filter(|&byte| byte != b'=') {
        let value = match byte { b'A'..=b'Z' => byte - b'A', b'a'..=b'z' => byte - b'a' + 26, b'0'..=b'9' => byte - b'0' + 52, b'+' => 62, _ => 63 };
        bits = (bits << 6) | u32::from(value);
        count += 6;
        if count >= 8 {
            count -= 8;
            out.push((bits >> count) as u8);
        }
    }
    out
}

#[test]
fn sixteen_bit_samples_round_to_the_third_party_pixels() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../../../🌈️colour/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for row in law["deep"].as_array().unwrap().iter().filter(|row| row["name"].as_str().unwrap().starts_with("png")) {
        let expected: Vec<u8> = row["rgba"].as_array().unwrap().iter().map(|byte| byte.as_u64().unwrap() as u8).collect();
        assert_eq!(decode_png(&base64(row["file"].as_str().unwrap())).unwrap().pixels, expected, "{}", row["name"]);
    }
}
