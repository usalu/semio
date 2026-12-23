//! 🧭️ Incremental reconstruction tests of the structure from motion: the bounded step fixtures and ceilings, the full synthetic multi-camera run and the low-parallax initial pair. See [`super`].

use super::*;

// #region 🔖️IncrementalTests
fn bounded_seed_fixture(degenerate: bool) -> (IncrementalSfm, SeedPairPreparation) {
    let intrinsics = Intrinsics { fx: 500.0, fy: 500.0, cx: 256.0, cy: 256.0, skew: 0.0, distortion: Distortion::None };
    let left = CameraPose(Se3::identity());
    let right = CameraPose(Se3 { r: So3::identity(), t: [0.35, 0.0, 0.0] });
    let mut keypoints = vec![Vec::new(), Vec::new()];
    let mut tracks = Vec::new();
    let mut matches = Vec::new();
    for index in 0..MAX_INTERACTIVE_SEED_CORRESPONDENCES {
        let point = [((index % 16) as f64 - 7.5) * 0.06, ((index / 16) as f64 - 7.5) * 0.06, 4.0 + (index % 5) as f64 * 0.08];
        let left_pixel = if degenerate { [256.0; 2] } else { reproject(&intrinsics, &left, point).expect("left projection") };
        let right_pixel = if degenerate { [256.0; 2] } else { reproject(&intrinsics, &right, point).expect("right projection") };
        keypoints[0].push(Keypoint { x: left_pixel[0] as f32, y: left_pixel[1] as f32, octave: 0, angle: 0.0, response: 1.0 });
        keypoints[1].push(Keypoint { x: right_pixel[0] as f32, y: right_pixel[1] as f32, octave: 0, angle: 0.0, response: 1.0 });
        tracks.push(vec![(0, index as u32), (1, index as u32)]);
        matches.push(Match { a: index as u32, b: index as u32, distance: 0 });
    }
    let sfm = IncrementalSfm::new(vec![intrinsics; keypoints.len()], FeatureTracks { tracks }, keypoints, SfmConfig::default());
    (sfm, SeedPairPreparation::new(0, 1, &matches))
}

fn bounded_registration_fixture(degenerate: bool) -> (IncrementalSfm, RegistrationPreparation) {
    let intrinsics = Intrinsics { fx: 500.0, fy: 500.0, cx: 256.0, cy: 256.0, skew: 0.0, distortion: Distortion::None };
    let registered = CameraPose(Se3::identity());
    let candidate = CameraPose(Se3 { r: So3::exp([0.02, -0.03, 0.01]), t: [0.2, 0.01, -0.02] });
    let mut keypoints = vec![Vec::new(), Vec::new()];
    let mut tracks = Vec::new();
    let mut points = std::collections::BTreeMap::new();
    for index in 0..MAX_INTERACTIVE_REGISTRATION_CORRESPONDENCES {
        let point = if degenerate { [0.0, 0.0, 4.0] } else { [((index % 8) as f64 - 3.5) * 0.14, ((index / 8) as f64 - 3.5) * 0.11, 4.0 + (index % 7) as f64 * 0.09] };
        let registered_pixel = reproject(&intrinsics, &registered, point).expect("registered projection");
        let candidate_pixel = reproject(&intrinsics, &candidate, point).expect("candidate projection");
        keypoints[0].push(Keypoint { x: registered_pixel[0] as f32, y: registered_pixel[1] as f32, octave: 0, angle: 0.0, response: 1.0 });
        keypoints[1].push(Keypoint { x: candidate_pixel[0] as f32, y: candidate_pixel[1] as f32, octave: 0, angle: 0.0, response: 1.0 });
        tracks.push(vec![(0, index as u32), (1, index as u32)]);
        points.insert(index, point);
    }
    let mut sfm = IncrementalSfm::new(vec![intrinsics; keypoints.len()], FeatureTracks { tracks }, keypoints, SfmConfig::default());
    sfm.cameras.push((0, registered));
    sfm.points = points;
    (sfm, RegistrationPreparation::new(1))
}

