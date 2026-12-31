//! 🧪️ The shared image-size vectors: at each limit and one byte over, in English and German.
use super::*;

#[test]
fn an_edit_that_replaces_images_counts_the_old_pixels_too() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("full.json")).unwrap();
    for row in fixture["rewritten"].as_array().unwrap() {
        let number = |key: &str| row[key].as_u64().unwrap() as usize;
        assert_eq!(rewritten_pixels(number("raw"), stored_bytes(number("replacedRaw"))), number("counted"), "{row}");
    }
}

#[test]
fn images_admitted_between_two_saves_add_up() {
    semio_framework_trace::grant_guest_linear_memory(Some(1 << 30));
    let fixture: serde_json::Value = serde_json::from_str(include_str!("full.json")).unwrap();
    let row = &fixture["sequence"];
    let raw = row["raw"].as_u64().unwrap() as usize;
    semio_os_spr::record_document_archive_extent(row["saved"].as_u64().unwrap() as usize);
    for expected in row["admitted"].as_array().unwrap() {
        let admitted = admit_archive(semio_os_spr::document_archive_extent(), raw, "en").is_ok();
        assert_eq!(Some(admitted), expected.as_bool(), "{row}");
        if admitted {
            note_new_pixels(raw);
        }
    }
    semio_os_spr::record_document_archive_extent(row["savedAgain"].as_u64().unwrap() as usize);
    assert_eq!(Some(admit_archive(semio_os_spr::document_archive_extent(), raw, "en").is_ok()), row["afterSave"].as_bool(), "{row}");
    semio_os_spr::record_document_archive_extent(0);
}

#[test]
fn the_extent_is_read_from_the_start_of_the_base64_text() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("header-extent.json")).unwrap();
    for row in fixture["headers"].as_array().unwrap().iter().filter(|row| row["decodable"].as_bool() == Some(true)) {
        let text = row["base64"].as_str().unwrap();
        let whole = header_extent(&semio_framework_io_base64::base64_standard_decode(text.as_bytes()).unwrap());
        assert_eq!(prefix_extent(text), whole, "{row}");
        assert_eq!(prefix_extent(&format!("{text}{}", "A".repeat(2 * HEADER_PREFIX_CHARACTERS))).is_some(), whole.is_some() && !text.ends_with('='), "{row}");
    }
}

#[test]
fn the_limits_follow_the_granted_memory() {
    let law: serde_json::Value = serde_json::from_str(include_str!("grants.json")).unwrap();
    for row in law["cases"].as_array().unwrap() {
        let archive = loadable_archive_bytes_for(row["granted"].as_u64().map(|bytes| bytes as usize));
        assert_eq!((archive, archive / 8 * 3), (row["archive"].as_u64().unwrap() as usize, row["budget"].as_u64().unwrap() as usize), "{row}");
    }
    let raw = law["photoRawBytes"].as_u64().unwrap() as usize;
    assert!(admit_exchange(0, 0, raw, 2048, 2048, "en").is_ok(), "a guest told nothing still takes one photo");
    let Err(refusal) = admit_exchange(stored_bytes(raw), 0, raw, 2048, 2048, "de") else { panic!("the second photo is refused") };
    assert_eq!(refusal.code.0, IMAGE_TOO_LARGE_SMALL_DEVICE_CODE);
}

#[test]
fn a_full_document_takes_no_new_image() {
    semio_framework_trace::grant_guest_linear_memory(Some(1 << 30));
    let fixture: serde_json::Value = serde_json::from_str(include_str!("full.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        for locale in ["en", "de"] {
            let admission = admit_archive(row["extent"].as_u64().unwrap() as usize, row["raw"].as_u64().unwrap() as usize, locale);
            assert_eq!(admission.is_ok(), row["admitted"].as_bool().unwrap(), "{row}");
            if let Err(fault) = admission {
                assert_eq!(fault.code.0, DOCUMENT_FULL_CODE, "{row}");
            }
        }
    }
}

