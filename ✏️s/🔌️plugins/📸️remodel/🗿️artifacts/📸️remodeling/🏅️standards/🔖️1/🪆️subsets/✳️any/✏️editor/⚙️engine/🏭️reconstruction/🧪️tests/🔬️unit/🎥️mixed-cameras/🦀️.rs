//! 🎥️ One scene through two lenses, one of them held both ways, imported one camera after the other. See [`super`].

use super::uncalibrated_orbit::photographed_through;
use super::*;
use semio_s_artifact_remodel_remodeling_camera::editor::remodeling::engine::camera::Intrinsics;
use semio_s_artifact_remodel_remodeling_images::editor::remodeling::engine::images as remodeling_image;

const FIXTURE: &str = include_str!("../../🧫️fixtures/🎥️mixed-cameras.json");

/// 🔃️ The picture turned clockwise by 90°.
fn turned(image: remodeling_image::ImageRgba8) -> remodeling_image::ImageRgba8 {
    let (width, height) = (image.width as usize, image.height as usize);
    let data = (0..width).flat_map(|x| (0..height).rev().map(move |y| (y * width + x) * 4)).flat_map(|at| image.data[at..at + 4].iter().copied()).collect();
    remodeling_image::ImageRgba8 { width: image.height, height: image.width, data }
}

#[test]
fn streams_of_other_lenses_and_orientations_join_into_one_model() {
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).expect("fixture json");
    let number = |value: &serde_json::Value| value.as_f64().expect("number");
    let [width, height] = std::array::from_fn(|axis| number(&fixture["sensor"][axis]) as u32);
    let orbit = number(&fixture["orbitPositions"]) as usize;
    let streams = fixture["streams"].as_array().expect("streams");
    let params = crate::editor::remodeling::engine::build_engine_params(&Default::default());
    let mut engine = ReconstructionEngine::new(&params);
    let mut truth = Vec::new();
    let mut taken = 0usize;
    for (stream, camera) in streams.iter().enumerate() {
        let focal = number(&camera["focalOverSensorWidth"]) * f64::from(width);
        let quarter_turn = camera["quarterTurn"].as_bool().expect("quarter turn");
        truth.push(focal);
        for (index, position) in camera["positions"].as_array().expect("positions").iter().enumerate() {
            let photo = photographed_through(number(position) as usize, orbit, width, height, focal);
            let photo = if quarter_turn { turned(photo) } else { photo };
            let stated = focal * (1.0 + number(&fixture["statedFocalError"]));
            let intrinsics = Intrinsics { fx: stated, fy: stated, cx: f64::from(photo.width) / 2.0, cy: f64::from(photo.height) / 2.0, skew: 0.0, distortion: params.distortion }.in_pixel_centres();
            let capture = FrameCapture { stream: stream as u32, intrinsics: Some(intrinsics), locked: false, source_row: None };
            let sharpness = sharpness_score(&photo);
            let verdict = engine.push_frame_with_sharpness(index as u32, photo, taken as f64 * 500.0, sharpness, capture);
            assert!(matches!(verdict, FrameAcceptance::Accepted), "stream {stream} frame {index}: {verdict:?}");
            taken += 1;
        }
    }
    while engine.stage() != EngineStage::DenseStereo {
        assert!(matches!(engine.advance(1), EngineStatus::Working { .. }), "the cameras of a mixed set are placed");
    }
    let cameras = &engine.reconstruction.as_ref().expect("reconstruction").cameras;
    assert_eq!(cameras.len(), taken, "every camera of every stream is in the one model");
    let centres: Vec<[f64; 3]> = cameras.iter().map(|(_, pose)| pose.0.inverse().act([0.0; 3])).collect();
    let middle: [f64; 3] = std::array::from_fn(|axis| centres.iter().map(|centre| centre[axis]).sum::<f64>() / centres.len() as f64);
    let radii: Vec<f64> = centres.iter().map(|centre| (0..3).map(|axis| (centre[axis] - middle[axis]).powi(2)).sum::<f64>().sqrt()).collect();
    let radius = radii.iter().sum::<f64>() / radii.len() as f64;
    let stray = radii.iter().map(|each| (each - radius).abs() / radius).fold(0.0f64, f64::max);
    assert!(stray <= number(&fixture["expected"]["maxRadiusStray"]), "the cameras of one orbit stray {stray} from its circle");
    let lenses = engine.lens_estimates();
    assert_eq!(lenses.len(), streams.len(), "every stream learns its lens: {lenses:?}");
    let focal = |stream: usize| lenses.iter().find(|lens| lens.stream as usize == stream).expect("lens of the stream").estimate.intrinsics.fx;
    for (stream, &truth) in truth.iter().enumerate() {
        assert!((focal(stream) / truth - 1.0).abs() <= number(&fixture["expected"]["maxFocalError"]), "stream {stream}: focal {} against {truth}", focal(stream));
    }
    for group in fixture["sharedLenses"].as_array().expect("shared lenses") {
        let group: Vec<usize> = group.as_array().expect("group").iter().map(|stream| number(stream) as usize).collect();
        for pair in group.windows(2) {
            assert!((focal(pair[0]) / focal(pair[1]) - 1.0).abs() < 1e-9, "streams {pair:?} share one focal length");
        }
    }
}
