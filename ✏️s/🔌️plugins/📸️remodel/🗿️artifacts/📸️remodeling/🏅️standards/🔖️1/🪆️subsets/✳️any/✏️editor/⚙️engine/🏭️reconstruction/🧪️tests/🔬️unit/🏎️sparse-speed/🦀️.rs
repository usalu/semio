//! 🏎️ Work bounds of the sparse stages on the shipped `synthetic-orbit` example: worker steps and solver
//! iterations of matching and bundle adjustment, counted instead of timed. See [`super`].

use super::*;
use semio_s_artifact_remodel_remodeling_camera::editor::remodeling::engine::camera as remodeling_camera;

/// 📷️ The engine over the example's photos, advanced until `stage` is entered.
fn orbit_engine_at(stage: EngineStage) -> ReconstructionEngine {
    let scene = <semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(semio_s_artifact_remodel_remodeling_examples::examples::synthetic_orbit::PRIMARY_TEXT).expect("parses");
    let params = crate::editor::remodeling::engine::build_engine_params(&scene.params);
    let capture = FrameCapture { stream: 0, intrinsics: crate::editor::remodeling::engine::stream_intrinsics(&scene.calibration, scene.streams[0].camera_id.as_deref()), locked: scene.calibration.cameras[0].locked, source_row: None };
    let mut engine = ReconstructionEngine::new(&params);
    for (index, (_, bytes)) in semio_s_artifact_remodel_remodeling_examples::examples::synthetic_orbit::frames().enumerate() {
        let image = semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::decode_still_image("image/png", bytes).expect("decodes");
        engine.push_frame_with_sharpness(index as u32, image, index as f64 * 500.0, 1.0, capture);
    }
    while engine.stage() != stage {
        assert!(matches!(engine.advance(1), EngineStatus::Working { .. }), "the run reaches {stage:?}");
    }
    engine
}

#[test]
fn matching_and_bundle_adjustment_of_the_orbit_stay_within_their_step_bounds() {
    let mut engine = orbit_engine_at(EngineStage::MatchingFeatures);
    let started = std::time::Instant::now();
    let (mut matching_steps, mut pair_steps) = (0usize, 0usize);
    while engine.stage() == EngineStage::MatchingFeatures {
        pair_steps += usize::from(engine.track_preparation.is_none());
        engine.advance(1);
        matching_steps += 1;
    }
    let pairs = engine.match_pairs.len();
    let keypoints: usize = engine.keypoints_per_frame.iter().map(Vec::len).sum();
    let comparisons: usize = engine.match_pairs.iter().map(|&(a, b)| engine.keypoints_per_frame[a].len() * engine.keypoints_per_frame[b].len()).sum();
    eprintln!("[speed] matching pairs={pairs} keypoints={keypoints} comparisons={comparisons} pair_steps={pair_steps} steps={matching_steps} seconds={:.2}", started.elapsed().as_secs_f64());
    let started = std::time::Instant::now();
    let mut pose_steps = 0usize;
    let mut slowest_pose = std::time::Duration::ZERO;
    while engine.stage() == EngineStage::EstimatingPoses {
        let step = std::time::Instant::now();
        engine.advance(1);
        slowest_pose = slowest_pose.max(step.elapsed());
        pose_steps += 1;
    }
    eprintln!("[speed] poses steps={pose_steps} seconds={:.2} slowest_step_ms={:.1}", started.elapsed().as_secs_f64(), slowest_pose.as_secs_f64() * 1e3);
    let started = std::time::Instant::now();
    let (mut bundle_steps, mut slowest) = (0usize, std::time::Duration::ZERO);
    let mut slowest_at = None;
    let mut adjustments: Vec<(usize, usize, usize)> = Vec::new();
    while engine.stage() == EngineStage::BundleAdjusting {
        let step = std::time::Instant::now();
        let before = engine.bundle_progress().map(|bundle| (bundle.substep, bundle.iteration));
        engine.advance(1);
        if step.elapsed() > slowest {
            slowest = step.elapsed();
            slowest_at = Some((bundle_steps, before, engine.bundle_progress().map(|bundle| (bundle.substep, bundle.iteration))));
        }
        bundle_steps += 1;
        if let Some(bundle) = engine.bundle_progress() {
            match adjustments.last_mut() {
                Some((substep, iterations, _)) if *substep == bundle.substep => *iterations = bundle.iteration,
                _ => adjustments.push((bundle.substep, bundle.iteration, bundle.observations)),
            }
        }
    }
    let reconstruction = engine.reconstruction.as_ref().expect("reconstruction");
    let squared: f64 = engine.observations.iter().map(|&(camera, point, pixel)| {
        let (frame, pose) = reconstruction.cameras[camera];
        let residual = remodeling_camera::reprojection_residual(&reconstruction.intrinsics[&frame], &pose, reconstruction.points[point], pixel);
        residual[0] * residual[0] + residual[1] * residual[1]
    }).sum();
    let rms = (squared / engine.observations.len().max(1) as f64).sqrt();
    eprintln!("[speed] bundle steps={bundle_steps} seconds={:.2} slowest_step_ms={:.1} slowest_at(step,before,after)={slowest_at:?} adjustments(substep,iterations,observations)={adjustments:?}", started.elapsed().as_secs_f64(), slowest.as_secs_f64() * 1e3);
    eprintln!("[speed] result cameras={} points={} observations={} rms_px={rms:.4} focal_px={:.1}", reconstruction.cameras.len(), reconstruction.points.len(), engine.observations.len(), reconstruction.intrinsics.values().next().expect("intrinsics").fx);
    assert!(pair_steps <= comparisons / 4_096 + 70 * pairs, "matching took {pair_steps} worker steps for {pairs} pairs and {comparisons} comparisons");
    let passes = 8 * adjustments.iter().map(|&(_, iterations, observations)| iterations * observations.div_ceil(256)).sum::<usize>();
    assert!(bundle_steps <= passes + 2_000, "bundle adjustment took {bundle_steps} worker steps, more than eight passes per iteration: {adjustments:?}");
    assert!(adjustments.iter().all(|&(_, iterations, _)| iterations <= 25), "an adjustment ran its whole iteration budget: {adjustments:?}");
}

