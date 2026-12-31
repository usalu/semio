//! 🐘️ Scale laws of the staged reconstruction engine: a phone capture of a hundred large frames is
//! accepted within the resident budget, extracted in bounded steps, and the lattice follows the voxel
//! size asked for. See [`super`].

use super::*;

const FIXTURE: &str = include_str!("../🧫️fixtures/🐘️large-capture.json");

fn fixture() -> serde_json::Value {
    serde_json::from_str(FIXTURE).expect("fixture json")
}

fn number(node: &serde_json::Value) -> usize {
    node.as_u64().expect("number") as usize
}

/// 🎨️ A textured frame that differs per `seed`: blocks of pseudo-random gray with hard corners.
fn textured(width: u32, height: u32, seed: usize) -> remodeling_image::ImageRgba8 {
    let mut data = vec![255u8; width as usize * height as usize * 4];
    for (index, pixel) in data.chunks_exact_mut(4).enumerate() {
        let (x, y) = (index % width as usize + seed * 17, index / width as usize);
        let value = (((x / 13).wrapping_mul(2_654_435_761) ^ (y / 11).wrapping_mul(40_503)) >> 3) as u8;
        pixel[..3].fill(value);
    }
    remodeling_image::ImageRgba8 { width, height, data }
}

fn resident(engine: &ReconstructionEngine) -> usize {
    engine.frames.iter().chain(&engine.frame_source.frames).map(|frame| frame.image.data.capacity()).sum()
}

#[test]
fn a_hundred_large_frames_are_accepted_and_stay_within_the_resident_budget() {
    let fixture = fixture();
    let (count, width, height, budget) = (number(&fixture["frames"]), number(&fixture["width"]) as u32, number(&fixture["height"]) as u32, number(&fixture["residentBudgetBytes"]));
    assert_eq!(budget, FRAME_RESIDENT_BYTES);
    let params = EngineParams { target_feature_count: number(&fixture["requestedFeatures"]), ..EngineParams::default() };
    let mut engine = ReconstructionEngine::new(&params);
    engine.enable_frame_reload(budget);
    engine.observe();
    let started = std::time::Instant::now();
    let mut peak = 0;
    for index in 0..count {
        let acceptance = engine.push_frame_with_sharpness(index as u32, textured(width, height, index), index as f64, 1.0, FrameCapture::default());
        assert_eq!(acceptance, FrameAcceptance::Accepted);
        peak = peak.max(resident(&engine));
    }
    engine.start().expect("a hundred large frames are admitted");
    let pushed = started.elapsed();
    let (mut reloads, mut longest) = (0, std::time::Duration::ZERO);
    engine.stage = EngineStage::ExtractingFeatures;
    while engine.cursor < 3 {
        if let Some(slot) = engine.missing_frame() {
            assert!(engine.supply_frame(slot, textured(width, height, slot)));
            reloads += 1;
        }
        let unit = std::time::Instant::now();
        let status = engine.advance(1);
        longest = longest.max(unit.elapsed());
        assert!(matches!(status, EngineStatus::Working { .. }));
        peak = peak.max(resident(&engine));
    }
    engine.cursor = count - 1;
    while engine.stage == EngineStage::ExtractingFeatures {
        if let Some(slot) = engine.missing_frame() {
            assert!(engine.supply_frame(slot, textured(width, height, slot)));
            reloads += 1;
        }
        let unit = std::time::Instant::now();
        engine.advance(1);
        longest = longest.max(unit.elapsed());
        peak = peak.max(resident(&engine));
    }
    let kept = engine.keypoints_per_frame[0].len();
    eprintln!("[SCALE] {count} frames {width}x{height}: peak resident {:.1} MiB (all frames {:.1} MiB), {reloads} reloads, admitted in {pushed:?}, longest unit {longest:?}, {kept} keypoints", peak as f64 / 1_048_576.0, (count * width as usize * height as usize * 4) as f64 / 1_048_576.0);
    assert!(peak <= budget, "resident {peak} exceeds {budget}");
    assert!(reloads > 0, "the last frame was released and supplied again");
    assert!(kept > 512 && kept <= 2_048, "a hundred frames keep {kept} keypoints each");
    if !cfg!(debug_assertions) {
        assert!(longest.as_millis() <= number(&fixture["maxStepMillisOptimised"]) as u128, "longest unit {longest:?}");
    }
}

