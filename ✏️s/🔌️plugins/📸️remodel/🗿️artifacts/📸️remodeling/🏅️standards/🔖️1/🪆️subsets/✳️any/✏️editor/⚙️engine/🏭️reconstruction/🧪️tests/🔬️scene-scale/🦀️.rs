use super::*;
use semio_s_artifact_remodel_remodeling_lie::standards::v1::subsets::any::schema::lie_internals::{Se3, So3};
use semio_s_artifact_remodel_remodeling_sfm::editor::remodeling::engine::sfm::Reconstruction;

fn pose(distance: f64) -> remodeling_camera::CameraPose {
    remodeling_camera::CameraPose(Se3 { r: So3::identity(), t: [0.0, 0.0, distance] })
}

fn cube_surface() -> Vec<[f64; 3]> {
    (0..216).map(|index| [index % 6, index / 6 % 6, index / 36].map(|step| step as f64 / 2.5 - 1.0)).collect()
}

/// 📏️ A handful of far mistriangulations must not shrink the object the scene is normalised to.
#[test]
fn far_outliers_do_not_shrink_the_normalised_object() {
    let inliers = cube_surface();
    let mut points = inliers.clone();
    points.extend([[900.0, 0.0, 0.0], [0.0, -700.0, 0.0], [0.0, 0.0, 1200.0], [500.0, 500.0, 500.0]]);
    let mut reconstruction = Reconstruction { cameras: vec![(0, pose(5.0))], points, point_track_ids: Vec::new(), intrinsics: Default::default() };
    normalize_reconstruction_frame(&mut reconstruction);
    let object = &reconstruction.points[..inliers.len()];
    let centre = object.iter().fold([0.0; 3], |sum, point| [0, 1, 2].map(|axis| sum[axis] + point[axis] / object.len() as f64));
    let radius = (object.iter().map(|point| (0..3).map(|axis| (point[axis] - centre[axis]).powi(2)).sum::<f64>()).sum::<f64>() / object.len() as f64).sqrt();
    assert!((radius - 1.0).abs() < 1e-9, "object radius {radius}");
    let depth = reconstruction.cameras[0].1.0.act(centre)[2];
    assert!(depth > 2.0 && depth < 5.0, "camera distance in object radii {depth}");
}

/// 🌫️ Each view searches the depths of the points it observes, however near or far they are; the
/// configured range only stands in when the sparse cloud says nothing.
#[test]
fn each_view_searches_the_depths_of_the_points_it_observes() {
    let points: Vec<[f64; 3]> = (0..200).map(|index| [0.0, 0.0, if index < 100 { 0.1 + 0.001 * index as f64 } else { 20.0 + 0.4 * (index - 100) as f64 }]).collect();
    let observations: Vec<(usize, usize, [f64; 2])> = (0..200).map(|point| (usize::from(point >= 100), point, [0.0; 2])).collect();
    let configured = remodeling_dense::PatchMatchConfig { depth_min: 1.2, depth_max: 5.2, ..Default::default() };
    let (near, far) = sparse_depth_range(&points, &observations, 0, &pose(0.0), &configured);
    assert!(near < 0.105 && near > 0.05 && far > 0.195 && far < 0.4, "near view {near}..{far}");
    let (near, far) = sparse_depth_range(&points, &observations, 1, &pose(0.0), &configured);
    assert!(near < 22.0 && near > 10.0 && far > 58.0 && far < 90.0, "far view {near}..{far}");
    let (near, far) = sparse_depth_range(&points, &observations, 2, &pose(0.0), &configured);
    assert!(near < 0.11 && far > 57.0, "a view without observations spans the cloud: {near}..{far}");
    assert_eq!(sparse_depth_range(&[], &[], 0, &pose(0.0), &configured), (1.2, 5.2));
}