#[test]
fn every_entry_way_follows_the_shared_limits() {
    semio_framework_trace::grant_guest_linear_memory(Some(1 << 30));
    let fixture: serde_json::Value = serde_json::from_str(include_str!("fixture.json")).unwrap();
    let number = |value: &serde_json::Value| value.as_u64().unwrap() as usize;
    assert_eq!(semio_os_spr::DOCUMENT_ARCHIVE_MAXIMUM_BYTES, number(&fixture["archiveBytes"]));
    assert_eq!(semio_os_spr::DOCUMENT_BACKBONE_OPERATION_MAXIMUM_PAYLOAD_BYTES, number(&fixture["syncOperationBytes"]));
    assert_eq!(IMAGE_BYTES_BUDGET, number(&fixture["imageBytesBudget"]));
    assert_eq!(IMAGE_EDIT_BYTES, number(&fixture["imageEditBytes"]));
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
    let fixture: serde_json::Value = serde_json::from_str(include_str!("fixture.json")).unwrap();
    let filler = &fixture["resize"]["filler"];
    filed(&mut document, "filler", filler["width"].as_u64().unwrap() as u32, filler["height"].as_u64().unwrap() as u32);
    for index in 0..row["onePixelImages"].as_u64().unwrap() {
        filed(&mut document, &format!("dot-{index}"), 1, 1);
    }
    for id in ["resized", "twin"].into_iter().take(if row["twin"].as_bool().unwrap() { 2 } else { 1 }) {
        let mut layer = semio_s_artifact_raster_raster_model::create_layer_of_kind("pixel").expect("a layer kind");
        if let RasterLayerNode::Pixel { id: layer_id, width: layer_width, height: layer_height, image_key, .. } = &mut layer {
            (*layer_id, *layer_width, *layer_height, *image_key) = (id.into(), Some(width), Some(height), Some("painted".into()));
        }
        document.layers.push(layer);
    }
    document
}

fn assert_resize_rows(twin: bool) {
    semio_framework_trace::grant_guest_linear_memory(Some(1 << 30));
    let fixture: serde_json::Value = serde_json::from_str(include_str!("fixture.json")).unwrap();
    let side = |value: &serde_json::Value| value.as_u64().unwrap() as u32;
    let (from, to) = (&fixture["resize"]["from"], &fixture["resize"]["to"]);
    let width = side(&to["width"]);
    let height = side(&to["height"]);
    let filler = &fixture["resize"]["filler"];
    assert_eq!(stored_bytes(width as usize * height as usize * 4) + stored_bytes(side(&filler["width"]) as usize * side(&filler["height"]) as usize * 4), IMAGE_BYTES_BUDGET);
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

#[test]
fn a_header_states_the_extent_and_refuses_before_decoding() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("header-extent.json")).unwrap();
    let bytes = |value: &serde_json::Value| semio_framework_io_base64::base64_standard_decode(value.as_str().unwrap()).expect("base64");
    let side = |value: &serde_json::Value| value.as_u64().unwrap() as u32;
    for row in fixture["headers"].as_array().unwrap() {
        assert_eq!(header_extent(&bytes(&row["base64"])), Some((side(&row["width"]), side(&row["height"]))), "{}", row["name"]);
    }
    for row in fixture["unknown"].as_array().unwrap() {
        assert_eq!(header_extent(&bytes(row)), None, "{row}");
    }
    let empty = semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();
    for row in fixture["admission"].as_array().unwrap() {
        for locale in ["en", "de"] {
            let judged = admit_header(&empty, &bytes(&row["base64"]), locale);
            assert_eq!(judged.is_ok(), row["admitted"].as_bool().unwrap(), "{row}");
            assert!(judged.err().is_none_or(|fault| fault.code.0 == IMAGE_TOO_LARGE_CODE), "{row}");
        }
    }
}

#[test]
fn an_oversized_import_keeps_its_shape_within_the_fit_extent() {
    let fixture: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/📐️picture-limit/🧪️tests/🧫️fixtures/fitted-picture.json")).unwrap();
    let extent = |row: &serde_json::Value| {
        let side = |key: &str| u32::try_from(row[key].as_u64().unwrap()).unwrap();
        (side("width"), side("height"))
    };
    let mut matched = 0;
    for row in fixture.iter().filter(|row| row["maximumPixels"].as_u64() == Some(IMPORT_FIT_PIXELS)) {
        let (from, to) = (extent(row), extent(&row["fitted"]));
        let fitted = fitted_extent(from.0, from.1);
        assert_eq!(fitted, to, "{row}");
        assert!(u64::from(fitted.0) * u64::from(fitted.1) <= IMPORT_FIT_PIXELS, "{row}");
        matched += 1;
        if from != fitted {
            for locale in ["en", "de"] {
                assert!(fit_notice(from, fitted, None, locale).contains(&format!("{} × {}", fitted.0, fitted.1)), "{row}");
            }
        }
    }
    assert!(matched > 0, "the shared fixture includes the native import budget");
}

#[test]
fn psd_and_psb_header_extent_uses_width_after_height() {
    for version in [1_u16, 2] {
        let mut bytes = b"8BPS".to_vec(); bytes.extend_from_slice(&version.to_be_bytes()); bytes.extend_from_slice(&[0; 6]); bytes.extend_from_slice(&3_u16.to_be_bytes()); bytes.extend_from_slice(&4_u32.to_be_bytes()); bytes.extend_from_slice(&6_u32.to_be_bytes()); bytes.extend_from_slice(&8_u16.to_be_bytes()); bytes.extend_from_slice(&3_u16.to_be_bytes());
        assert_eq!(header_extent(&bytes), Some((6, 4))); assert_eq!(header_extent(&bytes[..21]), None);
    }
}
