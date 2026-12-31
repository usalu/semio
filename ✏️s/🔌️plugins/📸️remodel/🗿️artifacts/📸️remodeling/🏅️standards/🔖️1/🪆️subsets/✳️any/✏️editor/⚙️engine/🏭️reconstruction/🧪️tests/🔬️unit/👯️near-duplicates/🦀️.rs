//! 👯️ Near-duplicate photos, as burst shots and two pictures from one spot give them: they must not cost a view its
//! camera. Counts: `🧫️fixtures/👯️near-duplicates.json`. See [`super`].

use super::*;

/// 📷️ Distinct views that get a camera when every chosen view of the example orbit is imported `copies` times, each
/// copy with its own sensor noise, one round of all views after the other.
fn placed_views(law: &serde_json::Value, copies: u32) -> usize {
    let whole = |key: &str| law[key].as_u64().expect("integer") as usize;
    let (views, step, noise) = (whole("views"), whole("everyNthFrame"), whole("noiseLevels") as u64);
    let frames: Vec<_> = semio_s_artifact_remodel_remodeling_examples::examples::synthetic_orbit::frames().map(|(_, bytes)| bytes).collect();
    let mut engine = ReconstructionEngine::new(&crate::editor::remodeling::engine::build_engine_params(&Default::default()));
    for copy in 0..copies as usize {
        for view in 0..views {
            let index = copy * views + view;
            let mut image = semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::decode_still_image("image/png", frames[view * step]).expect("decodes");
            let mut state = (index as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
            for (at, value) in image.data.iter_mut().enumerate() {
                if at % 4 != 3 {
                    state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                    let offset = ((state >> 33) % (2 * noise + 1)) as i64 - noise as i64;
                    *value = (i64::from(*value) + offset).clamp(0, 255) as u8;
                }
            }
            let verdict = engine.push_frame_with_sharpness(index as u32, image, index as f64 * 500.0, 1.0, FrameCapture::default());
            assert_eq!(verdict, FrameAcceptance::Accepted, "copy {copy} of view {view}");
        }
    }
    while engine.stage() != EngineStage::DenseStereo {
        assert!(matches!(engine.advance(1), EngineStatus::Working { .. }), "cameras are placed: {:?}", engine.stage());
    }
    let cameras = &engine.reconstruction.as_ref().expect("reconstruction").cameras;
    cameras.iter().map(|&(slot, _)| engine.frames[slot].index as usize % views).collect::<std::collections::BTreeSet<_>>().len()
}

#[test]
fn near_duplicate_photos_do_not_cost_a_view_its_camera() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/👯️near-duplicates.json")).expect("near duplicates fixture");
    let once = placed_views(&law, 1);
    assert!(once >= law["minimumPlacedViews"].as_u64().expect("views") as usize, "{once} views placed from single photos");
    for copies in law["copies"].as_array().expect("copies") {
        let copies = copies.as_u64().expect("copies") as u32;
        let repeated = placed_views(&law, copies);
        assert!(repeated >= once, "{copies} copies of every view place {repeated} views, single photos {once}");
    }
}
