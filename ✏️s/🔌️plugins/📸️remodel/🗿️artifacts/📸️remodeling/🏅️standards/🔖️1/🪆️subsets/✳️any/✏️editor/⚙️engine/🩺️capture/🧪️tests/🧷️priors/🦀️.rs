//! 🧪️ Capture priors against the language-neutral fixture.

use crate::editor::remodeling::engine::capture::*;
use semio_s_artifact_remodel_remodeling_camera::editor::remodeling::engine::camera as remodeling_camera;
use semio_s_artifact_remodel_remodeling_dense::editor::remodeling::engine::dense as remodeling_dense;
use semio_s_artifact_remodel_remodeling_lie::standards::v1::subsets::any::schema::lie_internals::{Se3, Sim3, So3};

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🧷️capture-priors.json")).expect("capture priors fixture json")
}

fn numbers<const N: usize>(value: &serde_json::Value) -> [f64; N] {
    std::array::from_fn(|index| value[index].as_f64().expect("number"))
}

/// 🎥️ The camera-to-world pose of a prior becomes the world-to-camera pose of the engine: the centre lands in the origin.
#[test]
fn a_pose_prior_is_inverted_to_world_to_camera() {
    let fixture = fixture();
    let pose = &fixture["pose"];
    let centre = numbers::<3>(&pose["centre"]);
    let prior = PosePrior { centre, rotation_wxyz: Some(numbers::<4>(&pose["rotationWxyz"])), centre_fixed: true, rotation_fixed: true, centre_sigma: None, rotation_sigma_deg: None };
    let camera = prior.camera_pose().expect("rotation is known");
    assert!(camera.0.act(centre).iter().all(|value| value.abs() < 1e-9));
    let back = camera.0.inverse().act([0.0; 3]);
    assert!((0..3).all(|axis| (back[axis] - centre[axis]).abs() < 1e-9));
}

/// 🌫️ A measured plane fills the stand-in depth map with scaled z-depth and the plane's normal, and the mask holds.
#[test]
fn a_depth_prior_fills_the_depth_map_with_normals_inside_the_mask() {
    let fixture = fixture();
    let data = &fixture["depth"];
    let (width, height) = (data["width"].as_u64().expect("width") as u32, data["height"].as_u64().expect("height") as u32);
    let focal = data["focal"].as_f64().expect("focal");
    let (normal, distance, scale) = (numbers::<3>(&data["planeNormal"]), data["planeDistance"].as_f64().expect("distance"), data["scale"].as_f64().expect("scale"));
    let length = normal.iter().map(|value| value * value).sum::<f64>().sqrt();
    let normal = normal.map(|value| value / length);
    let intrinsics = remodeling_camera::Intrinsics { fx: focal, fy: focal, cx: f64::from(width - 1) / 2.0, cy: f64::from(height - 1) / 2.0, skew: 0.0, distortion: remodeling_camera::Distortion::None };
    let z = |column: u32, row: u32| {
        let ray = intrinsics.unproject_ray([f64::from(column), f64::from(row)]);
        -distance / (0..3).map(|k| normal[k] * ray[k] / ray[2]).sum::<f64>()
    };
    let prior = DepthPrior { width, height, depth: (0..height).flat_map(|row| (0..width).map(move |column| (column, row))).map(|(column, row)| z(column, row) as f32).collect(), confidence: None };
    let mask = &data["mask"];
    let mask = FrameMask { width: mask["width"].as_u64().expect("width") as u32, height: mask["height"].as_u64().expect("height") as u32, keep: mask["keep"].as_array().expect("keep").iter().map(|value| value.as_u64().expect("flag") as u8).collect() };
    let priors = FramePriors { pose: None, depth: Some(prior.clone()), mask: Some(mask.clone()) };
    assert_eq!(priors.validate(), Ok(()));
    let mut map = remodeling_dense::DepthMap::new(width, height);
    for row in 0..height {
        prior.fill_row(&mut map, &intrinsics, scale, Some(&mask), row);
    }
    let (tolerance, cosine) = (data["tolerance"].as_f64().expect("tolerance"), data["normalCosine"].as_f64().expect("cosine"));
    for row in 0..height {
        for column in 0..width {
            let filled = map.get(column, row);
            if !mask.keeps([f64::from(column), f64::from(row)], (width, height)) {
                assert_eq!(filled, None);
                continue;
            }
            let depth = f64::from(filled.expect("kept pixel"));
            assert!((depth - z(column, row) * scale).abs() < tolerance * depth);
            let found = remodeling_dense::unpack_normal(map.normal[(row * width + column) as usize]);
            assert!((0..3).map(|k| f64::from(found[k]) * normal[k]).sum::<f64>() > cosine, "normal {found:?}");
        }
    }
}

/// 🚫️ Buffers that do not match their size and values no stage could use are refused.
#[test]
fn unusable_priors_are_refused() {
    let depth = DepthPrior { width: 4, height: 4, depth: vec![1.0; 15], confidence: None };
    assert_eq!(FramePriors { pose: None, depth: Some(depth), mask: None }.validate(), Err(PriorError::Size));
    let pose = PosePrior { centre: [f64::NAN, 0.0, 0.0], rotation_wxyz: None, centre_fixed: false, rotation_fixed: false, centre_sigma: None, rotation_sigma_deg: None };
    assert_eq!(FramePriors { pose: Some(pose), depth: None, mask: None }.validate(), Err(PriorError::NotFinite));
}

/// 🧭️ Known poses of two, three and five cameras determine the similarity into their world.
#[test]
fn known_poses_of_two_three_and_five_cameras_align_the_model() {
    let fixture = fixture();
    let law = &fixture["alignment"];
    let (scale, turn, shift) = (law["similarity"]["scale"].as_f64().expect("scale"), So3::exp(numbers::<3>(&law["similarity"]["rotation"])), numbers::<3>(&law["similarity"]["translation"]));
    let planted = Sim3 { s: scale, r: turn, t: shift };
    let priors: Vec<PosePrior> = law["cameras"].as_array().expect("cameras").iter().map(|camera| PosePrior { centre: numbers::<3>(&camera["centre"]), rotation_wxyz: Some(numbers::<4>(&camera["rotationWxyz"])), centre_fixed: true, rotation_fixed: true, centre_sigma: None, rotation_sigma_deg: None }).collect();
    let solved = |prior: &PosePrior| {
        let pose = prior.camera_pose().expect("rotation is known");
        let centre = turn.inverse().act(std::array::from_fn(|axis| prior.centre[axis] - shift[axis])).map(|value| value / scale);
        let rotation = pose.0.r.semio_compose_rs(&turn);
        remodeling_camera::CameraPose(Se3 { r: rotation, t: rotation.act(centre).map(|value| -value) })
    };
    for count in law["counts"].as_array().expect("counts").iter().map(|count| count.as_u64().expect("count") as usize) {
        let posed: Vec<(remodeling_camera::CameraPose, PosePrior)> = priors[..count].iter().map(|prior| (solved(prior), *prior)).collect();
        let found = prior_alignment(&posed).expect("the poses determine the world");
        for point in [[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] {
            let (seen, wanted) = (found.act(point), planted.act(point));
            assert!((0..3).all(|axis| (seen[axis] - wanted[axis]).abs() < 1e-6), "{count} cameras: {seen:?} against {wanted:?}");
        }
    }
    assert!(prior_alignment(&[(solved(&priors[0]), priors[0])]).is_none(), "one camera fixes no scale");
}
