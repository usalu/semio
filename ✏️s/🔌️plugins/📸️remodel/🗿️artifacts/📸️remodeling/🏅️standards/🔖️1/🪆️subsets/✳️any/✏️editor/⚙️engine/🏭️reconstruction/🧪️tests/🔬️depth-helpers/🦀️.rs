//! 🧵️ Laws of depth maps computed by helpers. See [`super`].

use super::*;
use semio_s_artifact_remodel_remodeling_camera::editor::remodeling::engine::camera as remodeling_camera;
use semio_s_artifact_remodel_remodeling_images::editor::remodeling::engine::images as remodeling_image;
use semio_s_artifact_remodel_remodeling_lie::standards::v1::subsets::any::schema::lie_internals::Se3;

/// 🧵️ Helpers in this thread: each answer arrives after a few polls, and every third task fails.
#[derive(Default)]
struct DelayedHelpers {
    running: std::collections::BTreeMap<u64, (u32, Vec<u8>)>,
    submitted: u64,
}

impl DepthHelpers for DelayedHelpers {
    fn capacity(&self) -> usize {
        3
    }

    fn submit(&mut self, task: &[u8]) -> Option<u64> {
        if self.running.len() == 3 {
            return None;
        }
        self.submitted += 1;
        let answer = if self.submitted % 3 == 0 { Vec::new() } else { remodeling_dense::run_depth_task(task) };
        self.running.insert(self.submitted, (20 + (self.submitted % 4) as u32 * 900, answer));
        Some(self.submitted)
    }

    fn poll(&mut self, ticket: u64) -> Option<Vec<u8>> {
        let Some((polls, _)) = self.running.get_mut(&ticket) else { return Some(Vec::new()) };
        *polls -= 1;
        (*polls == 0).then(|| self.running.remove(&ticket).expect("running task").1)
    }
}

/// 📷️ An engine about to run dense stereo over seven cameras in a row looking at textured photos.
fn engine_before_dense() -> ReconstructionEngine {
    let (width, height, views) = (64u32, 48u32, 7usize);
    let mut engine = ReconstructionEngine::new(&EngineParams::default());
    for index in 0..views as u32 {
        let mut image = remodeling_image::ImageRgba8::new(width, height);
        for (offset, pixel) in image.data.chunks_exact_mut(4).enumerate() {
            let (x, y) = (offset as u32 % width + 3 * index, offset as u32 / width);
            pixel[..3].fill((x.wrapping_mul(2_654_435_761) ^ y.wrapping_mul(40_503)).wrapping_mul(2_246_822_519).to_le_bytes()[3]);
        }
        engine.push_frame_with_sharpness(index, image, f64::from(index), 1.0, FrameCapture::default());
    }
    engine.start().expect("frames");
    let intrinsics = remodeling_camera::Intrinsics { fx: 80.0, fy: 80.0, cx: 32.0, cy: 24.0, skew: 0.0, distortion: remodeling_camera::Distortion::BrownConrady { k1: -0.03, k2: 0.0, k3: 0.0, p1: 0.0, p2: 0.0 } };
    let cameras = (0..views).map(|view| (view, remodeling_camera::CameraPose(Se3::exp([0.15 * view as f64 - 0.45, 0.0, 0.0, 0.0, 0.0, 0.0])))).collect();
    let points: Vec<[f64; 3]> = (0..25).map(|point| [f64::from(point % 5) * 0.2 - 0.4, f64::from(point / 5) * 0.2 - 0.4, 3.0 + f64::from(point % 3) * 0.2]).collect();
    engine.observations = (0..views).flat_map(|view| (0..points.len()).map(move |point| (view, point, [0.0, 0.0]))).collect();
    engine.reconstruction = Some(semio_s_artifact_remodel_remodeling_sfm::editor::remodeling::engine::sfm::Reconstruction { cameras, point_track_ids: (0..points.len()).collect(), points, intrinsics: (0..views).map(|view| (view, intrinsics)).collect() });
    engine.dense_camera_indices = (0..views).collect();
    engine.stage = EngineStage::DenseStereo;
    engine
}

/// 🌫️ The depth maps of the dense stage computed with `helpers`, checking that progress never goes back.
fn dense(helpers: &mut dyn DepthHelpers) -> Vec<remodeling_dense::DepthMap> {
    let mut engine = engine_before_dense();
    let mut reported = (0, None);
    for _ in 0..10_000_000 {
        if engine.stage() != EngineStage::DenseStereo {
            return std::mem::take(&mut engine.depth_maps);
        }
        assert!(!matches!(engine.advance_with(1, helpers), EngineStatus::Failed(_)), "the run failed");
        if engine.stage() == EngineStage::DenseStereo {
            let progress = engine.stage_progress();
            assert!(progress.0 >= reported.0, "progress went back from {reported:?} to {progress:?}");
            reported = progress;
        }
    }
    panic!("the dense stage did not end");
}

#[test]
fn depth_maps_computed_by_helpers_equal_the_serial_ones() {
    let serial = dense(&mut NoDepthHelpers);
    let mut helpers = DelayedHelpers::default();
    let parallel = dense(&mut helpers);
    assert_eq!(serial.len(), 7);
    assert!(serial.iter().all(|map| map.depth.iter().any(|depth| *depth > 0.0)), "every view has depths");
    assert!(helpers.submitted >= 3, "{} tasks went to helpers", helpers.submitted);
    assert_eq!(serial, parallel);
}