/// ⏱️ Where bundle adjustment of the uncalibrated orbit spends its time, per adjustment and per cleanup.
#[test]
#[ignore = "a measurement, run on demand"]
fn uncalibrated_bundle_adjustment_time_per_iteration() {
    let params = crate::editor::remodeling::engine::build_engine_params(&Default::default());
    let mut engine = ReconstructionEngine::new(&params);
    for (index, (_, bytes)) in semio_s_artifact_remodel_remodeling_examples::examples::synthetic_orbit::frames().enumerate() {
        let image = semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::decode_still_image("image/png", bytes).expect("decodes");
        engine.push_frame_with_sharpness(index as u32, image, index as f64 * 500.0, 1.0, FrameCapture::default());
    }
    while engine.stage() != EngineStage::BundleAdjusting {
        assert!(matches!(engine.advance(1), EngineStatus::Working { .. }), "the run reaches bundle adjustment");
    }
    let (mut substep, mut steps, mut iteration, mut observations) = (0usize, 0usize, 0usize, 0usize);
    let mut tail = 0usize;
    let (mut spent, mut slowest) = (std::time::Duration::ZERO, std::time::Duration::ZERO);
    let total = std::time::Instant::now();
    while engine.stage() == EngineStage::BundleAdjusting {
        let step = std::time::Instant::now();
        engine.advance(1);
        let elapsed = step.elapsed();
        let now = engine.bundle_progress();
        if now.map_or(0, |bundle| bundle.substep) != substep || engine.stage() != EngineStage::BundleAdjusting {
            eprintln!("[time] substep {substep}: {:.2} s, {steps} steps, slowest {:.1} ms, {iteration} iterations, {observations} observations", spent.as_secs_f64(), slowest.as_secs_f64() * 1e3);
            (steps, iteration, observations) = (0, 0, 0);
            (spent, slowest) = (std::time::Duration::ZERO, std::time::Duration::ZERO);
            substep = now.map_or(0, |bundle| bundle.substep);
        }
        if let Some(bundle) = now {
            (iteration, observations) = (bundle.iteration, bundle.observations);
        }
        tail = if now.is_some() { 0 } else { tail + 1 };
        steps += 1;
        spent += elapsed;
        slowest = slowest.max(elapsed);
    }
    let seconds = total.elapsed().as_secs_f64();
    let reconstruction = engine.reconstruction.as_ref().expect("reconstruction");
    assert!(tail <= 1_000, "the last cleanup, the one lens estimate and the finalization took {tail} turns");
    assert!(!engine.lens_estimates().is_empty(), "the refined lens is estimated");
    let squared: f64 = engine.observations.iter().map(|&(camera, point, pixel)| {
        let (frame, pose) = reconstruction.cameras[camera];
        let residual = remodeling_camera::reprojection_residual(&reconstruction.intrinsics[&frame], &pose, reconstruction.points[point], pixel);
        residual[0] * residual[0] + residual[1] * residual[1]
    }).sum();
    let rms = (squared / engine.observations.len().max(1) as f64).sqrt();
    eprintln!("[time] total {seconds:.2} s, cameras {}, observations {}, rms_px {rms:.4}, intrinsics {:?}", reconstruction.cameras.len(), engine.observations.len(), reconstruction.intrinsics.values().next().map(|k| (k.fx, k.distortion)));
}

