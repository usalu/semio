//! 🪜️ Laws of the camera solver over the language-neutral capture fixtures: seed ranking, a shuffled capture, a picture
//! placed late, the union of two models and the repair of unsupported cameras. The TypeScript oracle beside the fixture
//! checks the same numbers with mathjs. See [`super`].

use super::*;

// #region 🔖️CameraSolverTests
type Views = Vec<Vec<(usize, [f64; 2])>>;

fn solver_fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../🧫️fixtures/🪜️camera-solver.json")).expect("camera solver fixture")
}

fn number(value: &serde_json::Value) -> f64 {
    value.as_f64().expect("fixture number")
}

fn index(value: &serde_json::Value) -> usize {
    value.as_u64().expect("fixture index") as usize
}

fn list(value: &serde_json::Value) -> &[serde_json::Value] {
    value.as_array().expect("fixture list")
}

fn vector(value: &serde_json::Value) -> [f64; 3] {
    std::array::from_fn(|axis| number(&value[axis]))
}

fn lens(fixture: &serde_json::Value) -> Intrinsics {
    let lens = &fixture["lens"];
    let focal = number(&lens["focal"]);
    Intrinsics { fx: focal, fy: focal, cx: number(&lens["principalPoint"][0]), cy: number(&lens["principalPoint"][1]), skew: 0.0, distortion: Distortion::None }
}

fn poses(cameras: &serde_json::Value) -> Vec<CameraPose> {
    list(cameras).iter().map(|camera| CameraPose(Se3 { r: So3::exp(vector(&camera["rotation"])), t: vector(&camera["translation"]) })).collect()
}

/// 📷️ `[point, u, v]` rows of every camera.
fn tracked_views(observations: &serde_json::Value) -> Views {
    list(observations).iter().map(|view| list(view).iter().map(|row| (index(&row[0]), [number(&row[1]), number(&row[2])])).collect()).collect()
}

/// 🕸️ The model of a capture: one track per point, verified matches for every pair sharing twelve points and the true
/// relative rotations.
fn capture(intrinsics: Intrinsics, views: &Views, truth: &[CameraPose]) -> (IncrementalSfm, std::collections::BTreeMap<(usize, usize), So3>) {
    let keypoints: Vec<Vec<Keypoint>> = views.iter().map(|view| view.iter().map(|(_, pixel)| Keypoint { x: pixel[0] as f32, y: pixel[1] as f32, octave: 0, angle: 0.0, response: 1.0 }).collect()).collect();
    let points = views.iter().flatten().map(|&(point, _)| point + 1).max().unwrap_or(0);
    let mut tracks = vec![Vec::new(); points];
    for (frame, view) in views.iter().enumerate() {
        for (keypoint, &(point, _)) in view.iter().enumerate() {
            tracks[point].push((frame, keypoint as u32));
        }
    }
    let mut pairs = Vec::new();
    let mut rotations = std::collections::BTreeMap::new();
    for a in 0..views.len() {
        for b in a + 1..views.len() {
            let matches: Vec<Match> = tracks.iter().filter_map(|track| Some(Match { a: track.iter().find(|entry| entry.0 == a)?.1, b: track.iter().find(|entry| entry.0 == b)?.1, distance: 0 })).collect();
            if matches.len() >= 12 {
                rotations.insert((a, b), truth[b].0.r.semio_compose_rs(&truth[a].0.r.inverse()));
                pairs.push((a, b, matches));
            }
        }
    }
    let mut sfm = IncrementalSfm::new(vec![intrinsics; views.len()], FeatureTracks { tracks }, keypoints, SfmConfig::default());
    sfm.set_pairwise_matches(pairs);
    (sfm, rotations)
}

fn solve(solver: &mut CameraSolver, sfm: &mut IncrementalSfm) -> Vec<SolveEvent> {
    let mut events = Vec::new();
    let mut settled = 0;
    for _ in 0..2_000_000 {
        let working = solver.advance(sfm);
        assert!(solver.settled() >= settled, "progress never falls");
        settled = solver.settled();
        events.extend(solver.drain_events());
        if !working {
            return events;
        }
    }
    panic!("the camera solver does not finish");
}

/// 📏️ Largest distance between the true camera centres and the solved ones once aligned by a similarity.
fn center_error(sfm: &IncrementalSfm, truth: &[CameraPose]) -> f64 {
    let solved: Vec<(usize, CameraPose)> = sfm.cameras.clone();
    let source: Vec<[f64; 3]> = solved.iter().map(|(_, pose)| camera_center(pose)).collect();
    let target: Vec<[f64; 3]> = solved.iter().map(|&(frame, _)| camera_center(&truth[frame])).collect();
    let similarity = umeyama(&source, &target, true).expect("cameras that span a similarity");
    source.iter().zip(&target).map(|(&from, &to)| norm3(sub3(similarity.act(from), to))).fold(0.0, f64::max)
}

