//! 📦️ Paged raster samples retain their values under bounded scene preparation.

use semio_framework_test_fixtures::fixture_text;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_scene::preparation::{testkit, DocumentSceneError, DocumentSceneJob, DocumentSceneLimits};
use serde_json::{json, Value};

fn document() -> (DrawingSnapshot, Vec<[u8; 4]>) {
    let rows: Vec<Value> = serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🔣️.json")).unwrap();
    let mut source = rows.into_iter().find(|row| row["name"] == "shared asset geometry").unwrap()["document"].clone();
    let samples: Vec<[u8; 4]> = (0..1025).map(|i| [(i % 251) as u8, ((i * 3) % 253) as u8, ((i * 7) % 255) as u8, 255]).collect();
    let file = semio_framework_pixels::encode_png(&semio_framework_pixels::RasterImage { width: 1025, height: 1, pixels: samples.iter().flatten().copied().collect() }).unwrap();
    source["assets"]["shared"] = json!({"width": 1025, "height": 1, "mediaType": "image/png", "source": {"kind": "inline", "hash": semio_s_artifact_draw_drawing_model::picture_pixels::content_hash(&file), "data": semio_framework_value::bytes::encode_base64(&file)}});
    (serde_json::from_value(source).unwrap(), samples)
}

#[test]
fn paged_scene_samples_match_reference_across_short_turns() {
    let (document, samples) = document();
    let image = semio_framework_pixels::RasterImage { width: 1025, height: 1, pixels: samples.iter().flatten().copied().collect() };
    let reference = testkit::paged_raster_fixture(image);
    let mut job = DocumentSceneJob::new(&document, DocumentSceneLimits::default()).unwrap();
    let mut wallet = testkit::scene_wallet();
    let mut previous = 0;
    let mut completed = false;
    for _ in 0..100_000 {
        let progress = wallet.turn_effect(1, |work, effect| job.advance(1, work, effect)).unwrap();
        assert!(progress.work - previous <= 1);
        previous = progress.work;
        if progress.done { completed = true; break; }
    }
    assert!(completed);
    let plan = job.result().unwrap();
    let actual = &plan.assets.iter().find(|asset| asset.id == "shared").unwrap().image;
    assert_eq!((actual.width, actual.height), (reference.width, reference.height));
    assert_eq!(actual.samples.len(), samples.len());
    for (index, sample) in samples.iter().enumerate() {
        assert_eq!(actual.samples.get(index), Some(sample));
        assert_eq!(actual.samples.get(index), reference.samples.get(index));
    }
    let (mut owner, extra) = job.into_retirement();
    assert!(extra.is_none());
    semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(owner, wallet, 1);
    wallet.close_owned(plan);
}

#[test]
fn cancel_during_sample_copy_discards_unpublished_pages() {
    let (document, samples) = document();
    let mut job = DocumentSceneJob::new(&document, DocumentSceneLimits::default()).unwrap();
    let mut wallet = testkit::scene_wallet();
    let mut saw_partial = false;
    for _ in 0..100_000 {
        let progress = wallet.turn_effect(1, |work, effect| job.advance(1, work, effect)).unwrap();
        if progress.source_bytes >= 4 * 513 && progress.source_bytes < 4 * samples.len() { saw_partial = true; break; }
        assert!(!progress.done);
    }
    assert!(saw_partial);
    job.cancel();
    assert!(matches!(job.result(), Err(DocumentSceneError::Cancelled)));
    assert!(matches!(wallet.turn_effect(1, |work, effect| job.advance(1, work, effect)), Err(DocumentSceneError::Cancelled)));
    let (mut owner, plan) = job.into_retirement();
    assert!(plan.is_none());
    semio_s_artifact_draw_drawing_scene::draw_scene_funded_close!(owner, wallet, 1);
    assert!(owner.terminal_is_empty());
}
