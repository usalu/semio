//! 🔬️ Sparse stages of the reconstruction engine: the feature extraction, pair matching and verification, track building, pose estimation and bundle adjustment steps with their preparations. See [`super`].

use super::*;

// #region 🔖️Pipeline
/// 🔢️ Keypoints all frames together may keep: descriptors and matching work grow with it. A run over
/// many frames lowers the per-frame count to fit, never below [`MIN_FEATURES_PER_FRAME`].
const MAX_TOTAL_FEATURES: usize = 204_800;

const MIN_FEATURES_PER_FRAME: usize = 512;

/// 🗻️ Pyramid levels the bounded ORB detection spreads its keypoints over.
const FEATURE_PYRAMID_LEVELS: usize = 3;

/// 🔭️ The pyramid reaches down to a level whose long edge is at most twice this many pixels, however
/// large the photo and whatever the settings ask: that is where the detail of a soft photo is.
const FEATURE_COARSEST_LONG_EDGE_PX: u32 = 100;

/// 🔭️ Pyramid levels a photo with this long edge needs to reach [`FEATURE_COARSEST_LONG_EDGE_PX`].
pub(super) fn pyramid_levels_for(long_edge: u32) -> u8 {
    1 + (0..8).take_while(|&level| long_edge >> (level + 1) >= FEATURE_COARSEST_LONG_EDGE_PX).count() as u8
}

/// 📏️ Factor every pixel tolerance grows by for keypoints found on these pyramid levels: the pixel of
/// the median level, `2^k` pixels of the photo, is what such a keypoint is located to.
pub(super) fn keypoint_scale(octaves: impl Iterator<Item = u8>) -> f64 {
    let mut octaves: Vec<u8> = octaves.collect();
    if octaves.is_empty() {
        return 1.0;
    }
    let middle = octaves.len() / 2;
    let (_, &mut median, _) = octaves.select_nth_unstable(middle);
    f64::from(median).exp2()
}

/// 🔁️ Pictures beyond its window every picture of a large capture is matched against at least.
const LOOP_CLOSURE_PARTNERS: usize = 4;

/// 📶️ Where the global bundle adjustment in flight stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BundleProgress {
    pub substep: usize,
    pub iteration: usize,
    pub max_iterations: usize,
    pub observations: usize,
    pub cost: f64,
    pub weighted_rms: f64,
}

impl BundleProgress {
    /// 🧮️ The global pass this substep belongs to, counted from zero; a cleanup counts the passes before it.
    pub fn pass(&self) -> usize {
        self.substep / 2
    }

    /// 📏️ The loss-weighted root-mean-square reprojection error in pixels.
    pub fn error_px(&self) -> f64 {
        self.weighted_rms
    }
}

/// 🎯️ One phase of the bundle stage.
#[derive(Clone, Copy, Debug)]
enum BundleStagePhase {
    /// 🧹️ Prune points whose worst reprojection exceeds `tolerance` × the RANSAC threshold (or
    /// that fewer than two registered cameras see), then retriangulate.
    Cleanup { tolerance: f64 },
    /// 🌐️ Global adjustment with the loss of its [`AdjustKernel`].
    Adjust { kernel: AdjustKernel },
}

/// 🎚️ How lenient a global adjustment is towards large residuals.
#[derive(Clone, Copy, Debug)]
enum AdjustKernel {
    /// 🪢️ Huber at this multiple of the RANSAC threshold, wide enough for loop-closure observations.
    Loose(f64),
    /// 🔊️ This many standard deviations of the current residuals (see `IncrementalSfm::noise_loss`).
    Noise(f64),
}

/// 🎯️ The bundle stage's phases in order (see `step_bundle_adjusting`): lenient first, tighter every round.
const BUNDLE_STAGE_PLAN: [BundleStagePhase; 7] = [
    BundleStagePhase::Cleanup { tolerance: f64::INFINITY },
    BundleStagePhase::Adjust { kernel: AdjustKernel::Loose(16.0) },
    BundleStagePhase::Cleanup { tolerance: 12.0 },
    BundleStagePhase::Adjust { kernel: AdjustKernel::Noise(4.0) },
    BundleStagePhase::Cleanup { tolerance: 6.0 },
    BundleStagePhase::Adjust { kernel: AdjustKernel::Noise(2.0) },
    BundleStagePhase::Cleanup { tolerance: 3.0 },
];

/// 🎯️ Cameras the local bundle adjustment after each registration refines (the newest ones, in
/// registration order) and the iterations it spends. Without it the poses drift by about a degree
/// per registered view on the orbit fixture — 20° by the twenty-second camera and a scale that
/// doubled — because every registration inherits the errors of the points it was solved against.
const LOCAL_BUNDLE_WINDOW: usize = 5;

const LOCAL_BUNDLE_ITERATIONS: usize = 5;

/// ⚖️ Tracks every picture keeps, the longest ones first: enough to place and hold it, few enough that the adjustment
/// grows with the pictures and not with their pixels. A limit on the capture's tracks as a whole starves its later
/// pictures, whose tracks come last.
pub(super) const TRACKS_PER_PICTURE: usize = 600;

/// ⏱️ Tracks weighed per step.
const TRACKS_WEIGHED_PER_STEP: usize = 512;

/// ⏱️ Residual terms one bundle-adjustment unit accumulates; it also sizes the unit's share of the
/// reduced camera solve.
const BUNDLE_TERMS_PER_STEP: usize = 256;

/// ⏱️ Points pruned or tracks retriangulated per cleanup unit.
const CLEANUP_ITEMS_PER_STEP: usize = 16;

/// ⏱️ Points eliminated or factor units per lens-estimate step.
const LENS_ITEMS_PER_STEP: usize = 16;

/// 🎚️ The kernel width of the lens estimate, that of the last global adjustment.
const LENS_ESTIMATE_WIDENING: f64 = 2.0;

