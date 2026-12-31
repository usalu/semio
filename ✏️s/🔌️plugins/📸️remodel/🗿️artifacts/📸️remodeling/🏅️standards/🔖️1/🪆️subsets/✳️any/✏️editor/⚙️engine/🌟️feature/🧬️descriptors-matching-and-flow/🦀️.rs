//! 🧬️ Descriptors, matching and flow of the remodeling engine features: the oriented rBRIEF description, the brute-force, geometry-guided and ZNCC matching and the pyramidal Lucas-Kanade tracking. See [`super`].

use super::*;

// #region 🔖️Describe
const BRIEF_PATCH_RADIUS: u32 = 15;

const BRIEF_SEED: u64 = 0xB817_ED0B_5D3E_C0DE;

const BRIEF_BLUR_SIGMA: f32 = 1.2;

/// 🧬️ 256-bit rotation-aware BRIEF descriptor packed into 4 `u64` words (bit `i` lives at word `i / 64`, position `i % 64`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct Descriptor256(pub [u64; 4]);

impl Descriptor256 {
    /// 📏️ Hamming distance to `other`, as an inherent method for callers that prefer `a.hamming_distance(&b)` over the free [`hamming`] function; both are the same population-count-of-XOR computation, so AKAZE M-LDB descriptors from [`describe_akaze`] (emitted into this same type) match through either.
    pub fn hamming_distance(&self, other: &Descriptor256) -> u32 {
        hamming(self, other)
    }
}

/// 📏️ Hamming distance between two descriptors: population count of the XOR of each of the 4 words, summed.
/// <https://en.wikipedia.org/wiki/Hamming_distance>
pub fn hamming(a: &Descriptor256, b: &Descriptor256) -> u32 {
    (a.0[0] ^ b.0[0]).count_ones() + (a.0[1] ^ b.0[1]).count_ones() + (a.0[2] ^ b.0[2]).count_ones() + (a.0[3] ^ b.0[3]).count_ones()
}

/// 🎯️ Nearest and second-nearest candidate of one descriptor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct NearestPair {
    pub index: u32,
    pub distance: u32,
    pub second_distance: u32,
}

impl NearestPair {
    const NONE: Self = Self { index: u32::MAX, distance: u32::MAX, second_distance: u32::MAX };

    fn offer(&mut self, index: u32, distance: u32) {
        if distance < self.distance {
            self.second_distance = self.distance;
            self.distance = distance;
            self.index = index;
        } else if distance < self.second_distance {
            self.second_distance = distance;
        }
    }
}

/// 🤝️ Resumable brute-force matching of two descriptor sets that compares every pair exactly once,
/// keeping the nearest neighbours of both directions, so a cross check costs no second pass.
/// Ties go to the lower index in either direction.
#[derive(semio_framework_value::RetireOwned)]
pub struct PairMatcher {
    forward: Vec<NearestPair>,
    backward: Vec<NearestPair>,
}

impl PairMatcher {
    pub fn new(query: usize, train: usize) -> Self {
        Self { forward: Vec::with_capacity(query), backward: vec![NearestPair::NONE; train] }
    }

    /// ⏳️ Compares whole query rows until `comparison_budget` is spent; `true` once every row is done.
    pub fn advance(&mut self, query: &[Descriptor256], train: &[Descriptor256], comparison_budget: usize) -> bool {
        let mut spent = 0usize;
        while self.forward.len() < query.len() && spent < comparison_budget.max(1) {
            let row = self.forward.len() as u32;
            let descriptor = &query[row as usize];
            let mut nearest = NearestPair::NONE;
            for (column, (candidate, back)) in train.iter().zip(self.backward.iter_mut()).enumerate() {
                let distance = hamming(descriptor, candidate);
                nearest.offer(column as u32, distance);
                back.offer(row, distance);
            }
            self.forward.push(nearest);
            spent += train.len().max(1);
        }
        self.forward.len() == query.len()
    }

    /// 📶️ Query rows compared so far.
    pub fn completed_rows(&self) -> usize {
        self.forward.len()
    }

    /// ➡️ The nearest train descriptors of every completed query row.
    pub fn forward(&self) -> &[NearestPair] {
        &self.forward
    }

    /// ⬅️ The nearest query descriptors of every train row.
    pub fn backward(&self) -> &[NearestPair] {
        &self.backward
    }
}

