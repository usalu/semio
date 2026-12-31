//! 🔎️ Keypoint detectors of the remodeling engine features: the FAST and Harris corner responses, the oriented-FAST and Harris detectors and the resumable bounded detection preparation. See [`super`].

use super::*;

// #region 🔖️Detect
const FAST_CIRCLE_OFFSETS: [(i32, i32); 16] = [(0, -3), (1, -3), (2, -2), (3, -1), (3, 0), (3, 1), (2, 2), (1, 3), (0, 3), (-1, 3), (-2, 2), (-3, 1), (-3, 0), (-3, -1), (-2, -2), (-1, -3)];

const FAST_ARC_LENGTH: usize = 9;

const FAST_BORDER_MARGIN: i64 = 3;

const ORB_HARRIS_K: f32 = 0.04;

const ORB_STRUCTURE_TENSOR_SIGMA: f32 = 1.5;

const ORB_FAST_THRESHOLD: f32 = 0.08;

/// 🌒️ FAST threshold of a grid cell without a single corner at [`ORB_FAST_THRESHOLD`] (a shaded, underexposed or faintly
/// textured surface): half of it, reducing sensitivity to 8-bit sensor noise.
const ORB_FAINT_FAST_THRESHOLD: f32 = 0.04;
/// 🌒️ Faint corners take at most this fraction (one in so many) of a level's keypoints: on a noisy or blurred photo the
/// flat cells hold noise, which must not crowd out the corners that can be matched.
const ORB_FAINT_SHARE: usize = 8;

pub(super) const ORB_GRID_CELL: u32 = 24;

pub(super) const ORB_CENTROID_RADIUS: i32 = 9;

fn fast_longest_arc(signs: &[i8; 16]) -> Option<(usize, usize)> {
    let mut best: Option<(usize, usize)> = None;
    for start in 0..16 {
        let sign = signs[start];
        if sign == 0 {
            continue;
        }
        let mut len = 1;
        while len < 16 && signs[(start + len) % 16] == sign {
            len += 1;
        }
        if best.is_none_or(|(_, best_len)| len > best_len) {
            best = Some((start, len));
        }
    }
    best
}

/// 🟢️ The FAST-9 test: whether 9 contiguous points of the radius-3 circle around `(x, y)` are all brighter than the centre
/// by more than `threshold`, or all darker.
/// <https://www.edwardrosten.com/work/fast.html>
fn is_fast_corner(img: &ImageGray, x: i64, y: i64, threshold: f32) -> bool {
    let center = img.get(x as u32, y as u32);
    let signs: [i8; 16] = std::array::from_fn(|i| {
        let (dx, dy) = FAST_CIRCLE_OFFSETS[i];
        let value = img.get((x + i64::from(dx)) as u32, (y + i64::from(dy)) as u32);
        if value > center + threshold {
            1
        } else if value < center - threshold {
            -1
        } else {
            0
        }
    });
    fast_longest_arc(&signs).is_some_and(|(_, len)| len >= FAST_ARC_LENGTH)
}

/// 🟢️ [`is_fast_corner`] over rows `[first, last)` (clamped to the border margin), answering the corner
/// positions at [`ORB_FAINT_FAST_THRESHOLD`] with whether each is also one at [`ORB_FAST_THRESHOLD`].
fn fast_corner_rows(img: &ImageGray, first: u32, last: u32) -> Vec<(u32, u32, bool)> {
    let (w, h) = (i64::from(img.width), i64::from(img.height));
    let mut out = Vec::new();
    if w <= 2 * FAST_BORDER_MARGIN || h <= 2 * FAST_BORDER_MARGIN {
        return out;
    }
    let first = i64::from(first).max(FAST_BORDER_MARGIN);
    let last = i64::from(last).min(h - FAST_BORDER_MARGIN);
    for y in first..last {
        for x in FAST_BORDER_MARGIN..(w - FAST_BORDER_MARGIN) {
            if is_fast_corner(img, x, y, ORB_FAINT_FAST_THRESHOLD) {
                out.push((x as u32, y as u32, is_fast_corner(img, x, y, ORB_FAST_THRESHOLD)));
            }
        }
    }
    out
}

fn structure_tensor_fields(img: &ImageGray) -> (ImageGray, ImageGray, ImageGray) {
    let g = scharr_gradients(img);
    let gx2 = ImageGray { width: img.width, height: img.height, data: g.gx.iter().map(|&v| v * v).collect() };
    let gy2 = ImageGray { width: img.width, height: img.height, data: g.gy.iter().map(|&v| v * v).collect() };
    let gxy = ImageGray { width: img.width, height: img.height, data: g.gx.iter().zip(g.gy.iter()).map(|(&a, &b)| a * b).collect() };
    (gaussian_blur(&gx2, ORB_STRUCTURE_TENSOR_SIGMA), gaussian_blur(&gy2, ORB_STRUCTURE_TENSOR_SIGMA), gaussian_blur(&gxy, ORB_STRUCTURE_TENSOR_SIGMA))
}

/// 🌄️ Per-pixel Harris corner response `det(M) - k trace(M)^2` from the gaussian-weighted structure tensor `M` of the Scharr gradients.
/// <https://en.wikipedia.org/wiki/Corner_detection#The_Harris_.26_Stephens_.2F_Plessey_.2F_Shi.E2.80.93Tomasi_corner_detection_algorithms>
pub fn harris_response(img: &ImageGray, k: f32) -> Vec<f32> {
    let (sxx, syy, sxy) = structure_tensor_fields(img);
    sxx.data
        .iter()
        .zip(syy.data.iter())
        .zip(sxy.data.iter())
        .map(|((&a, &d), &b)| {
            let det = a * d - b * b;
            let trace = a + d;
            det - k * trace * trace
        })
        .collect()
}