fn bounded_triangulation_fixture(degenerate: bool) -> IncrementalSfm {
    let intrinsics = Intrinsics { fx: 500.0, fy: 500.0, cx: 256.0, cy: 256.0, skew: 0.0, distortion: Distortion::None };
    let point = [0.1, -0.1, 4.0];
    let mut keypoints = Vec::new();
    let mut track = Vec::new();
    let mut cameras = Vec::new();
    for frame in 0..MAX_INTERACTIVE_TRACK_OBSERVATIONS {
        let pose = if degenerate { CameraPose(Se3::identity()) } else { CameraPose(Se3 { r: So3::identity(), t: [frame as f64 * 0.04, 0.0, 0.0] }) };
        let pixel = reproject(&intrinsics, &pose, point).expect("track projection");
        keypoints.push(vec![Keypoint { x: pixel[0] as f32, y: pixel[1] as f32, octave: 0, angle: 0.0, response: 1.0 }]);
        track.push((frame, 0));
        cameras.push((frame, pose));
    }
    let mut sfm = IncrementalSfm::new(vec![intrinsics; keypoints.len()], FeatureTracks { tracks: vec![track] }, keypoints, SfmConfig { min_track_length: 2, ..SfmConfig::default() });
    sfm.cameras = cameras;
    sfm
}

#[test]
fn a_strict_cleanup_removes_outliers_beyond_the_triangulation_window() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🪢️long-tracks.json")).expect("long track fixture");
    let number = |value: &serde_json::Value| value.as_f64().expect("number");
    let index = |value: &serde_json::Value| value.as_u64().expect("index") as usize;
    let (focal, centre) = (number(&fixture["focal"]), &fixture["principalPoint"]);
    let intrinsics = Intrinsics { fx: focal, fy: focal, cx: number(&centre[0]), cy: number(&centre[1]), skew: 0.0, distortion: Distortion::None };
    let views = index(&fixture["views"]);
    let offset = [number(&fixture["offsetPixels"][0]), number(&fixture["offsetPixels"][1])];
    let points: Vec<[f64; 3]> = fixture["points"].as_array().expect("points").iter().map(|point| std::array::from_fn(|axis| number(&point[axis]))).collect();
    let corrupted: Vec<(usize, usize)> = fixture["corrupted"].as_array().expect("corrupted").iter().flat_map(|entry| entry["views"].as_array().expect("views").iter().map(|view| (index(&entry["point"]), index(view)))).collect();
    let mut keypoints = vec![Vec::new(); views];
    let mut cameras = Vec::new();
    for (view, observations) in keypoints.iter_mut().enumerate() {
        let pose = CameraPose(Se3 { r: So3::identity(), t: [view as f64 * number(&fixture["baselinePerView"]), 0.0, 0.0] });
        for (track, &point) in points.iter().enumerate() {
            let pixel = reproject(&intrinsics, &pose, point).expect("visible");
            let shift = if corrupted.contains(&(track, view)) { offset } else { [0.0; 2] };
            observations.push(Keypoint { x: (pixel[0] + shift[0]) as f32, y: (pixel[1] + shift[1]) as f32, octave: 0, angle: 0.0, response: 1.0 });
        }
        cameras.push((view, pose));
    }
    let tracks = (0..points.len()).map(|track| (0..views).map(|view| (view, track as u32)).collect()).collect();
    let mut sfm = IncrementalSfm::new(vec![intrinsics; views], FeatureTracks { tracks }, keypoints, SfmConfig::default());
    sfm.cameras = cameras;
    sfm.points = points.iter().copied().enumerate().collect();
    let mut cleanup = sfm.begin_bundle_with_tolerance(number(&fixture["cleanupTolerance"]));
    assert!((0..1000).any(|_| sfm.advance_bundle(&mut cleanup, 16)));
    let survivors: Vec<usize> = (0..points.len()).map(|track| sfm.feature_tracks().tracks[track].len()).collect();
    let expected: Vec<usize> = fixture["expectedObservationsPerPoint"].as_array().expect("expected").iter().map(index).collect();
    assert_eq!(survivors, expected);
    assert!(corrupted.iter().all(|&(track, view)| sfm.feature_tracks().tracks[track].iter().all(|&(frame, _)| frame != view)));
}

/// 🔭️ What a reconstruction of the synthetic arc ends with.
struct ArcOutcome {
    focal: f64,
    points: usize,
    rms_px: f64,
}