type BriefOffsetPair = ((i32, i32), (i32, i32));

fn brief_pattern() -> &'static [BriefOffsetPair; 256] {
    static PATTERN: std::sync::OnceLock<[BriefOffsetPair; 256]> = std::sync::OnceLock::new();
    PATTERN.get_or_init(|| {
        let mut rng = geometry::random::Rng::from_seed(BRIEF_SEED);
        let span = 2 * BRIEF_PATCH_RADIUS as u64 + 1;
        std::array::from_fn(|_| {
            let mut next_offset = || rng.next_range(0, span) as i32 - BRIEF_PATCH_RADIUS as i32;
            ((next_offset(), next_offset()), (next_offset(), next_offset()))
        })
    })
}

/// 🧬️ Oriented rBRIEF description: for each keypoint, extracts a `(2 BRIEF_PATCH_RADIUS + 1)^2` patch steered by the keypoint's angle (rotation folded into the bilinear sampling grid of [`extract_patch`]), gaussian pre-blurs it to damp noise, then sets bit `i` when the blurred intensity at the pattern's first fixed point-pair offset is less than at its second. The 256 offset pairs are generated once from a fixed published seed via `geometry::random`, so the pattern — and hence every descriptor — is identical across builds and runs.
/// <https://en.wikipedia.org/wiki/Oriented_FAST_and_rotated_BRIEF>
pub fn describe_orb(pyramid: &Pyramid, keypoints: &[Keypoint]) -> Vec<Descriptor256> {
    let pattern = brief_pattern();
    let side = 2 * BRIEF_PATCH_RADIUS + 1;
    keypoints
        .iter()
        .map(|kp| {
            let level_idx = (kp.octave as usize).min(pyramid.levels.len().saturating_sub(1));
            let level = &pyramid.levels[level_idx];
            let patch = extract_patch(level, kp.x, kp.y, BRIEF_PATCH_RADIUS, kp.angle);
            let patch_img = ImageGray { width: side, height: side, data: patch.data };
            let blurred = gaussian_blur(&patch_img, BRIEF_BLUR_SIGMA);
            let mut words = [0u64; 4];
            for (bit, &((ax, ay), (bx, by))) in pattern.iter().enumerate() {
                let sample_a = blurred.get((ax + BRIEF_PATCH_RADIUS as i32) as u32, (ay + BRIEF_PATCH_RADIUS as i32) as u32);
                let sample_b = blurred.get((bx + BRIEF_PATCH_RADIUS as i32) as u32, (by + BRIEF_PATCH_RADIUS as i32) as u32);
                if sample_a < sample_b {
                    words[bit / 64] |= 1u64 << (bit % 64);
                }
            }
            Descriptor256(words)
        })
        .collect()
}
// #endregion 🔖️Describe

// #region 🔖️Match
/// 🧭️ Ratio test of the guided pass: the geometry has removed most look-alikes, so it may be much laxer than the blind one.
const GUIDED_RATIO: f32 = 0.9;

/// 📏️ Most differing bits of a guided match: a quarter of a descriptor, well below the half two unrelated patches differ in.
const GUIDED_MAX_DISTANCE: u32 = 64;

const MATCH_ZNCC_THRESHOLD: f32 = 0.6;

const MATCH_ZNCC_PATCH_RADIUS: u32 = 7;

/// 🔗️ A correspondence between descriptor/keypoint index `a` (in the first set) and `b` (in the second set), with the Hamming (or Hamming-equivalent) distance that supported it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct Match {
    pub a: u32,
    pub b: u32,
    pub distance: u32,
}

fn best_and_second_hamming(query: &Descriptor256, pool: &[Descriptor256]) -> (u32, u32, u32) {
    let mut best = (u32::MAX, u32::MAX);
    let mut second = u32::MAX;
    for (j, candidate) in pool.iter().enumerate() {
        let d = hamming(query, candidate);
        if d < best.0 {
            second = best.0;
            best = (d, j as u32);
        } else if d < second {
            second = d;
        }
    }
    (best.0, best.1, second)
}

