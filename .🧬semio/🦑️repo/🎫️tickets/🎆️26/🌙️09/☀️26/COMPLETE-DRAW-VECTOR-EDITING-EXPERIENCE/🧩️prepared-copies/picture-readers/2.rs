//! 🖼️ A photo's file and its decoded raster are shared by every later preparation: a pointer move copies no picture bytes.

use semio_framework_test_fixtures::fixture_text;
use semio_s_artifact_draw_drawing_model::{picture_pixels, snapshot::DrawingSnapshot};
use semio_s_artifact_draw_drawing_scene::preparation::{testkit, DocumentScenePlan, DocumentSceneJob, DocumentSceneLimits};
use serde_json::{json, Value};

const PHOTO_BYTES: usize = 5_000_000;

fn chunk_crc(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(u32::MAX, |crc, &byte| (0..8).fold(crc ^ u32::from(byte), |crc, _| (crc >> 1) ^ (0xedb8_8320 & (crc & 1).wrapping_neg())))
}

fn photo() -> Vec<u8> {
    let mut file = semio_framework_pixels::encode_png(&semio_framework_pixels::RasterImage { width: 64, height: 32, pixels: [10, 120, 240, 255].repeat(64 * 32) }).unwrap();
    let end = file.split_off(file.len() - 12);
    let mut private = b"prVt".to_vec();
    private.resize(4 + PHOTO_BYTES, 7);
    file.extend((PHOTO_BYTES as u32).to_be_bytes());
    file.extend_from_slice(&private);
    file.extend(chunk_crc(&private).to_be_bytes());
    file.extend(end);
    file
}

fn document() -> DrawingSnapshot {
    let rows: Vec<Value> = serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🔣️.json")).unwrap();
    let mut source = rows.into_iter().find(|row| row["name"] == "shared asset geometry").unwrap()["document"].clone();
    let file = photo();
    source["assets"]["shared"] = json!({"width": 64, "height": 32, "mediaType": "image/png", "source": {"kind": "inline", "hash": picture_pixels::content_hash(&file), "data": semio_framework_value::bytes::encode_base64(&file)}});
    serde_json::from_value(source).unwrap()
}

fn prepare(document: &DrawingSnapshot, wallet: &mut testkit::Wallet) -> (DocumentScenePlan, bool) {
    let mut job = DocumentSceneJob::new(document, DocumentSceneLimits::default()).unwrap();
    let mut decoded = false;
    for _ in 0..1_000_000 {
        let progress = wallet.turn_effect(4096, |work, effect| job.advance(4096, work, effect)).unwrap();
        decoded |= progress.phase == "pixels";
        if progress.done {
            let plan = job.result().unwrap();
            let (mut owner, extra) = job.into_retirement();
            assert!(extra.is_none());
            semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(owner, wallet, 1);
            return (plan, decoded);
        }
    }
    panic!("preparation did not finish");
}

#[test]
fn a_later_preparation_shares_the_photo_and_its_raster() {
    let document = document();
    let mut wallet = testkit::scene_wallet();
    let (first, _) = prepare(&document, &mut wallet);
    let (second, decoded_again) = prepare(&document, &mut wallet);
    let (before, after) = (&first.assets[0], &second.assets[0]);
    assert!(!decoded_again);
    assert!(std::sync::Arc::ptr_eq(&before.image, &after.image));
    let (held, shared) = (before.picture.as_ref().unwrap(), after.picture.as_ref().unwrap());
    assert!(held.bytes.len() > PHOTO_BYTES);
    assert!(std::sync::Arc::ptr_eq(&held.bytes, &shared.bytes));
    wallet.close_owned(first);
    wallet.close_owned(second);
}
