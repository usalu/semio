//! 🧠️ Laws of a run that is short of memory. See [`super`].

use super::*;
use semio_s_artifact_remodel_remodeling_images::editor::remodeling::engine::images as remodeling_image;

// #region 🔖️MemoryShortage
fn engine() -> ReconstructionEngine {
    let mut engine = ReconstructionEngine::new(&EngineParams::default());
    for index in 0..3u32 {
        let mut image = remodeling_image::ImageRgba8::new(64, 48);
        for (offset, pixel) in image.data.chunks_exact_mut(4).enumerate() {
            pixel[..3].fill(((offset + index as usize * 9) * 37 % 251) as u8);
        }
        engine.push_frame_with_sharpness(index, image, f64::from(index), 1.0, FrameCapture::default());
    }
    engine
}

#[test]
fn a_run_without_the_memory_it_needs_ends_with_the_missing_amount() {
    let mut short = engine();
    short.memory_limit = MEMORY_HEADROOM_BYTES - 1;
    assert!(matches!(short.advance(1), EngineStatus::Failed(reason) if reason == "not enough memory for 8 MiB more"));
    assert_eq!(short.memory_shortage(), Some(MEMORY_HEADROOM_BYTES));
    assert!(matches!(short.advance(1), EngineStatus::Failed(_)), "it stays ended");
}

#[test]
fn a_run_with_the_memory_it_needs_is_not_short() {
    let mut fed = engine();
    fed.memory_limit = SPARSE_STAGE_BYTES;
    let _ = fed.advance(4);
    assert_eq!(fed.memory_shortage(), None);
}

#[test]
fn an_amount_no_allocator_grants_is_refused_without_aborting() {
    assert!(allocatable(1 << 20));
    assert!(!allocatable(usize::MAX / 2));
}
// #endregion 🔖️MemoryShortage
