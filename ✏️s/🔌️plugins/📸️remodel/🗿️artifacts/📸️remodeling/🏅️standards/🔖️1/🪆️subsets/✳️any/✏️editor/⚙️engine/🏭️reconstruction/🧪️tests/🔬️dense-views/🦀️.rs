//! 👁️ Laws of the choice and size of the views that get a depth map. See [`super`].

use super::*;

// #region 🔖️DenseViews
#[test]
fn every_distinct_view_gets_depth_and_above_the_maximum_every_point_stays_covered() {
    let centres: Vec<[f64; 3]> = (0..100).map(|index| [f64::from(index), 0.0, 0.0]).collect();
    let axes = vec![[0.0, 0.0, 1.0]; 100];
    let seen: Vec<Vec<usize>> = (0..100).map(|view| (view..view + 4).map(|point| point % 100).collect()).collect();
    assert_eq!(dense_view_indices(&centres, &axes, &seen, 100, 10.0, 150), (0..100).collect::<Vec<_>>(), "all of a walk");
    let doubled: Vec<[f64; 3]> = (0..100).map(|index| [f64::from(index / 2), 0.0, 0.0]).collect();
    assert_eq!(dense_view_indices(&doubled, &axes, &seen, 100, 10.0, 150), (0..100).step_by(2).collect::<Vec<_>>(), "one of each near-duplicate pair");
    let chosen = dense_view_indices(&centres, &axes, &seen, 100, 10.0, 80);
    assert_eq!(chosen.len(), 80);
    for point in 0..100 {
        assert!(chosen.iter().filter(|&&view| seen[view].contains(&point)).count() >= 3, "point {point}");
    }
}

#[test]
fn depth_maps_of_many_views_are_reduced_until_they_fit() {
    assert_eq!(dense_factor(1_600, 1_200, 30), 3);
    assert_eq!(dense_factor(1_920, 1_080, 60), 3);
    assert_eq!(dense_factor(1_280, 960, 36), 2);
    assert_eq!(dense_factor(1_600, 1_200, 150), 5);
}
#[test]
fn source_views_from_the_same_place_are_passed_over() {
    let centres = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0], [3.0, 0.0, 0.0]];
    let axes = [[0.0, 0.0, 1.0]; 5];
    assert_eq!(source_camera_indices(2, &centres, &axes, 0.1, 2), [0, 3]);
    assert_eq!(source_camera_indices(3, &centres, &axes, 0.1, 2), [2, 4]);
    assert_eq!(source_camera_indices(0, &[[0.0; 3]; 3], &axes[..3], 0.1, 2), [1, 2]);
}

/// 🔀️ Photos of a ring taken in no particular order take their neighbours on the ring as sources, not those of the order.
#[test]
fn source_views_of_a_shuffled_ring_are_its_neighbours_on_the_ring() {
    const PHOTOS: usize = 20;
    let place = |picture: usize| picture * 7 % PHOTOS;
    let angle = |picture: usize| std::f64::consts::TAU * place(picture) as f64 / PHOTOS as f64;
    let centres: Vec<[f64; 3]> = (0..PHOTOS).map(|picture| [2.0 * angle(picture).cos(), 2.0 * angle(picture).sin(), 1.0]).collect();
    let axes: Vec<[f64; 3]> = centres.iter().map(|centre| centre.map(|value| -value / 5.0_f64.sqrt())).collect();
    for view in 0..PHOTOS {
        let mut apart: Vec<usize> = source_camera_indices(view, &centres, &axes, 0.1, 4).into_iter().map(|other| place(other).abs_diff(place(view)).min(PHOTOS - place(other).abs_diff(place(view)))).collect();
        apart.sort_unstable();
        assert_eq!(apart, [1, 1, 2, 2], "view {view}");
    }
}

#[test]
fn a_depth_map_adds_a_bounded_sample_of_its_confident_points_to_the_preview() {
    let intrinsics = remodeling_camera::Intrinsics { fx: 100.0, fy: 100.0, cx: 50.0, cy: 0.0, skew: 0.0, distortion: remodeling_camera::Distortion::None };
    let pose = remodeling_camera::CameraPose(semio_s_artifact_remodel_remodeling_lie::standards::v1::subsets::any::schema::lie_internals::Se3::identity());
    let mut map = remodeling_dense::DepthMap::new(100, 1);
    for index in 0..100 {
        map.depth[index] = if index % 4 == 0 { 0.0 } else { 2.0 };
        map.confidence[index] = if index < 50 { 250 } else { 10 };
    }
    let mut preview = vec![[9.0; 3]];
    sample_depth_map(&map, &(pose, intrinsics), 10, &mut preview);
    assert!(preview.len() >= 5 && preview.len() <= 11 && preview[0] == [9.0; 3], "{}", preview.len());
    assert!(preview[1..].iter().all(|point| (point[2] - 2.0).abs() < 1e-9 && point[0] <= 0.0), "only the confident half: {preview:?}");
    let shown = preview.len();
    sample_depth_map(&remodeling_dense::DepthMap::new(4, 4), &(pose, intrinsics), 10, &mut preview);
    assert_eq!(preview.len(), shown, "a map without depths adds nothing");
}
// #endregion 🔖️DenseViews
