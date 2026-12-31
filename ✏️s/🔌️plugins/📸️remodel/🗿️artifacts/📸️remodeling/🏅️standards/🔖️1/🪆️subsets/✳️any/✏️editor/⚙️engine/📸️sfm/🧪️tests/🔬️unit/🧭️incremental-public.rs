//! 🧭️ Public incremental reconstruction tests.
use super::*;

#[test]
fn run_all_reconstructs_synthetic_multi_camera_scene() {
    let n_cams = 6;
    let scene = synthetic_scene(2026, n_cams, 50, false);
    let scene_obs = project_observations(&scene, 0.3, 0.0, 2026);
    let intr = scene.cameras[0].0;

    let mut by_point: Vec<Vec<(usize, [f64; 2])>> = vec![Vec::new(); scene.points_world.len()];
    for o in &scene_obs {
        by_point[o.point_index].push((o.camera_index, o.pixel));
    }
    let mut keypoints_per_frame: Vec<Vec<Keypoint>> = vec![Vec::new(); n_cams];
    let mut tracks: Vec<Vec<(usize, u32)>> = Vec::new();
    for cam_obs in &by_point {
        let mut track = Vec::new();
        for &(c, px) in cam_obs {
            let kp_idx = keypoints_per_frame[c].len() as u32;
            keypoints_per_frame[c].push(Keypoint { x: px[0] as f32, y: px[1] as f32, octave: 0, angle: 0.0, response: 1.0 });
            track.push((c, kp_idx));
        }
        if track.len() >= 2 {
            tracks.push(track);
        }
    }
    let feature_tracks = FeatureTracks { tracks };

    let frame_order: Vec<usize> = (0..n_cams).collect();
    let matches01: Vec<Match> = feature_tracks
        .tracks
        .iter()
        .filter_map(|track| {
            let a = track.iter().find(|&&(f, _)| f == 0)?;
            let b = track.iter().find(|&&(f, _)| f == 1)?;
            Some(Match { a: a.1, b: b.1, distance: 0 })
        })
        .collect();
    assert!(matches01.len() >= 8, "expected enough shared tracks between frames 0 and 1, got {}", matches01.len());
    let pairwise_matches = vec![(0usize, 1usize, matches01)];

    let cfg = SfmConfig { ransac_threshold_px: 2.5, min_track_length: 2, ba_max_iterations: 30, robust_loss: RobustLoss::Huber(2.0), min_triangulation_angle_rad: 1.0_f64.to_radians(), min_visible_points_to_keep_camera: 6 };
    let mut sfm = IncrementalSfm::new(vec![intr; keypoints_per_frame.len()], feature_tracks.clone(), keypoints_per_frame.clone(), cfg);
    let recon = sfm.run_all(&frame_order, &pairwise_matches).expect("run_all should reconstruct the synthetic scene");

    assert!(recon.cameras.len() + 1 >= n_cams, "expected almost all cameras registered, got {}", recon.cameras.len());
    assert!(recon.points.len() >= 10, "expected a reasonable number of triangulated points, got {}", recon.points.len());

    let true_centers: Vec<[f64; 3]> = recon.cameras.iter().map(|&(f, _)| camera_center(&scene.cameras[f].1)).collect();
    let recovered_centers: Vec<[f64; 3]> = recon.cameras.iter().map(|&(_, pose)| camera_center(&pose)).collect();
    let sim = umeyama(&recovered_centers, &true_centers, true).expect("recovered cameras should not be degenerate");

    let mut max_center_err = 0.0_f64;
    for (rec, truth) in recovered_centers.iter().zip(true_centers.iter()) {
        let aligned = sim.act(*rec);
        max_center_err = max_center_err.max(vec3d_length(vec3d_sub(aligned, *truth)));
    }
    assert!(max_center_err < 1.0, "aligned camera center error {max_center_err} too high (orbit radius 5)");

    let mut reproj_errs = Vec::new();
    for (i, &tid) in recon.point_track_ids.iter().enumerate() {
        let point = recon.points[i];
        for &(f, kp) in &feature_tracks.tracks[tid] {
            let Some(&(_, pose)) = recon.cameras.iter().find(|&(cf, _)| *cf == f) else { continue };
            let k = keypoints_per_frame[f][kp as usize];
            let obs = [f64::from(k.x), f64::from(k.y)];
            if let Some(pred) = reproject(&intr, &pose, point) {
                reproj_errs.push(((pred[0] - obs[0]).powi(2) + (pred[1] - obs[1]).powi(2)).sqrt());
            }
        }
    }
    assert!(!reproj_errs.is_empty(), "expected some reprojection measurements");
    let mean_reproj: f64 = reproj_errs.iter().sum::<f64>() / reproj_errs.len() as f64;
    assert!(mean_reproj < 2.0, "mean reprojection error {mean_reproj} too high");
}