/// 🔭️ One stream's refined lens on the raster `extent` of its frames.
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub struct StreamLens {
    pub stream: u32,
    pub extent: [u32; 2],
    pub estimate: semio_s_artifact_remodel_remodeling_sfm::editor::remodeling::engine::sfm::LensEstimate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum FeaturePhase {
    Luma,
    Detect,
    Describe,
}

#[derive(semio_framework_value::RetireOwned)]
pub struct FeaturePreparation {
    pub(super) frame: usize,
    pub phase: FeaturePhase,
    pub cursor: usize,
    pub(super) gray: Vec<f32>,
    /// 🧭️ The resumable detector, alive through [`FeaturePhase::Detect`].
    pub detection: Option<remodeling_feature::BoundedDetectionPreparation>,
    /// 🗻️ The detector's pyramid, kept through [`FeaturePhase::Describe`] for the descriptors.
    pyramid: Option<remodeling_image::Pyramid>,
    pub(super) keypoints: Vec<remodeling_feature::Keypoint>,
    descriptors: Vec<remodeling_feature::Descriptor256>,
}

#[derive(semio_framework_value::RetireOwned)]
pub struct PairMatchPreparation {
    pub(super) frame_a: usize,
    pub(super) frame_b: usize,
    /// 🤝️ The descriptor comparison, `None` once its verdicts are in `matches`.
    pub matcher: Option<remodeling_feature::PairMatcher>,
    pub(super) matches: Vec<remodeling_feature::Match>,
    /// 🧭️ Geometric verification of the matched pair, once the descriptor matching is complete:
    /// hypothesis batches spent so far and the best essential-matrix estimate they produced.
    verification: Option<PairVerification>,
}

/// 🧭️ Running state of one pair's geometric verification.
#[derive(semio_framework_value::RetireOwned)]
struct PairVerification {
    correspondences: Vec<([f64; 2], [f64; 2])>,
    attempts: usize,
    /// 🕳️ The best polished model so far, by explained correspondences.
    pub(super) best: Option<semio_s_artifact_remodel_remodeling_sfm_geometry::editor::remodeling::engine::sfm::geometry::TwoViewResult>,
}

/// 🧭️ Hypotheses one verification call draws (each a five-point solve — a 10×10 elimination and a
/// degree-ten root finding, ~2 ms in a debug build — scored over the pair, then polished for
/// ~0.7 ms). One per unit: two draws measured 3.8 ms at best, and under the host's scheduling
/// jitter that unit overran the 8 ms law in runs the watchdog would quarantine.
const PAIR_VERIFICATION_HYPOTHESES_PER_STEP: usize = 1;

/// 🧭️ Most calls one pair's verification spends drawing hypotheses before it commits the best model.
const PAIR_VERIFICATION_STEPS: usize = 64;

/// 🧭️ Fewest hypotheses a pair draws, however clean its matches look.
const PAIR_VERIFICATION_MIN_STEPS: usize = 8;

/// 🎲️ Probability that at least one drawn five-point sample was free of outliers.
const PAIR_VERIFICATION_CONFIDENCE: f64 = 0.999;

/// 🎯️ Hypotheses a pair needs once its best model explains `inliers` of `matches` matches: the
/// standard adaptive RANSAC bound `ln(1 - confidence) / ln(1 - share⁵)`, within the step limits.
pub(super) fn verification_attempts_needed(inliers: usize, matches: usize) -> usize {
    let clean = (inliers as f64 / matches.max(1) as f64).powi(5);
    if clean >= 1.0 {
        return PAIR_VERIFICATION_MIN_STEPS;
    }
    let needed = ((1.0 - PAIR_VERIFICATION_CONFIDENCE).ln() / (1.0 - clean).ln()).ceil();
    if needed.is_finite() { (needed as usize).clamp(PAIR_VERIFICATION_MIN_STEPS, PAIR_VERIFICATION_STEPS) } else { PAIR_VERIFICATION_STEPS }
}

/// 🥀️ `(hypotheses, inliers)`: a pair whose best model explains fewer matches than this after that many hypotheses is given up.
/// A five-point model fits five of any matches and a few more by chance, so such a pair stays at chance level; on the example
/// and block orbits no pair that was kept in the end fell under these floors, which save over half of all hypotheses.
const PAIR_VERIFICATION_HOPELESS: [(usize, usize); 3] = [(8, 7), (16, 8), (24, 9)];

/// 🥀️ Whether a pair's verification ends here without a model worth keeping, see [`PAIR_VERIFICATION_HOPELESS`].
pub(super) fn verification_hopeless(attempts: usize, inliers: usize) -> bool {
    PAIR_VERIFICATION_HOPELESS.iter().any(|&(after, floor)| attempts >= after && inliers < floor)
}

/// 🧭️ Sampson tolerance of the verification, in pixels; divided by the focal length into the
/// normalized coordinates the solver scores in, so a 96-pixel frame is judged as leniently as a
/// 320-pixel one. Tight on purpose: at 2 px a fifth of a 10° pair's kept matches were still wrong
/// and the registration chain drifted 20° around the orbit; at 1 px the kept matches are 98–100 %
/// true and a legitimate pair still keeps dozens.
const PAIR_VERIFICATION_THRESHOLD_PX: f64 = 1.0;

/// 🧭️ Fewest inliers a pair keeps, and the share of its matches they must make up; below either
/// the pair's matches are all dropped as noise. A five-point model fits five of any eight random
/// matches and picks up a few more by chance, so eight of eight is what a 60° pair of unrelated
/// views answers; a pair that shares a view answers dozens at well over half.
const PAIR_VERIFICATION_MIN_INLIERS: usize = 12;

const PAIR_VERIFICATION_MIN_INLIER_SHARE: f64 = 0.5;

/// 🗿️ Share of a pair's matches one rotation must explain for the two pictures to count as taken from one spot.
const STILL_PAIR_MIN_SHARE: f64 = 0.8;

/// 🗿️ The rotation that alone carries the first picture's matched rays onto the second's, with the matches it explains
/// within `tolerance` radians; none where the camera moved, which leaves parallax no rotation explains. Such a pair links
/// tracks but has no epipolar geometry and no depth.
pub(super) fn still_rotation(matches: &[([f64; 2], [f64; 2])], a: &semio_s_artifact_remodel_remodeling_camera::editor::remodeling::engine::camera::Intrinsics, b: &semio_s_artifact_remodel_remodeling_camera::editor::remodeling::engine::camera::Intrinsics, tolerance: f64) -> Option<(semio_s_artifact_remodel_remodeling_lie::standards::v1::subsets::any::schema::lie_internals::So3, Vec<usize>)> {
    let unit = |ray: [f64; 3]| {
        let length = ray.iter().map(|value| value * value).sum::<f64>().sqrt();
        ray.map(|value| value / length)
    };
    let rays: Vec<([f64; 3], [f64; 3])> = matches.iter().map(|&(first, second)| (unit(a.unproject_ray(first)), unit(b.unproject_ray(second)))).collect();
    let mut inliers: Vec<usize> = (0..rays.len()).collect();
    let mut rotation = None;
    for widening in [8.0, 4.0, 2.0, 1.0] {
        let mut correlation = semio_s_artifact_remodel_remodeling_algebra::standards::v1::subsets::any::schema::algebra_internals::Mat3d::from_axes([0.0; 3], [0.0; 3], [0.0; 3]);
        for &index in &inliers {
            let (first, second) = rays[index];
            for column in 0..3 {
                for row in 0..3 {
                    correlation.cols[column][row] += second[row] * first[column];
                }
            }
        }
        let fitted = semio_s_artifact_remodel_remodeling_lie::standards::v1::subsets::any::schema::lie_internals::So3::project_to_so3(&correlation);
        inliers = (0..rays.len()).filter(|&index| fitted.act(rays[index].0).iter().zip(rays[index].1).map(|(turned, seen)| (turned - seen) * (turned - seen)).sum::<f64>().sqrt() <= tolerance * widening).collect();
        if inliers.len() < PAIR_VERIFICATION_MIN_INLIERS {
            return None;
        }
        rotation = Some(fitted);
    }
    rotation.filter(|_| inliers.len() as f64 >= STILL_PAIR_MIN_SHARE * rays.len() as f64).map(|rotation| (rotation, inliers))
}

/// 🌲️ How far, in radians, a pair may turn otherwise than the tree of strongest pairs: a base for its own error, a
/// share for every tree edge the drift accumulates over (the pair that closes a loop spans them all), and a ceiling
/// below the turn of a look-alike match.
const ROTATION_TOLERANCE_RAD: (f64, f64, f64) = (0.35, 0.035, 1.3);

#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum TrackPhase {
    Union,
    Group,
    Finish,
    Select,
}

