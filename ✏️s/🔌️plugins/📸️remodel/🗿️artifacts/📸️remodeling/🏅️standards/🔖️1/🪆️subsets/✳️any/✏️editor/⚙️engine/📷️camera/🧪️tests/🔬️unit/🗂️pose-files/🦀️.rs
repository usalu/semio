use super::*;

const TOLERANCE: f64 = 1e-9;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../🧫️fixtures/🗂️pose-files/🔣️.json")).expect("fixture")
}

fn text(value: &serde_json::Value) -> &str {
    value.as_str().expect("text")
}

fn bytes(value: &serde_json::Value) -> Vec<u8> {
    let hex = text(value);
    (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).expect("hex")).collect()
}

fn close(actual: &[f64], expected: &serde_json::Value, context: &str) {
    let expected = expected.as_array().expect("numbers");
    assert_eq!(actual.len(), expected.len(), "{context}");
    for (a, e) in actual.iter().zip(expected) {
        let e = e.as_f64().expect("number");
        assert!((a - e).abs() <= TOLERANCE * e.abs().max(1.0), "{context}: {a} != {e}");
    }
}

fn assert_poses(actual: &[ImportedPose], expected: &serde_json::Value) {
    let expected = expected.as_array().expect("poses");
    assert_eq!(actual.len(), expected.len());
    for (pose, want) in actual.iter().zip(expected) {
        let name = text(&want["name"]);
        assert_eq!(pose.name, name);
        close(&pose.position, &want["position"], name);
        let half_turn = pose.rotation_wxyz[0] < TOLERANCE && pose.rotation_wxyz.iter().zip(0_usize..).map(|(a, i)| a * want["rotation"][i].as_f64().expect("number")).sum::<f64>() < 0.0;
        close(&pose.rotation_wxyz.map(|part| if half_turn { -part } else { part }), &want["rotation"], name);
        match pose.camera {
            None => assert!(want["camera"].is_null(), "{name}"),
            Some(camera) => {
                let want = &want["camera"];
                let model = match camera.model {
                    CameraModel::Pinhole => "pinhole",
                    CameraModel::BrownConrady => "brownConrady",
                    CameraModel::Fisheye => "fisheye",
                };
                assert_eq!(model, text(&want["model"]), "{name}");
                assert_eq!([u64::from(camera.width), u64::from(camera.height)], [want["width"].as_u64().expect("width"), want["height"].as_u64().expect("height")], "{name}");
                close(&[camera.fx, camera.fy, camera.cx, camera.cy], &want["intrinsics"], name);
                close(&camera.distortion, &want["distortion"], name);
            }
        }
        assert_eq!(pose.position_sigma_m, want["positionSigma"].as_f64(), "{name}");
        assert_eq!(pose.rotation_sigma_deg, want["rotationSigma"].as_f64(), "{name}");
        assert_eq!(pose.depth_path.as_deref(), want["depth"].as_str(), "{name}");
        assert_eq!(pose.mask_path.as_deref(), want["mask"].as_str(), "{name}");
    }
}

fn assert_points(actual: impl Iterator<Item = Result<ImportedPoint, PoseFileError>>, expected: &serde_json::Value) {
    let actual: Vec<ImportedPoint> = actual.collect::<Result<_, _>>().expect("points");
    let expected = expected.as_array().expect("points");
    assert_eq!(actual.len(), expected.len());
    for (point, want) in actual.iter().zip(expected) {
        close(&point.position, &want["position"], "point");
        close(&point.color.map(f64::from), &want["color"], "point");
    }
}