/// 🌱️ `init_pair` on a low-parallax, near-planar seed pair (same depth-shallow, small-baseline
/// geometry as `five_point_recovers_pose_on_planar_scene_where_eight_point_struggles` — the classic
/// 8-point degeneracy, and representative of consecutive video frames rather than a wide-baseline
/// photoset): confirms `init_pair` -> [`estimate_init_pair_essential`] actually routes through the
/// five-point solver end to end (not just at the primitive level) and comes out with a usable pose and
/// a fully triangulated seed point cloud.
#[test]
fn init_pair_recovers_pose_and_triangulates_on_low_parallax_pair() {
    let intr = Intrinsics { fx: 800.0, fy: 800.0, cx: 320.0, cy: 240.0, skew: 0.0, distortion: Distortion::None };
    let pose_a = CameraPose(Se3::identity());
    let pose_b = CameraPose(Se3 { r: So3::exp([0.02, 0.15, -0.02]), t: [0.6, 0.02, 0.05] });
    let mut rng = Rng::from_seed(3033);
    let mut keypoints_a = Vec::new();
    let mut keypoints_b = Vec::new();
    let mut track_list: Vec<Vec<(usize, u32)>> = Vec::new();
    while track_list.len() < 200 {
        let p = [(rng.next_f64() - 0.5) * 2.0, (rng.next_f64() - 0.5) * 2.0, 5.0 + (rng.next_f64() - 0.5) * 0.5];
        let (Some(a), Some(b)) = (reproject(&intr, &pose_a, p), reproject(&intr, &pose_b, p)) else { continue };
        let a_noised = [a[0] + normal(&mut rng, 0.0, 0.05), a[1] + normal(&mut rng, 0.0, 0.05)];
        let b_noised = [b[0] + normal(&mut rng, 0.0, 0.05), b[1] + normal(&mut rng, 0.0, 0.05)];
        let kp_idx = keypoints_a.len() as u32;
        keypoints_a.push(Keypoint { x: a_noised[0] as f32, y: a_noised[1] as f32, octave: 0, angle: 0.0, response: 1.0 });
        keypoints_b.push(Keypoint { x: b_noised[0] as f32, y: b_noised[1] as f32, octave: 0, angle: 0.0, response: 1.0 });
        track_list.push(vec![(0usize, kp_idx), (1usize, kp_idx)]);
    }
    let matches: Vec<Match> = (0..track_list.len() as u32).map(|i| Match { a: i, b: i, distance: 0 }).collect();
    let tracks = FeatureTracks { tracks: track_list };
    let cfg = SfmConfig { ransac_threshold_px: 2.0, min_track_length: 2, ..SfmConfig::default() };
    let mut sfm = IncrementalSfm::new(vec![intr; 2], tracks, vec![keypoints_a, keypoints_b], cfg);
    sfm.init_pair(0, 1, &matches).expect("init_pair should succeed on a low-parallax pair once routed through the five-point solver");

    let recon = sfm.reconstruction();
    assert_eq!(recon.cameras.len(), 2, "init_pair should register exactly the two seed cameras");
    assert!(recon.points.len() > 100, "expected most tracks to triangulate, got {}", recon.points.len());

    let recovered_rel = relative_pose(&recon.cameras[0].1, &recon.cameras[1].1);
    let true_rel = relative_pose(&pose_a, &pose_b);
    let rot_err = rotation_error_deg(&recovered_rel.r, &true_rel.r);
    assert!(rot_err < 1.0, "init_pair rotation error {rot_err} deg exceeds 1 deg on the low-parallax pair");
}