#[derive(semio_framework_value::RetireOwned)]
struct TrackGroup {
    pub(super) observations: Vec<(usize, u32)>,
    pub(super) frames: std::collections::BTreeSet<usize>,
    conflict: bool,
}

#[derive(semio_framework_value::RetireOwned)]
pub struct TrackPreparation {
    pub phase: TrackPhase,
    pub pair: usize,
    pub matched: usize,
    /// 🔘️ Sized once for every observation the pair table can name (see [`Self::with_capacity`]): a
    /// table growing past 2¹⁵ keypoint nodes rehashed every one of them inside a single bounded union
    /// step (10 ms on the adversarial law's 200 000-match pair), and an ordered map instead spends as
    /// long freeing its nodes in the step that completes the tracks.
    node_of: std::collections::HashMap<(usize, u32), usize>,
    pub(super) observations: Vec<(usize, u32)>,
    parent: Vec<usize>,
    rank: Vec<u8>,
    /// 🎞️ 64-bit words of one frame set.
    words: usize,
    /// 🎞️ Per node, [`Self::words`] words: the frames its root's set already observes. A union whose two sets share a frame is refused — that match would put two
    /// keypoints of one frame in one track, which is a wrong match by definition — so a wrong
    /// match can no longer fuse two good tracks into a conflicting group that is then thrown away.
    pub(super) frames: Vec<u64>,
    pub grouping_cursor: usize,
    groups: std::collections::BTreeMap<usize, TrackGroup>,
    pub(super) tracks: Vec<Vec<(usize, u32)>>,
    /// 📏️ Tracks still to be weighed, by their length.
    by_length: std::collections::BTreeMap<usize, Vec<usize>>,
    /// ⚖️ Per track whether a picture still needed it, and per picture the tracks it holds.
    kept: Vec<bool>,
    held: Vec<usize>,
}

impl TrackPreparation {
    /// 🧮️ A preparation whose node table and per-node vectors hold `observations` entries without
    /// ever growing: two per match at most. The reservation is address space the union steps then
    /// touch page by page, so no step pays a whole-table rehash or vector doubling.
    pub(super) fn with_capacity(observations: usize, frames: usize) -> Self {
        let words = frames.div_ceil(64).max(1);
        Self {
            words,
            phase: TrackPhase::Union,
            pair: 0,
            matched: 0,
            node_of: std::collections::HashMap::with_capacity(observations),
            observations: Vec::with_capacity(observations),
            parent: Vec::with_capacity(observations),
            rank: Vec::with_capacity(observations),
            frames: Vec::with_capacity(observations * words),
            grouping_cursor: 0,
            groups: std::collections::BTreeMap::new(),
            tracks: Vec::new(),
            by_length: std::collections::BTreeMap::new(),
            kept: Vec::new(),
            held: vec![0; frames],
        }
    }

    fn node(&mut self, observation: (usize, u32)) -> usize {
        if let Some(&node) = self.node_of.get(&observation) {
            return node;
        }
        let node = self.observations.len();
        self.node_of.insert(observation, node);
        self.observations.push(observation);
        self.parent.push(node);
        self.rank.push(0);
        self.frames.extend((0..self.words).map(|word| if observation.0 / 64 == word { 1u64 << (observation.0 % 64) } else { 0 }));
        node
    }

    fn root(&mut self, mut node: usize) -> usize {
        while self.parent[node] != node {
            let parent = self.parent[node];
            self.parent[node] = self.parent[parent];
            node = self.parent[node];
        }
        node
    }

    fn union(&mut self, left: usize, right: usize) {
        let mut left = self.root(left);
        let mut right = self.root(right);
        if left == right || (0..self.words).any(|word| self.frames[left * self.words + word] & self.frames[right * self.words + word] != 0) {
            return;
        }
        if self.rank[left] < self.rank[right] {
            std::mem::swap(&mut left, &mut right);
        }
        self.parent[right] = left;
        for word in 0..self.words {
            self.frames[left * self.words + word] |= self.frames[right * self.words + word];
        }
        if self.rank[left] == self.rank[right] {
            self.rank[left] = self.rank[left].saturating_add(1);
        }
    }
}

pub fn append_luma_slice(source: &remodeling_image::ImageRgba8, destination: &mut remodeling_image::ImageGray, cursor: &mut usize, pixel_budget: usize, factor: u32) -> bool {
    let factor = factor.max(1) as usize;
    let pixels = destination.width as usize * destination.height as usize;
    let end = cursor.saturating_add((pixel_budget / (factor * factor)).max(1)).min(pixels);
    for index in *cursor..end {
        let (x, y) = (index % destination.width as usize, index / destination.width as usize);
        let mut sum = 0.0;
        for row in y * factor..(y + 1) * factor {
            for column in x * factor..(x + 1) * factor {
                let offset = (row * source.width as usize + column) * 4;
                sum += 0.299 * f32::from(source.data[offset]) + 0.587 * f32::from(source.data[offset + 1]) + 0.114 * f32::from(source.data[offset + 2]);
            }
        }
        destination.data.push(sum / (255.0 * (factor * factor) as f32));
    }
    *cursor = end;
    end == pixels
}

/// 🔭️ The lens of every frame the adjustment may refine, named by the first stream taken through it. Streams share one
/// when their calibrated rasters are each other turned by 90° at the same focal length: one camera held both ways.
fn lens_streams(frames: &[AcceptedFrame]) -> Vec<Option<u32>> {
    let mut seen: Vec<(u32, [u32; 2], Option<f64>, u32)> = Vec::new();
    frames
        .iter()
        .map(|frame| {
            let stream = frame.capture.refinable_stream()?;
            if let Some(&(.., lens)) = seen.iter().find(|entry| entry.0 == stream) {
                return Some(lens);
            }
            let extent = [frame.image.width, frame.image.height];
            let focal = frame.capture.intrinsics.map(|intrinsics| intrinsics.fx);
            let turned = seen.iter().find(|&&(_, other, stated, _)| {
                extent[0] != extent[1] && other == [extent[1], extent[0]] && focal.zip(stated).is_some_and(|(focal, stated)| (focal - stated).abs() <= remodeling_image::SAME_LENS_TOLERANCE * stated)
            });
            let lens = turned.map_or(stream, |&(.., lens)| lens);
            seen.push((stream, extent, focal, lens));
            Some(lens)
        })
        .collect()
}