/// 📷️ The engine over `photos` pictures once around the textured block, document default parameters, advanced until
/// `until` holds.
fn orbit_of(frames: Vec<semio_s_artifact_remodel_remodeling_images::editor::remodeling::engine::images::ImageRgba8>, mut params: EngineParams, max_pairs_per_frame: usize, until: EngineStage, mut left: impl FnMut(EngineStage, f64, f64)) -> ReconstructionEngine {
    params.max_pairs_per_frame = max_pairs_per_frame;
    let mut engine = ReconstructionEngine::new(&params);
    for (index, image) in frames.into_iter().enumerate() {
        let sharpness = sharpness_score(&image);
        engine.push_frame_with_sharpness(index as u32, image, index as f64 * 500.0, sharpness, FrameCapture::default());
    }
    let (mut stage, mut entered, mut slowest) = (engine.stage(), std::time::Instant::now(), 0.0f64);
    while stage != until {
        let step = std::time::Instant::now();
        let status = engine.advance(1);
        assert!(matches!(status, EngineStatus::Working { .. }), "the run passes {stage:?}: {status:?}");
        slowest = slowest.max(step.elapsed().as_secs_f64() * 1e3);
        if engine.stage() != stage {
            left(stage, entered.elapsed().as_secs_f64(), slowest);
            (stage, entered, slowest) = (engine.stage(), std::time::Instant::now(), 0.0);
        }
    }
    engine
}

fn block_orbit(photos: usize) -> Vec<semio_s_artifact_remodel_remodeling_images::editor::remodeling::engine::images::ImageRgba8> {
    (0..photos).map(|index| super::uncalibrated_orbit::photographed(index, photos, 320, 240)).collect()
}

/// 📷️ Placed cameras and descriptor comparisons per photo of a `photos` orbit; prints where the time goes.
fn large_orbit(photos: usize) -> (usize, usize) {
    let params = crate::editor::remodeling::engine::build_engine_params(&Default::default());
    let per_picture = params.max_pairs_per_frame;
    let engine = orbit_of(block_orbit(photos), params, per_picture, EngineStage::DenseStereo, |stage, seconds, slowest| eprintln!("[large] {photos} photos: {stage:?} {seconds:.1} s, longest unit {slowest:.1} ms"));
    let comparisons: usize = engine.match_pairs.iter().map(|&(a, b)| engine.keypoints_per_frame[a].len() * engine.keypoints_per_frame[b].len()).sum();
    let reconstruction = engine.reconstruction.as_ref().expect("reconstruction");
    eprintln!("[large] {photos} photos: cameras {}, pairs {}, comparisons per photo {}, points {}, observations {}", reconstruction.cameras.len(), engine.match_pairs.len(), comparisons / photos, reconstruction.points.len(), engine.observations.len());
    (reconstruction.cameras.len(), comparisons / photos)
}

#[test]
#[ignore = "a capture of realistic size, run on demand in an optimised build"]
fn a_hundred_photo_orbit_places_every_camera_at_a_constant_matching_cost_per_photo() {
    let (_, small) = large_orbit(50);
    let (cameras, large) = large_orbit(100);
    assert_eq!(cameras, 100);
    assert!(large <= small + small * 3 / 10, "comparisons per photo grew from {small} to {large}");
}

fn placed(frames: Vec<semio_s_artifact_remodel_remodeling_images::editor::remodeling::engine::images::ImageRgba8>, max_pairs_per_frame: usize) -> usize {
    let params = crate::editor::remodeling::engine::build_engine_params(&Default::default());
    orbit_of(frames, params, max_pairs_per_frame, EngineStage::DenseStereo, |_, _, _| {}).reconstruction.expect("reconstruction").cameras.len()
}

/// 🔁️ More verified pairs must never place fewer cameras.
#[test]
#[ignore = "a capture of realistic size, run on demand in an optimised build"]
fn exhaustive_and_windowed_pairing_place_the_same_cameras_on_the_block_orbit() {
    for photos in [30, 36] {
        assert_eq!((placed(block_orbit(photos), photos), placed(block_orbit(photos), 16)), (photos, photos), "{photos} photos");
    }
}

#[test]
fn exhaustive_and_windowed_pairing_place_every_camera_of_the_example_orbit() {
    let frames = || semio_s_artifact_remodel_remodeling_examples::examples::synthetic_orbit::frames().map(|(_, bytes)| semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::decode_still_image("image/png", bytes).expect("decodes")).collect();
    assert_eq!((placed(frames(), 36), placed(frames(), 16)), (36, 36));
}