/// 🎲️ A deterministic standard normal sample.
fn arc_normal(rng: &mut Rng) -> f64 {
    (-2.0 * rng.next_f64().max(1e-12).ln()).sqrt() * (std::f64::consts::TAU * rng.next_f64()).cos()
}

/// 🔭️ An arc of eight views of 120 points through a 272 px lens with `noise_px` pixel noise and every
/// seventeenth observation 30 px off, reconstructed while assuming 320 px, over the engine's cleanup and adjustment rounds.
fn reconstruct_arc(refine: bool, noise_px: f64) -> ArcOutcome {
    let poses: Vec<CameraPose> = (0..8).map(|view| arc_pose(view, 0.16 * view as f64 - 0.56, 4.0)).collect();
    reconstruct(ArcScene { poses, extent: [1.8, 1.4, 1.6], points: 120, true_focal: 272.0, assumed_focal: 320.0, noise_px }, refine)
}

/// 🎥️ A camera looking at the origin from `distance`, turned by `yaw` and pitched alternately up and down.
fn arc_pose(view: usize, yaw: f64, distance: f64) -> CameraPose {
    CameraPose(Se3 { r: So3::exp([if view % 2 == 0 { 0.2 } else { -0.15 }, yaw, 0.0]), t: [0.0, 0.0, distance] })
}

/// 🌍️ What a synthetic capture shows and what the reconstruction is told about its lens.
struct ArcScene {
    poses: Vec<CameraPose>,
    extent: [f64; 3],
    points: usize,
    true_focal: f64,
    assumed_focal: f64,
    noise_px: f64,
}

/// 🏗️ Reconstructs `scene` over the engine's cleanup and adjustment rounds.
fn reconstruct(scene: ArcScene, refine: bool) -> ArcOutcome {
    let ArcScene { poses, extent, points, true_focal, assumed_focal, noise_px } = scene;
    let truth = Intrinsics { fx: true_focal, fy: true_focal, cx: 160.0, cy: 120.0, skew: 0.0, distortion: Distortion::None };
    let assumed = Intrinsics { fx: assumed_focal, fy: assumed_focal, ..truth };
    let views = poses.len();
    let mut rng = Rng::from_seed(7);
    let mut keypoints = vec![Vec::new(); views];
    let mut tracks = Vec::new();
    let mut matches = Vec::new();
    for index in 0..points {
        let point = [((index * 37 % 101) as f64 / 101.0 - 0.5) * extent[0], ((index * 53 % 103) as f64 / 103.0 - 0.5) * extent[1], ((index * 71 % 107) as f64 / 107.0 - 0.5) * extent[2]];
        for (view, pose) in poses.iter().enumerate() {
            let pixel = reproject(&truth, pose, point).expect("visible");
            let outlier = if (index * views + view) % 17 == 5 { 30.0 } else { 0.0 };
            keypoints[view].push(Keypoint { x: (pixel[0] + noise_px * arc_normal(&mut rng) + outlier) as f32, y: (pixel[1] + noise_px * arc_normal(&mut rng)) as f32, octave: 0, angle: 0.0, response: 1.0 });
        }
        tracks.push((0..views).map(|view| (view, index as u32)).collect());
        matches.push(Match { a: index as u32, b: index as u32, distance: 0 });
    }
    let mut sfm = IncrementalSfm::new(vec![assumed; views], FeatureTracks { tracks }, keypoints, SfmConfig { ransac_threshold_px: 4.0, ..SfmConfig::default() });
    if refine {
        sfm.refine_intrinsics(vec![Some(0); views]);
    }
    let second = if views > 8 { 2 } else { 3 };
    let mut seed = SeedPairPreparation::new(0, second, &matches);
    assert!((0..100_000).any(|_| sfm.advance_seed_pair(&mut seed, 8).expect("seed pair")));
    for view in (1..views).filter(|&view| view != second) {
        let mut registration = RegistrationPreparation::new(view);
        assert!((0..100_000).any(|_| sfm.advance_registration(&mut registration, 8).expect("registration")), "view {view}");
    }
    for (tolerance, widening) in [(f64::INFINITY, None), (12.0, Some(4.0)), (6.0, Some(2.0))] {
        let mut cleanup = sfm.begin_bundle_with_tolerance(tolerance);
        assert!((0..100_000).any(|_| sfm.advance_bundle(&mut cleanup, 16)));
        let loss = widening.map_or(RobustLoss::Huber(64.0), |widening| sfm.noise_loss(widening));
        let frames = sfm.registered_frames();
        let mut adjustment = sfm.begin_bundle_adjustment(&frames, &frames[..1], loss, 50).expect("adjustment");
        assert!((0..100_000).any(|_| sfm.advance_bundle_adjustment(&mut adjustment, 256)));
    }
    let mut cleanup = sfm.begin_bundle();
    assert!((0..100_000).any(|_| sfm.advance_bundle(&mut cleanup, 16)));
    let (mut squared, mut count) = (0.0, 0usize);
    for (&track, &point) in &sfm.points {
        for &(frame, keypoint) in &sfm.tracks.tracks[track] {
            let pose = sfm.pose_of(frame).expect("registered");
            let predicted = reproject(&sfm.frame_calibration(frame), &pose, point).expect("in front");
            let observed = sfm.obs_px(frame, keypoint);
            squared += (predicted[0] - observed[0]).powi(2) + (predicted[1] - observed[1]).powi(2);
            count += 1;
        }
    }
    ArcOutcome { focal: sfm.frame_calibration(0).fx, points: sfm.points.len(), rms_px: (squared / count.max(1) as f64).sqrt() }
}