/// 🗺️ Grid-based adaptive non-maximal suppression: partitions the image into `cell x cell` bins and keeps, per bin, the top `per_cell` pixels by Shi-Tomasi minimum eigenvalue `mean(M) - sqrt(diff(M)^2 + off(M)^2)` of the gaussian-weighted structure tensor, for spatially uniform coverage.
/// <https://en.wikipedia.org/wiki/Corner_detection#The_Harris_.26_Stephens_.2F_Plessey_.2F_Shi.E2.80.93Tomasi_corner_detection_algorithms>
pub fn shi_tomasi_grid(img: &ImageGray, cell: u32, per_cell: usize) -> Vec<(u32, u32, f32)> {
    let cell = cell.max(1);
    let (sxx, syy, sxy) = structure_tensor_fields(img);
    let cells_x = img.width.div_ceil(cell).max(1);
    let cells_y = img.height.div_ceil(cell).max(1);
    let mut buckets: Vec<Vec<(u32, u32, f32)>> = vec![Vec::new(); (cells_x * cells_y) as usize];
    for (idx, ((&a, &d), &b)) in sxx.data.iter().zip(syy.data.iter()).zip(sxy.data.iter()).enumerate() {
        let x = idx as u32 % img.width;
        let y = idx as u32 / img.width;
        let mean = (a + d) * 0.5;
        let diff = (a - d) * 0.5;
        let min_eig = mean - (diff * diff + b * b).sqrt();
        let bucket = ((y / cell) * cells_x + (x / cell)) as usize;
        buckets[bucket].push((x, y, min_eig));
    }
    let mut out = Vec::new();
    for bucket in &mut buckets {
        bucket.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal));
        out.extend(bucket.iter().take(per_cell).copied());
    }
    out
}

fn bucket_top_k(points: &[(u32, u32, f32)], cell: u32, cells_x: u32, per_cell: usize) -> Vec<(u32, u32, f32)> {
    let mut buckets: std::collections::HashMap<u32, Vec<(u32, u32, f32)>> = std::collections::HashMap::new();
    for &(x, y, score) in points {
        let bucket = (y / cell) * cells_x + (x / cell);
        buckets.entry(bucket).or_default().push((x, y, score));
    }
    let mut keys: Vec<u32> = buckets.keys().copied().collect();
    keys.sort_unstable();
    let mut out = Vec::new();
    for key in keys {
        let bucket = buckets.get_mut(&key).expect("key was collected from buckets.keys()");
        bucket.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal));
        out.extend(bucket.iter().take(per_cell).copied());
    }
    out
}

pub(super) fn intensity_centroid_angle(level: &ImageGray, cx: f32, cy: f32, radius: i32) -> f32 {
    let mut m10 = 0.0f32;
    let mut m01 = 0.0f32;
    let radius_sq = (radius * radius) as f32;
    for dy in -radius..=radius {
        for dx in -radius..=radius {
            let (fx, fy) = (dx as f32, dy as f32);
            if fx * fx + fy * fy > radius_sq {
                continue;
            }
            let intensity = level.sample(cx + fx, cy + fy);
            m10 += fx * intensity;
            m01 += fy * intensity;
        }
    }
    centroid_orientation(m01, m10)
}

/// 🧿️ Orientation in radians of the intensity centroid with first moments `(m10, m01)`. Evaluated in `f64` and rounded once, because host `atan2f` implementations differ in the last bit and that bit decides descriptor comparisons.
pub(super) fn centroid_orientation(m01: f32, m10: f32) -> f32 {
    f64::from(m01).atan2(f64::from(m10)) as f32
}

/// 🎯️ Oriented-FAST keypoint detector across a pyramid: runs the FAST test ([`is_fast_corner`]) per level, rescoring survivors with [`harris_response`] (dropping edge/flat responses), distributes `target_count` across levels and over each level with [`share_corners`], and assigns an orientation via the intensity centroid `atan2(sum(y I), sum(x I))` over a circular neighbourhood.
/// <https://en.wikipedia.org/wiki/Oriented_FAST_and_rotated_BRIEF>
pub fn detect_orb_keypoints(pyramid: &Pyramid, target_count: usize) -> Vec<Keypoint> {
    if pyramid.levels.is_empty() || target_count == 0 {
        return Vec::new();
    }
    let (mut candidates, mut faint) = (Vec::new(), Vec::new());
    for level in pyramid.levels.iter().take(usize::from(u8::MAX) + 1) {
        let (mut strong_level, mut faint_level) = (Vec::new(), Vec::new());
        if level.width > 2 * FAST_BORDER_MARGIN as u32 && level.height > 2 * FAST_BORDER_MARGIN as u32 {
            let harris = harris_response(level, ORB_HARRIS_K);
            for (x, y, strong) in fast_corner_rows(level, 0, level.height) {
                let score = harris[(y * level.width + x) as usize];
                if score > 0.0 {
                    let level_corners = if strong { &mut strong_level } else { &mut faint_level };
                    level_corners.push((x, y, score));
                }
            }
        }
        candidates.push(strong_level);
        faint.push(faint_level);
    }
    let sizes: Vec<(u32, u32)> = pyramid.levels.iter().map(|level| (level.width, level.height)).collect();
    share_corners(&candidates, &faint, &sizes, target_count, DetectorPolicy::Orb)
        .into_iter()
        .map(|(octave, (x, y, response))| {
            let angle = intensity_centroid_angle(&pyramid.levels[usize::from(octave)], x as f32, y as f32, ORB_CENTROID_RADIUS);
            Keypoint { x: x as f32, y: y as f32, octave, angle, response }
        })
        .collect()
}

