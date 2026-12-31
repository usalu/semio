//! 🎯️ Five-point, bundle adjustment and diagnostic tests of the structure from motion: the shared pose helpers, the eight-point and five-point essential estimation, the true-pose checks, the bundle convergence and the ignored cost diagnostic. See [`super`].

use super::*;
use semio_s_artifact_remodel_remodeling_sfm_geometry::editor::remodeling::engine::sfm::geometry::{essential_five_point_candidates, p3p_grunert, pose_graph_optimize};

// #region 🔖️TwoViewFivePointTests
pub(super) fn relative_pose(a: &CameraPose, b: &CameraPose) -> Se3 {
    b.0.semio_compose_rs(&a.0.inverse())
}

pub(super) fn rotation_error_deg(a: &So3, b: &So3) -> f64 {
    norm3(a.semio_compose_rs(&b.inverse()).log()).to_degrees()
}

fn frob_norm(m: &[[f64; 3]; 3]) -> f64 {
    m.iter().flatten().map(|v| v * v).sum::<f64>().sqrt()
}

/// 🌱️ [`estimate_init_pair_essential`] (the switcher `init_pair` now runs) must actually pick the
/// five-point model over 8-point by MSAC score on the exact planar/low-parallax fixture the previous
/// test proves 8-point struggles on — the concrete regression this ticket exists to fix: `init_pair`
/// used to call 8-point unconditionally, silently keeping the worse model on video-like low-parallax
/// pairs even though the better one was one function call away.
#[test]
fn estimate_init_pair_essential_prefers_five_point_on_planar_scene() {
    let intr = Intrinsics { fx: 800.0, fy: 800.0, cx: 320.0, cy: 240.0, skew: 0.0, distortion: Distortion::None };
    let pose_a = CameraPose(Se3::identity());
    let pose_b = CameraPose(Se3 { r: So3::exp([0.02, 0.15, -0.02]), t: [0.6, 0.02, 0.05] });
    let mut rng = Rng::from_seed(2021);
    let mut corr = Vec::new();
    while corr.len() < 200 {
        let p = [(rng.next_f64() - 0.5) * 2.0, (rng.next_f64() - 0.5) * 2.0, 5.0 + (rng.next_f64() - 0.5) * 0.5];
        let (Some(mut a), Some(mut b)) = (reproject(&intr, &pose_a, p), reproject(&intr, &pose_b, p)) else { continue };
        a = [a[0] + normal(&mut rng, 0.0, 0.05), a[1] + normal(&mut rng, 0.0, 0.05)];
        b = [b[0] + normal(&mut rng, 0.0, 0.05), b[1] + normal(&mut rng, 0.0, 0.05)];
        corr.push((a, b));
    }
    let truth = relative_pose(&pose_a, &pose_b);

    let chosen = estimate_init_pair_essential(&corr, &intr, &intr, 5).expect("switcher should recover a model on the planar scene");
    let TwoViewModel::Fundamental(e) = chosen.model else { panic!("expected a fundamental/essential model") };
    let inlier_rays: Vec<([f64; 2], [f64; 2])> = chosen
        .inliers
        .iter()
        .map(|&i| {
            let ra = intr.unproject_ray(corr[i].0);
            let rb = intr.unproject_ray(corr[i].1);
            ([ra[0], ra[1]], [rb[0], rb[1]])
        })
        .collect();
    let pose = decompose_essential(&e, &inlier_rays).expect("switcher's chosen model should decompose to a pose");
    let rot_err = rotation_error_deg(&pose.r, &truth.r);
    assert!(rot_err < 0.5, "switcher's chosen model rotation error {rot_err} deg exceeds 0.5 deg on the planar scene (should have picked five-point)");
}

/// 🎯️ Bundle adjustment ([`SfmBundleProblem`] via [`schur_lm`]): starting from perturbed
/// cameras/points, converges to near the noise floor — post-BA per-coordinate reprojection RMSE below
/// `1.05x` the injected pixel-noise std, not merely "better than the perturbed start".
#[test]
fn bundle_adjustment_converges_near_noise_floor() {
    let scene = synthetic_scene(50, 4, 45, false);
    let noise_std = 0.4;
    let obs = project_observations(&scene, noise_std, 0.0, 51);
    let mut by_point: HashMap<usize, Vec<(usize, [f64; 2])>> = HashMap::new();
    for o in &obs {
        by_point.entry(o.point_index).or_default().push((o.camera_index, o.pixel));
    }
    let mut point_ids: Vec<usize> = by_point.iter().filter(|(_, v)| v.len() >= 2).map(|(&k, _)| k).collect();
    point_ids.sort_unstable();
    assert!(point_ids.len() > 15, "expected enough multi-view points for a meaningful BA test, got {}", point_ids.len());

    let mut terms = Vec::new();
    let mut observations = HashMap::new();
    for (bi, &pid) in point_ids.iter().enumerate() {
        for &(ci, px) in &by_point[&pid] {
            terms.push(ResidualTerm { a_index: Some(ci), b_index: Some(bi), dim: 2 });
            observations.insert((ci, bi), px);
        }
    }
    let problem = SfmBundleProblem { intrinsics: scene.cameras.iter().map(|&(intrinsics, _)| intrinsics).collect(), num_cameras: scene.cameras.len(), num_points: point_ids.len(), terms, observations, fixed_cameras: Vec::new(), shared: None, noise_scale: HashMap::new() };

    let a0: Vec<VecD> = scene
        .cameras
        .iter()
        .enumerate()
        .map(|(i, (_, pose))| {
            let mut rng = Rng::from_seed(1000 + i as u64);
            let perturb: [f64; 6] = std::array::from_fn(|_| (rng.next_f64() - 0.5) * 0.02);
            VecD::from_vec(Se3::exp(perturb).semio_compose_rs(&pose.0).log().to_vec())
        })
        .collect();
    let b0: Vec<VecD> = point_ids
        .iter()
        .map(|&pid| {
            let mut rng = Rng::from_seed(2000 + pid as u64);
            let jitter: [f64; 3] = std::array::from_fn(|_| (rng.next_f64() - 0.5) * 0.05);
            VecD::from_vec(scene.points_world[pid].into_iter().zip(jitter).map(|(coordinate, offset)| coordinate + offset).collect())
        })
        .collect();

    let cfg = LmConfig { max_iters: 100, loss: RobustLoss::Trivial, ..LmConfig::default() };
    let result = schur_lm(&problem, a0, b0, &cfg);

    let mut sq_sum = 0.0f64;
    let mut count = 0usize;
    for (&(ci, bi), &obs_px) in &problem.observations {
        let xi: [f64; 6] = std::array::from_fn(|k| result.a_params[ci].get(k));
        let point: [f64; 3] = std::array::from_fn(|k| result.b_params[bi].get(k));
        let pose = CameraPose(Se3::exp(xi));
        if let Some(pred) = reproject(&problem.intrinsics[ci], &pose, point) {
            sq_sum += (pred[0] - obs_px[0]).powi(2) + (pred[1] - obs_px[1]).powi(2);
            count += 1;
        }
    }
    let rmse = (sq_sum / (2.0 * count as f64)).sqrt();
    println!("[bundle_adjustment] iterations={} converged={} rmse={rmse} noise_std={noise_std}", result.iterations, result.converged);
    assert!(rmse < 1.05 * noise_std, "post-BA RMSE {rmse} exceeds 1.05x the injected noise std {noise_std}");
}

