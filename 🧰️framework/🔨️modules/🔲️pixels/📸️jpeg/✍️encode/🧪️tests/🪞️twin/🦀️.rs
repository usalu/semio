//! 🧪️ The banded writer reproduces the files of its TypeScript twin byte for byte.
use super::JpegRowEncoder;

#[test]
fn shared_files_match_the_typescript_twin() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for row in cases["cases"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let number = |key: &str| row[key].as_u64().unwrap() as u32;
        let (width, height) = (number("width"), number("height"));
        let background: [u8; 3] = std::array::from_fn(|at| row["background"][at].as_u64().unwrap() as u8);
        let mut pixels = Vec::new();
        for y in 0..height {
            for x in 0..width {
                let third = width.div_ceil(3);
                let alpha = if x < third { 255 } else if x < 2 * third { 128 } else { 0 };
                pixels.extend_from_slice(&[(x * 255 / (width - 1).max(1)) as u8, (y * 255 / (height - 1).max(1)) as u8, ((x + y) * 2) as u8, alpha]);
            }
        }
        let mut encoder = JpegRowEncoder::new(width, height, number("quality") as u8, background).unwrap();
        let mut file = Vec::new();
        while !encoder.done() {
            let mut page = Vec::with_capacity(JpegRowEncoder::MAXIMUM_APPEND_BYTES);
            encoder.encode(&pixels, 0, &mut page).unwrap();
            file.append(&mut page);
        }
        assert_eq!(file.iter().map(|byte| format!("{byte:02x}")).collect::<String>(), fixture["files"][name].as_str().unwrap(), "{name}");
    }
}