fn frame_intrinsics(frame: &AcceptedFrame, params: &EngineParams) -> remodeling_camera::Intrinsics {
    frame.capture.intrinsics.unwrap_or_else(|| default_intrinsics(frame.image.width, frame.image.height, params.assumed_focal_ratio, params.distortion))
}

impl ReconstructionEngine {
    /// 🎯️ One fuel-bounded luma/detect/describe slice; returns whether more frames remain.
    /// 🧭️ One frame's features in fuel-bounded slices: luma conversion by pixel runs, the resumable
    /// ORB/Harris detection ([`remodeling_feature::BoundedDetectionPreparation`]) by row bands, then
    /// rBRIEF description a few keypoints at a time; returns whether frames remain.
    pub fn step_extracting_features(&mut self) -> bool {
        const PIXELS_PER_STEP: usize = 4_096;
        const DETECTION_PIXELS_PER_STEP: usize = 512;
        const DESCRIPTORS_PER_STEP: usize = 4;
        if self.cursor >= self.frames.len() {
            return false;
        }
        let ceiling = (MAX_TOTAL_FEATURES / self.frames.len()).max(MIN_FEATURES_PER_FRAME);
        let target_feature_count = self.params.target_feature_count.min(ceiling);
        if self.feature_preparation.as_ref().is_none_or(|preparation| preparation.phase == FeaturePhase::Luma) && self.lacks_frame(self.cursor) {
            return true;
        }
        if self.feature_preparation.is_none() {
            if self.cursor == 0 && target_feature_count < self.params.target_feature_count {
                self.record(EngineObservation::FeaturesCapped { per_frame: target_feature_count, requested: self.params.target_feature_count });
            }
            let pixels = self.frames[self.cursor].image.width as usize * self.frames[self.cursor].image.height as usize;
            self.feature_preparation = Some(FeaturePreparation {
                frame: self.cursor,
                phase: FeaturePhase::Luma,
                cursor: 0,
                gray: Vec::with_capacity(pixels),
                detection: None,
                pyramid: None,
                keypoints: Vec::with_capacity(target_feature_count),
                descriptors: Vec::with_capacity(target_feature_count),
            });
        }
        let preparation = self.feature_preparation.as_mut().expect("feature preparation");
        let image = &self.frames[preparation.frame].image;
        match preparation.phase {
            FeaturePhase::Luma => {
                let pixels = image.width as usize * image.height as usize;
                let end = preparation.cursor.saturating_add(PIXELS_PER_STEP).min(pixels);
                for index in preparation.cursor..end {
                    let offset = index * 4;
                    preparation.gray.push((0.299 * f32::from(image.data[offset]) + 0.587 * f32::from(image.data[offset + 1]) + 0.114 * f32::from(image.data[offset + 2])) / 255.0);
                }
                preparation.cursor = end;
                if end == pixels {
                    let base = remodeling_image::ImageGray { width: image.width, height: image.height, data: std::mem::take(&mut preparation.gray) };
                    let levels = pyramid_levels_for(base.width.max(base.height));
                    let detector = remodeling_feature::BoundedDetector { octaves: self.params.detector.octaves.map(|octaves| octaves.max(levels)), ..self.params.detector };
                    preparation.detection = Some(remodeling_feature::BoundedDetectionPreparation::new(base, FEATURE_PYRAMID_LEVELS.max(usize::from(levels)), target_feature_count, detector, self.params.upright_descriptors));
                    preparation.phase = FeaturePhase::Detect;
                    preparation.cursor = 0;
                }
            }
            FeaturePhase::Detect => {
                let rows = (DETECTION_PIXELS_PER_STEP / (image.width as usize).max(1)).max(1);
                let detection = preparation.detection.as_mut().expect("bounded detection");
                if detection.advance(rows) {
                    let (pyramid, keypoints) = preparation.detection.take().expect("completed detection").finish();
                    preparation.pyramid = Some(pyramid);
                    preparation.keypoints = keypoints;
                    preparation.phase = FeaturePhase::Describe;
                    preparation.cursor = 0;
                }
            }
            FeaturePhase::Describe => {
                let end = preparation.cursor.saturating_add(DESCRIPTORS_PER_STEP).min(preparation.keypoints.len());
                let pyramid = preparation.pyramid.as_ref().expect("detector pyramid");
                preparation.descriptors.extend(remodeling_feature::describe_orb(pyramid, &preparation.keypoints[preparation.cursor..end]));
                preparation.cursor = end;
                if end == preparation.keypoints.len() {
                    if self.lacks_frame(self.cursor) {
                        return true;
                    }
                    let mut complete = self.feature_preparation.take().expect("completed feature preparation");
                    complete.keypoints.iter_mut().for_each(|keypoint| *keypoint = keypoint.in_base_pixels());
                    self.record(EngineObservation::FeaturesExtracted { frame: complete.frame, keypoints: complete.keypoints.len() });
                    let image = &self.frames[complete.frame].image;
                    self.keypoint_colors_per_frame.push(complete.keypoints.iter().map(|keypoint| keypoint_color(image, keypoint.x, keypoint.y)).collect());
                    self.keypoints_per_frame.push(complete.keypoints);
                    self.descriptors_per_frame.push(complete.descriptors);
                    self.cursor += 1;
                }
            }
        }
        self.cursor < self.frames.len()
    }

    /// 🕸️ One bounded unit of pair selection; `true` once [`Self::match_pairs`] is complete. A small capture is matched
    /// exhaustively. A large one matches each picture with its successors in capture order and, for loop closures, with
    /// the pictures most alike it, so the pairs grow with the number of pictures and not with its square.
    pub(super) fn step_build_match_pairs(&mut self) -> bool {
        let pictures = self.descriptors_per_frame.len();
        let per_picture = self.params.max_pairs_per_frame.max(1);
        if pictures <= per_picture + 1 {
            self.match_pairs = (0..pictures).flat_map(|first| (first + 1..pictures).map(move |second| (first, second))).collect();
            return true;
        }
        let window = self.params.sequential_window.clamp(1, per_picture);
        if self.params.loop_closure && self.picture_index.len() < pictures {
            self.picture_index.add(&self.descriptors_per_frame);
            return false;
        }
        let picture = self.pair_selection_cursor;
        if picture < pictures {
            self.selected_pairs.extend((picture + 1..pictures.min(picture + window + 1)).map(|other| (picture, other)));
            if self.params.loop_closure {
                let count = per_picture.saturating_sub(window).max(LOOP_CLOSURE_PARTNERS);
                self.selected_pairs.extend(self.picture_index.most_alike(picture, window, count).into_iter().map(|other| (picture.min(other), picture.max(other))));
            }
            self.pair_selection_cursor += 1;
            return false;
        }
        self.match_pairs = std::mem::take(&mut self.selected_pairs).into_iter().collect();
        self.picture_index = Default::default();
        true
    }

