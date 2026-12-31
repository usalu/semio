//! 🧷️ Capture priors through whole runs over the example orbit: depth without a metric scale and given poses. See [`super`].

use super::*;

/// 🌫️ Samples of the first depth map the run estimated.
fn depth_samples(engine: &ReconstructionEngine) -> Option<usize> {
    engine.recorded.iter().flatten().find_map(|observation| if let EngineObservation::DepthMapEstimated { samples, .. } = observation { Some(*samples) } else { None })
}

/// 📷️ Eight photos of the example orbit, with `priors` by frame index, advanced until `until` holds.
fn orbit_until(priors: impl Fn(u32) -> FramePriors, until: impl Fn(&ReconstructionEngine) -> bool) -> ReconstructionEngine {
    let mut engine = ReconstructionEngine::new(&crate::editor::remodeling::engine::build_engine_params(&Default::default()));
    engine.observe();
    for (index, (_, bytes)) in semio_s_artifact_remodel_remodeling_examples::examples::synthetic_orbit::frames().enumerate().take(8) {
        let image = semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::decode_still_image("image/png", bytes).expect("decodes");
        engine.push_frame_with_sharpness(index as u32, image, index as f64 * 500.0, 1.0, FrameCapture::default());
        engine.set_priors(FrameCapture::entity(0, index as u32), priors(index as u32)).expect("usable priors");
    }
    while !until(&engine) {
        assert!(matches!(engine.advance(1), EngineStatus::Working { .. }), "the run goes on: {:?}", engine.stage());
    }
    engine
}

/// 📏️ Measured depth that cannot give the model a scale is left out of it, and stereo stands in.
#[test]
fn measured_depth_on_a_model_without_metric_scale_gives_way_to_stereo() {
    let unknown = FramePriors { pose: None, depth: Some(DepthPrior { width: 4, height: 4, depth: vec![0.0; 16], confidence: None }), mask: None };
    let engine = orbit_until(|_| unknown.clone(), |engine| depth_samples(engine).is_some());
    assert!(!engine.is_metric());
    assert!(depth_samples(&engine).is_some_and(|samples| samples > 0), "stereo measured the first view");
}

/// 📌️ Given poses come out of the run as they went in.
#[test]
fn given_poses_are_unchanged_after_the_run() {
    let finished = |engine: &ReconstructionEngine| engine.stage() == EngineStage::DenseStereo;
    let found = orbit_until(|_| FramePriors::default(), finished).reconstruction.expect("a reconstruction").cameras;
    assert_eq!(found.len(), 8);
    let given: std::collections::BTreeMap<u32, PosePrior> = found
        .iter()
        .map(|&(slot, pose)| {
            let turn = pose.0.r.inverse().to_quat();
            (slot as u32, PosePrior { centre: pose.0.inverse().act([0.0; 3]), rotation_wxyz: Some([turn.w, turn.x, turn.y, turn.z]), centre_fixed: true, rotation_fixed: true, centre_sigma: None, rotation_sigma_deg: None })
        })
        .collect();
    let engine = orbit_until(|index| FramePriors { pose: given.get(&index).copied(), depth: None, mask: None }, finished);
    assert!(engine.is_metric());
    let cameras = &engine.reconstruction.as_ref().expect("a reconstruction").cameras;
    assert_eq!(cameras.len(), 8);
    for &(slot, pose) in cameras {
        let centre = pose.0.inverse().act([0.0; 3]);
        assert!((0..3).all(|axis| (centre[axis] - given[&(slot as u32)].centre[axis]).abs() < 1e-9), "camera {slot} moved");
    }
}

#[test]
fn fixed_centres_use_a_single_consistent_transform() {
    use semio_s_artifact_remodel_remodeling_lie::standards::v1::subsets::any::schema::lie_internals::{Se3, So3};
    use semio_s_artifact_remodel_remodeling_camera::editor::remodeling::engine::camera::CameraPose;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("📍️alignment.json")).unwrap();
    let number = |value: &serde_json::Value| {
        let v = value.as_array().unwrap();
        [v[0].as_f64().unwrap(), v[1].as_f64().unwrap(), v[2].as_f64().unwrap()]
    };
    for case in fixture["cases"].as_array().unwrap() {
        let posed: Vec<_> = case["source"].as_array().unwrap().iter().zip(case["target"].as_array().unwrap()).map(|(from, to)| {
            let from = number(from);
            let camera = CameraPose(Se3 { r: So3::identity(), t: from.map(|value| -value) });
            let prior = PosePrior { centre: number(to), rotation_wxyz: None, centre_fixed: true, rotation_fixed: false, centre_sigma: None, rotation_sigma_deg: None };
            (camera, prior)
        }).collect();
        let found = fixed_centre_alignment(&posed);
        assert_eq!(found.is_some(), case["accepted"].as_bool().unwrap(), "{}", case["id"]);
        if let Some(transform) = found {
            for (camera, prior) in &posed {
                let centre = transform.act(camera.0.inverse().act([0.0; 3]));
                let error = (0..3).map(|axis| (centre[axis] - prior.centre[axis]).powi(2)).sum::<f64>().sqrt();
                assert!(error <= fixture["tolerance"].as_f64().unwrap());
            }
        }
    }
}
