use super::{erase_in_place, similar_selection};
use crate::RasterImage;

fn bytes(value: &serde_json::Value) -> Vec<u8> {
    value.as_array().expect("values").iter().flat_map(|entry| match entry.as_array() {
        Some(pixel) => pixel.iter().map(|channel| channel.as_u64().expect("channel") as u8).collect(),
        None => vec![entry.as_u64().expect("byte") as u8],
    }).collect()
}

#[test]
fn the_magic_eraser_takes_and_erases_the_similar_pixels_of_the_shared_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("fixture");
    let number = |value: &serde_json::Value| value.as_u64().expect("number") as u32;
    let original = RasterImage { width: number(&fixture["width"]), height: number(&fixture["height"]), pixels: bytes(&fixture["pixels"]) };
    for case in fixture["cases"].as_array().expect("cases") {
        let selection = case.get("selection").map(bytes);
        let coverage = similar_selection(&original, number(&case["seed"][0]), number(&case["seed"][1]), number(&case["tolerance"]) as u8, case["contiguous"].as_bool().expect("contiguous"), selection.as_deref()).expect("selection");
        assert_eq!(coverage, bytes(&case["coverage"]), "{}", case["name"]);
        let mut image = RasterImage { width: original.width, height: original.height, pixels: original.pixels.clone() };
        let changed = erase_in_place(&mut image, &coverage, case["mask"].as_bool().expect("mask")).expect("erase");
        assert_eq!(image.pixels, bytes(&case["expected"]), "{}", case["name"]);
        assert_eq!(changed, image.pixels != original.pixels, "{}", case["name"]);
    }
}

#[test]
fn a_seed_outside_the_image_is_refused() {
    let image = RasterImage { width: 1, height: 1, pixels: vec![0; 4] };
    assert!(similar_selection(&image, 1, 0, 0, false, None).is_err());
}