    /// 🤝️ Consumes at most `COMPARISONS_PER_STEP` Hamming comparisons across a resumable pair match,
    /// then takes the ratio and cross-check verdicts of the whole pair in one unit.
    pub fn step_matching_features(&mut self) -> bool {
        const COMPARISONS_PER_STEP: usize = 8_192;
        if self.pair_cursor >= self.match_pairs.len() {
            return false;
        }
        let (frame_a, frame_b) = self.match_pairs[self.pair_cursor];
        let preparation = self.pair_match_preparation.get_or_insert_with(|| PairMatchPreparation {
            frame_a,
            frame_b,
            matcher: Some(remodeling_feature::PairMatcher::new(self.descriptors_per_frame[frame_a].len(), self.descriptors_per_frame[frame_b].len())),
            matches: Vec::new(),
            verification: None,
        });
        let Some(matcher) = preparation.matcher.as_mut() else { return self.step_verifying_pair() };
        if !matcher.advance(&self.descriptors_per_frame[frame_a], &self.descriptors_per_frame[frame_b], COMPARISONS_PER_STEP) {
            return true;
        }
        let observations = &mut self.recorded;
        for (query, nearest) in matcher.forward().iter().enumerate() {
            let query = query as u32;
            if nearest.index == u32::MAX {
                continue;
            }
            let candidate = nearest.index;
            let ambiguous = nearest.second_distance != u32::MAX && (nearest.distance as f32) >= self.params.match_ratio * nearest.second_distance as f32;
            let observation = if ambiguous {
                EngineObservation::MatchRatioRejected { frame_a, frame_b, query, best: nearest.distance, second: nearest.second_distance }
            } else if self.params.match_mutual && matcher.backward()[candidate as usize].index != query {
                EngineObservation::MatchCrossCheckRejected { frame_a, frame_b, query, candidate }
            } else {
                preparation.matches.push(remodeling_feature::Match { a: query, b: candidate, distance: nearest.distance });
                EngineObservation::MatchAccepted { frame_a, frame_b, query, candidate, distance: nearest.distance }
            };
            if let Some(recorded) = observations.as_mut() {
                recorded.push(observation);
            }
        }
        preparation.matcher = None;
        true
    }