/// 🤝️ Brute-force Hamming matching from `desc_a` into `desc_b` with Lowe's ratio test (best distance must be less than `ratio` times the second-best), optionally cross-checked so a match only survives when it is also `desc_a`'s best match for its own best-in-`desc_b` partner.
/// <https://en.wikipedia.org/wiki/Nearest_neighbor_search#Nearest_neighbor_algorithms_in_high-dimensional_spaces>
pub fn match_brute(desc_a: &[Descriptor256], desc_b: &[Descriptor256], ratio: f32, mutual: bool) -> Vec<Match> {
    if desc_b.is_empty() {
        return Vec::new();
    }
    let mut matches = Vec::new();
    for (i, da) in desc_a.iter().enumerate() {
        let (best_dist, best_idx, second_dist) = best_and_second_hamming(da, desc_b);
        if second_dist == u32::MAX || (best_dist as f32) < ratio * (second_dist as f32) {
            matches.push(Match { a: i as u32, b: best_idx, distance: best_dist });
        }
    }
    if mutual {
        matches.retain(|m| {
            let (_, back_idx, _) = best_and_second_hamming(&desc_b[m.b as usize], desc_a);
            back_idx == m.a
        });
    }
    matches
}

/// 🧭️ The verified geometry of a pair, over pixels without lens distortion.
#[derive(Clone, Copy, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub enum MatchGuide {
    /// 🧱️ A point of the first picture maps to one point of the second.
    Homography([[f64; 3]; 3]),
    /// 🎥️ A point of the first picture lies on one line of the second (a fundamental matrix).
    Epipolar([[f64; 3]; 3]),
}

impl MatchGuide {
    /// 📏️ Pixels by which `second` misses the place the geometry gives `first`; infinite where it gives none.
    pub fn offset(&self, first: [f64; 2], second: [f64; 2]) -> f64 {
        let (Self::Homography(matrix) | Self::Epipolar(matrix)) = self;
        let [x, y, w]: [f64; 3] = std::array::from_fn(|row| matrix[row][0] * first[0] + matrix[row][1] * first[1] + matrix[row][2]);
        match self {
            Self::Homography(_) if w.abs() > 1e-12 => (x / w - second[0]).hypot(y / w - second[1]),
            Self::Epipolar(_) if x.hypot(y) > 1e-12 => (x * second[0] + y * second[1] + w).abs() / x.hypot(y),
            _ => f64::INFINITY,
        }
    }
}

/// 🔁️ Resumable second matching pass of a verified pair: every keypoint without a match is compared with the unmatched
/// keypoints of the other picture that lie where the geometry allows, and keeps its nearest one that passes a laxer ratio
/// test; a keypoint of the second picture claimed twice goes to the nearer descriptor. It recovers what the blind ratio
/// test drops on repeated patterns.
#[derive(semio_framework_value::RetireOwned)]
pub struct GuidedMatcher {
    guide: MatchGuide,
    band_px: f64,
    points_a: Vec<[f64; 2]>,
    points_b: Vec<[f64; 2]>,
    free_a: Vec<bool>,
    free_b: Vec<bool>,
    row: usize,
    /// 🥇️ Per keypoint of the second picture, the `(distance, keypoint of the first)` that claims it.
    claims: Vec<Option<(u32, u32)>>,
}

impl GuidedMatcher {
    /// 🆕️ A pass over two pictures' undistorted keypoints that leaves the `taken` matches alone.
    pub fn new(guide: MatchGuide, band_px: f64, points_a: Vec<[f64; 2]>, points_b: Vec<[f64; 2]>, taken: &[Match]) -> Self {
        let (mut free_a, mut free_b) = (vec![true; points_a.len()], vec![true; points_b.len()]);
        for matched in taken {
            free_a[matched.a as usize] = false;
            free_b[matched.b as usize] = false;
        }
        let claims = vec![None; points_b.len()];
        Self { guide, band_px, points_a, points_b, free_a, free_b, row: 0, claims }
    }

    /// ⏳️ Visits keypoints of the first picture until `budget` candidates are looked at; `true` once every one is.
    pub fn advance(&mut self, descriptors_a: &[Descriptor256], descriptors_b: &[Descriptor256], budget: usize) -> bool {
        let mut spent = 0usize;
        while self.row < self.points_a.len() && spent < budget.max(1) {
            let row = self.row;
            self.row += 1;
            if !self.free_a[row] {
                spent += 1;
                continue;
            }
            let mut nearest = NearestPair::NONE;
            for (column, &point) in self.points_b.iter().enumerate() {
                if self.free_b[column] && self.guide.offset(self.points_a[row], point) <= self.band_px {
                    nearest.offer(column as u32, hamming(&descriptors_a[row], &descriptors_b[column]));
                }
            }
            spent += self.points_b.len().max(1);
            if nearest.distance > GUIDED_MAX_DISTANCE || (nearest.second_distance != u32::MAX && nearest.distance as f32 >= GUIDED_RATIO * nearest.second_distance as f32) {
                continue;
            }
            let claim = &mut self.claims[nearest.index as usize];
            if claim.is_none_or(|(distance, _)| nearest.distance < distance) {
                *claim = Some((nearest.distance, row as u32));
            }
        }
        self.row == self.points_a.len()
    }