fn every_point(intrinsics_views: &serde_json::Value) -> Views {
    list(intrinsics_views).iter().map(|view| list(view).iter().enumerate().map(|(point, pixel)| (point, [number(&pixel[0]), number(&pixel[1])])).collect()).collect()
}

#[test]
fn a_wider_pair_with_fewer_matches_seeds_before_a_narrow_one() {
    let fixture = solver_fixture();
    let ranking = &fixture["ranking"];
    let truth = poses(&ranking["cameras"]);
    let rank = |scene: &str, entry: &str| {
        let views = every_point(&ranking[scene]);
        let (a, b) = (index(&ranking[entry]["pair"][0]), index(&ranking[entry]["pair"][1]));
        let matches: Vec<Match> = (0..index(&ranking[entry]["matches"]) as u32).map(|keypoint| Match { a: keypoint, b: keypoint, distance: 0 }).collect();
        let (sfm, rotations) = capture(lens(&fixture), &views, &truth);
        sfm.rank_seed_pair(a, b, &matches, rotations.get(&(a, b)).copied())
    };
    assert!(rank("volume", "wide") > rank("volume", "narrow"));
    assert!(rank("volume", "planar") > 2.0 * rank("plane", "planar"), "a plane at a small angle seeds poorly");

    let views: Views = every_point(&ranking["volume"]).into_iter().take(3).collect();
    let (mut sfm, rotations) = capture(lens(&fixture), &views, &truth);
    sfm.pairwise_matches.retain(|&(a, b, _)| (a, b) != (1, 2));
    for (_, b, matches) in &mut sfm.pairwise_matches {
        if *b == index(&ranking["wide"]["pair"][1]) {
            matches.truncate(index(&ranking["wide"]["matches"]));
        }
    }
    let mut solver = CameraSolver::new(3, rotations, Default::default(), 0);
    let events = solve(&mut solver, &mut sfm);
    let seeded: Vec<usize> = events.iter().filter_map(|event| if let SolveEvent::CameraRegistered { frame, .. } = event { Some(*frame) } else { None }).take(2).collect();
    assert_eq!(seeded, vec![0, 2]);
    assert_eq!(sfm.registered_count(), 3);
}

#[test]
fn a_shuffled_capture_places_every_camera() {
    let fixture = solver_fixture();
    let truth = poses(&fixture["shuffled"]["cameras"]);
    let views = tracked_views(&fixture["shuffled"]["observations"]);
    let (mut sfm, rotations) = capture(lens(&fixture), &views, &truth);
    let mut solver = CameraSolver::new(views.len(), rotations, Default::default(), 0);
    solve(&mut solver, &mut sfm);
    assert_eq!(sfm.registered_count(), views.len());
    assert_eq!(solver.settled(), views.len());
    assert!(solver.separate_parts(&sfm).is_empty());
    let error = center_error(&sfm, &truth);
    assert!(error < 0.15, "camera centres off by {error} at a distance of 6");
}

#[test]
fn a_picture_refused_at_first_is_placed_once_it_sees_more() {
    let fixture = solver_fixture();
    let late = &fixture["late"];
    let truth = poses(&late["cameras"]);
    let views = tracked_views(&late["observations"]);
    let (mut sfm, rotations) = capture(lens(&fixture), &views, &truth);
    let seed = (index(&late["seed"][0]), index(&late["seed"][1]));
    let still = sfm.pairwise_matches.iter().map(|&(a, b, _)| (a, b)).filter(|&pair| pair != seed).collect();
    let mut solver = CameraSolver::new(views.len(), rotations, still, 0);
    let events = solve(&mut solver, &mut sfm);
    let frame = index(&late["frame"]);
    let refused = events.iter().position(|event| *event == SolveEvent::CameraRejected { frame });
    let placed = events.iter().position(|event| matches!(event, SolveEvent::CameraRegistered { frame: other, .. } if *other == frame));
    assert!(refused.expect("refused first") < placed.expect("placed later"), "{events:?}");
    assert_eq!(sfm.registered_count(), views.len());
    let error = center_error(&sfm, &truth);
    assert!(error < 0.15, "camera centres off by {error}");
}

#[test]
fn the_similarity_between_two_models_is_the_least_squares_one_of_the_agreeing_points() {
    let fixture = solver_fixture();
    let merge = &fixture["merge"];
    let source: Vec<[f64; 3]> = list(&merge["source"]).iter().map(vector).collect();
    let target: Vec<[f64; 3]> = list(&merge["target"]).iter().map(vector).collect();
    let tolerances = vec![number(&merge["tolerance"]); source.len()];
    let mut search = SimilaritySearch::new(source, target, tolerances);
    assert!((0..1000).any(|_| search.advance()));
    let (similarity, inliers) = search.finish().expect("a similarity");
    assert_eq!(inliers, list(&merge["inliers"]).iter().map(index).collect::<Vec<_>>());
    let expected = &merge["expected"];
    assert!((similarity.s - number(&expected["scale"])).abs() < 1e-7);
    assert!(norm3(sub3(similarity.t, vector(&expected["translation"]))) < 1e-7);
    for column in 0..3 {
        let turned = similarity.r.act(std::array::from_fn(|axis| if axis == column { 1.0 } else { 0.0 }));
        let row: [f64; 3] = std::array::from_fn(|axis| number(&expected["matrix"][axis][column]));
        assert!(norm3(sub3(turned, row)) < 1e-7);
    }
}