#[test]
fn the_lens_estimate_matches_an_independent_solver() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔭️lens-estimate.json")).expect("lens estimate fixture");
    let number = |value: &serde_json::Value| value.as_f64().expect("fixture number");
    let views = number(&fixture["views"]) as usize;
    let assumed = number(&fixture["assumedFocalPx"]);
    let lens = Intrinsics { fx: assumed, fy: assumed, cx: number(&fixture["raster"][0]) / 2.0, cy: number(&fixture["raster"][1]) / 2.0, skew: 0.0, distortion: Distortion::None };
    let keypoints: Vec<Vec<Keypoint>> = (0..views).map(|view| fixture["observations"][view].as_array().expect("view").iter().map(|pixel| Keypoint { x: number(&pixel[0]) as f32, y: number(&pixel[1]) as f32, octave: 0, angle: 0.0, response: 1.0 }).collect()).collect();
    let points = keypoints[0].len() as u32;
    let tracks = (0..points).map(|index| (0..views).map(|view| (view, index)).collect()).collect();
    let matches: Vec<Match> = (0..points).map(|index| Match { a: index, b: index, distance: 0 }).collect();
    let mut sfm = IncrementalSfm::new(vec![lens; views], FeatureTracks { tracks }, keypoints, SfmConfig { ransac_threshold_px: 8.0, ..SfmConfig::default() });
    sfm.refine_intrinsics(vec![Some(0); views]);
    let mut seed = SeedPairPreparation::new(0, 3, &matches);
    assert!((0..100_000).any(|_| sfm.advance_seed_pair(&mut seed, 8).expect("seed pair")));
    for view in [1, 2, 4, 5] {
        let mut registration = RegistrationPreparation::new(view);
        assert!((0..100_000).any(|_| sfm.advance_registration(&mut registration, 8).expect("registration")), "view {view}");
    }
    let mut cleanup = sfm.begin_bundle_with_tolerance(f64::INFINITY);
    assert!((0..100_000).any(|_| sfm.advance_bundle(&mut cleanup, 16)));
    for _ in 0..4 {
        let frames = sfm.registered_frames();
        let mut adjustment = sfm.begin_bundle_adjustment(&frames, &frames[..1], RobustLoss::Trivial, 100).expect("adjustment");
        assert!((0..100_000).any(|_| sfm.advance_bundle_adjustment(&mut adjustment, 256)));
    }
    let mut preparation = sfm.begin_lens_estimates(RobustLoss::Trivial).expect("a released lens");
    assert!((0..100_000).any(|_| preparation.advance(4)));
    let estimates = preparation.estimates();
    let [estimate] = estimates.as_slice() else { panic!("one lens, got {}", estimates.len()) };
    let expected = &fixture["expected"];
    let Distortion::BrownConrady { k1, k2, .. } = estimate.intrinsics.distortion else { panic!("refined distortion") };
    let [k1_sigma, k2_sigma] = estimate.radial_sigma.expect("radial sigma");
    println!("focal {:.3} ± {:.3}, k1 {k1:.4} ± {k1_sigma:.4}, k2 {k2:.4} ± {k2_sigma:.4}, rms {:.4}", estimate.intrinsics.fx, estimate.focal_sigma_px, estimate.rms_px);
    assert_eq!((estimate.cameras, estimate.observations), (views, views * points as usize));
    assert!((estimate.intrinsics.fx - number(&expected["focalPx"])).abs() <= 0.3 * number(&expected["focalSigmaPx"]));
    assert!((k1 - number(&expected["k1"])).abs() <= 0.3 * number(&expected["k1Sigma"]));
    for (ours, key) in [(estimate.focal_sigma_px, "focalSigmaPx"), (k1_sigma, "k1Sigma"), (k2_sigma, "k2Sigma"), (estimate.rms_px, "rmsPx")] {
        assert!((ours / number(&expected[key]) - 1.0).abs() <= 0.1, "{key}: {ours} against {}", expected[key]);
    }
}

