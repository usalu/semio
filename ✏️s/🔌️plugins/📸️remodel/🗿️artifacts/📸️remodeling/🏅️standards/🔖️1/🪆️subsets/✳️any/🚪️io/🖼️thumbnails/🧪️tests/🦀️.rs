use super::*;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{RemodelingContentDigest, RemodelingContentKind};

fn descriptor(bytes: &[u8], width: u32, height: u32, mime: &str) -> ThumbnailBlob {
    let mut digest = RemodelingContentDigest::default(); digest.record(bytes);
    ThumbnailBlob { content_id: digest.content_id(RemodelingContentKind::Image), mime: mime.into(), width, height, byte_length: bytes.len() as u32, leaf_count: bytes.len().div_ceil(4096) as u32 }
}

#[test]
fn third_party_png_fixture_and_malformed_images() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("fixture");
    let width = fixture["width"].as_u64().unwrap() as u32;
    let height = fixture["height"].as_u64().unwrap() as u32;
    let pixels: Vec<u8> = fixture["pixels"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    let mut encoded = Vec::new();
    { let mut encoder = png::Encoder::new(&mut encoded, width, height); encoder.set_color(png::ColorType::Rgba); encoder.set_depth(png::BitDepth::Eight); let mut writer = encoder.write_header().unwrap(); writer.write_image_data(&pixels).unwrap(); }
    let blob = descriptor(&encoded, width, height, "image/png");
    assert!(verify_thumbnail_encoded(&blob, &encoded));
    let mut job = ThumbnailAdmission::new("source-a", THUMBNAIL_RECIPE, "image/png", width, height, encoded.clone()).expect("admission");
    assert!(matches!(job.advance(0), ThumbnailAdmissionProgress::Working));
    let mut prepared = None;
    for _ in 0..100_000 {
        let before = job.hashed_bytes().0;
        let progress = job.advance(16);
        assert!(job.hashed_bytes().0.saturating_sub(before) <= 16);
        match progress {
            ThumbnailAdmissionProgress::Working => {},
            ThumbnailAdmissionProgress::Complete(result) => { prepared = Some(result); break; },
            ThumbnailAdmissionProgress::Failed(error) => panic!("admission: {error:?}"),
        }
    }
    let prepared = prepared.expect("bounded admission completed");
    assert_eq!(prepared.binding.source_content_id, "source-a");
    assert_eq!(prepared.binding.blob.as_ref(), Some(&blob));
    assert_eq!(prepared.chunks.iter().flat_map(|chunk| chunk.0.iter().copied()).collect::<Vec<_>>(), encoded);
    assert!(ThumbnailAdmission::new("source-a", "unknown-recipe", "image/png", width, height, encoded.clone()).is_err());
    assert!(ThumbnailAdmission::new("bad source", THUMBNAIL_RECIPE, "image/png", width, height, encoded.clone()).is_err());
    assert!(!verify_thumbnail_encoded(&descriptor(&encoded, width + 1, height, "image/png"), &encoded));
    assert!(!verify_thumbnail_encoded(&descriptor(&encoded, width, height, "image/jpeg"), &encoded));
    let truncated = &encoded[..encoded.len() / 2];
    assert!(!verify_thumbnail_encoded(&descriptor(truncated, width, height, "image/png"), truncated));
    let mut corrupt = encoded.clone();
    let last = corrupt.len() - 1; corrupt[last] ^= 1;
    assert!(!verify_thumbnail_encoded(&descriptor(&corrupt, width, height, "image/png"), &corrupt));
    let mut invalid_job = ThumbnailAdmission::new("source-a", THUMBNAIL_RECIPE, "image/png", width, height, corrupt).expect("header admitted");
    let mut refused = false;
    for _ in 0..100_000 {
        match invalid_job.advance(16) {
            ThumbnailAdmissionProgress::Working => {},
            ThumbnailAdmissionProgress::Failed(ThumbnailAdmissionError::InvalidEncoding) => { refused = true; break; },
            _ => break,
        }
    }
    assert!(refused, "corrupted bytes were not refused");
    let oversized = vec![0u8; 65537];
    assert!(!verify_thumbnail_encoded(&descriptor(&oversized, width, height, "image/png"), &oversized));
}

#[test]
fn jpeg_is_decoded_under_the_thumbnail_pixel_limit() {
    let encoded = jpg::encode_jpg(&jpg::blank_jpg_snapshot(), &jpg::JpgEncodeOptions::default()).expect("jpeg");
    let blob = descriptor(&encoded, 1, 1, "image/jpeg");
    assert!(verify_thumbnail_encoded(&blob, &encoded));
    let truncated = &encoded[..encoded.len() / 2];
    assert!(!verify_thumbnail_encoded(&descriptor(truncated, 1, 1, "image/jpeg"), truncated));
}