#[test]
fn two_models_sharing_twenty_tracks_become_one() {
    let fixture = solver_fixture();
    let merge = &fixture["merge"];
    let truth = poses(&merge["cameras"]);
    let points: Vec<[f64; 3]> = list(&merge["points"]).iter().map(vector).collect();
    let scale = number(&merge["similarity"]["scale"]);
    let turn = So3::exp(vector(&merge["similarity"]["rotation"]));
    let shift = vector(&merge["similarity"]["translation"]);
    let views: Views = truth.iter().map(|pose| points.iter().enumerate().map(|(point, &world)| (point, reproject(&lens(&fixture), pose, world).expect("visible"))).collect()).collect();
    let (mut sfm, _) = capture(lens(&fixture), &views, &truth);
    let half = truth.len() / 2;
    let kept = Part { cameras: (0..half).map(|frame| (frame, truth[frame])).collect(), points: points.iter().copied().enumerate().collect() };
    sfm.cameras = (half..truth.len()).map(|frame| (frame, CameraPose(Se3 { r: truth[frame].0.r.semio_compose_rs(&turn), t: scale3(truth[frame].0.act(shift), 1.0 / scale) }))).collect();
    sfm.points = points.iter().map(|&point| scale3(turn.inverse().act(sub3(point, shift)), 1.0 / scale)).enumerate().collect();
    let mut search = sfm.similarity_to(&kept);
    assert!((0..1000).any(|_| search.advance()));
    let (similarity, inliers) = search.finish().expect("a similarity");
    assert_eq!(inliers.len(), points.len());
    assert!((similarity.s - scale).abs() < 1e-6);
    sfm.join(kept, &similarity);
    assert_eq!((sfm.registered_count(), sfm.point_count()), (truth.len(), points.len()));
    for &(frame, pose) in &sfm.cameras {
        assert!(norm3(sub3(camera_center(&pose), camera_center(&truth[frame]))) < 1e-6, "camera {frame}");
        assert!(norm3(sub3(pose.0.r.log(), truth[frame].0.r.log())) < 1e-6, "camera {frame}");
    }
}

#[test]
fn a_misplaced_camera_is_resected_and_an_unsupported_one_leaves_with_its_observations() {
    let fixture = solver_fixture();
    let unsupported = &fixture["unsupported"];
    let truth = poses(&unsupported["cameras"]);
    let views = tracked_views(&unsupported["observations"]);
    let (mut sfm, rotations) = capture(lens(&fixture), &views, &truth);
    let mut solver = CameraSolver::new(views.len(), rotations, Default::default(), 0);
    assert!(solver.advance(&mut sfm), "the observations are indexed before any cleanup");
    sfm.cameras = truth.iter().copied().enumerate().collect();
    let misplaced = index(&unsupported["misplaced"]["frame"]);
    let offset = vector(&unsupported["misplaced"]["offset"]);
    sfm.cameras[misplaced].1 .0.t = std::array::from_fn(|axis| truth[misplaced].0.t[axis] + offset[axis]);
    sfm.points = list(&unsupported["points"]).iter().map(vector).enumerate().collect();
    let mut cleanup = sfm.begin_bundle();
    assert!((0..1000).any(|_| sfm.advance_bundle(&mut cleanup, 16)));

    let mut events = Vec::new();
    assert!((0..100_000).any(|_| {
        let working = solver.advance_repair(&mut sfm);
        events.extend(solver.drain_events());
        !working
    }));
    let removed = index(&unsupported["removed"]);
    assert!(solver.changed());
    assert!(events.contains(&SolveEvent::CameraRejected { frame: removed }));
    assert_eq!(sfm.registered_count(), views.len() - 1);
    assert!(sfm.camera_pose(removed).is_none());
    assert!(sfm.feature_tracks().tracks.iter().all(|track| track.iter().all(|entry| entry.0 != removed)));
    let resected = sfm.camera_pose(misplaced).expect("resected");
    assert!(norm3(sub3(camera_center(&resected), camera_center(&truth[misplaced]))) < 0.03);
    assert!(sfm.feature_tracks().tracks.iter().filter(|track| track.iter().any(|entry| entry.0 == misplaced)).count() >= 50);
}
// #endregion 🔖️CameraSolverTests