/// 🧺️ Chooses the corners of each level. The pyramid detectors split `target_count` in proportion to the level's pixel area, and what a level cannot fill passes on to the next coarser one (an enlarged, soft or noisy photo has few corners at full resolution); [`DetectorPolicy::Harris`] has one level with the whole count. Within a level the strongest corners of every grid cell are kept, for spatial spread; a cell without a corner keeps its strongest `faint` ones, ahead of the weakest others.
fn share_corners(candidates: &[Vec<(u32, u32, f32)>], faint: &[Vec<(u32, u32, f32)>], sizes: &[(u32, u32)], target_count: usize, policy: DetectorPolicy) -> Vec<(u8, (u32, u32, f32))> {
    let areas: Vec<f64> = sizes.iter().take(candidates.len()).map(|&(width, height)| f64::from(width) * f64::from(height)).collect();
    let total_area: f64 = areas.iter().sum::<f64>().max(1.0);
    let (mut shared, mut unused) = (Vec::new(), 0usize);
    for (octave, ((level, &(width, height)), area)) in candidates.iter().zip(sizes).zip(&areas).enumerate() {
        let level_target = if policy == DetectorPolicy::Harris { target_count } else { ((area / total_area) * target_count as f64).round() as usize + unused };
        let cells_x = width.div_ceil(ORB_GRID_CELL).max(1);
        let cells_y = height.div_ceil(ORB_GRID_CELL).max(1);
        let per_cell = level_target.div_ceil((cells_x * cells_y) as usize).max(1);
        let strongest = |corners: &[(u32, u32, f32)], count: usize| {
            let mut selected = bucket_top_k(corners, ORB_GRID_CELL, cells_x, per_cell);
            selected.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal));
            selected.truncate(count);
            selected
        };
        let cell = |&(x, y, _): &(u32, u32, f32)| (y / ORB_GRID_CELL) * cells_x + x / ORB_GRID_CELL;
        let filled: std::collections::BTreeSet<u32> = level.iter().map(cell).collect();
        let dim: Vec<(u32, u32, f32)> = faint.get(octave).into_iter().flatten().filter(|&corner| !filled.contains(&cell(corner))).copied().collect();
        let faint_budget = level_target / ORB_FAINT_SHARE;
        let dim_cells = dim.iter().map(cell).collect::<std::collections::BTreeSet<u32>>().len().max(1);
        let mut dim = bucket_top_k(&dim, ORB_GRID_CELL, cells_x, (faint_budget / dim_cells).max(1));
        dim.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal));
        dim.truncate(faint_budget);
        let mut selected = strongest(level, level_target - dim.len());
        selected.extend(dim);
        unused = level_target - selected.len();
        shared.extend(selected.into_iter().map(|corner| (octave as u8, corner)));
    }
    shared
}

/// 🌄️ Standalone Harris-only keypoint detector — the third `detector: harris` option promised by the plugin UI, independent of FAST: scores every pixel with [`harris_response`], keeps the positive-response ones, applies the same grid-bucketed top-k spatial spread as [`detect_orb_keypoints`], and assigns orientation via the intensity centroid, so the resulting [`Keypoint`]s (all at `octave: 0`, single-level) feed straight into [`describe_orb`]/[`match_brute`] unchanged.
/// <https://en.wikipedia.org/wiki/Harris_Corner_Detector>
pub fn detect_harris_keypoints(image: &ImageGray, target_count: usize) -> Vec<Keypoint> {
    if target_count == 0 || image.width == 0 || image.height == 0 {
        return Vec::new();
    }
    let harris = harris_response(image, ORB_HARRIS_K);
    let candidates: Vec<(u32, u32, f32)> = harris.iter().enumerate().map(|(idx, &score)| (idx as u32 % image.width, idx as u32 / image.width, score)).filter(|&(_, _, score)| score > 0.0).collect();
    let cells_x = image.width.div_ceil(ORB_GRID_CELL).max(1);
    let cells_y = image.height.div_ceil(ORB_GRID_CELL).max(1);
    let per_cell = target_count.div_ceil((cells_x * cells_y) as usize).max(1);
    let mut selected = bucket_top_k(&candidates, ORB_GRID_CELL, cells_x, per_cell);
    selected.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal));
    selected.truncate(target_count);
    selected
        .into_iter()
        .map(|(x, y, response)| {
            let angle = intensity_centroid_angle(image, x as f32, y as f32, ORB_CENTROID_RADIUS);
            Keypoint { x: x as f32, y: y as f32, octave: 0, angle, response }
        })
        .collect()
}

/// 🧭️ The candidate scorer of a bounded detection.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum DetectorPolicy {
    /// ⚽️ FAST-9 corners rescored by Harris across the pyramid, oriented by the intensity centroid
    /// (the [`detect_orb_keypoints`] policy).
    Orb,
    /// 🔍️ Every positive Harris response on the base level (the [`detect_harris_keypoints`] policy).
    Harris,
    /// 🌀️ Hessian-determinant blobs of the AKAZE nonlinear diffusion scale space, one octave per pyramid level.
    /// <https://en.wikipedia.org/wiki/AKAZE>
    Akaze,
}

/// 🎛️ A detector policy with the settings it honours.
#[derive(Clone, Copy, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub struct BoundedDetector {
    pub policy: DetectorPolicy,
    /// 🔭️ Pyramid levels (scale octaves) searched; `None` keeps the caller's level count.
    pub octaves: Option<u8>,
    /// 📏️ Largest ratio of principal curvatures a keypoint may have, rejecting points that sit on an edge and slide
    /// along it; `None` or a value below `1` keeps every point.
    /// <https://en.wikipedia.org/wiki/Scale-invariant_feature_transform#Eliminating_edge_responses>
    pub edge_threshold: Option<f32>,
}

impl BoundedDetector {
    /// ⚽️ ORB with the caller's level count and no edge rejection.
    pub const ORB: Self = Self { policy: DetectorPolicy::Orb, octaves: None, edge_threshold: None };
    /// 🔍️ Harris on the base level with no edge rejection.
    pub const HARRIS: Self = Self { policy: DetectorPolicy::Harris, octaves: None, edge_threshold: None };
    /// 🌀️ AKAZE with the caller's level count and no edge rejection.
    pub const AKAZE: Self = Self { policy: DetectorPolicy::Akaze, octaves: None, edge_threshold: None };
}

