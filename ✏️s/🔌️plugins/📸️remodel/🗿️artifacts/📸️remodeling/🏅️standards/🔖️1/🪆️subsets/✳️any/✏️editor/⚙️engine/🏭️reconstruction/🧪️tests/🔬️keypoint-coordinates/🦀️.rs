//! 📍️ The keypoints the engine hands to matching, tracks and pose estimation are full-image pixels on
//! every pyramid octave. See [`super`].

use super::*;

const FIXTURE: &str = include_str!("../../../🌟️feature/🧪️tests/🧫️fixtures/📐️octave-corners.json");

#[test]
fn corners_found_on_coarse_octaves_are_reported_where_they_are_in_the_photo() {
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).expect("fixture json");
    let number = |node: &serde_json::Value| node.as_u64().expect("number") as u32;
    let (width, height) = (number(&fixture["width"]), number(&fixture["height"]));
    let [left, top, right, bottom] = ["left", "top", "right", "bottom"].map(|edge| number(&fixture["square"][edge]));
    let mut data = vec![255u8; width as usize * height as usize * 4];
    for (index, pixel) in data.chunks_exact_mut(4).enumerate() {
        let (x, y) = (index as u32 % width, index as u32 / width);
        let inside = x >= left && x < right && y >= top && y < bottom;
        pixel[..3].fill(number(&fixture[if inside { "foreground" } else { "background" }]) as u8);
    }
    let mut engine = ReconstructionEngine::new(&EngineParams { target_feature_count: number(&fixture["targetFeatures"]) as usize, ..EngineParams::default() });
    for index in 0..2 {
        engine.push_frame_with_sharpness(index, remodeling_image::ImageRgba8 { width, height, data: data.clone() }, f64::from(index), 1.0, FrameCapture::default());
    }
    engine.start().expect("admitted");
    engine.stage = EngineStage::ExtractingFeatures;
    while engine.keypoints_per_frame.is_empty() {
        engine.advance(1);
    }
    let corners: Vec<[f32; 2]> = [left, right].iter().flat_map(|&x| [top, bottom].into_iter().map(move |y| [x as f32 - 0.5, y as f32 - 0.5])).collect();
    let tolerance = number(&fixture["toleranceInLevelPixels"]) as f32;
    for octave in fixture["octaves"].as_array().expect("octaves").iter().map(number) {
        let found: Vec<_> = engine.keypoints_per_frame[0].iter().filter(|keypoint| u32::from(keypoint.octave) == octave).collect();
        assert!(!found.is_empty(), "no corner found on octave {octave}");
        for keypoint in found {
            let reach = tolerance * (1u32 << octave) as f32;
            assert!(corners.iter().any(|corner| (keypoint.x - corner[0]).abs() <= reach && (keypoint.y - corner[1]).abs() <= reach), "octave {octave} keypoint ({}, {}) is not at a corner of the square", keypoint.x, keypoint.y);
        }
    }
}

#[test]
fn pyramids_reach_a_small_coarsest_level_and_tolerances_grow_with_the_keypoints_level() {
    for (long_edge, levels) in [(96, 1), (320, 2), (640, 3), (1_600, 5), (3_200, 6)] {
        assert_eq!(sparse_stages::pyramid_levels_for(long_edge), levels, "long edge {long_edge}");
    }
    for (octaves, scale) in [(vec![], 1.0), (vec![0, 0, 1], 1.0), (vec![2, 3, 2], 4.0), (vec![3, 0, 3, 3], 8.0)] {
        assert_eq!(sparse_stages::keypoint_scale(octaves.clone().into_iter()), scale, "octaves {octaves:?}");
    }
}