#[test]
fn a_supplied_frame_of_another_extent_is_refused() {
    let mut engine = ReconstructionEngine::new(&EngineParams::default());
    engine.enable_frame_reload(64);
    engine.push_frame_with_sharpness(0, textured(8, 8, 0), 0.0, 1.0, FrameCapture::default());
    engine.push_frame_with_sharpness(1, textured(8, 8, 1), 1.0, 1.0, FrameCapture::default());
    engine.start().expect("admitted");
    assert!(!engine.supply_frame(0, textured(4, 4, 0)));
    assert!(!engine.supply_frame(9, textured(8, 8, 0)));
    assert!(engine.supply_frame(1, textured(8, 8, 1)));
    assert!(resident(&engine) <= 8 * 8 * 4);
}

#[test]
fn the_lattice_follows_the_voxel_size_between_the_pixel_footprint_and_the_coarsest_useful_one() {
    let fixture = fixture();
    let points: Vec<[f64; 3]> = (0..1_000).map(|index| [f64::from(index % 10) / 4.5 - 1.0, f64::from(index / 10 % 10) / 4.5 - 1.0, f64::from(index / 100) / 4.5 - 1.0]).collect();
    let requested = fixture["lattice"]["requestedVoxel"].as_array().expect("voxels");
    let expected = fixture["lattice"]["cellsAcrossObject"].as_array().expect("cells");
    for (requested, expected) in requested.iter().zip(expected) {
        let params = EngineParams { tsdf_voxel_size: requested.as_f64().expect("voxel"), ..EngineParams::default() };
        let mut engine = ReconstructionEngine::new(&params);
        engine.reconstruction = Some(semio_s_artifact_remodel_remodeling_sfm::editor::remodeling::engine::sfm::Reconstruction { points: points.clone(), cameras: Vec::new(), point_track_ids: Vec::new(), intrinsics: Default::default() });
        engine.fusion_views = vec![(remodeling_camera::CameraPose(semio_s_artifact_remodel_remodeling_lie::standards::v1::subsets::any::schema::lie_internals::Se3 { r: semio_s_artifact_remodel_remodeling_lie::standards::v1::subsets::any::schema::lie_internals::So3::identity(), t: [0.0, 0.0, 3.0] }), remodeling_camera::Intrinsics { fx: 3_000.0, fy: 3_000.0, cx: 320.0, cy: 240.0, skew: 0.0, distortion: remodeling_camera::Distortion::None })];
        let (voxel, truncation, extent) = engine.choose_lattice();
        assert_eq!((extent / voxel).round() as u64, expected.as_u64().expect("cells"), "requested {requested}");
        assert!(truncation >= 3.0 * voxel && truncation <= 6.0 * voxel);
    }
}

#[test]
fn a_track_seen_by_every_frame_of_a_large_capture_stays_one_track_and_refuses_two_keypoints_of_a_frame() {
    let count = number(&fixture()["frames"]);
    let link = |a: usize, b: usize, from: u32, to: u32| (a, b, vec![remodeling_feature::Match { a: from, b: to, distance: 0 }]);
    let mut engine = ReconstructionEngine::new(&EngineParams::default());
    engine.pairwise_matches = (0..count - 1).map(|frame| link(frame, frame + 1, 0, 0)).collect();
    engine.pairwise_matches.push(link(3, count - 1, 1, 0));
    let tracks = loop {
        if let Some(tracks) = engine.step_build_tracks() {
            break tracks;
        }
    };
    let mut lengths: Vec<usize> = tracks.tracks.iter().map(Vec::len).collect();
    lengths.sort_unstable();
    assert_eq!(lengths, [1, count]);
}