    /// 🤝️ The further matches, by keypoint of the second picture.
    pub fn finish(self) -> Vec<Match> {
        self.claims.into_iter().enumerate().filter_map(|(column, claim)| claim.map(|(distance, row)| Match { a: row, b: column as u32, distance })).collect()
    }
}

/// 🩹️ ZNCC patch-correlation fallback for pairs where binary descriptors fail (cross-sensor or low-texture imagery): for each keypoint in `kp_a`, gathers `kp_b` candidates within `search_radius` via a [`crate::standards::v1::subsets::any::schema::spatial_internals::Grid2`], scores each with [`zncc`] over patches from [`extract_patch`], and keeps the best candidate above a `0.6` correlation floor. The reported `distance` is `round((1 - zncc) * 1000)`, a monotone integer proxy so lower still means a better match.
pub fn match_zncc_fallback(img_a: &ImageGray, kp_a: &[Keypoint], img_b: &ImageGray, kp_b: &[Keypoint], search_radius: f32) -> Vec<Match> {
    if kp_b.is_empty() {
        return Vec::new();
    }
    let cell = f64::from(search_radius.max(1.0));
    let mut grid = semio_s_artifact_remodel_remodeling_spatial::standards::v1::subsets::any::schema::spatial_internals::Grid2::new(cell);
    for (j, kp) in kp_b.iter().enumerate() {
        grid.insert([f64::from(kp.x), f64::from(kp.y)], j as u32);
    }
    let mut matches = Vec::new();
    for (i, kpa) in kp_a.iter().enumerate() {
        let patch_a = extract_patch(img_a, kpa.x, kpa.y, MATCH_ZNCC_PATCH_RADIUS, 0.0);
        let mut best_score = MATCH_ZNCC_THRESHOLD;
        let mut best_idx = u32::MAX;
        for j in grid.neighbors9([f64::from(kpa.x), f64::from(kpa.y)]) {
            let kpb = &kp_b[j as usize];
            if (kpb.x - kpa.x).hypot(kpb.y - kpa.y) > search_radius {
                continue;
            }
            let patch_b = extract_patch(img_b, kpb.x, kpb.y, MATCH_ZNCC_PATCH_RADIUS, 0.0);
            let score = zncc(&patch_a, &patch_b);
            if score > best_score {
                best_score = score;
                best_idx = j;
            }
        }
        if best_idx != u32::MAX {
            matches.push(Match { a: i as u32, b: best_idx, distance: ((1.0 - best_score) * 1000.0).round() as u32 });
        }
    }
    matches
}
// #endregion 🔖️Match

// #region 🔖️Flow
const KLT_SINGULAR_EPSILON: f32 = 1e-6;

const KLT_CONVERGE_EPS: f32 = 1e-4;

/// 🌊️ One point's optical-flow track: subpixel position in the target frame, validity, and the final RMS intensity-residual error over its window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrackPoint {
    pub x: f32,
    pub y: f32,
    pub valid: bool,
    pub error: f32,
}

