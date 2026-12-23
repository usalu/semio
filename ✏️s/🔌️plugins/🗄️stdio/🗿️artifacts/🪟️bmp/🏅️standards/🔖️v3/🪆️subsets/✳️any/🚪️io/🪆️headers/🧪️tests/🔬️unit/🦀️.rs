//! 🧪️ BMP header and RLE variants against language-neutral fixtures and the `image` crate.
use crate::schema::operations::bmp_rgba8_preview;
use crate::standards::v_v3::subsets::any::io::{decode_bmp, decode_bmp_noticed, encode_bmp};
use semio_framework_test_fixtures::fixture_text;

fn cases() -> Vec<serde_json::Value> {
    let fixtures: serde_json::Value = serde_json::from_str(fixture_text!("../🧫️fixtures/🔣️.json")).unwrap();
    fixtures["cases"].as_array().unwrap().clone()
}

fn bytes(hex: &serde_json::Value) -> Vec<u8> {
    let hex = hex.as_str().unwrap();
    (0..hex.len()).step_by(2).map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap()).collect()
}

fn oracle(data: &[u8]) -> Vec<u8> {
    image::load_from_memory_with_format(data, image::ImageFormat::Bmp).expect("image crate reads the file").to_rgba8().into_raw()
}

#[test]
fn every_variant_decodes_to_the_fixture_pixels_and_matches_the_image_crate() {
    for case in cases() {
        let name = case["name"].as_str().unwrap();
        let data = bytes(&case["hex"]);
        let noticed = decode_bmp_noticed(&data).unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_eq!((u64::from(noticed.value.image.width), u64::from(noticed.value.image.height)), (case["width"].as_u64().unwrap(), case["height"].as_u64().unwrap()), "{name}");
        let pixels = bmp_rgba8_preview(&noticed.value).unwrap();
        let expected: Vec<u8> = case["rgba"].as_array().unwrap().iter().flat_map(|pixel| pixel.as_array().unwrap().iter().map(|lane| lane.as_u64().unwrap() as u8)).collect();
        assert_eq!(pixels, expected, "{name}");
        let codes: Vec<&str> = noticed.notices.iter().map(|notice| notice.code.as_str()).collect();
        assert_eq!(serde_json::json!(codes), case["notices"], "{name}");
        assert_eq!(oracle(&data), expected, "{name}");
    }
}

#[test]
fn a_variant_written_back_keeps_every_pixel_for_both_readers() {
    for case in cases() {
        let name = case["name"].as_str().unwrap();
        let snapshot = decode_bmp(&bytes(&case["hex"])).unwrap();
        let written = encode_bmp(&snapshot).unwrap();
        assert_eq!(decode_bmp(&written).unwrap(), snapshot, "{name}");
        assert_eq!(oracle(&written), bmp_rgba8_preview(&snapshot).unwrap(), "{name}");
    }
}

#[test]
fn a_run_that_leaves_the_image_is_refused() {
    let mut data = bytes(&cases().iter().find(|case| case["name"] == "RLE8 runs and absolute run").unwrap()["hex"]);
    let offset = u32::from_le_bytes(data[10..14].try_into().unwrap()) as usize;
    data[offset] = 200;
    assert!(decode_bmp(&data).unwrap_err().contains("leaves the image"));
}
