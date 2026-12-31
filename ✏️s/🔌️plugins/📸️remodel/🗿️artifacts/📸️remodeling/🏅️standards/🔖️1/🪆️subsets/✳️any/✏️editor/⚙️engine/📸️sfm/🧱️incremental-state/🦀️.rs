//! 🧱️ State of the incremental structure from motion: the interactive limits, the configuration, the reconstruction, the bundle problem, the phase and preparation records and the accessors of the incremental reconstruction. See [`super`].

use super::*;

/// 🌱️ Matches the seed pair is solved over, taken evenly over its whole match list; every adjustment after it uses all
/// observations.
pub(super) const MAX_INTERACTIVE_SEED_CORRESPONDENCES: usize = 256;

pub(super) const MAX_INTERACTIVE_SEED_HYPOTHESES: usize = 32;

/// 📍️ Points one camera is resected from, spread over its picture; the adjustment that follows uses all of them.
pub(super) const MAX_INTERACTIVE_REGISTRATION_CORRESPONDENCES: usize = 256;

/// 🎯️ P3P samples one registration draws at least and at most; in between it draws until a sample of three inliers is
/// all but certain at the best share seen.
pub(super) const MIN_INTERACTIVE_REGISTRATION_ATTEMPTS: u64 = 32;
pub(super) const MAX_INTERACTIVE_REGISTRATION_ATTEMPTS: u64 = 512;

/// ⏱️ P3P samples one unit draws.
pub(super) const REGISTRATION_DRAWS_PER_CALL: u64 = 4;

/// 🎯️ Confidence that at least one drawn sample holds inliers only.
pub(super) const REGISTRATION_CONFIDENCE: f64 = 0.999;

/// ⏱️ Inliers a new best sample, and the final pose, are refined over at most.
pub(super) const REGISTRATION_SAMPLE_REFINE: usize = 48;
pub(super) const REGISTRATION_FINAL_REFINE: usize = 128;

/// 🎯️ What a PnP pose must explain to be committed: this many correspondences, this share of them, in this many cells
/// of an 8 × 8 raster over the picture.
pub(super) const MIN_REGISTRATION_INLIERS: usize = 12;
pub(super) const MIN_INTERACTIVE_REGISTRATION_INLIER_SHARE: f64 = 0.25;
pub(super) const MIN_REGISTRATION_CELLS: u32 = 4;

/// 🎯️ Shared triangulated points the two-view fallback needs to agree on one scale and pose.
pub(super) const MIN_FALLBACK_POINTS: usize = 6;

/// 🎯️ Reprojection tolerance of the bounded PnP relative to the configured RANSAC threshold: the
/// points it registers against were triangulated from neighbouring views a few degrees apart, from
/// integer-pixel keypoints, so they carry a few pixels of error the later bundle cleanup removes;
/// held to the seed threshold, a correct pose on the orbit fixture explained 29 % of its
/// correspondences and was refused.
pub(super) const INTERACTIVE_REGISTRATION_THRESHOLD_FACTOR: f64 = 2.0;

/// 🎯️ Bounded hypothesis batches the two-view registration fallback spends before it commits to the
/// best essential matrix it found (each batch is one [`MAX_INTERACTIVE_SEED_HYPOTHESES`] draw from
/// each of the five-point and eight-point estimators).
pub(super) const MAX_INTERACTIVE_TWO_VIEW_ATTEMPTS: usize = 32;

/// 🎯️ Hypotheses each estimator draws per two-view fallback call: four five-point and four
/// eight-point solves, unpolished, keep one call inside a worker step; the best model is polished
/// once when the fallback commits.
pub(super) const INTERACTIVE_TWO_VIEW_HYPOTHESES_PER_CALL: usize = 4;

/// 🔭️ Views one point is triangulated from, taken evenly over its whole track: the first views of a long track are
/// neighbours with hardly a baseline between them.
pub(super) const MAX_INTERACTIVE_TRACK_OBSERVATIONS: usize = 32;


/// 🎯️ Up to `count` indices spread evenly over `length` items.
pub(super) fn evenly(length: usize, count: usize) -> impl Iterator<Item = usize> {
    let count = count.min(length);
    (0..count).map(move |index| index * length / count)
}