fn klt_lucas_kanade_level(level_a: &ImageGray, level_b: &ImageGray, lx: f32, ly: f32, initial_disp: (f32, f32), window_radius: i32, max_iters: usize) -> ((f32, f32), bool, f32) {
    let r = window_radius;
    let mut window = Vec::with_capacity(((2 * r + 1) * (2 * r + 1)) as usize);
    for dy in -r..=r {
        for dx in -r..=r {
            let (fx, fy) = (dx as f32, dy as f32);
            let t = level_a.sample(lx + fx, ly + fy);
            let gx = (level_a.sample(lx + fx + 1.0, ly + fy) - level_a.sample(lx + fx - 1.0, ly + fy)) * 0.5;
            let gy = (level_a.sample(lx + fx, ly + fy + 1.0) - level_a.sample(lx + fx, ly + fy - 1.0)) * 0.5;
            window.push((fx, fy, t, gx, gy));
        }
    }
    let mut sxx = 0.0f32;
    let mut sxy = 0.0f32;
    let mut syy = 0.0f32;
    for &(_, _, _, gx, gy) in &window {
        sxx += gx * gx;
        sxy += gx * gy;
        syy += gy * gy;
    }
    let det = sxx * syy - sxy * sxy;
    if det.abs() < KLT_SINGULAR_EPSILON {
        return (initial_disp, false, f32::INFINITY);
    }
    let mut disp = initial_disp;
    let mut error = f32::INFINITY;
    for _ in 0..max_iters {
        let mut bx = 0.0f32;
        let mut by = 0.0f32;
        let mut sum_sq = 0.0f32;
        for &(fx, fy, t, gx, gy) in &window {
            let sample_x = lx + disp.0 + fx;
            let sample_y = ly + disp.1 + fy;
            if sample_x < 0.0 || sample_y < 0.0 || sample_x > (level_b.width - 1) as f32 || sample_y > (level_b.height - 1) as f32 {
                return (disp, false, f32::INFINITY);
            }
            let residual = level_b.sample(sample_x, sample_y) - t;
            bx += gx * residual;
            by += gy * residual;
            sum_sq += residual * residual;
        }
        let delta_x = (sxy * by - syy * bx) / det;
        let delta_y = (sxy * bx - sxx * by) / det;
        disp.0 += delta_x;
        disp.1 += delta_y;
        error = (sum_sq / window.len() as f32).sqrt();
        if delta_x.hypot(delta_y) < KLT_CONVERGE_EPS {
            break;
        }
    }
    (disp, true, error)
}

fn klt_track_single(pyr_a: &Pyramid, pyr_b: &Pyramid, x0: f32, y0: f32, window_radius: i32, max_iters: usize) -> TrackPoint {
    let n_levels = pyr_a.levels.len().min(pyr_b.levels.len());
    if n_levels == 0 {
        return TrackPoint { x: x0, y: y0, valid: false, error: f32::INFINITY };
    }
    let mut disp = (0.0f32, 0.0f32);
    let mut ok = true;
    let mut error = f32::INFINITY;
    for level in (0..n_levels).rev() {
        let scale = pyr_a.scale.powi(level as i32);
        let level_a = &pyr_a.levels[level];
        let level_b = &pyr_b.levels[level];
        let (level_disp, level_ok, level_error) = klt_lucas_kanade_level(level_a, level_b, x0 * scale, y0 * scale, disp, window_radius, max_iters);
        disp = level_disp;
        ok = level_ok;
        error = level_error;
        if level > 0 {
            disp = (disp.0 / pyr_a.scale, disp.1 / pyr_a.scale);
        }
    }
    let (fx, fy) = (x0 + disp.0, y0 + disp.1);
    let finest = &pyr_a.levels[0];
    let in_bounds = fx >= 0.0 && fy >= 0.0 && fx < finest.width as f32 && fy < finest.height as f32;
    TrackPoint { x: fx, y: fy, valid: ok && in_bounds, error }
}

/// 🌊️ Pyramidal Lucas-Kanade tracking of `points` (given in `pyr_a`'s level-0 coordinates) from `pyr_a` into `pyr_b`: coarse-to-fine over shared pyramid levels, each level running Gauss-Newton on a 2-DoF translation using the template's gradient structure tensor (an inverse-compositional simplification, since a pure translation warp has a constant Jacobian) and the image-difference residual over a `(2 window_radius + 1)^2` window. A point is marked invalid if its structure tensor is near-singular, a sample step leaves the image bounds, or the final position lands outside the level-0 image.
/// <https://en.wikipedia.org/wiki/Lucas%E2%80%93Kanade_method>
pub fn klt_track(pyr_a: &Pyramid, pyr_b: &Pyramid, points: &[(f32, f32)], window_radius: i32, max_iters: usize) -> Vec<TrackPoint> {
    points.iter().map(|&(x0, y0)| klt_track_single(pyr_a, pyr_b, x0, y0, window_radius, max_iters)).collect()
}

