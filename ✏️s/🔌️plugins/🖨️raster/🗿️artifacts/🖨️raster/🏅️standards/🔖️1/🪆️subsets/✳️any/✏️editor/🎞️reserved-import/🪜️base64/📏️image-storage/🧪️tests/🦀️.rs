//! 🧪️ The shared image-size vectors: at each limit and one byte over, in English and German.
use super::*;

#[test]
fn every_entry_way_follows_the_shared_limits() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("fixture.json")).unwrap();
    let number = |value: &serde_json::Value| value.as_u64().unwrap() as usize;
    assert_eq!(semio_os_spr::DOCUMENT_ARCHIVE_MAXIMUM_BYTES, number(&fixture["archiveBytes"]));
    assert_eq!(semio_os_spr::DOCUMENT_BACKBONE_OPERATION_MAXIMUM_PAYLOAD_BYTES, number(&fixture["syncOperationBytes"]));
    assert_eq!(IMAGE_BYTES_BUDGET, number(&fixture["imageBytesBudget"]));
    assert_eq!(SYNCABLE_IMAGE_BYTES, number(&fixture["syncableImageBytes"]));
    for row in fixture["cases"].as_array().unwrap() {
        for locale in ["en", "de"] {
            let width = number(&row["width"]) as u32;
            let released = row["releasedBytes"].as_u64().unwrap_or(0) as usize;
            let admission = admit_exchange(number(&row["heldBytes"]), released, number(&row["rawBytes"]), width, number(&row["height"]) as u32, locale);
            assert_eq!(admission.is_ok(), row["admitted"].as_bool().unwrap(), "{row}");
            let told = match admission {
                Ok(notice) => notice,
                Err(fault) => {
                    assert_eq!(fault.code.0, IMAGE_TOO_LARGE_CODE, "{row}");
                    assert!(fault.message.len() <= 224, "{row}");
                    Some(fault.message.to_string())
                }
            };
            assert_eq!(told.is_some(), row["noticed"].as_bool().unwrap(), "{row}");
            assert!(told.is_none_or(|told| told.contains(&format!("{width} × "))), "{row}");
        }
    }
}

fn filed(document: &mut RasterSnapshot, key: &str, width: u32, height: u32) {
    let image = semio_framework_pixels::RasterImage { width, height, pixels: vec![255; width as usize * height as usize * 4] };
    let asset = semio_s_artifact_raster_raster_model::RasterImageAsset { mime: "image/png".into(), data: semio_framework_pixels::encode_png(&image).expect("a PNG") };
    document.assets.insert(key.to_string(), semio_s_artifact_raster_raster_io::mint_raster_asset_child(key, &asset)).expect("the asset is filed");
}

fn resized_document(row: &serde_json::Value, width: u32, height: u32) -> RasterSnapshot {
    let mut document = semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();
    filed(&mut document, "painted", width, height);
    for index in 0..row["onePixelImages"].as_u64().unwrap() {
        filed(&mut document, &format!("dot-{index}"), 1, 1);
    }
    for id in ["resized", "twin"].into_iter().take(if row["twin"].as_bool().unwrap() { 2 } else { 1 }) {
        let mut layer = semio_s_artifact_raster_raster_model::create_layer_of_kind("pixel");
        if let RasterLayerNode::Pixel { id: layer_id, width: layer_width, height: layer_height, image_key, .. } = &mut layer {
            (*layer_id, *layer_width, *layer_height, *image_key) = (id.into(), Some(width), Some(height), Some("painted".into()));
        }
        document.layers.push(layer);
    }
    document
}

fn assert_resize_rows(twin: bool) {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("fixture.json")).unwrap();
    let side = |value: &serde_json::Value| value.as_u64().unwrap() as u32;
    let (from, to) = (&fixture["resize"]["from"], &fixture["resize"]["to"]);
    let width = side(&to["width"]);
    let height = (IMAGE_BYTES_BUDGET / 4 * 3 / 4 / width as usize) as u32;
    assert_eq!(stored_bytes(width as usize * height as usize * 4), IMAGE_BYTES_BUDGET);
    for row in fixture["resize"]["cases"].as_array().unwrap().iter().filter(|row| row["twin"].as_bool() == Some(twin)) {
        let document = resized_document(row, side(&from["width"]), side(&from["height"]));
        assert_eq!(held_bytes(&document) as u64, row["heldBytes"].as_u64().unwrap(), "{row}");
        let admission = admit_resize(&document, "resized", width, height, "en");
        assert_eq!(admission.is_ok(), row["admitted"].as_bool().unwrap(), "{row}");
        semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document);
    }
}

#[test]
fn enlarging_a_layer_releases_the_image_it_replaces() {
    assert_resize_rows(false);
}

#[test]
fn enlarging_one_of_two_layers_keeps_their_shared_image_counted() {
    assert_resize_rows(true);
}