// #region 🔖️Incremental
/// 🎛️ Tuning for [`IncrementalSfm`]: RANSAC inlier threshold (pixels), minimum track length to
/// triangulate, bundle-adjustment iteration cap, IRLS robust loss, minimum triangulation angle, and
/// the per-camera visible-point floor used by [`IncrementalSfm::prune_outliers`].
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub struct SfmConfig {
    pub ransac_threshold_px: f64,
    pub min_track_length: usize,
    pub ba_max_iterations: usize,
    pub robust_loss: RobustLoss,
    pub min_triangulation_angle_rad: f64,
    pub min_visible_points_to_keep_camera: usize,
}

impl Default for SfmConfig {
    fn default() -> Self {
        Self { ransac_threshold_px: 2.0, min_track_length: 3, ba_max_iterations: 50, robust_loss: RobustLoss::Huber(2.0), min_triangulation_angle_rad: 2.0_f64.to_radians(), min_visible_points_to_keep_camera: 6 }
    }
}

/// 📦️ A finished (or in-progress) reconstruction snapshot: registered cameras (by frame index), their
/// triangulated points, each point's originating track id, and calibrations keyed by frame index.
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub struct Reconstruction {
    pub cameras: Vec<(usize, CameraPose)>,
    pub points: Vec<[f64; 3]>,
    pub point_track_ids: Vec<usize>,
    pub intrinsics: std::collections::BTreeMap<usize, Intrinsics>,
}

/// 🧩️ Bundle-adjustment [`BipartiteResiduals`] problem for [`IncrementalSfm`]'s `local_ba`/`global_ba`:
/// A-blocks are cameras (the `se(3)` log of the world-to-camera pose, stepped by left multiplication),
/// B-blocks are points (3-dof XYZ). Jacobians are analytic ([`reprojection_jacobians`]).
/// `observations` maps `(a_index, b_index)` to that camera-point pair's pixel observation, since
/// [`BipartiteResiduals::evaluate`] receives a term but not its index into `residual_terms()`.
#[derive(semio_framework_value::RetireOwned)]
pub struct SfmBundleProblem {
    /// 📷️ Fixed calibration in the camera block order.
    pub intrinsics: Vec<Intrinsics>,
    pub num_cameras: usize,
    pub num_points: usize,
    pub terms: Vec<ResidualTerm>,
    pub observations: std::collections::HashMap<(usize, usize), [f64; 2]>,
    /// 📌️ Cameras (by A-index) the adjustment holds still: their pose Jacobian is zero, so with
    /// damping on the diagonal the solver's step for them is zero. Holding the two oldest cameras
    /// of a window pins the reconstruction's gauge — rotation, translation AND scale — which
    /// otherwise floats freely through every local adjustment and shows up as the seed pair's
    /// pose wandering off by degrees while nothing in the images moved.
    pub fixed_cameras: Vec<bool>,
    /// 🔭️ Lens parameters the adjustment refines; `None` keeps every calibration fixed.
    pub shared: Option<SharedIntrinsics>,
    /// 🔊️ Noise of an observation relative to the whole set, by `(a_index, b_index)`; absent means `1`.
    pub noise_scale: std::collections::HashMap<(usize, usize), f64>,
}

/// 🔭️ Intrinsics refined jointly with the poses: one A block per camera group, after the cameras,
/// holding `[log focal scale, k1, k2, 0, 0, 0]`. The grouped cameras' entries of
/// [`SfmBundleProblem::intrinsics`] are their assumed starting calibration.
#[derive(semio_framework_value::RetireOwned)]
pub struct SharedIntrinsics {
    /// 🗂️ Group of each camera, in the camera block order.
    pub group_of: Vec<Option<usize>>,
    /// ⚓️ Starting `(k1, k2)` of each group, the centre of its weak prior.
    pub priors: Vec<[f64; 2]>,
}

/// ⚖️ One-sigma of the weak prior on the log focal scale and on the radial coefficients `k1` and `k2`. `k2` only shows
/// near the image corners, so it stays close to its start unless the observations there are strong.
const FOCAL_PRIOR_SIGMA: f64 = 0.3;
const RADIAL_PRIOR_SIGMA: [f64; 2] = [0.1, 0.03];

/// 🚧️ Largest refined log focal scale (a factor of 1.6 either way) and radial coefficient: beyond them weak
/// data is trading focal length against distortion, not measuring a lens.
const SHARED_BOUNDS: [f64; 3] = [0.47, 0.5, 0.5];

