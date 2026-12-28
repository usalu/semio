//! 🖼️ An imported picture ends as one image layer through the registered retained job, as the plugin host drives it.

use super::*;
use semio_framework_test_fixtures::fixture_text;

fn import(payload: &str) -> DrawingCommand {
    DrawingCommand::ImportImage(import_image::ImportImage { payload: payload.into(), name: Some("Artwork.png".into()), parent_id: None, insert_index: None, x: None, y: None, replace_id: None })
}

#[semio_framework_async_macros::async_test]
async fn an_imported_picture_publishes_one_layer_and_one_asset() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../🎮️commands/📥️import-image/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let (mut app, meta) = inline_selection_app().await;
    let before = app.snapshot().unwrap();
    for (index, row) in fixture["cases"].as_array().unwrap().iter().take(2).enumerate() {
        let (_, receipt) = settled(&mut app, import(row["input"]["payload"].as_str().unwrap()), &meta).await;
        assert_one_artifact_publication(&receipt);
        let after = app.snapshot().unwrap();
        assert_eq!(after.layers.len(), before.layers.len() + index + 1);
        assert_eq!(after.assets.len(), before.assets.len() + index + 1);
    }
}

#[semio_framework_async_macros::async_test]
async fn a_picture_of_several_hundred_thousand_pixels_publishes_the_pixels_a_third_party_wrote() {
    let (width, height) = (640_u32, 480_u32);
    let pixels: Vec<u8> = (0..width * height).flat_map(|at| [(at % 251) as u8, (at % 241) as u8, (at % 239) as u8, 255]).collect();
    let mut encoded = Vec::new();
    let mut encoder = png::Encoder::new(&mut encoded, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().unwrap().write_image_data(&pixels).unwrap();
    let (mut app, meta) = inline_selection_app().await;
    let (_, receipt) = settled(&mut app, import(&format!("data:image/png;base64,{}", base64_codec::base64_standard_encode(&encoded))), &meta).await;
    assert_one_artifact_publication(&receipt);
    let after = app.snapshot().unwrap();
    let asset = after.assets.values().next().expect("one image asset");
    assert_eq!((asset.width, asset.height), (width, height));
    assert_eq!(asset.bytes(), &encoded[..]);
}

/// ⛽️ Law: a picture whose decoding takes more than one turn's work is imported: the job ends its turn with work to spare for what the turn
/// still charges behind it.
#[semio_framework_async_macros::async_test]
async fn a_picture_that_takes_several_turns_stays_inside_its_loan() {
    let (width, height) = (200_u32, 200_u32);
    let pixels: Vec<u8> = (0..width * height * 4).map(|at| (at.wrapping_add(1).wrapping_mul(2_654_435_761) >> 13) as u8).collect();
    let mut encoded = Vec::new();
    let mut encoder = png::Encoder::new(&mut encoded, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().unwrap().write_image_data(&pixels).unwrap();
    let (mut app, meta) = inline_selection_app().await;
    let (_, receipt) = settled(&mut app, import(&format!("data:image/png;base64,{}", base64_codec::base64_standard_encode(&encoded))), &meta).await;
    assert_one_artifact_publication(&receipt);
    assert_eq!(app.snapshot().unwrap().assets.values().next().expect("one image asset").bytes(), &encoded[..]);
}
