//! 🧪️ Exercises worker raster offers and codec retirement against neutral pixel fixtures.
use super::*;
use semio_framework_job::{root_cancel_token, Generation, OperationId, StepBudget, StepContext};
use semio_framework_value::{RetainedCloneGrant, RetainedWorkPoll};
use serde_json::Value;

fn run<T>(grant: RetainedCloneGrant, run: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> T) -> T {
    let mut progress = RetainedCloneProgress::default();
    let mut sequence = 0;
    let budget = StepBudget::new(1_000_000, u64::MAX, grant);
    let mut cx = StepContext::new(OperationId(1), Generation(1), budget, root_cancel_token(), || Some(0), &mut sequence, &mut progress);
    cx.with_original_effect(grant, |_, effect| run(effect)).unwrap().unwrap().0
}

#[test]
fn raster_decoder_publishes_actual_pixels_after_its_backing_retires() {
    let rows: Vec<Value> = serde_json::from_str(include_str!("codec.json")).unwrap();
    let stock = RetainedCloneGrant {
        maximum_items: 64,
        maximum_copy_bytes: 4 * 1024 * 1024,
        maximum_capacity_bytes: 4 * 1024 * 1024,
        maximum_release_bytes: 16 * 1024 * 1024,
        maximum_depth: 64,
    };
    for row in rows {
        let mime = if row["mime"] == "png" { RasterDecodeMime::Png } else { RasterDecodeMime::Jpeg };
        let source = SharedUtf8::from(row["uri"].as_str().unwrap());
        let Some((checked, _)) = run(stock, |effect| CheckedRasterSource::admit(&source, 0..source.len(), mime, 1, effect)).unwrap()
            else { panic!("original raster fixture was refused") };
        let mut decode = PendingRasterDecode::new(checked);
        assert!(decode.dimensions().is_none());
        for _ in 0..32_768 {
            if decode.dimensions().is_some() { break; }
            if decode.ready_for_codec_close() {
                let step = run(stock, |effect| decode.close_codec_body(stock.maximum_copy_bytes, effect));
                if let RetainedWorkPoll::Complete(turn) = step { turn.result.unwrap(); }
            } else {
                run(stock, |effect| decode.advance(effect)).unwrap();
            }
        }
        let dimensions = (row["width"].as_u64().unwrap() as u32, row["height"].as_u64().unwrap() as u32);
        assert_eq!(decode.dimensions(), Some(dimensions), "{}", row["mime"]);
        assert!(!decode.has_codec_backing());
        let sample: Vec<u8> = serde_json::from_value(row["sample"].clone()).unwrap();
        let image = decode.take_image().unwrap();
        assert_eq!(image.pixels.len(), dimensions.0 as usize * dimensions.1 as usize * 4);
        assert!(image.pixels.chunks_exact(sample.len()).all(|pixels| pixels == sample.as_slice()));
    }
}