/// 🔭️ `assumed` with the focal scale and radial coefficients of a shared block; a fisheye lens keeps its coefficients.
pub(super) fn refined_intrinsics(assumed: &Intrinsics, [log_scale, k1, k2]: [f64; 3]) -> Intrinsics {
    let scale = log_scale.exp();
    let distortion = match assumed.distortion {
        Distortion::None => Distortion::BrownConrady { k1, k2, k3: 0.0, p1: 0.0, p2: 0.0 },
        Distortion::BrownConrady { k3, p1, p2, .. } => Distortion::BrownConrady { k1, k2, k3, p1, p2 },
        fisheye => fisheye,
    };
    Intrinsics { fx: assumed.fx * scale, fy: assumed.fy * scale, distortion, ..*assumed }
}

/// ✖️ `matrix` with every entry multiplied by `factor`.
fn scaled(mut matrix: MatD, factor: f64) -> MatD {
    for row in 0..matrix.rows {
        for col in 0..matrix.cols {
            matrix.set(row, col, matrix.get(row, col) * factor);
        }
    }
    matrix
}

impl SfmBundleProblem {
    fn group_of(&self, camera: usize) -> Option<usize> {
        self.shared.as_ref().and_then(|shared| shared.group_of[camera])
    }

    fn intrinsics_of(&self, a_params: &[VecD], camera: usize) -> Intrinsics {
        match self.group_of(camera) {
            Some(group) => {
                let block = &a_params[self.num_cameras + group];
                refined_intrinsics(&self.intrinsics[camera], [block.get(0), block.get(1), block.get(2)])
            }
            None => self.intrinsics[camera],
        }
    }
}

impl BipartiteResiduals for SfmBundleProblem {
    fn num_a_blocks(&self) -> usize {
        self.num_cameras + self.shared.as_ref().map_or(0, |shared| shared.priors.len())
    }

    fn num_b_blocks(&self) -> usize {
        self.num_points
    }

    fn a_block_dim(&self) -> usize {
        6
    }

    fn b_block_dim(&self) -> usize {
        3
    }

    fn residual_terms(&self) -> &[ResidualTerm] {
        &self.terms
    }

    fn evaluate(&self, a_params: &[VecD], b_params: &[VecD], term: &ResidualTerm) -> (VecD, MatD, MatD) {
        let (r, ja, jb, _) = self.evaluate_coupled(a_params, b_params, term);
        (r, ja, jb)
    }

    fn evaluate_coupled(&self, a_params: &[VecD], b_params: &[VecD], term: &ResidualTerm) -> (VecD, MatD, MatD, Option<(usize, MatD)>) {
        let ai = term.a_index.expect("sfm bundle terms always touch an A block");
        let Some(bi) = term.b_index else {
            let group = ai - self.num_cameras;
            let [k1, k2] = self.shared.as_ref().expect("a prior term has a shared block").priors[group];
            let centre = [0.0, k1, k2, 0.0, 0.0, 0.0];
            let sigma = [FOCAL_PRIOR_SIGMA, RADIAL_PRIOR_SIGMA[0], RADIAL_PRIOR_SIGMA[1], 1.0, 1.0, 1.0];
            let mut jacobian = MatD::zeros(6, 6);
            for k in 0..6 {
                jacobian.set(k, k, 1.0 / sigma[k]);
            }
            let residual = (0..6).map(|k| (a_params[ai].get(k) - centre[k]) / sigma[k]).collect();
            return (VecD::from_vec(residual), jacobian, MatD::zeros(6, 3), None);
        };
        let obs = self.observations[&(ai, bi)];
        let pose = CameraPose(Se3::exp(std::array::from_fn(|k| a_params[ai].get(k))));
        let point: [f64; 3] = std::array::from_fn(|k| b_params[bi].get(k));
        let intrinsics = self.intrinsics_of(a_params, ai);
        let r = reprojection_residual(&intrinsics, &pose, point, obs);
        let (mut ja, mut jb, lens) = reprojection_jacobians(&intrinsics, &pose, point, obs);
        if self.fixed_cameras.get(ai).copied().unwrap_or(false) {
            ja = MatD::zeros(2, 6);
        }
        let weight = self.noise_scale.get(&(ai, bi)).map_or(1.0, |scale| 1.0 / scale);
        let shared = self.group_of(ai).map(|group| {
            let mut jacobian = MatD::zeros(2, 6);
            for row in 0..2 {
                jacobian.set(row, 0, intrinsics.fx * lens.get(row, 0) + intrinsics.fy * lens.get(row, 1));
                if matches!(intrinsics.distortion, Distortion::BrownConrady { .. }) {
                    jacobian.set(row, 1, lens.get(row, 5));
                    jacobian.set(row, 2, lens.get(row, 6));
                }
            }
            (self.num_cameras + group, scaled(jacobian, weight))
        });
        if weight != 1.0 {
            ja = scaled(ja, weight);
            jb = scaled(jb, weight);
        }
        (VecD::from_vec(vec![r[0] * weight, r[1] * weight]), ja, jb, shared)
    }