/// ✂️ Whether the symmetric 2×2 curvature matrix `[xx xy; xy yy]` is elongated beyond `limit`.
fn is_edge(xx: f32, yy: f32, xy: f32, limit: Option<f32>) -> bool {
    limit.filter(|ratio| *ratio >= 1.0).is_some_and(|ratio| (xx * yy - xy * xy) * (ratio + 1.0) * (ratio + 1.0) <= ratio * (xx + yy) * (xx + yy))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
enum BoundedDetectionPhase {
    /// 🌀️ AKAZE scale space of `level`, `row` rows of the current pass done.
    Akaze { level: usize, row: u32 },
    /// 📶️ Building pyramid level `level + 1` from level `level`, `row` rows of it done.
    Level { level: usize, row: u32 },
    /// 📱️ Scharr gradient products of `level`, `row` rows done.
    Gradients { level: usize, row: u32 },
    /// 🫧️ Horizontal pass of the structure-tensor blur, `row` rows done.
    BlurRows { level: usize, row: u32 },
    /// 🪟️ Vertical pass of the blur and the Harris score, `row` rows done.
    BlurColumns { level: usize, row: u32 },
    /// 📐️ Testing the corners of `level`, `row` rows of it done (positions and scores kept per row).
    Corners { level: usize, row: u32 },
    /// 🗄️ Suppressing non-maxima among the kept corners of `level`, `row` rows of it done.
    Suppress { level: usize, row: u32 },
    /// 👉️ Spreading and ranking the candidates of each level.
    Select,
    /// 🔆️ Assigning intensity-centroid orientations, `cursor` keypoints done.
    Orient { cursor: usize },
    Done,
}

/// 🧭️ Resumable ORB/Harris keypoint detection for a fuel-bounded worker: the same pyramid, FAST +
/// Harris candidate scoring, grid-bucketed spread and intensity-centroid orientation as
/// [`detect_orb_keypoints`] / [`detect_harris_keypoints`], computed one row band at a time. Every
/// band is handed to the batch filters with a halo of rows wide enough for the blur, Scharr and FAST
/// footprints, so the band's interior rows are bit-identical to a whole-image pass — the pyramid and
/// the candidate set never depend on the band size — while one call touches only
/// `rows × width` pixels plus that fixed halo.
#[derive(semio_framework_value::RetireOwned)]
pub struct BoundedDetectionPreparation {
    detector: BoundedDetector,
    /// 🌄️ The active level's streamed Harris response.
    harris: Option<HarrisStream>,
    /// 🌀️ The active level's AKAZE scale space.
    akaze: Option<AkazeStream>,
    /// 🟢️ The active level's corners by row: `(x, score)`, from the FAST pass, for the suppression.
    corner_rows: Vec<Vec<(u32, f32)>>,
    /// 🌒️ The corners of the active level that only pass [`ORB_FAINT_FAST_THRESHOLD`], by row.
    faint_rows: Vec<Vec<(u32, f32)>>,
    /// 🧭️ Leave every keypoint at angle `0` (an upright descriptor) instead of steering it by the
    /// intensity centroid. Steering wins on the orbit fixture at every step size measured (5°–36°,
    /// `diagnose_orb_matching_vs_orbit_step`), so it is the default; upright is the option for
    /// captures known to carry no roll.
    upright: bool,
    pub(super) target_count: usize,
    pub(super) levels: Vec<ImageGray>,
    level_count: usize,
    pub(super) candidates: Vec<Vec<(u32, u32, f32)>>,
    /// 🌒️ Per level, the faint corners that may fill a cell without any other.
    faint: Vec<Vec<(u32, u32, f32)>>,
    pub(super) keypoints: Vec<Keypoint>,
    phase: BoundedDetectionPhase,
}

/// 🌫️ Rows the blur of one pyramid level reaches past a band (`sigma = 1` → kernel radius 3).
const LEVEL_BLUR_HALO_ROWS: u32 = 3;

/// 🌄️ Rows the corner suppression (radius 3) reaches past a band.
const CORNER_HALO_ROWS: u32 = 3;

/// 🌄️ The Harris response of one level computed in row bands: the Scharr gradient products, their
/// separable `sigma = 1.5` blur as two streamed passes, and the score. Each pass reads only what
/// earlier passes finished, so a band costs its own rows and nothing is recomputed for a halo —
/// the halo-band version of this (whole filters re-run on 12 extra rows per band) could not keep
/// an adversarial 512×512 frame's band inside a worker step.
#[derive(semio_framework_value::RetireOwned)]
struct HarrisStream {
    pub(super) width: u32,
    pub(super) height: u32,
    /// 🖥️ Scharr products `gx²`, `gy²`, `gx·gy`, then (in place) their horizontally blurred versions.
    xx: Vec<f32>,
    yy: Vec<f32>,
    xy: Vec<f32>,
    /// ↔️ Horizontally blurred products, source of the vertical pass.
    hxx: Vec<f32>,
    hyy: Vec<f32>,
    hxy: Vec<f32>,
    /// 🎮️ Per-pixel Harris response.
    pub(super) score: Vec<f32>,
    kernel: Vec<f32>,
    edge_threshold: Option<f32>,
}

fn mirror(index: i64, n: i64) -> i64 {
    let mut index = index;
    loop {
        if index < 0 {
            index = -1 - index;
        } else if index >= n {
            index = 2 * n - 1 - index;
        } else {
            return index;
        }
    }
}

impl HarrisStream {
    pub(super) fn new(width: u32, height: u32) -> Self {
        let pixels = width as usize * height as usize;
        let radius = (3.0 * ORB_STRUCTURE_TENSOR_SIGMA).ceil() as i64;
        let mut kernel: Vec<f32> = (-radius..=radius).map(|k| ((k * k) as f32 * (-0.5 / (ORB_STRUCTURE_TENSOR_SIGMA * ORB_STRUCTURE_TENSOR_SIGMA))).exp()).collect();
        let total: f32 = kernel.iter().sum();
        for weight in &mut kernel {
            *weight /= total;
        }
        Self { width, height, xx: vec![0.0; pixels], yy: vec![0.0; pixels], xy: vec![0.0; pixels], hxx: vec![0.0; pixels], hyy: vec![0.0; pixels], hxy: vec![0.0; pixels], score: vec![0.0; pixels], kernel, edge_threshold: None }
    }

    /// 🚀️ Scharr gradient products of rows `[first, last)`.
    fn gradients(&mut self, image: &ImageGray, first: u32, last: u32) {
        let (w, h) = (i64::from(self.width), i64::from(self.height));
        for y in i64::from(first)..i64::from(last) {
            for x in 0..w {
                let p = |dx: i64, dy: i64| image.data[(mirror(y + dy, h) * w + mirror(x + dx, w)) as usize];
                let gx = (3.0 * (p(1, -1) - p(-1, -1)) + 10.0 * (p(1, 0) - p(-1, 0)) + 3.0 * (p(1, 1) - p(-1, 1))) / 32.0;
                let gy = (3.0 * (p(-1, 1) - p(-1, -1)) + 10.0 * (p(0, 1) - p(0, -1)) + 3.0 * (p(1, 1) - p(1, -1))) / 32.0;
                let index = (y * w + x) as usize;
                self.xx[index] = gx * gx;
                self.yy[index] = gy * gy;
                self.xy[index] = gx * gy;
            }
        }
    }

    /// 👻️ Horizontal blur of rows `[first, last)`.
    fn blur_rows(&mut self, first: u32, last: u32) {
        let w = i64::from(self.width);
        let radius = (self.kernel.len() / 2) as i64;
        for y in i64::from(first)..i64::from(last) {
            for x in 0..w {
                let (mut sxx, mut syy, mut sxy) = (0.0f32, 0.0f32, 0.0f32);
                for (k, weight) in self.kernel.iter().enumerate() {
                    let source = (y * w + mirror(x + k as i64 - radius, w)) as usize;
                    sxx += weight * self.xx[source];
                    syy += weight * self.yy[source];
                    sxy += weight * self.xy[source];
                }
                let index = (y * w + x) as usize;
                self.hxx[index] = sxx;
                self.hyy[index] = syy;
                self.hxy[index] = sxy;
            }
        }
    }

    /// ✂️ Whether the blurred structure tensor at `(x, y)` is elongated beyond the edge threshold. Asked of the
    /// survivors of the suppression only, so a rejected pixel never promotes its neighbours to maxima.
    fn is_edge_at(&self, x: u32, y: u32) -> bool {
        let (w, h) = (i64::from(self.width), i64::from(self.height));
        let radius = (self.kernel.len() / 2) as i64;
        let [xx, yy, xy] = self.kernel.iter().enumerate().fold([0.0f32; 3], |sum, (k, weight)| {
            let source = (mirror(i64::from(y) + k as i64 - radius, h) * w + i64::from(x)) as usize;
            [sum[0] + weight * self.hxx[source], sum[1] + weight * self.hyy[source], sum[2] + weight * self.hxy[source]]
        });
        is_edge(xx, yy, xy, self.edge_threshold)
    }

    /// 💧️ Vertical blur and Harris score of rows `[first, last)` (reads the finished horizontal pass).
    fn blur_columns(&mut self, first: u32, last: u32) {
        let (w, h) = (i64::from(self.width), i64::from(self.height));
        let radius = (self.kernel.len() / 2) as i64;
        for y in i64::from(first)..i64::from(last) {
            for x in 0..w {
                let (mut sxx, mut syy, mut sxy) = (0.0f32, 0.0f32, 0.0f32);
                for (k, weight) in self.kernel.iter().enumerate() {
                    let source = (mirror(y + k as i64 - radius, h) * w + x) as usize;
                    sxx += weight * self.hxx[source];
                    syy += weight * self.hyy[source];
                    sxy += weight * self.hxy[source];
                }
                let det = sxx * syy - sxy * sxy;
                let trace = sxx + syy;
                self.score[(y * w + x) as usize] = det - ORB_HARRIS_K * trace * trace;
            }
        }
    }
}

/// 🧭️ Keypoints one orientation call handles per fuel unit.
const ORIENTATIONS_PER_UNIT: usize = 8;

/// 🎯️ Radius (pixels, per level) inside which only the strongest candidate survives. FAST answers a
/// cluster of adjacent pixels around one corner; without suppression the same corner is two or
/// three keypoints, a pair matches one of them and the next pair another, and the track builder
/// sees two tracks where one point was observed — on the orbit fixture most tracks spanned a single
/// registered frame and every registration after the fifth starved.
const CANDIDATE_SUPPRESSION_RADIUS: u32 = 3;

/// 🪜️ AKAZE sublevels per octave.
const AKAZE_SUBLEVELS: u8 = 3;

/// 🎚️ Smallest scale-normalized Hessian determinant (intensities in `0..1`) counted as a blob, so flat noise is not one.
const AKAZE_MIN_RESPONSE: f32 = 1e-5;

/// 📊️ Bins of the gradient-magnitude histogram the contrast factor is read from.
const AKAZE_CONTRAST_BINS: usize = 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
enum AkazePass {
    Gradients,
    Response,
    Extrema,
    Diffuse { step: usize },
}

/// 🌀️ One octave of the AKAZE scale space computed in row bands: per sublevel the Scharr gradients, the
/// scale-normalized Hessian determinant and its local maxima, then the FED diffusion steps to the next sublevel.
/// `best` keeps the strongest maximum of any sublevel per pixel.
/// <https://en.wikipedia.org/wiki/Anisotropic_diffusion>
#[derive(semio_framework_value::RetireOwned)]
struct AkazeStream {
    current: Vec<f32>,
    next: Vec<f32>,
    gx: Vec<f32>,
    gy: Vec<f32>,
    conductivity: Vec<f32>,
    response: Vec<f32>,
    best: Vec<f32>,
    histogram: Vec<u32>,
    contrast: f32,
    taus: Vec<f32>,
    width: u32,
    height: u32,
    sublevel: u8,
    pass: AkazePass,
}

/// 🧮️ The Scharr derivative pair of `data` at `(x, y)` with mirrored borders.
fn scharr_at(data: &[f32], width: i64, height: i64, x: i64, y: i64) -> (f32, f32) {
    let p = |dx: i64, dy: i64| data[(mirror(y + dy, height) * width + mirror(x + dx, width)) as usize];
    let gx = (3.0 * (p(1, -1) - p(-1, -1)) + 10.0 * (p(1, 0) - p(-1, 0)) + 3.0 * (p(1, 1) - p(-1, 1))) / 32.0;
    let gy = (3.0 * (p(-1, 1) - p(-1, -1)) + 10.0 * (p(0, 1) - p(0, -1)) + 3.0 * (p(1, 1) - p(1, -1))) / 32.0;
    (gx, gy)
}

impl AkazeStream {
    fn new(image: &ImageGray) -> Self {
        let pixels = image.data.len();
        Self { current: image.data.clone(), next: vec![0.0; pixels], gx: vec![0.0; pixels], gy: vec![0.0; pixels], conductivity: vec![0.0; pixels], response: vec![0.0; pixels], best: vec![0.0; pixels], histogram: vec![0; AKAZE_CONTRAST_BINS], contrast: 0.0, taus: Vec::new(), width: image.width, height: image.height, sublevel: 0, pass: AkazePass::Gradients }
    }

    fn sigma(sublevel: u8) -> f32 {
        1.6 * 2f32.powf(f32::from(sublevel) / f32::from(AKAZE_SUBLEVELS))
    }

    /// ⏱️ Runs rows `[first, last)` of the current pass; `true` once every sublevel is scored.
    fn advance(&mut self, first: u32, last: u32, edge_threshold: Option<f32>) -> bool {
        let (w, h) = (i64::from(self.width), i64::from(self.height));
        let rows = i64::from(first)..i64::from(last);
        match self.pass {
            AkazePass::Gradients => {
                for y in rows {
                    for x in 0..w {
                        let index = (y * w + x) as usize;
                        let (gx, gy) = scharr_at(&self.current, w, h, x, y);
                        self.gx[index] = gx;
                        self.gy[index] = gy;
                        if self.sublevel == 0 {
                            let bin = (gx.hypot(gy) * AKAZE_CONTRAST_BINS as f32) as usize;
                            self.histogram[bin.min(AKAZE_CONTRAST_BINS - 1)] += 1;
                        }
                    }
                }
                if last == self.height {
                    if self.sublevel == 0 {
                        let goal = (self.current.len() as f32 * 0.7) as u32;
                        let mut seen = 0u32;
                        let bin = self.histogram.iter().position(|count| {
                            seen += count;
                            seen >= goal
                        });
                        self.contrast = (bin.unwrap_or(0) + 1) as f32 / AKAZE_CONTRAST_BINS as f32;
                    }
                    self.pass = AkazePass::Response;
                }
            }
            AkazePass::Response => {
                let norm = Self::sigma(self.sublevel).powi(4);
                let contrast_squared = self.contrast * self.contrast;
                for y in rows {
                    for x in 0..w {
                        let index = (y * w + x) as usize;
                        let (lxx, lxy_a) = scharr_at(&self.gx, w, h, x, y);
                        let (lxy_b, lyy) = scharr_at(&self.gy, w, h, x, y);
                        let lxy = 0.5 * (lxy_a + lxy_b);
                        self.response[index] = (lxx * lyy - lxy * lxy) * norm;
                        self.conductivity[index] = 1.0 / (1.0 + (self.gx[index] * self.gx[index] + self.gy[index] * self.gy[index]) / contrast_squared);
                    }
                }
                if last == self.height {
                    self.pass = AkazePass::Extrema;
                }
            }
            AkazePass::Extrema => {
                let margin = FAST_BORDER_MARGIN;
                for y in rows.filter(|y| *y >= margin && *y < h - margin) {
                    for x in margin..w - margin {
                        let index = (y * w + x) as usize;
                        let value = self.response[index];
                        if value <= AKAZE_MIN_RESPONSE || value <= self.best[index] {
                            continue;
                        }
                        let peak = (-1..=1).all(|dy| (-1..=1).all(|dx| self.response[((y + dy) * w + x + dx) as usize] <= value));
                        let (lxx, lxy_a) = scharr_at(&self.gx, w, h, x, y);
                        let (lxy_b, lyy) = scharr_at(&self.gy, w, h, x, y);
                        if peak && !is_edge(lxx, lyy, 0.5 * (lxy_a + lxy_b), edge_threshold) {
                            self.best[index] = value;
                        }
                    }
                }
                if last == self.height {
                    if self.sublevel + 1 == AKAZE_SUBLEVELS {
                        return true;
                    }
                    let (from, to) = (Self::sigma(self.sublevel), Self::sigma(self.sublevel + 1));
                    self.taus = fed_tau_schedule(0.5 * (to * to - from * from), AKAZE_FED_TAU_MAX);
                    self.pass = AkazePass::Diffuse { step: 0 };
                }
            }
            AkazePass::Diffuse { step } => {
                let tau = self.taus[step];
                for y in rows {
                    for x in 0..w {
                        let index = (y * w + x) as usize;
                        let (center, weight) = (self.current[index], self.conductivity[index]);
                        let flux: f32 = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                            .iter()
                            .map(|&(dx, dy): &(i64, i64)| {
                                let other = ((y + dy).clamp(0, h - 1) * w + (x + dx).clamp(0, w - 1)) as usize;
                                0.5 * (weight + self.conductivity[other]) * (self.current[other] - center)
                            })
                            .sum();
                        self.next[index] = center + tau * flux;
                    }
                }
                if last == self.height {
                    std::mem::swap(&mut self.current, &mut self.next);
                    if step + 1 == self.taus.len() {
                        self.sublevel += 1;
                        self.pass = AkazePass::Gradients;
                    } else {
                        self.pass = AkazePass::Diffuse { step: step + 1 };
                    }
                }
            }
        }
        false
    }
}

impl BoundedDetectionPreparation {
    /// 🚦️ The first scoring phase of one pyramid level under the detector's policy.
    fn scoring(&self, level: usize) -> BoundedDetectionPhase {
        match self.detector.policy {
            DetectorPolicy::Akaze => BoundedDetectionPhase::Akaze { level, row: 0 },
            DetectorPolicy::Orb | DetectorPolicy::Harris => BoundedDetectionPhase::Gradients { level, row: 0 },
        }
    }

    /// 🧭️ Detection over `levels` pyramid levels of `base` (the detector's own octave count wins), aiming at
    /// `target_count` keypoints.
    pub fn new(base: ImageGray, levels: usize, target_count: usize, detector: BoundedDetector, upright: bool) -> Self {
        let level_count = match detector.policy {
            DetectorPolicy::Harris => 1,
            DetectorPolicy::Orb | DetectorPolicy::Akaze => detector.octaves.map_or(levels, usize::from).max(1),
        };
        let pyramid = level_count > 1 && base.width > 1 && base.height > 1;
        let mut preparation = Self { detector, harris: None, akaze: None, corner_rows: Vec::new(), faint_rows: Vec::new(), upright, target_count, levels: vec![base], level_count, candidates: Vec::new(), faint: Vec::new(), keypoints: Vec::new(), phase: BoundedDetectionPhase::Level { level: 0, row: 0 } };
        if !pyramid {
            preparation.phase = preparation.scoring(0);
        }
        preparation
    }

    /// 📏️ The rows `[first, last)` of `image` with up to `halo` rows on either side, and the offset
    /// of `first` inside the copy.
    fn band(image: &ImageGray, first: u32, last: u32, halo: u32) -> (ImageGray, u32) {
        let start = first.saturating_sub(halo);
        let end = last.saturating_add(halo).min(image.height);
        let width = image.width as usize;
        let data = image.data[start as usize * width..end as usize * width].to_vec();
        (ImageGray { width: image.width, height: end - start, data }, first - start)
    }

    /// ⏱️ Advances by at most `row_budget` rows of the active level (or its band-equivalent in the
    /// selection and orientation phases); `true` once the keypoints are ready.
    pub fn advance(&mut self, row_budget: usize) -> bool {
        let rows = row_budget.max(1) as u32;
        match self.phase {
            BoundedDetectionPhase::Level { level, row } => {
                let previous = &self.levels[level];
                let next_height = previous.height.div_ceil(2);
                let next_width = previous.width.div_ceil(2);
                if self.levels.len() == level + 1 {
                    self.levels.push(ImageGray { width: next_width, height: next_height, data: Vec::with_capacity(next_width as usize * next_height as usize) });
                }
                let end = (row + rows).min(next_height);
                let previous = &self.levels[level];
                let (band, offset) = Self::band(previous, 2 * row, (2 * end).min(previous.height), LEVEL_BLUR_HALO_ROWS);
                let blurred = gaussian_blur(&band, 1.0);
                let width = blurred.width as usize;
                let interior_rows = (2 * end).min(previous.height) - 2 * row;
                let interior = ImageGray { width: blurred.width, height: interior_rows, data: blurred.data[offset as usize * width..(offset + interior_rows) as usize * width].to_vec() };
                let halved = remodeling_image::downsample_half(&interior);
                debug_assert_eq!(halved.height, end - row);
                self.levels[level + 1].data.extend_from_slice(&halved.data);
                if end == next_height {
                    let built = level + 1;
                    let last = &self.levels[built];
                    self.phase = if built + 1 < self.level_count && last.width > 1 && last.height > 1 { BoundedDetectionPhase::Level { level: built, row: 0 } } else { self.scoring(0) };
                } else {
                    self.phase = BoundedDetectionPhase::Level { level, row: end };
                }
            }
            BoundedDetectionPhase::Akaze { level, row } => {
                let image = &self.levels[level];
                let stream = self.akaze.get_or_insert_with(|| AkazeStream::new(image));
                let end = (row + rows).min(image.height);
                let finished = stream.advance(row, end, self.detector.edge_threshold);
                let row = if end == image.height { 0 } else { end };
                if finished {
                    let width = image.width as usize;
                    self.corner_rows = stream.best.chunks(width).map(|line| line.iter().enumerate().filter(|(_, &score)| score > 0.0).map(|(x, &score)| (x as u32, score)).collect()).collect();
                    self.akaze = None;
                    self.phase = BoundedDetectionPhase::Suppress { level, row: 0 };
                } else {
                    self.phase = BoundedDetectionPhase::Akaze { level, row };
                }
            }
            BoundedDetectionPhase::Gradients { level, row } => {
                let image = &self.levels[level];
                let edge_threshold = self.detector.edge_threshold;
                let stream = self.harris.get_or_insert_with(|| HarrisStream { edge_threshold, ..HarrisStream::new(image.width, image.height) });
                let end = (row + rows).min(image.height);
                stream.gradients(image, row, end);
                self.phase = if end == image.height { BoundedDetectionPhase::BlurRows { level, row: 0 } } else { BoundedDetectionPhase::Gradients { level, row: end } };
            }
            BoundedDetectionPhase::BlurRows { level, row } => {
                let height = self.levels[level].height;
                let stream = self.harris.as_mut().expect("harris stream");
                let end = (row + rows).min(height);
                stream.blur_rows(row, end);
                self.phase = if end == height { BoundedDetectionPhase::BlurColumns { level, row: 0 } } else { BoundedDetectionPhase::BlurRows { level, row: end } };
            }
            BoundedDetectionPhase::BlurColumns { level, row } => {
                let height = self.levels[level].height;
                let stream = self.harris.as_mut().expect("harris stream");
                let end = (row + rows).min(height);
                stream.blur_columns(row, end);
                self.phase = if end == height { BoundedDetectionPhase::Corners { level, row: 0 } } else { BoundedDetectionPhase::BlurColumns { level, row: end } };
            }
            BoundedDetectionPhase::Corners { level, row } => {
                let image = &self.levels[level];
                let stream = self.harris.as_ref().expect("harris stream");
                if self.corner_rows.len() != image.height as usize {
                    self.corner_rows = vec![Vec::new(); image.height as usize];
                    self.faint_rows = vec![Vec::new(); image.height as usize];
                }
                let end = (row + rows).min(image.height);
                if image.width > 2 * FAST_BORDER_MARGIN as u32 && image.height > 2 * FAST_BORDER_MARGIN as u32 {
                    let positions: Vec<(u32, u32, bool)> = match self.detector.policy {
                        DetectorPolicy::Orb => fast_corner_rows(image, row, end),
                        DetectorPolicy::Harris | DetectorPolicy::Akaze => (row..end).flat_map(|y| (0..image.width).map(move |x| (x, y, true))).collect(),
                    };
                    for (x, y, strong) in positions {
                        let score = stream.score[(y * image.width + x) as usize];
                        if score > 0.0 {
                            let rows = if strong { &mut self.corner_rows } else { &mut self.faint_rows };
                            rows[y as usize].push((x, score));
                        }
                    }
                }
                self.phase = if end == image.height { BoundedDetectionPhase::Suppress { level, row: 0 } } else { BoundedDetectionPhase::Corners { level, row: end } };
            }
            BoundedDetectionPhase::Suppress { level, row } => {
                if self.candidates.len() == level {
                    self.candidates.push(Vec::new());
                    self.faint.push(Vec::new());
                }
                let height = self.levels[level].height;
                let end = (row + rows).min(height);
                let (halo_first, halo_last) = (row.saturating_sub(CORNER_HALO_ROWS), end.saturating_add(CORNER_HALO_ROWS).min(height));
                let width = self.levels[level].width as usize;
                let grid_rows = (halo_last - halo_first) as usize;
                let scored = |corner_rows: &[Vec<(u32, f32)>]| {
                    let mut grid = vec![0.0f32; grid_rows * width];
                    for y in halo_first..halo_last {
                        for &(x, score) in corner_rows.get(y as usize).into_iter().flatten() {
                            grid[(y - halo_first) as usize * width + x as usize] = score;
                        }
                    }
                    grid
                };
                let grid = scored(&self.corner_rows);
                let faint_grid = scored(&self.faint_rows);
                let radius = CANDIDATE_SUPPRESSION_RADIUS as i64;
                let is_edge = |x: u32, y: u32| self.harris.as_ref().is_some_and(|stream| stream.is_edge_at(x, y));
                let peak = |x: u32, y: u32, score: f32, grids: &[&[f32]]| {
                    (-radius..=radius).all(|dy| {
                        let gy = i64::from(y - halo_first) + dy;
                        gy < 0
                            || gy >= grid_rows as i64
                            || (-radius..=radius).all(|dx| {
                                let gx = i64::from(x) + dx;
                                gx < 0 || gx >= width as i64 || (dx == 0 && dy == 0) || grids.iter().all(|grid| {
                                    let other = grid[gy as usize * width + gx as usize];
                                    !(other > score || (other == score && (dy < 0 || (dy == 0 && dx < 0))))
                                })
                            })
                    })
                };
                let (mut found, mut found_faint): (Vec<(u32, u32, f32)>, Vec<(u32, u32, f32)>) = (Vec::new(), Vec::new());
                for y in row..end {
                    for &(x, score) in self.corner_rows.get(y as usize).into_iter().flatten() {
                        if peak(x, y, score, &[&grid]) && !is_edge(x, y) {
                            found.push((x, y, score));
                        }
                    }
                    for &(x, score) in self.faint_rows.get(y as usize).into_iter().flatten() {
                        if peak(x, y, score, &[&grid, &faint_grid]) && !is_edge(x, y) {
                            found_faint.push((x, y, score));
                        }
                    }
                }
                self.candidates[level].extend(found);
                self.faint[level].extend(found_faint);
                if end == height {
                    self.harris = None;
                    self.corner_rows = Vec::new();
                    self.faint_rows = Vec::new();
                    self.phase = if level + 1 < self.levels.len() && self.detector.policy != DetectorPolicy::Harris { self.scoring(level + 1) } else { BoundedDetectionPhase::Select };
                } else {
                    self.phase = BoundedDetectionPhase::Suppress { level, row: end };
                }
            }
            BoundedDetectionPhase::Select => {
                let candidates = std::mem::take(&mut self.candidates);
                let faint = std::mem::take(&mut self.faint);
                let sizes: Vec<(u32, u32)> = self.levels.iter().map(|level| (level.width, level.height)).collect();
                self.keypoints.extend(share_corners(&candidates, &faint, &sizes, self.target_count, self.detector.policy).into_iter().map(|(octave, (x, y, response))| Keypoint { x: x as f32, y: y as f32, octave, angle: 0.0, response }));
                self.phase = if self.upright { BoundedDetectionPhase::Done } else { BoundedDetectionPhase::Orient { cursor: 0 } };
            }
            BoundedDetectionPhase::Orient { cursor } => {
                let end = cursor.saturating_add(row_budget.max(1) * ORIENTATIONS_PER_UNIT).min(self.keypoints.len());
                for keypoint in &mut self.keypoints[cursor..end] {
                    let level = &self.levels[usize::from(keypoint.octave)];
                    keypoint.angle = intensity_centroid_angle(level, keypoint.x, keypoint.y, ORB_CENTROID_RADIUS);
                }
                self.phase = if end == self.keypoints.len() { BoundedDetectionPhase::Done } else { BoundedDetectionPhase::Orient { cursor: end } };
            }
            BoundedDetectionPhase::Done => {}
        }
        self.phase == BoundedDetectionPhase::Done
    }

    /// 🧭️ The phase the next call works on, for the worker-law tests' diagnostics.
    pub fn phase_label(&self) -> String {
        format!("{:?}", self.phase)
    }

    /// 🧭️ The pyramid the keypoints live in and the keypoints, once [`Self::advance`] answered `true`.
    pub fn finish(self) -> (Pyramid, Vec<Keypoint>) {
        (Pyramid { levels: self.levels, scale: 0.5 }, self.keypoints)
    }
}
// #endregion 🔖️Detect