#[test]
fn colmap_text_and_binary_models_match_the_oracle() {
    let fixture = fixture();
    let colmap = &fixture["colmap"];
    let expected = &colmap["expected"];
    assert_poses(&colmap_poses_text(text(&colmap["cameras"]), text(&colmap["images"])).expect("text"), &expected["poses"]);
    assert_poses(&colmap_poses_binary(&bytes(&colmap["camerasBin"]), &bytes(&colmap["imagesBin"])).expect("binary"), &expected["poses"]);
    assert_points(colmap_points_text(text(&colmap["points3d"])), &expected["points"]);
    assert_points(colmap_points_binary(&bytes(&colmap["points3dBin"])).expect("count"), &expected["points"]);
}

#[test]
fn transforms_and_csv_match_the_oracle() {
    let fixture = fixture();
    for case in fixture["transforms"].as_array().expect("cases") {
        assert_poses(&transforms_poses(text(&case["input"]), &|| false).expect("transforms"), &case["expected"]);
    }
    for case in fixture["csv"].as_array().expect("cases") {
        assert_poses(&csv_poses(text(&case["input"])).expect("csv"), &case["expected"]);
    }
}

#[test]
fn writers_invert_the_readers() {
    let fixture = fixture();
    let colmap = &fixture["colmap"];
    let poses = colmap_poses_text(text(&colmap["cameras"]), text(&colmap["images"])).expect("text");
    let points: Vec<ImportedPoint> = colmap_points_text(text(&colmap["points3d"])).collect::<Result<_, _>>().expect("points");
    let written = write_colmap_text(&poses, &points).expect("write");
    assert_poses(&colmap_poses_text(&written.cameras, &written.images).expect("reread"), &colmap["expected"]["poses"]);
    assert_points(colmap_points_text(&written.points3d), &colmap["expected"]["points"]);
    for case in fixture["transforms"].as_array().expect("cases") {
        let poses = transforms_poses(text(&case["input"]), &|| false).expect("transforms");
        let written = write_transforms_json(&poses).expect("write");
        assert_poses(&transforms_poses(&written, &|| false).expect("reread"), &case["expected"]);
    }
}

#[test]
fn formats_are_identified_from_name_and_head() {
    for case in fixture()["identify"].as_array().expect("cases") {
        let found = identify_pose_file(text(&case["name"]), text(&case["head"]).as_bytes()).map(|format| format!("{format:?}"));
        assert_eq!(found.as_deref(), case["format"].as_str(), "{}", text(&case["name"]));
    }
}

#[test]
fn hostile_inputs_are_refused_with_their_line() {
    let fixture = fixture();
    let camera = text(&fixture["colmap"]["cameras"]);
    for case in fixture["refusals"].as_array().expect("cases") {
        let input = text(&case["input"]);
        let error = match text(&case["reader"]) {
            "cameras" => colmap_poses_text(input, "").err(),
            "images" => colmap_poses_text(camera, input).err(),
            "points" => colmap_points_text(input).find_map(Result::err),
            "pointsBin" => colmap_points_binary(&bytes(&case["input"])).map_or_else(Some, |mut points| points.find_map(Result::err)),
            "transforms" => transforms_poses(input, &|| false).err(),
            "csv" => csv_poses(input).err(),
            other => panic!("unknown reader {other}"),
        };
        assert_eq!(format!("{:?}", error.expect("refusal")), text(&case["error"]), "{input}");
    }
}

#[test]
fn every_truncation_of_a_binary_model_is_refused_without_panicking() {
    let fixture = fixture();
    let cameras = bytes(&fixture["colmap"]["camerasBin"]);
    let images = bytes(&fixture["colmap"]["imagesBin"]);
    let points = bytes(&fixture["colmap"]["points3dBin"]);
    for end in 0..images.len() {
        assert!(colmap_poses_binary(&cameras, &images[..end]).is_err(), "images {end}");
    }
    for end in 0..cameras.len() {
        assert!(colmap_poses_binary(&cameras[..end], &images).is_err(), "cameras {end}");
    }
    for end in 0..points.len() {
        assert!(!colmap_points_binary(&points[..end]).is_ok_and(|mut read| read.all(|point| point.is_ok())), "points {end}");
    }
}