/// ↩️ Forward-backward consistency pruning: re-tracks each already-valid `tracked` point from `pyr_b` back into `pyr_a` and invalidates it (in place) if the backward track itself fails or its round-trip distance to the original `points` entry exceeds `max_fb_error`.
/// <https://en.wikipedia.org/wiki/Lucas%E2%80%93Kanade_method>
pub fn forward_backward_prune(pyr_a: &Pyramid, pyr_b: &Pyramid, points: &[(f32, f32)], tracked: &mut [TrackPoint], window_radius: i32, max_iters: usize, max_fb_error: f32) {
    for (tp, &(ox, oy)) in tracked.iter_mut().zip(points.iter()) {
        if !tp.valid {
            continue;
        }
        let back = klt_track_single(pyr_b, pyr_a, tp.x, tp.y, window_radius, max_iters);
        let fb_error = (back.x - ox).hypot(back.y - oy);
        if !back.valid || fb_error > max_fb_error {
            tp.valid = false;
        }
    }
}
// #endregion 🔖️Flow

/// 🗂️ Words of the picture index's vocabulary.
const PICTURE_WORDS: usize = 256;

/// 🗂️ Descriptors of one picture that vote for its words.
const PICTURE_SAMPLES: usize = 256;

/// 🗂️ A compact appearance index over the pictures of one capture: a vocabulary taken evenly from the capture's own
/// descriptors, one word histogram per picture, and tf-idf cosine similarity between them.
#[derive(Default, semio_framework_value::RetireOwned)]
pub struct PictureIndex {
    vocabulary: Vec<Descriptor256>,
    histograms: Vec<Vec<u32>>,
    occurrences: Vec<u32>,
}

/// 🎯️ Up to `count` items spread evenly over `items`.
fn evenly<T: Copy>(items: &[T], count: usize) -> impl Iterator<Item = T> + '_ {
    let count = count.min(items.len());
    (0..count).map(move |index| items[index * items.len() / count])
}

impl PictureIndex {
    /// 🔢️ Pictures already indexed.
    pub fn len(&self) -> usize {
        self.histograms.len()
    }

    /// 🕳️ Whether no picture is indexed.
    pub fn is_empty(&self) -> bool {
        self.histograms.is_empty()
    }

    /// ➕️ Indexes the next picture of `capture`, the descriptors of every picture of it in capture order.
    pub fn add(&mut self, capture: &[Vec<Descriptor256>]) {
        if self.vocabulary.is_empty() {
            let share = PICTURE_WORDS.div_ceil(capture.len().max(1));
            let pool: Vec<Descriptor256> = capture.iter().flat_map(|picture| evenly(picture, share)).collect();
            self.vocabulary = evenly(&pool, PICTURE_WORDS).collect();
            self.occurrences = vec![0; self.vocabulary.len()];
        }
        let mut histogram = vec![0_u32; self.vocabulary.len()];
        for descriptor in evenly(&capture[self.histograms.len()], PICTURE_SAMPLES) {
            if let Some(word) = (0..self.vocabulary.len()).min_by_key(|&word| hamming(&descriptor, &self.vocabulary[word])) {
                histogram[word] += 1;
            }
        }
        for (total, &count) in self.occurrences.iter_mut().zip(&histogram) {
            *total += u32::from(count > 0);
        }
        self.histograms.push(histogram);
    }

    /// 🔍️ The `count` indexed pictures most alike `picture` that lie more than `beyond` places from it in capture order.
    pub fn most_alike(&self, picture: usize, beyond: usize, count: usize) -> Vec<usize> {
        let pictures = self.histograms.len() as f64;
        let rarity: Vec<f64> = self.occurrences.iter().map(|&seen| (1.0 + pictures / f64::from(seen.max(1))).ln()).collect();
        let weigh = |histogram: &[u32]| -> Vec<f64> {
            let weighted: Vec<f64> = histogram.iter().zip(&rarity).map(|(&count, rarity)| f64::from(count) * rarity).collect();
            let length = weighted.iter().map(|value| value * value).sum::<f64>().sqrt().max(f64::MIN_POSITIVE);
            weighted.into_iter().map(|value| value / length).collect()
        };
        let own = weigh(&self.histograms[picture]);
        let mut scored: Vec<(f64, usize)> = (0..self.histograms.len()).filter(|&other| other.abs_diff(picture) > beyond).map(|other| (weigh(&self.histograms[other]).iter().zip(&own).map(|(a, b)| a * b).sum(), other)).collect();
        scored.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        scored.into_iter().take(count).map(|(_, other)| other).collect()
    }
}