#[test]
fn assumed_focal_length_is_recovered_and_outliers_leave_a_quiet_capture() {
    let outcome = reconstruct_arc(true, 0.3);
    assert!((outcome.focal - 272.0).abs() <= 0.02 * 272.0, "refined focal {}", outcome.focal);
    assert!(outcome.rms_px < 1.0, "rms over the kept observations {}", outcome.rms_px);
    assert!(outcome.points >= 110, "kept {} of 120 points", outcome.points);
}

#[test]
fn a_noisy_capture_keeps_its_tracks() {
    let outcome = reconstruct_arc(true, 1.5);
    assert!((outcome.focal - 272.0).abs() <= 0.03 * 272.0, "refined focal {}", outcome.focal);
    assert!(outcome.rms_px < 3.0, "rms over the kept observations {}", outcome.rms_px);
    assert!(outcome.points >= 105, "kept {} of 120 points", outcome.points);
}

#[test]
fn calibrated_intrinsics_stay_as_given() {
    assert_eq!(reconstruct_arc(false, 0.3).focal, 320.0);
}

#[test]
fn a_wrong_focal_length_returns_on_an_orbit_and_stays_bounded_on_a_plane() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🔭️self-calibration.json")).expect("self-calibration fixture");
    let number = |value: &serde_json::Value| value.as_f64().expect("fixture number");
    for case in fixture["cases"].as_array().expect("cases") {
        let views = number(&case["views"]) as usize;
        let arc = number(&case["arcDegrees"]).to_radians();
        let distance = number(&fixture["cameraDistance"]);
        let step = if arc >= std::f64::consts::TAU - 1e-9 { arc / views as f64 } else { arc / (views - 1) as f64 };
        let poses = (0..views).map(|view| arc_pose(view, step * view as f64 - 0.5 * arc, distance)).collect();
        let truth = number(&fixture["trueFocalPx"]);
        let extent = std::array::from_fn(|axis| number(&case["extent"][axis]));
        let outcome = reconstruct(ArcScene { poses, extent, points: number(&fixture["points"]) as usize, true_focal: truth, assumed_focal: number(&case["assumedFocalPx"]), noise_px: number(&case["noisePx"]) }, true);
        println!("{}: focal {:.2} of {truth}, rms {:.3}, points {}", case["name"], outcome.focal, outcome.rms_px, outcome.points);
        assert!((outcome.focal - truth).abs() <= number(&case["tolerance"]) * truth, "{}: refined focal {}", case["name"], outcome.focal);
    }
}

/// 🔮️ The refined lens and its uncertainty agree with an independent mathjs solver on the same observations.
#[test]
fn the_lens_estimate_matches_an_independent_solver() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🔭️lens-estimate.json")).expect("lens estimate fixture");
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

