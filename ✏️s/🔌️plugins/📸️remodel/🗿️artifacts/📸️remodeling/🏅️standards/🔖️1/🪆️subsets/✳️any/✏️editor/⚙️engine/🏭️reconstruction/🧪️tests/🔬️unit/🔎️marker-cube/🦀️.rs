//! 🔎️ Diagnosis of camera placement on the marker cube: per picture the verified partners, visible points, PnP inliers
//! and why it was refused. See [`super`].

use super::*;

#[test]
#[ignore = "a diagnosis, run on demand in an optimised build"]
fn marker_cube_camera_placement_diagnostic() {
    let (frames, _, _, _) = super::synthetic_scene::orbiting_cube_frames(30, 240, 1.0, 3.2);
    let params = crate::editor::remodeling::engine::build_engine_params(&Default::default());
    let mut engine = ReconstructionEngine::new(&params);
    for (index, image) in frames.into_iter().enumerate() {
        let sharpness = sharpness_score(&image);
        engine.push_frame_with_sharpness(index as u32, image, index as f64 * 500.0, sharpness, FrameCapture::default());
    }
    while engine.stage() != EngineStage::DenseStereo {
        if !matches!(engine.advance(1), EngineStatus::Working { .. }) {
            break;
        }
    }
    for frame in 0..engine.accepted_frame_count() {
        let Some(report) = engine.pose_report(frame) else { break };
        eprintln!("[cube] frame {frame}: partners {}, visible {}, inliers {}, tries {}, registered {}, rejection {:?}", report.partners, report.visible, report.inliers, report.tries, report.registered, report.rejection);
    }
    let (cameras, points) = engine.reconstruction_extent();
    eprintln!("[cube] stage {:?}: cameras {cameras}, points {points}, parts {:?}", engine.stage(), engine.separate_parts());
}