    /// 🧭️ Geometric verification of the pair whose descriptor matching just completed: a bounded
    /// five-point RANSAC over the matched keypoints, one hypothesis batch per call, and only the
    /// best model's inliers survive into the pair table. Descriptor matching alone leaves a fifth
    /// to a quarter of a 10° pair's matches wrong (and nearly all of a 40° pair's); every wrong
    /// match that reaches the track builder either fuses two good tracks or plants a wrong
    /// observation in one, and a registration drawing on such tracks found 3 consistent
    /// correspondences out of 20. A pair without keypoints (a descriptor-only test harness) or with
    /// fewer than [`PAIR_VERIFICATION_MIN_INLIERS`] matches skips the solve and keeps its matches.
    fn step_verifying_pair(&mut self) -> bool {
        let preparation = self.pair_match_preparation.as_mut().expect("pair match preparation");
        let verifiable = preparation.matches.len() >= PAIR_VERIFICATION_MIN_INLIERS && self.keypoints_per_frame.len() > preparation.frame_a.max(preparation.frame_b) && self.frames.len() > preparation.frame_a.max(preparation.frame_b);
        if verifiable {
            let (frame_a, frame_b) = (preparation.frame_a, preparation.frame_b);
            let a = frame_intrinsics(&self.frames[frame_a], &self.params);
            let b = frame_intrinsics(&self.frames[frame_b], &self.params);
            let verification = preparation.verification.get_or_insert_with(|| PairVerification {
                correspondences: preparation
                    .matches
                    .iter()
                    .map(|matched| {
                        let a = self.keypoints_per_frame[frame_a][matched.a as usize];
                        let b = self.keypoints_per_frame[frame_b][matched.b as usize];
                        ([f64::from(a.x), f64::from(a.y)], [f64::from(b.x), f64::from(b.y)])
                    })
                    .collect(),
                attempts: 0,
                best: None,
            });
            let seed = ((frame_a as u64) << 32 | frame_b as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ verification.attempts as u64;
            let scale = keypoint_scale(preparation.matches.iter().map(|matched| self.keypoints_per_frame[frame_a][matched.a as usize].octave.max(self.keypoints_per_frame[frame_b][matched.b as usize].octave)));
            let threshold = PAIR_VERIFICATION_THRESHOLD_PX * scale / a.fx.max(a.fy).max(b.fx).max(b.fy).max(1.0);
            let still = (verification.attempts == 0).then(|| still_rotation(&verification.correspondences, &a, &b, threshold)).flatten();
            if still.is_none() && !verification_hopeless(verification.attempts, verification.best.as_ref().map_or(0, |best| best.inliers.len())) && verification.attempts < verification_attempts_needed(verification.best.as_ref().map_or(0, |best| best.inliers.len()), verification.correspondences.len()) {
                if let Some(candidate) = semio_s_artifact_remodel_remodeling_sfm_geometry::editor::remodeling::engine::sfm::geometry::estimate_essential_five_point_bounded(&verification.correspondences, &a, &b, threshold, seed, PAIR_VERIFICATION_HYPOTHESES_PER_STEP, 0) {
                    let polished = semio_s_artifact_remodel_remodeling_sfm_geometry::editor::remodeling::engine::sfm::geometry::polish_essential(candidate, &verification.correspondences, &a, &b, threshold);
                    if verification.best.as_ref().is_none_or(|best| polished.inliers.len() > best.inliers.len()) {
                        verification.best = Some(polished);
                    }
                }
                verification.attempts += 1;
                return true;
            }
            let turned = still.as_ref().map(|(rotation, _)| *rotation);
            let survivors: Vec<usize> = still.map(|(_, inliers)| inliers).or_else(|| verification.best.as_ref().map(|best| best.inliers.clone())).unwrap_or_default();
            let model = verification.best.as_ref().map(|best| best.model.clone());
            let inliers: Vec<([f64; 2], [f64; 2])> = survivors
                .iter()
                .map(|&index| verification.correspondences[index])
                .map(|(first, second)| {
                    let (first, second) = (a.unproject_ray(first), b.unproject_ray(second));
                    ([first[0], first[1]], [second[0], second[1]])
                })
                .collect();
            let mut kept = std::collections::BTreeSet::new();
            kept.extend(survivors);
            let before = preparation.matches.len();
            if kept.len() >= PAIR_VERIFICATION_MIN_INLIERS && kept.len() as f64 >= PAIR_VERIFICATION_MIN_INLIER_SHARE * before as f64 {
                let mut index = 0usize;
                preparation.matches.retain(|_| {
                    let keep = kept.contains(&index);
                    index += 1;
                    keep
                });
                if let Some(rotation) = turned {
                    self.pair_rotations.insert((frame_a, frame_b), rotation);
                    self.still_pairs.insert((frame_a, frame_b));
                } else if let Some(semio_s_artifact_remodel_remodeling_sfm_geometry::editor::remodeling::engine::sfm::geometry::TwoViewModel::Fundamental(essential)) = model {
                    if let Some(pose) = semio_s_artifact_remodel_remodeling_sfm_geometry::editor::remodeling::engine::sfm::geometry::decompose_essential(&essential, &inliers) {
                        self.pair_rotations.insert((frame_a, frame_b), pose.r);
                    }
                }
            } else {
                preparation.matches.clear();
            }
            let dropped = before - preparation.matches.len();
            if dropped > 0 {
                self.record(EngineObservation::PairGeometryRejected { frame_a, frame_b, dropped });
            }
        }
        let complete = self.pair_match_preparation.take().expect("completed pair match");
        self.record(EngineObservation::PairMatched { frame_a: complete.frame_a, frame_b: complete.frame_b, matches: complete.matches.len() });
        self.pairwise_matches.push((complete.frame_a, complete.frame_b, complete.matches));
        self.pair_cursor += 1;
        self.pair_cursor < self.match_pairs.len()
    }

    /// 🌲️ Clears the matches of every pair whose relative rotation contradicts the capture's strongest pairs. The pairs
    /// with the most matches, which join neighbouring views, span a tree that orients every picture; a pair that turns
    /// otherwise matched surfaces that only look alike (opposite faces of a box, repeated windows), which may well agree
    /// among themselves.
    pub(super) fn reject_inconsistent_pairs(&mut self) {
        type Rotation = semio_s_artifact_remodel_remodeling_lie::standards::v1::subsets::any::schema::lie_internals::So3;
        let mut strongest: Vec<(usize, usize, usize)> = self.pairwise_matches.iter().filter(|(first, second, matches)| !matches.is_empty() && self.pair_rotations.contains_key(&(*first, *second))).map(|(first, second, matches)| (matches.len(), *first, *second)).collect();
        strongest.sort_by(|a, b| b.0.cmp(&a.0).then((a.1, a.2).cmp(&(b.1, b.2))));
        let pictures = strongest.iter().map(|&(_, first, second)| first.max(second) + 1).max().unwrap_or(0);
        let mut joined: Vec<usize> = (0..pictures).collect();
        let mut tree: Vec<Vec<(usize, Rotation)>> = vec![Vec::new(); pictures];
        for &(_, first, second) in &strongest {
            let (mut one, mut other) = (first, second);
            while joined[one] != one {
                joined[one] = joined[joined[one]];
                one = joined[one];
            }
            while joined[other] != other {
                joined[other] = joined[joined[other]];
                other = joined[other];
            }
            if one != other {
                joined[one] = other;
                let turn = self.pair_rotations[&(first, second)];
                tree[first].push((second, turn));
                tree[second].push((first, turn.inverse()));
            }
        }
        let mut orientations: Vec<Option<Rotation>> = vec![None; pictures];
        let mut above: Vec<(usize, usize)> = (0..pictures).map(|picture| (picture, 0)).collect();
        for root in 0..pictures {
            if orientations[root].is_some() {
                continue;
            }
            orientations[root] = Some(Rotation::identity());
            let mut open = vec![root];
            while let Some(picture) = open.pop() {
                let Some(orientation) = orientations[picture] else { continue };
                for &(next, turn) in &tree[picture] {
                    if orientations[next].is_none() {
                        orientations[next] = Some(turn.semio_compose_rs(&orientation));
                        above[next] = (picture, above[picture].1 + 1);
                        open.push(next);
                    }
                }
            }
        }
        for (first, second, matches) in &mut self.pairwise_matches {
            let Some(direct) = self.pair_rotations.get(&(*first, *second)) else { continue };
            let (Some(Some(from)), Some(Some(to))) = (orientations.get(*first), orientations.get(*second)) else { continue };
            let around = to.semio_compose_rs(&from.inverse());
            let (mut one, mut other, mut hops) = (*first, *second, 0usize);
            while one != other && above[one].1 + above[other].1 > 0 {
                if above[one].1 >= above[other].1 {
                    one = above[one].0;
                } else {
                    other = above[other].0;
                }
                hops += 1;
            }
            let (base, share, ceiling) = ROTATION_TOLERANCE_RAD;
            if !matches.is_empty() && around.semio_compose_rs(&direct.inverse()).log().iter().map(|value| value * value).sum::<f64>().sqrt() > (base + share * hops as f64).min(ceiling) {
                let dropped = matches.len();
                matches.clear();
                if let Some(recorded) = self.recorded.as_mut() {
                    recorded.push(EngineObservation::PairGeometryRejected { frame_a: *first, frame_b: *second, dropped });
                }
            }
        }
    }

    /// 🧵️ Consumes at most 4,096 union/group observations or 64 finalized groups.
    pub fn step_build_tracks(&mut self) -> Option<semio_s_artifact_remodel_remodeling_sfm_geometry::editor::remodeling::engine::sfm::geometry::FeatureTracks> {
        const OBSERVATIONS_PER_STEP: usize = 1_024;
        const GROUPS_PER_STEP: usize = 64;
        if self.track_preparation.is_none() {
            self.reject_inconsistent_pairs();
        }
        let pairwise_matches = &self.pairwise_matches;
        let frame_count = self.frames.len().max(pairwise_matches.iter().map(|&(a, b, _)| a.max(b) + 1).max().unwrap_or(0));
        let preparation = self.track_preparation.get_or_insert_with(|| TrackPreparation::with_capacity(pairwise_matches.iter().map(|(_, _, matches)| 2 * matches.len()).sum(), frame_count));
        match preparation.phase {
            TrackPhase::Union => {
                let mut work = 0;
                while preparation.pair < self.pairwise_matches.len() && work < OBSERVATIONS_PER_STEP {
                    let (frame_a, frame_b, matches) = &self.pairwise_matches[preparation.pair];
                    if preparation.matched >= matches.len() {
                        preparation.pair += 1;
                        preparation.matched = 0;
                        continue;
                    }
                    let matched = matches[preparation.matched];
                    let frame_a = *frame_a;
                    let frame_b = *frame_b;
                    preparation.matched += 1;
                    let left = preparation.node((frame_a, matched.a));
                    let right = preparation.node((frame_b, matched.b));
                    preparation.union(left, right);
                    work += 1;
                }
                if preparation.pair == self.pairwise_matches.len() {
                    preparation.phase = TrackPhase::Group;
                }
            }
            TrackPhase::Group => {
                let end = preparation.grouping_cursor.saturating_add(OBSERVATIONS_PER_STEP).min(preparation.observations.len());
                for index in preparation.grouping_cursor..end {
                    let observation = preparation.observations[index];
                    let root = preparation.root(index);
                    let group = preparation.groups.entry(root).or_insert_with(|| TrackGroup { observations: Vec::new(), frames: std::collections::BTreeSet::new(), conflict: false });
                    if !group.frames.insert(observation.0) {
                        group.conflict = true;
                    }
                    group.observations.push(observation);
                }
                preparation.grouping_cursor = end;
                if end == preparation.observations.len() {
                    preparation.phase = TrackPhase::Finish;
                }
            }
            TrackPhase::Finish => {
                for _ in 0..GROUPS_PER_STEP {
                    let Some((_, group)) = preparation.groups.pop_first() else { break };
                    if !group.conflict {
                        preparation.by_length.entry(group.observations.len()).or_default().push(preparation.tracks.len());
                        preparation.tracks.push(group.observations);
                        preparation.kept.push(false);
                    }
                }
                if preparation.groups.is_empty() {
                    preparation.phase = TrackPhase::Select;
                }
            }
            TrackPhase::Select => {
                for _ in 0..TRACKS_WEIGHED_PER_STEP {
                    let Some(mut longest) = preparation.by_length.last_entry() else { break };
                    let Some(track) = longest.get_mut().pop() else {
                        longest.remove();
                        continue;
                    };
                    let observations = &preparation.tracks[track];
                    if observations.iter().any(|&(frame, _)| preparation.held[frame] < TRACKS_PER_PICTURE) {
                        preparation.kept[track] = true;
                        for &(frame, _) in observations {
                            preparation.held[frame] += 1;
                        }
                    }
                }
                if preparation.by_length.is_empty() {
                    let mut complete = self.track_preparation.take().expect("completed tracks");
                    let mut kept = complete.kept.iter();
                    complete.tracks.retain(|_| kept.next() == Some(&true));
                    return Some(semio_s_artifact_remodel_remodeling_sfm_geometry::editor::remodeling::engine::sfm::geometry::FeatureTracks { tracks: complete.tracks });
                }
            }
        }
        None
    }

    /// 🏗️ Seeds [`crate::editor::remodeling::engine::sfm::IncrementalSfm`] on the adjacent pair with the most verified
    /// matches (first calls), then registers + triangulates one frame per bounded unit, walking
    /// outwards from the seed — forwards to the last frame, then backwards to the first — so every
    /// frame is registered against already-registered neighbours; each registration is followed by
    /// a local bundle adjustment. A frame that fails to register is skipped (best effort, like
    /// `run_all`). Where the seed pair cannot be solved the stage ends with zero cameras, which the
    /// engine reports as a failure: an empty reconstruction is no result.
    pub(super) fn step_estimating_poses(&mut self) -> Result<bool, String> {
        if self.sfm.is_none() {
            let intrinsics = self.frames.iter().map(|frame| frame_intrinsics(frame, &self.params)).collect();
            let tracks = self.tracks.clone().expect("tracks built before EstimatingPoses");
            let keypoints = self.keypoints_per_frame.clone();
            let mut config = self.params.sfm.clone();
            config.ransac_threshold_px *= keypoint_scale(keypoints.iter().flatten().map(|keypoint| keypoint.octave));
            let mut sfm = semio_s_artifact_remodel_remodeling_sfm::editor::remodeling::engine::sfm::IncrementalSfm::new(intrinsics, tracks, keypoints, config);
            sfm.refine_intrinsics(lens_streams(&self.frames));
            if self.recorded.is_some() {
                sfm.observe_points();
            }
            let seed = self.pairwise_matches.iter().filter(|&&(a, b, _)| b == a + 1 && !self.still_pairs.contains(&(a, b))).max_by_key(|&&(a, _, ref matches)| (matches.len(), std::cmp::Reverse(a))).map(|(a, b, matches)| (*a, *b, semio_s_artifact_remodel_remodeling_sfm::editor::remodeling::engine::sfm::SeedPairPreparation::new(*a, *b, matches)));
            sfm.set_pairwise_matches(std::mem::take(&mut self.pairwise_matches));
            self.sfm = Some(sfm);
            match seed {
                Some((a, b, preparation)) => {
                    self.seed_pair_preparation = Some(preparation);
                    let n = self.frames.len();
                    self.registration_order = ((b + 1)..n).chain((0..a).rev()).collect();
                }
                None => {
                    self.record(EngineObservation::SeedPairFailed { detail: "no adjacent pair of frames shares verified matches".to_string() });
                    self.pose_cursor = usize::MAX;
                }
            }
        }
        if let Some(preparation) = self.seed_pair_preparation.as_mut() {
            match self.sfm.as_mut().expect("seed SfM").advance_seed_pair(preparation, 1) {
                Ok(false) => {}
                Ok(true) => {
                    self.seed_pair_preparation = None;
                    self.pose_cursor = 0;
                    let seeded: Vec<usize> = (0..self.frames.len()).filter(|&frame| !self.registration_order.contains(&frame)).collect();
                    for frame in seeded {
                        if let Some(pose) = self.sfm.as_ref().and_then(|sfm| sfm.camera_pose(frame)) {
                            self.record(EngineObservation::CameraRegistered { frame, pose });
                        }
                    }
                }
                Err(error) => {
                    self.seed_pair_preparation = None;
                    self.pose_cursor = usize::MAX;
                    self.record(EngineObservation::SeedPairFailed { detail: error.to_string() });
                    return Ok(false);
                }
            }
            return Ok(true);
        }
        let n = self.registration_order.len();
        let sfm = self.sfm.as_mut().expect("initialized SfM");
        if let Some(bundle) = self.bundle_iterations.as_mut() {
            if sfm.advance_bundle_adjustment(bundle, BUNDLE_TERMS_PER_STEP) {
                self.bundle_iterations = None;
                let frame = self.registration_order[self.pose_cursor];
                if let Some(pose) = sfm.camera_pose(frame) {
                    self.record(EngineObservation::CameraRegistered { frame, pose });
                }
                self.registration_preparation = None;
                self.pose_cursor += 1;
            }
            return Ok(self.pose_cursor < n || self.registration_preparation.is_some());
        }
        let registered = sfm.registered_count();
        if self.params.max_registered_cameras > 0 && registered >= self.params.max_registered_cameras {
            return Ok(false);
        }
        if self.pose_cursor >= n {
            return Ok(false);
        }
        if self.registration_preparation.is_none() {
            self.registration_preparation = Some(semio_s_artifact_remodel_remodeling_sfm::editor::remodeling::engine::sfm::RegistrationPreparation::new(self.registration_order[self.pose_cursor]));
        }
        let result = sfm.advance_registration(self.registration_preparation.as_mut().expect("registration preparation"), 1);
        let frame = self.registration_order[self.pose_cursor];
        let registered = sfm.camera_pose(frame);
        match result {
            Ok(true) => {
                let local = registered.and_then(|_| {
                    let frames = sfm.local_bundle_frames(LOCAL_BUNDLE_WINDOW);
                    sfm.begin_bundle_adjustment(&frames, &frames[..frames.len().min(2)], sfm.robust_loss(), LOCAL_BUNDLE_ITERATIONS)
                });
                if local.is_some() {
                    self.bundle_iterations = local;
                } else if registered.is_some() {
                    self.record(EngineObservation::CameraRegistered { frame, pose: registered.expect("registered pose") });
                    self.registration_preparation = None;
                    self.pose_cursor += 1;
                } else {
                    self.registration_preparation = None;
                    self.pose_cursor += 1;
                }
            }
            Err(_) => {
                self.record(EngineObservation::CameraRejected { frame });
                self.registration_preparation = None;
                self.pose_cursor += 1;
            }
            Ok(false) => {}
        }
        Ok(self.pose_cursor < n || self.registration_preparation.is_some())
    }

    /// 📶️ The global adjustment in flight: its stage substep, iterations spent, iteration budget,
    /// fitted observations and robust cost.
    pub fn bundle_progress(&self) -> Option<BundleProgress> {
        let bundle = self.bundle_iterations.as_ref().filter(|_| self.stage == EngineStage::BundleAdjusting)?;
        let (iteration, max_iterations) = bundle.iterations();
        Some(BundleProgress { substep: self.ba_substep, iteration, max_iterations, observations: bundle.observation_count(), cost: bundle.cost(), weighted_rms: bundle.weighted_rms() })
    }

    /// 📶️ `(iterations spent, iteration budget)` over every global pass of the bundle stage.
    pub(super) fn bundle_stage_progress(&self) -> (u64, u64) {
        let budget = self.params.sfm.ba_max_iterations.max(1);
        let passes = BUNDLE_STAGE_PLAN.iter().filter(|phase| matches!(phase, BundleStagePhase::Adjust { .. })).count();
        let done = self.ba_substep / 2 * budget + self.bundle_progress().map_or(0, |progress| progress.iteration);
        (done.min(passes * budget) as u64, (passes * budget) as u64)
    }

    /// 🎯️ One bounded unit of the bundle stage, which walks [`BUNDLE_STAGE_PLAN`]: a cleanup pass
    /// (prune + retriangulate) or a global adjustment one iteration per step over every camera and
    /// point, up to the document's iteration budget per adjustment.
    ///
    /// 🔁️ Why several adjustments: the first runs with a wide Huber kernel on the unpruned points so the
    /// loop-closure observations — which a drifted chain reprojects tens of pixels off, and which are
    /// the only evidence that can pull the loop shut — act with their full residual; each cleanup prunes
    /// at limits scaled to the measured noise and each later adjustment narrows its kernel with it, so
    /// outliers leave while a noisy capture keeps its tracks.
    pub(super) fn step_bundle_adjusting(&mut self) -> bool {
        let Some(plan) = BUNDLE_STAGE_PLAN.get(self.ba_substep) else { return self.step_lens_estimates() };
        let Some(sfm) = self.sfm.as_mut() else { return false };
        match *plan {
            BundleStagePhase::Cleanup { tolerance } => {
                let preparation = self.bundle_preparation.get_or_insert_with(|| sfm.begin_bundle_with_tolerance(tolerance));
                if sfm.advance_bundle(preparation, CLEANUP_ITEMS_PER_STEP) {
                    self.bundle_preparation = None;
                    self.ba_substep += 1;
                    if self.ba_substep == BUNDLE_STAGE_PLAN.len() {
                        self.tracks = Some(sfm.feature_tracks().clone());
                    }
                }
            }
            BundleStagePhase::Adjust { kernel } => {
                if self.bundle_iterations.is_none() {
                    let loss = match kernel {
                        AdjustKernel::Loose(factor) => semio_s_artifact_remodel_remodeling_optimize::standards::v1::subsets::any::schema::optimize_internals::RobustLoss::Huber(self.params.sfm.ransac_threshold_px * factor),
                        AdjustKernel::Noise(widening) => sfm.noise_loss(widening),
                    };
                    let frames = sfm.registered_frames();
                    self.bundle_iterations = sfm.begin_bundle_adjustment(&frames, &frames[..frames.len().min(1)], loss, self.params.sfm.ba_max_iterations);
                    if self.bundle_iterations.is_none() {
                        self.ba_substep += 1;
                        return self.ba_substep < BUNDLE_STAGE_PLAN.len();
                    }
                }
                let bundle = self.bundle_iterations.as_mut().expect("an open adjustment");
                let (before, _) = bundle.iterations();
                let finished = sfm.advance_bundle_adjustment(bundle, BUNDLE_TERMS_PER_STEP);
                let (after, _) = bundle.iterations();
                let concluded = if finished { Some(after) } else { (after > before && before > 0).then_some(before) };
                let report = concluded.zip(self.bundle_progress()).map(|(iteration, progress)| EngineObservation::BundleIteration { pass: progress.pass(), iteration, error_px: progress.error_px() });
                if finished {
                    self.bundle_iterations = None;
                    self.ba_substep += 1;
                }
                if let Some(report) = report {
                    self.record(report);
                }
            }
        }
        true
    }

    /// 📏️ One bounded unit of the estimate of every refined lens, after the last adjustment; `false` once done.
    fn step_lens_estimates(&mut self) -> bool {
        let Some(sfm) = self.sfm.as_ref().filter(|_| self.lens_estimates.is_none()) else { return false };
        if self.lens_preparation.is_none() {
            self.lens_preparation = sfm.begin_lens_estimates(sfm.noise_loss(LENS_ESTIMATE_WIDENING));
        }
        let Some(preparation) = self.lens_preparation.as_mut() else {
            self.lens_estimates = Some(Vec::new());
            return false;
        };
        if !preparation.advance(LENS_ITEMS_PER_STEP) {
            return true;
        }
        let lenses = lens_streams(&self.frames);
        self.lens_estimates = Some(preparation
            .estimates()
            .into_iter()
            .flat_map(|estimate| {
                let mut taken: Vec<(u32, usize)> = Vec::new();
                for (slot, frame) in self.frames.iter().enumerate() {
                    if lenses[slot] == lenses[estimate.frame] && !taken.iter().any(|&(stream, _)| stream == frame.capture.stream) {
                        taken.push((frame.capture.stream, slot));
                    }
                }
                taken.into_iter().map(|(stream, slot)| {
                    let raster = &self.frames[slot].image;
                    let estimate = semio_s_artifact_remodel_remodeling_sfm::editor::remodeling::engine::sfm::LensEstimate { frame: slot, intrinsics: sfm.frame_calibration(slot), ..estimate.clone() };
                    StreamLens { stream, extent: [raster.width, raster.height], estimate }
                }).collect::<Vec<_>>()
            })
            .collect());
        self.lens_preparation = None;
        false
    }

    /// 🔭️ What the reconstruction learned about each lens it refined, in the pixels of its frames.
    pub fn lens_estimates(&self) -> &[StreamLens] {
        self.lens_estimates.as_deref().unwrap_or_default()
    }
}
// #endregion 🔖️Pipeline