#[test]
fn bounded_sfm_preserves_each_view_calibration() {
    let fixture = include_str!("../../🧫️fixtures/📷️multi-view.csv");
    let number = |field: &str| field.parse::<f64>().expect("fixture number");
    let mut intrinsics = Vec::new();
    let mut keypoints = vec![Vec::new(); 3];
    let mut tracks = Vec::new();
    let mut matches = Vec::new();
    let mut expected_points = Vec::new();
    let mut expected_poses = Vec::new();
    let mut dimensions = Vec::new();
    for row in fixture.lines() {
        let fields: Vec<_> = row.split(',').collect();
        match fields[0] {
            "camera" => {
                let values: Vec<_> = fields[2..].iter().map(|field| number(field)).collect();
                let [width, height, fx, fy, cx, cy, skew, k1, k2, k3, d4, d5, angle, tx, ty, tz] = values.as_slice() else { panic!("malformed camera row") };
                let distortion = match fields[1] {
                    "pinhole" => Distortion::None,
                    "brownConrady" => Distortion::BrownConrady { k1: *k1, k2: *k2, k3: *k3, p1: *d4, p2: *d5 },
                    "fisheye" => Distortion::FisheyeEquidistant { k1: *k1, k2: *k2, k3: *k3, k4: *d4 },
                    _ => panic!("unknown lens model"),
                };
                intrinsics.push(Intrinsics { fx: *fx, fy: *fy, cx: *cx, cy: *cy, skew: *skew, distortion });
                expected_poses.push(CameraPose(Se3 { r: So3::exp([0.0, *angle, 0.0]), t: [*tx, *ty, *tz] }));
                dimensions.push([*width, *height]);
            }
            "point" => {
                let point = std::array::from_fn(|axis| number(fields[axis + 1]));
                let index = expected_points.len() as u32;
                for (frame, frame_keypoints) in keypoints.iter_mut().enumerate() {
                    let pixel = [number(fields[4 + frame * 2]), number(fields[5 + frame * 2])];
                    assert!(pixel.iter().zip(dimensions[frame]).all(|(pixel, limit)| (0.0..limit).contains(pixel)));
                    let projected = reproject(&intrinsics[frame], &expected_poses[frame], point).expect("visible fixture point");
                    assert!(pixel.iter().zip(projected).all(|(expected, actual)| (expected - actual).abs() < 1e-8));
                    frame_keypoints.push(Keypoint { x: pixel[0] as f32, y: pixel[1] as f32, octave: 0, angle: 0.0, response: 1.0 });
                }
                expected_points.push(point);
                tracks.push((0..keypoints.len()).map(|frame| (frame, index)).collect());
                matches.push(Match { a: index, b: index, distance: 0 });
            }
            _ => {}
        }
    }
    let mut sfm = IncrementalSfm::new(intrinsics.clone(), FeatureTracks { tracks }, keypoints, SfmConfig { min_track_length: 2, ..SfmConfig::default() });
    let mut seed = SeedPairPreparation::new(0, 1, &matches);
    assert!((0..1000).any(|_| sfm.advance_seed_pair(&mut seed, 8).expect("asymmetric seed")));
    let mut registration = RegistrationPreparation::new(2);
    assert!((0..1000).any(|_| sfm.advance_registration(&mut registration, 8).expect("asymmetric PnP registration")));

    sfm.cameras[2].1.0.t[0] += 0.03;
    let mut adjustment = sfm.begin_bundle_adjustment(&[0, 1, 2], &[0, 1], RobustLoss::Trivial, 20).expect("calibrated adjustment");
    assert!((0..1000).any(|_| sfm.advance_bundle_adjustment(&mut adjustment, 16)));
    let mut cleanup = sfm.begin_bundle();
    assert!((0..1000).any(|_| sfm.advance_bundle(&mut cleanup, 8)));
    let mut snapshot = sfm.begin_reconstruction_snapshot();
    assert!((0..1000).any(|_| sfm.advance_reconstruction_snapshot(&mut snapshot, 8)));
    let reconstruction = IncrementalSfm::finish_reconstruction_snapshot(snapshot);
    assert_eq!(reconstruction.cameras.len(), intrinsics.len());
    assert_eq!(reconstruction.points.len(), expected_points.len());
    for (frame, pose) in reconstruction.cameras {
        assert_eq!(reconstruction.intrinsics[&frame], intrinsics[frame]);
        assert!(norm3(sub3(pose.0.t, expected_poses[frame].0.t)) < 1e-3);
        assert!(norm3(sub3(pose.0.r.log(), expected_poses[frame].0.r.log())) < 1e-3);
    }
    for (point, expected) in reconstruction.points.into_iter().zip(expected_points) {
        assert!(norm3(sub3(point, expected)) < 1e-3, "{point:?} vs {expected:?}");
    }
}