    fn term_loss(&self, term: &ResidualTerm, loss: &RobustLoss) -> RobustLoss {
        if term.b_index.is_none() {
            RobustLoss::Trivial
        } else {
            *loss
        }
    }

    fn retract_a(&self, block: usize, a: &VecD, step: &VecD) -> VecD {
        if block >= self.num_cameras {
            let mut moved = a.add(step);
            for (k, bound) in SHARED_BOUNDS.into_iter().enumerate() {
                moved.set(k, moved.get(k).clamp(-bound, bound));
            }
            return moved;
        }
        let pose = Se3::exp(std::array::from_fn(|k| a.get(k)));
        VecD::from_vec(Se3::exp(std::array::from_fn(|k| step.get(k))).semio_compose_rs(&pose).log().to_vec())
    }
}

/// 🎥️ Two-view essential-matrix estimation for [`IncrementalSfm::init_pair`]'s seed pair: runs both the
/// Nistér five-point solver ([`estimate_essential_five_point`], primary) and the normalized 8-point
/// [`estimate_essential`] (kept as a working fallback, not deleted), keeping whichever achieves the lower
/// (better) MSAC cost. Consecutive video frames — this crate's primary target, unlike a curated
/// wide-baseline photoset — have far smaller parallax than a typical photogrammetry pair, exactly the
/// regime where the unconstrained 8-DOF linear 8-point fit degenerates (see
/// [`estimate_essential_five_point`]'s docs and the `TwoViewFivePointTests` planar-scene contract test)
/// while the constrained 5-DOF five-point manifold stays well-conditioned. Both solvers run over the same
/// correspondences with the same normalized-ray MSAC threshold, so their [`TwoViewResult::score`]s are
/// directly comparable; five-point wins ties.
#[cfg(test)]
pub(super) fn estimate_init_pair_essential(matches: &[([f64; 2], [f64; 2])], a: &Intrinsics, b: &Intrinsics, seed: u64) -> Option<TwoViewResult> {
    const FIVE_POINT_THRESHOLD: f64 = 0.005;
    let five_point = estimate_essential_five_point(matches, a, b, FIVE_POINT_THRESHOLD, seed);
    let eight_point = estimate_essential(matches, a, b);
    match (five_point, eight_point) {
        (Some(five), Some(eight)) => Some(if five.score <= eight.score { five } else { eight }),
        (Some(five), None) => Some(five),
        (None, Some(eight)) => Some(eight),
        (None, None) => None,
    }
}

