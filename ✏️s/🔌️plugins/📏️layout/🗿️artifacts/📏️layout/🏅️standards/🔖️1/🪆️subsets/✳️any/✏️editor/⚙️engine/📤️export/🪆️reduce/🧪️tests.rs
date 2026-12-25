//! 🧪️ The size and pixel laws of picture reduction, from the neutral fixture.

use super::*;

#[test]
fn pictures_keep_what_the_output_shows_within_the_budget() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let pair = |value: &serde_json::Value| (value[0].as_u64().unwrap() as u32, value[1].as_u64().unwrap() as u32);
    for row in law["sizes"].as_array().unwrap() {
        let shown = (row["shown"][0].as_f64().unwrap(), row["shown"][1].as_f64().unwrap());
        let size = reduced_size(pair(&row["source"]), shown, row["dpi"].as_f64().unwrap() / 72.0, row["budget"].as_u64().unwrap());
        assert_eq!(size, pair(&row["size"]), "{row}");
    }
    for row in law["pixels"].as_array().unwrap() {
        let rgba: Vec<u8> = row["rgba"].as_array().unwrap().iter().map(|byte| byte.as_u64().unwrap() as u8).collect();
        let pixel = reduced_pixel(|index| rgba.get(index * 4..index * 4 + 4)?.try_into().ok(), pair(&row["source"]), pair(&row["target"]), 0, 0).unwrap();
        assert_eq!(pixel.to_vec(), row["expected"].as_array().unwrap().iter().map(|byte| byte.as_u64().unwrap() as u8).collect::<Vec<_>>(), "{row}");
    }
}