#[test]
fn maximum_seed_pair_and_degenerate_solve_steps_stay_below_hard_ceiling() {
    let (mut sfm, mut preparation) = bounded_seed_fixture(false);
    assert_eq!(preparation.matches.len(), MAX_INTERACTIVE_SEED_CORRESPONDENCES);
    let mut steps = 0usize;
    loop {
        let started = std::time::Instant::now();
        let complete = sfm.advance_seed_pair(&mut preparation, 1).expect("maximum admitted seed pair");
        step_ceiling::admit_step(started.elapsed(), format_args!("maximum 64-correspondence/32-hypothesis seed worker step {steps} exceeded 8 ms"));
        steps += 1;
        if complete {
            break;
        }
        assert!(steps < 1_000, "bounded seed pair failed to terminate");
    }

    let (mut malformed, mut malformed_preparation) = bounded_seed_fixture(true);
    while malformed_preparation.phase == SeedPairPhase::Collect {
        let started = std::time::Instant::now();
        let result = malformed.advance_seed_pair(&mut malformed_preparation, 1);
        step_ceiling::admit_step(started.elapsed(), format_args!("degenerate seed collection/solve worker step exceeded 8 ms"));
        if result.is_err() {
            return;
        }
    }
    let started = std::time::Instant::now();
    assert!(malformed.advance_seed_pair(&mut malformed_preparation, 1).is_err(), "coincident correspondences must be rejected");
    step_ceiling::admit_step(started.elapsed(), format_args!("degenerate maximum seed solve exceeded 8 ms"));
}

#[test]
fn maximum_registration_and_malformed_pnp_steps_stay_below_hard_ceiling_in_each_build_profile() {
    for degenerate in [false, true] {
        let (mut sfm, mut preparation) = bounded_registration_fixture(degenerate);
        let mut steps = 0usize;
        loop {
            let started = std::time::Instant::now();
            let result = sfm.advance_registration(&mut preparation, 1);
            step_ceiling::admit_step(started.elapsed(), format_args!("bounded one-hypothesis registration worker step {steps} exceeded 8 ms"));
            steps += 1;
            match result {
                Ok(true) if !degenerate => break,
                Err(SfmError::PnpFailed) if degenerate => break,
                Ok(false) => {}
                outcome => panic!("unexpected bounded registration outcome: {outcome:?}"),
            }
            assert!(steps < 2 * sfm.tracks.tracks.len() + MAX_INTERACTIVE_REGISTRATION_ATTEMPTS as usize + 4, "bounded registration failed to terminate");
        }
        assert_eq!(preparation.world_points.len(), MAX_INTERACTIVE_REGISTRATION_CORRESPONDENCES);
    }
}

#[test]
fn maximum_track_triangulation_and_degenerate_geometry_steps_stay_below_hard_ceiling_in_each_build_profile() {
    for degenerate in [false, true] {
        let mut sfm = bounded_triangulation_fixture(degenerate);
        let mut preparation = BundlePreparation { point_track_ids: Vec::new(), cursor: 0, phase: BundlePhase::Retriangulate, tolerance: 3.0, noise: ResidualNoise::estimate(&[]) };
        let started = std::time::Instant::now();
        assert!(!sfm.advance_bundle(&mut preparation, 1));
        step_ceiling::admit_step(started.elapsed(), format_args!("bounded triangulation worker step exceeded 8 ms"));
        assert_eq!(sfm.points.contains_key(&0), !degenerate);
    }
}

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
// #endregion 🔖️IncrementalTests