/// 🏗️ Incremental structure-from-motion pipeline: register cameras one at a time via PnP against an
/// already-triangulated point cloud, growing the reconstruction frame by frame.
#[derive(semio_framework_value::RetireOwned)]
pub struct IncrementalSfm {
    pub(super) intrinsics: Vec<Intrinsics>,
    pub(super) tracks: FeatureTracks,
    pub(super) keypoints_per_frame: Vec<Vec<Keypoint>>,
    pub(super) pairwise_matches: Vec<(usize, usize, Vec<Match>)>,
    pub(super) cfg: SfmConfig,
    pub(super) cameras: Vec<(usize, CameraPose)>,
    pub(super) points: std::collections::BTreeMap<usize, [f64; 3]>,
    pub(super) point_events: Option<Vec<(usize, [f64; 3], bool)>>,
    /// 🔭️ Intrinsics refinement: each frame's group (`None` = calibrated), its assumed starting
    /// calibration and each group's current `[log focal scale, k1, k2]`.
    pub(super) intrinsics_group: Vec<Option<usize>>,
    pub(super) assumed_intrinsics: Vec<Intrinsics>,
    pub(super) group_state: Vec<[f64; 3]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum SeedPairPhase {
    Collect,
    Solve,
    Triangulate,
    Done,
}

#[derive(semio_framework_value::RetireOwned)]
pub struct SeedPairPreparation {
    pub(super) frame_a: usize,
    pub(super) frame_b: usize,
    pub(super) matches: Vec<Match>,
    pub(super) cursor: usize,
    pub(super) correspondences: Vec<([f64; 2], [f64; 2])>,
    pub(super) phase: SeedPairPhase,
    /// 🎯️ Hypothesis batches spent and the best (polished) essential-matrix estimate they
    /// produced, with the raw inlier count of the candidate it was polished from: one bounded
    /// five-point batch per call, so no call runs the whole search.
    pub(super) attempts: usize,
    pub(super) best: Option<TwoViewResult>,
    pub(super) best_raw_score: f64,
}

/// 🎯️ Five-point hypotheses one seed-solve call draws, and the calls a seed spends before it
/// commits to the best model found.
pub(super) const SEED_HYPOTHESES_PER_CALL: usize = 2;

pub(super) const SEED_SOLVE_CALLS: usize = 32;

impl SeedPairPreparation {
    pub fn new(frame_a: usize, frame_b: usize, matches: &[Match]) -> Self {
        Self {
            frame_a,
            frame_b,
            matches: evenly(matches.len(), MAX_INTERACTIVE_SEED_CORRESPONDENCES).map(|index| matches[index]).collect(),
            cursor: 0,
            correspondences: Vec::with_capacity(matches.len().min(MAX_INTERACTIVE_SEED_CORRESPONDENCES)),
            phase: SeedPairPhase::Collect,
            attempts: 0,
            best: None,
            best_raw_score: f64::INFINITY,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum RegistrationPhase {
    Collect,
    Solve,
    /// 📍️ Refine the best sample over its inliers and judge it.
    Refine,
    /// 📐️ PnP found no pose: pick the registered reference sharing the most direct matches.
    TwoViewSelect,
    /// 📐️ Collect that reference's correspondences (stride-subsampled to the bounded maximum).
    TwoViewCollect,
    /// 📐️ One bounded essential-matrix hypothesis batch per call, keeping the best model so far.
    TwoViewSolve,
    /// 📐️ Walk the triangulated tracks shared with the reference to recover the metric scale.
    TwoViewScale,
    /// 📐️ Commit the scaled pose once it reprojects the shared points.
    TwoViewCommit,
    Triangulate,
    Done,
    Failed,
}

/// 📐️ Bounded two-view fallback state for one frame PnP could not register: essential matrix
/// against the best-connected registered camera, scaled by the shared triangulated points. Every field is a cursor or a fixed-size buffer,
/// so no call materializes more than [`MAX_INTERACTIVE_REGISTRATION_CORRESPONDENCES`] items.
#[derive(semio_framework_value::RetireOwned)]
pub(super) struct TwoViewFallback {
    pub(super) reference: usize,
    pub(super) correspondences: Vec<([f64; 2], [f64; 2])>,
    pub(super) attempts: usize,
    pub(super) best: Option<TwoViewResult>,
    pub(super) relative: Option<Se3>,
    pub(super) cursor: usize,
    pub(super) scales: Vec<f64>,
    pub(super) shared: Vec<([f64; 3], [f64; 2])>,
}

/// 🩺️ Why PnP gave a picture no pose.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum RegistrationRejection {
    FewPoints,
    FewInliers,
    LowShare,
    Clumped,
}

#[derive(semio_framework_value::RetireOwned)]
pub struct RegistrationPreparation {
    pub(super) frame: usize,
    pub(super) cursor: usize,
    pub(super) attempts: u64,
    pub(super) world_points: Vec<[f64; 3]>,
    pub(super) observations: Vec<[f64; 2]>,
    pub(super) phase: RegistrationPhase,
    pub(super) two_view: Option<Box<TwoViewFallback>>,
    /// 🎯️ Best PnP hypothesis so far over all draws: pose and inlier count. One draw is one random 3-point sample, so
    /// committing the FIRST pose registers the camera on whatever three correspondences came up — and every later
    /// triangulation and registration inherits that pose's error (the orbit fixture's third camera came out 16° off,
    /// the fourth 108°).
    pub(super) best: Option<(CameraPose, usize)>,
    /// 🩺️ Inliers of the judged pose and why it was refused.
    pub(super) inliers: usize,
    pub(super) rejection: Option<RegistrationRejection>,
}

impl RegistrationPreparation {
    pub fn new(frame: usize) -> Self {
        Self { frame, cursor: 0, attempts: 0, world_points: Vec::with_capacity(MAX_INTERACTIVE_REGISTRATION_CORRESPONDENCES), observations: Vec::with_capacity(MAX_INTERACTIVE_REGISTRATION_CORRESPONDENCES), phase: RegistrationPhase::Collect, two_view: None, best: None, inliers: 0, rejection: None }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum BundlePhase {
    Prune,
    Retriangulate,
    Done,
}

/// 🎯️ A bundle adjustment in flight (see [`IncrementalSfm::begin_bundle_adjustment`]).
#[derive(semio_framework_value::RetireOwned)]
pub struct BundleAdjustment {
    pub(super) frames: Vec<usize>,
    pub(super) point_track_ids: Vec<usize>,
    pub(super) problem: SfmBundleProblem,
    pub(super) cfg: LmConfig,
    pub(super) preparation: SchurLmPreparation,
}

impl BundleAdjustment {
    /// 📶️ Levenberg–Marquardt iterations spent and the iteration budget.
    pub fn iterations(&self) -> (usize, usize) {
        (self.preparation.iterations(), self.cfg.max_iters)
    }

    /// 📉️ Robust cost at the accepted parameters.
    pub fn cost(&self) -> f64 {
        self.preparation.cost()
    }

    /// 📏️ Loss-weighted root-mean-square reprojection error at the accepted parameters, in pixels.
    pub fn weighted_rms(&self) -> f64 {
        self.preparation.weighted_rms()
    }

    /// 📏️ Observations the adjustment fits.
    pub fn observation_count(&self) -> usize {
        self.problem.observations.len()
    }
}

/// 🔊️ Robust per-axis standard deviation of the reprojection residuals, over all observations and per pyramid level.
#[derive(semio_framework_value::RetireOwned)]
pub struct ResidualNoise {
    pub(super) overall: f64,
    pub(super) levels: Vec<f64>,
}

/// 📐️ Median length of a 2D Gaussian residual in units of its per-axis standard deviation.
const RAYLEIGH_MEDIAN: f64 = 1.1774;
/// 🚧️ Bounds of an estimated standard deviation in pixels, and the samples a level needs for its own.
const NOISE_BOUNDS_PX: (f64, f64) = (0.25, 4.0);
const NOISE_LEVEL_SAMPLES: usize = 30;

impl ResidualNoise {
    /// 🧮️ From `(pyramid level, residual length)` samples; the median ignores gross outliers.
    pub(super) fn estimate(samples: &[(usize, f64)]) -> Self {
        let sigma = |mut lengths: Vec<f64>| {
            if lengths.is_empty() {
                return 1.0;
            }
            let middle = lengths.len() / 2;
            (*lengths.select_nth_unstable_by(middle, f64::total_cmp).1 / RAYLEIGH_MEDIAN).clamp(NOISE_BOUNDS_PX.0, NOISE_BOUNDS_PX.1)
        };
        let overall = sigma(samples.iter().map(|&(_, length)| length).collect());
        let count = samples.iter().map(|&(level, _)| level + 1).max().unwrap_or(0);
        let levels = (0..count)
            .map(|level| {
                let lengths: Vec<f64> = samples.iter().filter(|sample| sample.0 == level).map(|sample| sample.1).collect();
                if lengths.len() < NOISE_LEVEL_SAMPLES {
                    overall
                } else {
                    sigma(lengths)
                }
            })
            .collect();
        Self { overall, levels }
    }

    pub(super) fn level(&self, level: usize) -> f64 {
        self.levels.get(level).copied().unwrap_or(self.overall)
    }

    /// 🚧️ Residual length in pixels an observation of `level` may reach at tolerance `1`: two sigma, at least 1 px, at most `ceiling`.
    pub(super) fn limit(&self, level: usize, ceiling: f64) -> f64 {
        (2.0 * self.level(level)).clamp(1.0, ceiling.max(1.0))
    }
}

#[derive(semio_framework_value::RetireOwned)]
pub struct BundlePreparation {
    pub(super) point_track_ids: Vec<usize>,
    pub(super) cursor: usize,
    pub(super) phase: BundlePhase,
    /// 🧹️ Multiple of an observation's noise-scaled limit (see [`ResidualNoise::limit`]) it may reach before pruning.
    pub(super) tolerance: f64,
    pub(super) noise: ResidualNoise,
}

#[derive(semio_framework_value::RetireOwned)]
pub struct ReconstructionSnapshotPreparation {
    pub(super) camera_cursor: usize,
    pub(super) point_cursor: usize,
    pub(super) point_track_ids: Vec<usize>,
    pub(super) reconstruction: Reconstruction,
}

impl IncrementalSfm {
    /// 🆕️ Starts an empty incremental reconstruction over a shared calibration, precomputed feature tracks and per-frame keypoints.
    /// 🆕️ Opens a reconstruction with one calibration for each feature frame, in the same order.
    pub fn new(intrinsics: Vec<Intrinsics>, tracks: FeatureTracks, keypoints_per_frame: Vec<Vec<Keypoint>>, cfg: SfmConfig) -> Self {
        assert_eq!(intrinsics.len(), keypoints_per_frame.len(), "one calibration per feature frame");
        Self { intrinsics, tracks, keypoints_per_frame, pairwise_matches: Vec::new(), cfg, cameras: Vec::new(), points: std::collections::BTreeMap::new(), point_events: None, intrinsics_group: Vec::new(), assumed_intrinsics: Vec::new(), group_state: Vec::new() }
    }

    /// 🧮️ Retained heap bytes of everything this reconstruction holds on to: the tracks and keypoints it
    /// was handed, the pairwise match table, the registered cameras, the triangulated point map and any
    /// recorded point events. A memory probe needs this without seeing the private fields.
    pub fn retained_bytes(&self) -> usize {
        let nested = |outer: usize, inner: usize| outer + inner;
        nested(
            self.tracks.tracks.len() * size_of::<Vec<(usize, u32)>>(),
            self.tracks.tracks.iter().map(|track| track.capacity() * size_of::<(usize, u32)>()).sum::<usize>(),
        ) + nested(
            self.keypoints_per_frame.len() * size_of::<Vec<Keypoint>>(),
            self.keypoints_per_frame.iter().map(|frame| frame.capacity() * size_of::<Keypoint>()).sum::<usize>(),
        ) + nested(
            self.pairwise_matches.len() * size_of::<(usize, usize, Vec<Match>)>(),
            self.pairwise_matches.iter().map(|(_, _, matches)| matches.capacity() * size_of::<Match>()).sum::<usize>(),
        ) + self.cameras.capacity() * size_of::<(usize, CameraPose)>()
            + self.points.len() * (size_of::<usize>() + size_of::<[f64; 3]>() + 16)
            + self.point_events.as_ref().map_or(0, |events| events.capacity() * size_of::<(usize, [f64; 3], bool)>())
    }

    /// 🔭️ Declares which frames carry an assumed calibration: frames of equal `stream` share one lens,
    /// refined by the global adjustments once enough cameras are registered; `None` frames stay fixed.
    pub fn refine_intrinsics(&mut self, streams: Vec<Option<u32>>) {
        assert_eq!(streams.len(), self.intrinsics.len(), "one stream per feature frame");
        let mut known: Vec<u32> = Vec::new();
        self.group_state.clear();
        self.intrinsics_group = streams
            .iter()
            .enumerate()
            .map(|(frame, stream)| {
                stream.map(|stream| {
                    known.iter().position(|&other| other == stream).unwrap_or_else(|| {
                        known.push(stream);
                        let (k1, k2) = match self.intrinsics[frame].distortion {
                            Distortion::BrownConrady { k1, k2, .. } => (k1, k2),
                            _ => (0.0, 0.0),
                        };
                        self.group_state.push([0.0, k1, k2]);
                        known.len() - 1
                    })
                })
            })
            .collect();
        self.assumed_intrinsics = self.intrinsics.clone();
    }

    /// 📷️ The current calibration of `frame`, refined when it was assumed.
    pub fn frame_calibration(&self, frame: usize) -> Intrinsics {
        self.intrinsics[frame]
    }

    /// 🔭️ Starts recording every triangulated (`true`) and pruned (`false`) point by track id.
    pub fn observe_points(&mut self) {
        self.point_events.get_or_insert_with(Vec::new);
    }

    /// 📤️ Hands every recorded point event to `sink`, oldest first.
    pub fn drain_point_events(&mut self, mut sink: impl FnMut(usize, [f64; 3], bool)) {
        for (track, point, kept) in self.point_events.as_mut().map(std::mem::take).unwrap_or_default() {
            sink(track, point, kept);
        }
    }

    /// 📷️ The registered pose of `frame`, if any.
    pub fn camera_pose(&self, frame: usize) -> Option<CameraPose> {
        self.pose_of(frame)
    }

    /// 🕸️ Attaches the pairwise match table used for two-view registration fallbacks (track union-find alone
    /// drops conflicted chains that JPEG matching often creates, starving essential-matrix correspondence).
    pub fn set_pairwise_matches(&mut self, pairwise_matches: Vec<(usize, usize, Vec<Match>)>) {
        self.pairwise_matches = pairwise_matches;
    }

    #[cfg(test)]
    pub(super) fn is_registered(&self, frame: usize) -> bool {
        self.cameras.iter().any(|&(f, _)| f == frame)
    }

    pub(super) fn pose_of(&self, frame: usize) -> Option<CameraPose> {
        self.cameras.iter().find(|&&(f, _)| f == frame).map(|&(_, p)| p)
    }

    pub(super) fn obs_px(&self, frame: usize, kp: u32) -> [f64; 2] {
        let k = self.keypoints_per_frame[frame][kp as usize];
        [f64::from(k.x), f64::from(k.y)]
    }

    pub(super) fn track_obs_in(&self, track: &[(usize, u32)], frame: usize) -> Option<[f64; 2]> {
        track.iter().find(|&&(f, _)| f == frame).map(|&(f, kp)| self.obs_px(f, kp))
    }

    /// 🎯️ Number of already-triangulated tracks also observed in `frame` — the 2D-3D
    /// correspondence count [`register_next`](Self::register_next) would feed to PnP.
    /// 🕸️ Direct pairwise match count between `frame` and any currently registered camera.
    #[cfg(test)]
    pub fn pairwise_match_count(&self, frame: usize) -> usize {
        let registered: std::collections::HashSet<usize> = self.cameras.iter().map(|&(f, _)| f).collect();
        let mut best = 0usize;
        for &(a, b, ref matches) in &self.pairwise_matches {
            if matches.len() < 8 {
                continue;
            }
            if (a == frame && registered.contains(&b)) || (b == frame && registered.contains(&a)) {
                best = best.max(matches.len());
            }
        }
        best
    }

    #[cfg(test)]
    pub fn pnp_correspondence_count(&self, frame: usize) -> usize {
        self.tracks.tracks.iter().enumerate().filter(|(track_id, track)| self.points.contains_key(track_id) && self.track_obs_in(track, frame).is_some()).count()
    }

    /// 🌱️ Whether `frame` already has a registered camera pose in this reconstruction.
    #[cfg(test)]
    pub fn has_camera(&self, frame: usize) -> bool {
        self.is_registered(frame)
    }

    /// 🔢️ How many triangulated points `frame` observes — the 2D–3D correspondences a PnP
    /// registration of that frame can draw from.
    pub fn correspondence_count(&self, frame: usize) -> usize {
        self.points.keys().filter(|&&track_id| self.tracks.tracks.get(track_id).is_some_and(|track| track.iter().any(|&(observed, _)| observed == frame))).count()
    }

    /// 🧵️ The observations `(frame, keypoint)` of every triangulated track `frame` observes, with
    /// the track's point — what a registration of `frame` sees, laid out for an audit.
    pub fn correspondences_of(&self, frame: usize) -> Vec<(usize, [f64; 3], Vec<(usize, u32)>)> {
        self.points.iter().filter_map(|(&track_id, &point)| self.tracks.tracks.get(track_id).filter(|track| track.iter().any(|&(observed, _)| observed == frame)).map(|track| (track_id, point, track.clone()))).collect()
    }

    /// 🧵️ Every track observing `frame`, with whether it already carries a point.
    pub fn tracks_observing(&self, frame: usize) -> Vec<(Vec<(usize, u32)>, bool)> {
        self.tracks.tracks.iter().enumerate().filter(|(_, track)| track.iter().any(|&(observed, _)| observed == frame)).map(|(track_id, track)| (track.clone(), self.points.contains_key(&track_id))).collect()
    }

    /// 🔢️ Triangulated points.
    pub fn point_count(&self) -> usize {
        self.points.len()
    }

    pub fn registered_count(&self) -> usize {
        self.cameras.len()
    }

    pub fn camera_pose_prefix(&self, maximum: usize) -> Vec<CameraPose> {
        self.cameras.iter().take(maximum).map(|&(_, pose)| pose).collect()
    }

    pub fn point_prefix(&self, maximum: usize) -> Vec<[f64; 3]> {
        self.points.values().take(maximum).copied().collect()
    }
}
// #endregion 🔖️Incremental
