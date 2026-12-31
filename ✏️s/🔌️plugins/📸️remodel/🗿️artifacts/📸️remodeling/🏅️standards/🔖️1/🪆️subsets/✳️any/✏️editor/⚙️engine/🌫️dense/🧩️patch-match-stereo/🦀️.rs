//! 🧩️ Multi-view stereo of the dense reconstruction: PatchMatch, the plane sweep and the depth filters. See [`super`].

use super::*;

#[path = "🧮️window-warp/🦀️.rs"]
mod window_warp;
use window_warp::{sample_scalar, sample_window, BrownLens, Cast, Raster};

#[cfg(test)]
#[path = "../🧪️tests/🔀️motion-basis.rs"]
mod motion_basis_tests;

#[cfg(test)]
#[path = "../🧪️tests/🔬️neighbors.rs"]
mod neighbor_tests;

// #region 🔖️PatchMatch
/// 🎲️ SplitMix64 seeded pseudo-random generator. This crate has no dependency on a shared RNG
/// crate, so a tiny, deterministic, allocation-free generator is hand-rolled here purely to drive
/// PatchMatch's random plane initialization and per-iteration perturbation.
/// <https://prng.di.unimi.it/splitmix64.c>
struct SplitMix64(u64);

impl SplitMix64 {
    #[inline]
    pub(super) fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// 🎲️ Uniform value in `[0, 1)`.
    fn next_unit(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    /// 🎲️ Uniform value in `[lo, hi)`.
    fn next_range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.next_unit()
    }
}

/// 🌍️ A local plane hypothesis expressed in the reference camera's frame: a point the plane passes
/// through plus its (not necessarily unit) normal.
pub(super) struct Plane {
    point: [f64; 3],
    pub(super) normal: [f64; 3],
}

/// 📏️ Largest radius of a matching window.
const PATCH_MATCH_MAX_RADIUS: i32 = 4;
const PATCH_MATCH_MAX_SAMPLES: usize = ((2 * PATCH_MATCH_MAX_RADIUS + 1) * (2 * PATCH_MATCH_MAX_RADIUS + 1)) as usize;
/// 👯️ A neighbour's hypothesis within this relative depth and normal cosine of the pixel's own is not scored again.
const PATCH_MATCH_SAME_DEPTH: f32 = 0.002;
const PATCH_MATCH_SAME_NORMAL: f32 = 0.995;
/// 🔝️ Source views one cost ranks.
const PATCH_MATCH_MAX_SOURCES: usize = 64;
/// 🔝️ The score no source view can exceed: ZNCC with its rounding.
const PATCH_MATCH_SCORE_MAX: f32 = 1.001;

/// 🕸️ A window of this radius, the one a document asks for unless told otherwise, takes every second pixel in a
/// checkerboard: the same extent for half the samples.
const PATCH_MATCH_SPARSE_RADIUS: i32 = 3;

/// 🕸️ The `(dx, dy)` offsets of a matching window of `radius`.
#[inline]
pub fn window_offsets(radius: i32) -> impl Iterator<Item = (i32, i32)> + Clone {
    let sparse = radius == PATCH_MATCH_SPARSE_RADIUS;
    (-radius..=radius).flat_map(move |dy| (-radius..=radius).map(move |dx| (dx, dy))).filter(move |(dx, dy)| !sparse || (dx + dy) % 2 == 0)
}

/// 🔦️ Normalised ray `(x, y)` of every reference pixel and of the window margin around the image, so
/// the lens is inverted once per pixel instead of once per sample of every hypothesis.
#[derive(Default, semio_framework_value::RetireOwned)]
pub(super) struct RayTable {
    width: u32,
    height: u32,
    rays: Vec<[f32; 2]>,
}

impl RayTable {
    pub(super) fn new(width: u32, height: u32) -> Self {
        let (width, height) = (width + 2 * PATCH_MATCH_MAX_RADIUS as u32, height + 2 * PATCH_MATCH_MAX_RADIUS as u32);
        Self { width, height, rays: Vec::with_capacity(width as usize * height as usize) }
    }

    /// 🔦️ Inverts the lens for at most `budget` further pixels; `true` once the table is complete.
    #[inline]
    pub(super) fn extend(&mut self, intr: &remodeling_camera::Intrinsics, budget: usize) -> bool {
        let total = self.width as usize * self.height as usize;
        for index in self.rays.len()..self.rays.len().saturating_add(budget).min(total) {
            let x = (index % self.width as usize) as i64 - i64::from(PATCH_MATCH_MAX_RADIUS);
            let y = (index / self.width as usize) as i64 - i64::from(PATCH_MATCH_MAX_RADIUS);
            let ray = intr.unproject_ray([x as f64, y as f64]);
            self.rays.push([ray[0] as f32, ray[1] as f32]);
        }
        self.rays.len() == total
    }

    fn index(&self, x: i64, y: i64) -> isize {
        let margin = i64::from(PATCH_MATCH_MAX_RADIUS);
        ((y + margin) * i64::from(self.width) + x + margin) as isize
    }

    fn ray(&self, x: i64, y: i64) -> [f64; 3] {
        let ray = self.rays[self.index(x, y) as usize];
        [f64::from(ray[0]), f64::from(ray[1]), 1.0]
    }
}

/// 🔀️ The rigid motion from the reference camera's frame into one source camera's frame.
struct SourceMotion {
    columns: [[f64; 3]; 3],
    translation: [f64; 3],
}

impl SourceMotion {
    fn from_world_basis(basis: &[[f64; 3]; 4], source: &remodeling_camera::CameraPose) -> Self {
        let translation = source.0.act(basis[0]);
        let columns = std::array::from_fn(|axis| {
            let end = source.0.act(basis[axis + 1]);
            std::array::from_fn(|row| end[row] - translation[row])
        });
        Self { columns, translation }
    }

}

/// 🕸️ The window of one matching radius: its offsets and the same offsets as steps through the ray table.
struct Stencil {
    len: usize,
    offsets: [(i32, i32); PATCH_MATCH_MAX_SAMPLES],
    steps: [isize; PATCH_MATCH_MAX_SAMPLES],
}

impl Stencil {
    fn new(radius: i32, rays: &RayTable) -> Self {
        let mut stencil = Self { len: 0, offsets: [(0, 0); PATCH_MATCH_MAX_SAMPLES], steps: [0; PATCH_MATCH_MAX_SAMPLES] };
        for (dx, dy) in window_offsets(radius) {
            stencil.offsets[stencil.len] = (dx, dy);
            stencil.steps[stencil.len] = dy as isize * rays.width as isize + dx as isize;
            stencil.len += 1;
        }
        stencil
    }
}

/// 📐️ Reference-view context of the plane-induced warps.
pub(super) struct RefContext<'a> {
    img: &'a remodeling_image::ImageGray,
    rays: &'a RayTable,
    stencil: Stencil,
    motions: Vec<SourceMotion>,
}

impl<'a> RefContext<'a> {
    pub(super) fn new(img: &'a remodeling_image::ImageGray, rays: &'a RayTable, ref_pose: &remodeling_camera::CameraPose, src_views: &[(remodeling_image::ImageGray, remodeling_camera::CameraPose, remodeling_camera::Intrinsics)], radius: i32) -> Self {
        let stencil = Stencil::new(radius, rays);
        if src_views.is_empty() {
            return Self { img, rays, stencil, motions: Vec::new() };
        }
        let to_world = ref_pose.0.inverse();
        let basis = [
            to_world.act([0.0; 3]),
            to_world.act([1.0, 0.0, 0.0]),
            to_world.act([0.0, 1.0, 0.0]),
            to_world.act([0.0, 0.0, 1.0]),
        ];
        let motions = src_views.iter().take(PATCH_MATCH_MAX_SOURCES)
            .map(|(_, pose, _)| SourceMotion::from_world_basis(&basis, pose)).collect();
        Self { img, rays, stencil, motions }
    }
}

/// 🧩️ One window's samples about their mean, with their summed squares.
pub(super) struct Window {
    deviations: [f32; PATCH_MATCH_MAX_SAMPLES],
    len: usize,
    variance: f32,
}

impl Window {
    fn about_mean(mut values: [f32; PATCH_MATCH_MAX_SAMPLES], len: usize) -> Self {
        let mean = values[..len].iter().sum::<f32>() / len as f32;
        let mut variance = 0.0f32;
        for value in &mut values[..len] {
            *value -= mean;
            variance += *value * *value;
        }
        Self { deviations: values, len, variance }
    }

    /// 🎯️ [`remodeling_image::zncc`] of two windows of one size.
    fn zncc(&self, other: &Self) -> f32 {
        const MIN_PIXEL_VARIANCE: f32 = 1e-6;
        let floor = MIN_PIXEL_VARIANCE * self.len as f32;
        if self.variance < floor || other.variance < floor {
            return 0.0;
        }
        let numerator = self.deviations[..self.len].iter().zip(&other.deviations[..other.len]).fold(0.0f32, |sum, (a, b)| sum + a * b);
        numerator / (self.variance * other.variance).sqrt()
    }
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// 🌍️ The per-pixel plane induced by a depth/normal hypothesis at `center`: the plane passes
/// through the reference camera-frame point at that depth along the pixel's ray.
fn plane_from_depth_normal(rays: &RayTable, center: (u32, u32), depth: f32, normal: [f32; 3]) -> Plane {
    let center_ray = rays.ray(i64::from(center.0), i64::from(center.1));
    let d = f64::from(depth);
    let point = [center_ray[0] * d, center_ray[1] * d, center_ray[2] * d];
    let normal = [f64::from(normal[0]), f64::from(normal[1]), f64::from(normal[2])];
    Plane { point, normal }
}

/// 🔀️ How one hypothesis carries a reference ray into one source view: the plane-induced homography `offset R + t nᵀ`,
/// signed so that the third row is positive in front of the camera.
enum Warp<'a> {
    /// 📐️ A source lens without distortion: the calibration is part of the matrix.
    Pinhole([[f64; 3]; 3]),
    /// 🔎️ Any other lens: the matrix yields the normalised point, which the lens projects.
    Lens([[f64; 3]; 3], &'a remodeling_camera::Intrinsics),
}

impl<'a> Warp<'a> {
    fn new(motion: &SourceMotion, intr: &'a remodeling_camera::Intrinsics, plane: &Plane, offset: f64) -> Self {
        let sign = if offset < 0.0 { -1.0 } else { 1.0 };
        let moved: [[f64; 3]; 3] = std::array::from_fn(|row| std::array::from_fn(|column| sign * (offset * motion.columns[column][row] + motion.translation[row] * plane.normal[column])));
        if !matches!(intr.distortion, remodeling_camera::Distortion::None) {
            return Self::Lens(moved, intr);
        }
        Self::Pinhole([
            std::array::from_fn(|column| intr.fx * moved[0][column] + intr.skew * moved[1][column] + intr.cx * moved[2][column]),
            std::array::from_fn(|column| intr.fy * moved[1][column] + intr.cy * moved[2][column]),
            moved[2],
        ])
    }
}

/// 🧩️ Warps the reference window centered at `center` into one source view under `plane`, sampling
/// bilinearly; `None` as soon as any offset fails to warp (behind the camera, parallel to the ray,
/// or projects behind the source camera).
fn warp_patch_to_src(ref_ctx: &RefContext<'_>, motion: &SourceMotion, src_view: &(remodeling_image::ImageGray, remodeling_camera::CameraPose, remodeling_camera::Intrinsics), center: (u32, u32), plane: &Plane) -> Option<Window> {
    let (src_img, _, src_intr) = src_view;
    let offset = dot3(plane.normal, plane.point);
    let (rows, lens) = match Warp::new(motion, src_intr, plane, offset) {
        Warp::Pinhole(rows) => (rows, None),
        Warp::Lens(rows, intr) => (rows, Some(intr)),
    };
    let cast = Cast {
        rays: &ref_ctx.rays.rays,
        steps: &ref_ctx.stencil.steps[..ref_ctx.stencil.len],
        center: ref_ctx.rays.index(i64::from(center.0), i64::from(center.1)),
        normal: plane.normal.map(|value| value as f32),
        offset: offset as f32,
        rows: rows.map(|row| row.map(|value| value as f32)),
    };
    let image = Raster { data: &src_img.data, width: src_img.width, height: src_img.height };
    let mut values = [0.0f32; PATCH_MATCH_MAX_SAMPLES];
    let samples = &mut values[..ref_ctx.stencil.len];
    match lens {
        None => sample_window(&cast, image, samples, None)?,
        Some(intr) => match intr.distortion {
            remodeling_camera::Distortion::BrownConrady { k1, k2, k3, p1, p2 } => {
                let [fx, fy, cx, cy, skew, k1, k2, k3, p1, p2] = [intr.fx, intr.fy, intr.cx, intr.cy, intr.skew, k1, k2, k3, p1, p2].map(|value| value as f32);
                sample_window(&cast, image, samples, Some(&BrownLens { fx, fy, cx, cy, skew, k1, k2, k3, p1, p2 }))?
            }
            _ => sample_scalar(&cast, image, samples, |x, y| intr.project([f64::from(x), f64::from(y), 1.0]).map(|pixel| [pixel[0] as f32, pixel[1] as f32]))?,
        },
    }
    Some(Window::about_mean(values, ref_ctx.stencil.len))
}

/// 🪟️ The reference window centered at `center`.
pub(super) fn reference_window(ref_ctx: &RefContext<'_>, center: (u32, u32)) -> Window {
    let img = ref_ctx.img;
    let mut values = [0.0f32; PATCH_MATCH_MAX_SAMPLES];
    let (right, bottom) = (i64::from(img.width) - 1, i64::from(img.height) - 1);
    for (value, &(dx, dy)) in values.iter_mut().zip(&ref_ctx.stencil.offsets[..ref_ctx.stencil.len]) {
        let x = (i64::from(center.0) + i64::from(dx)).clamp(0, right);
        let y = (i64::from(center.1) + i64::from(dy)).clamp(0, bottom);
        *value = img.data[(y * (right + 1) + x) as usize];
    }
    Window::about_mean(values, ref_ctx.stencil.len)
}

/// 🔝️ The highest aggregated score still reachable: the mean of the `best_k` largest of the `scores` so far, ordered from
/// best to worst, and `open` further views each scoring [`PATCH_MATCH_SCORE_MAX`].
pub(super) fn reachable_score(scores: &[f32], open: usize, best_k: usize) -> f32 {
    let take = best_k.max(1).min(scores.len() + open);
    let unseen = open.min(take);
    (std::iter::repeat_n(PATCH_MATCH_SCORE_MAX, unseen).sum::<f32>() + scores[..take - unseen].iter().sum::<f32>()) / take as f32
}

/// 🎯️ Average ZNCC over the `best_k` lowest-cost (highest-ZNCC) source views' warps under `plane`;
/// source views for which the warp fails are skipped before ranking. `best_k` is clamped to the
/// number of views that produced a valid warp, so `usize::MAX` means "use every valid view" (the
/// [`PlaneSweep`](self) fast path's all-views aggregation). Gipuma-style multi-view PatchMatch keeps
/// only the strongest-agreeing subset per pixel rather than averaging in occluded/low-texture source
/// views that would otherwise drag the score down. `-1.0` (the worst possible ZNCC) when no source
/// view produced a valid warp. A hypothesis that cannot exceed `floor` however the remaining views score is given up, answering
/// a bound that does not exceed it.
fn patch_zncc_cost(ref_ctx: &RefContext<'_>, reference: &Window, src_views: &[(remodeling_image::ImageGray, remodeling_camera::CameraPose, remodeling_camera::Intrinsics)], center: (u32, u32), plane: &Plane, best_k: usize, floor: f32) -> f32 {
    let mut scores = [0.0f32; PATCH_MATCH_MAX_SOURCES];
    let mut count = 0;
    let views = src_views.len().min(ref_ctx.motions.len());
    for (index, (src_view, motion)) in src_views.iter().zip(&ref_ctx.motions).enumerate() {
        if let Some(window) = warp_patch_to_src(ref_ctx, motion, src_view, center, plane) {
            let score = reference.zncc(&window);
            let at = scores[..count].partition_point(|other| other.total_cmp(&score).is_ge());
            scores.copy_within(at..count, at + 1);
            scores[at] = score;
            count += 1;
        }
        let open = views - index - 1;
        if count > 0 && open > 0 && floor > f32::NEG_INFINITY {
            let bound = reachable_score(&scores[..count], open, best_k);
            if bound <= floor {
                return bound;
            }
        }
    }
    if count == 0 {
        return -1.0;
    }
    reachable_score(&scores[..count], 0, best_k)
}

/// 🎯️ [`patch_zncc_cost`] for a per-pixel depth/normal hypothesis, via [`plane_from_depth_normal`].
pub(super) fn multi_view_cost(ref_ctx: &RefContext<'_>, reference: &Window, src_views: &[(remodeling_image::ImageGray, remodeling_camera::CameraPose, remodeling_camera::Intrinsics)], center: (u32, u32), depth: f32, normal: [f32; 3], best_k: usize, floor: f32) -> f32 {
    let plane = plane_from_depth_normal(ref_ctx.rays, center, depth, normal);
    patch_zncc_cost(ref_ctx, reference, src_views, center, &plane, best_k, floor)
}

/// 🧭️ Random unit normal in the hemisphere facing the reference camera (`z < 0`, since camera-frame
/// points in front of the camera have `z > 0`).
fn random_hemisphere_normal(rng: &mut SplitMix64) -> [f32; 3] {
    loop {
        let x = rng.next_range(-1.0, 1.0);
        let y = rng.next_range(-1.0, 1.0);
        let z = rng.next_range(-1.0, -0.2);
        let len = (x * x + y * y + z * z).sqrt();
        if len > 1e-6 {
            return [x / len, y / len, z / len];
        }
    }
}

/// 🧭️ Small random perturbation of a unit normal, renormalized and re-clamped to face the camera.
fn perturb_normal(rng: &mut SplitMix64, n: [f32; 3], magnitude: f32) -> [f32; 3] {
    let perturbed = [n[0] + rng.next_range(-magnitude, magnitude), n[1] + rng.next_range(-magnitude, magnitude), (n[2] + rng.next_range(-magnitude, magnitude)).min(-0.05)];
    let len = (perturbed[0] * perturbed[0] + perturbed[1] * perturbed[1] + perturbed[2] * perturbed[2]).sqrt();
    if len < 1e-6 {
        return n;
    }
    [perturbed[0] / len, perturbed[1] / len, perturbed[2] / len]
}

/// 🧭️ 4-connected in-bounds neighbors of `(x, y)`.
fn neighbor_offsets(x: u32, y: u32, width: u32, height: u32) -> impl Iterator<Item = (u32, u32)> {
    [
        x.checked_sub(1).map(|left| (left, y)),
        x.checked_add(1).filter(|&right| right < width).map(|right| (right, y)),
        y.checked_sub(1).map(|above| (x, above)),
        y.checked_add(1).filter(|&below| below < height).map(|below| (x, below)),
    ].into_iter().flatten()
}

/// ⚙️ Tuning knobs for [`patchmatch_mvs`].
#[derive(Clone, Copy, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub struct PatchMatchConfig {
    pub window_radius: i32,
    pub iterations: u32,
    pub depth_min: f32,
    pub depth_max: f32,
    pub seed: u64,
    /// 🔝️ Number of lowest-cost (highest-ZNCC) source views aggregated per pixel, per
    /// [`patch_zncc_cost`]; clamped to however many views produced a valid warp at that pixel.
    pub best_k: usize,
    /// 🚧️ Confidence a published pixel must exceed, or `None` to publish every pixel a source view
    /// warped into. Confidence is the aggregated ZNCC rescaled to `[0, 1]`, so `0.5` is ZNCC `0`:
    /// exactly the score of a textureless patch (zero variance), which carries no depth evidence
    /// yet otherwise publishes whatever hypothesis it was initialised with — a flat background
    /// then fuses into the surface as a shell around the object.
    pub confidence_floor: Option<f32>,
}

impl Default for PatchMatchConfig {
    #[inline]
    fn default() -> Self {
        Self { window_radius: 3, iterations: 4, depth_min: 0.1, depth_max: 100.0, seed: 0x5EED_1234_ABCD_EF01, best_k: 3, confidence_floor: None }
    }
}

/// 🌫️ Sequential Gipuma-style PatchMatch multi-view stereo: every reference pixel carries a plane
/// hypothesis (depth + normal), initialized randomly within `[depth_min, depth_max]` via a seeded
/// [`SplitMix64`], then refined over `cfg.iterations` red/black checkerboard passes. Each pass
/// propagates a pixel's 4-connected neighbor hypotheses when they score a higher `cfg.best_k`-view
/// aggregated ZNCC (via [`plane_from_depth_normal`]'s induced warp into the strongest-agreeing
/// `cfg.best_k` source views, per [`patch_zncc_cost`]), then tries one randomly perturbed hypothesis
/// with a search radius that shrinks geometrically with the iteration index. Confidence is the ZNCC
/// cost rescaled from `[-1, 1]` to `[0, 1]`; pixels for which no source view ever produced a valid
/// warp are left at the invalid sentinel.
pub fn patchmatch_mvs(
    ref_img: &remodeling_image::ImageGray,
    ref_cam: &(remodeling_camera::CameraPose, remodeling_camera::Intrinsics),
    src_views: &[(remodeling_image::ImageGray, remodeling_camera::CameraPose, remodeling_camera::Intrinsics)],
    cfg: &PatchMatchConfig,
) -> DepthMap {
    let (width, height) = (ref_img.width, ref_img.height);
    let mut out = DepthMap::new(width, height);
    if width == 0 || height == 0 || src_views.is_empty() {
        return out;
    }
    let mut rays = RayTable::new(width, height);
    rays.extend(&ref_cam.1, usize::MAX);
    let ref_ctx = RefContext::new(ref_img, &rays, &ref_cam.0, src_views, cfg.window_radius.clamp(1, PATCH_MATCH_MAX_RADIUS));
    let n = (width as usize) * (height as usize);
    let mut depths = vec![0.0f32; n];
    let mut normals = vec![[0.0f32, 0.0, -1.0]; n];
    let mut costs = vec![-1.0f32; n];

    for y in 0..height {
        for x in 0..width {
            let i = depthmap_index(width, x, y);
            let mut rng = SplitMix64::new(cfg.seed ^ (u64::from(i as u32)).wrapping_mul(0x9E37_79B9_7F4A_7C15));
            let d = rng.next_range(cfg.depth_min, cfg.depth_max);
            let n_hat = random_hemisphere_normal(&mut rng);
            let c = multi_view_cost(&ref_ctx, &reference_window(&ref_ctx, (x, y)), src_views, (x, y), d, n_hat, cfg.best_k, f32::NEG_INFINITY);
            depths[i] = d;
            normals[i] = n_hat;
            costs[i] = c;
        }
    }

    for iter in 0..cfg.iterations {
        for parity in 0..2u32 {
            for y in 0..height {
                for x in 0..width {
                    if (x + y) % 2 != parity {
                        continue;
                    }
                    let i = depthmap_index(width, x, y);
                    let mut best_depth = depths[i];
                    let mut best_normal = normals[i];
                    let mut best_cost = costs[i];
                    let reference = reference_window(&ref_ctx, (x, y));
                    for (nx, ny) in neighbor_offsets(x, y, width, height) {
                        let ni = depthmap_index(width, nx, ny);
                        let cost = multi_view_cost(&ref_ctx, &reference, src_views, (x, y), depths[ni], normals[ni], cfg.best_k, best_cost);
                        if cost > best_cost {
                            best_cost = cost;
                            best_depth = depths[ni];
                            best_normal = normals[ni];
                        }
                    }
                    let mut rng = SplitMix64::new(cfg.seed ^ (u64::from(iter) + 1).wrapping_mul(0xD1B5_4A32_9E37_79B9) ^ u64::from(i as u32));
                    let shrink = 0.5f32.powi(iter as i32);
                    let depth_span = (cfg.depth_max - cfg.depth_min).max(1e-6) * 0.5 * shrink;
                    let cand_depth = (best_depth + rng.next_range(-depth_span, depth_span)).clamp(cfg.depth_min, cfg.depth_max);
                    let cand_normal = perturb_normal(&mut rng, best_normal, 0.3 * shrink);
                    let cand_cost = multi_view_cost(&ref_ctx, &reference, src_views, (x, y), cand_depth, cand_normal, cfg.best_k, best_cost);
                    if cand_cost > best_cost {
                        best_cost = cand_cost;
                        best_depth = cand_depth;
                        best_normal = cand_normal;
                    }
                    depths[i] = best_depth;
                    normals[i] = best_normal;
                    costs[i] = best_cost;
                }
            }
        }
    }

    for y in 0..height {
        for x in 0..width {
            let i = depthmap_index(width, x, y);
            if costs[i] > -1.0 && publishes(costs[i], cfg.confidence_floor) {
                out.depth[i] = depths[i];
                out.normal[i] = pack_normal(normals[i]);
                out.confidence[i] = pack_confidence((costs[i] + 1.0) * 0.5);
            }
        }
    }
    out
}

/// 🚧️ Whether a pixel whose aggregated ZNCC is `cost` clears [`PatchMatchConfig::confidence_floor`].
fn publishes(cost: f32, confidence_floor: Option<f32>) -> bool {
    confidence_floor.is_none_or(|floor| ((cost + 1.0) * 0.5).clamp(0.0, 1.0) > floor)
}

/// 🧭️ Fuel-bounded phases for the production PatchMatch path.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum PatchMatchPhase {
    Allocate,
    Initialize,
    Propagate,
    Publish,
    Done,
}

/// 🌫️ Owned PatchMatch checkpoint. Each advance touches at most `pixel_budget` hypotheses; image
/// buffers are filled incrementally and the completed map is moved out without a terminal copy.
/// ⏱️ Pixels one `pixel_budget` unit covers in the phases that evaluate no matching cost
/// (buffer growth, publication): a plain per-pixel copy is thousands of times cheaper than one
/// multi-view ZNCC evaluation, so charging both one unit per pixel made the cheap phases dominate a
/// run's step count.
pub const PATCH_MATCH_BULK_PIXELS_PER_UNIT: usize = 4_096;

#[derive(semio_framework_value::RetireOwned)]
pub struct PatchMatchPreparation {
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) phase: PatchMatchPhase,
    cursor: usize,
    iteration: u32,
    parity: u32,
    pub(super) depths: Vec<f32>,
    pub(super) normals: Vec<[f32; 3]>,
    pub(super) costs: Vec<f32>,
    pub(super) output: DepthMap,
    pub(super) rays: RayTable,
    full: (u32, u32),
    coarse: Option<CoarseLevel>,
    seeds: Option<Seeds>,
}

/// 🌱️ The hypotheses of the half-size level, which the full size starts from.
#[derive(semio_framework_value::RetireOwned)]
struct Seeds {
    width: u32,
    height: u32,
    depths: Vec<f32>,
    normals: Vec<[f32; 3]>,
}

/// 🔍️ The views at half size, where hypotheses spread at a quarter of the cost before the full size refines them.
#[derive(semio_framework_value::RetireOwned)]
struct CoarseLevel {
    reference: remodeling_image::ImageGray,
    camera: (remodeling_camera::CameraPose, remodeling_camera::Intrinsics),
    sources: Vec<(remodeling_image::ImageGray, remodeling_camera::CameraPose, remodeling_camera::Intrinsics)>,
}

/// 🤏️ Smallest side of a view that still gets a half-size level: below it the half size keeps too little texture to seed the full one.
const PATCH_MATCH_COARSE_MIN_SIDE: u32 = 384;

fn halved_intrinsics(intr: remodeling_camera::Intrinsics) -> remodeling_camera::Intrinsics {
    remodeling_camera::Intrinsics { fx: intr.fx * 0.5, fy: intr.fy * 0.5, cx: (intr.cx + 0.5) * 0.5 - 0.5, cy: (intr.cy + 0.5) * 0.5 - 0.5, skew: intr.skew * 0.5, distortion: intr.distortion }
}

/// 🟰️ Appends at most `budget` further pixels of the 2×2 block average of `full`; `true` once `half` is complete.
fn extend_half(full: &remodeling_image::ImageGray, half: &mut remodeling_image::ImageGray, budget: &mut usize) -> bool {
    let total = half.width as usize * half.height as usize;
    let end = half.data.len().saturating_add(*budget).min(total);
    *budget -= end - half.data.len();
    for index in half.data.len()..end {
        let (x, y) = (index % half.width as usize * 2, index / half.width as usize * 2);
        let row = full.width as usize;
        half.data.push(0.25 * (full.data[y * row + x] + full.data[y * row + x + 1] + full.data[(y + 1) * row + x] + full.data[(y + 1) * row + x + 1]));
    }
    end == total
}

/// 🔬️ Refinement of a view seeded from its half-size level: propagation passes, halvings of the search span
/// already behind the first pass, and random hypotheses per pixel and pass, each a quarter as far as the one before.
const PATCH_MATCH_REFINE_ITERATIONS: u32 = 1;
const PATCH_MATCH_REFINE_SHIFT: i32 = 4;
const PATCH_MATCH_REFINE_SAMPLES: u32 = 2;

/// 🔦️ Lens inversions one `pixel_budget` unit of [`PatchMatchPreparation`] covers.
const PATCH_MATCH_RAYS_PER_UNIT: usize = 256;

impl PatchMatchPreparation {
    pub fn new(width: u32, height: u32) -> Self {
        let pixels = width as usize * height as usize;
        Self {
            width,
            height,
            phase: PatchMatchPhase::Allocate,
            cursor: 0,
            iteration: 0,
            parity: 0,
            depths: Vec::with_capacity(pixels),
            normals: Vec::with_capacity(pixels),
            costs: Vec::with_capacity(pixels),
            output: DepthMap { width, height, depth: Vec::with_capacity(pixels), normal: Vec::with_capacity(pixels), confidence: Vec::with_capacity(pixels) },
            rays: RayTable::new(width, height),
            full: (width, height),
            coarse: None,
            seeds: None,
        }
    }

    fn enter(&mut self, width: u32, height: u32) {
        (self.width, self.height, self.cursor, self.iteration, self.parity) = (width, height, 0, 0, 0);
        self.rays = RayTable::new(width, height);
        self.phase = PatchMatchPhase::Allocate;
    }

    #[inline]
    pub fn phase(&self) -> PatchMatchPhase {
        self.phase
    }

    /// 🔍️ Whether this view starts at half size.
    fn two_levels(&self, iterations: u32) -> bool {
        iterations > 0 && self.full.0.min(self.full.1) >= PATCH_MATCH_COARSE_MIN_SIDE
    }

    /// ⏳️ `(done, total)` hypothesis passes over the pixels of both levels: per level the initialisation and two half sweeps per iteration.
    pub fn progress(&self, iterations: u32) -> (u64, u64) {
        let passes = |width: u32, height: u32, iterations: u32| u64::from(width) * u64::from(height) * (1 + 2 * u64::from(iterations));
        let (before, after) = match (self.two_levels(iterations), self.seeds.is_some()) {
            (false, _) => (0, 0),
            (true, false) => (0, passes(self.full.0, self.full.1, PATCH_MATCH_REFINE_ITERATIONS)),
            (true, true) => (passes(self.full.0 / 2, self.full.1 / 2, iterations), 0),
        };
        let own = match (self.two_levels(iterations), self.seeds.is_some()) {
            (false, _) => passes(self.full.0, self.full.1, iterations),
            (true, false) => passes(self.full.0 / 2, self.full.1 / 2, iterations),
            (true, true) => passes(self.full.0, self.full.1, PATCH_MATCH_REFINE_ITERATIONS),
        };
        let pixels = u64::from(self.width) * u64::from(self.height);
        let done = match self.phase {
            PatchMatchPhase::Allocate => 0,
            PatchMatchPhase::Initialize => self.cursor as u64,
            PatchMatchPhase::Propagate => pixels * (1 + 2 * u64::from(self.iteration) + u64::from(self.parity)) + self.cursor as u64,
            PatchMatchPhase::Publish | PatchMatchPhase::Done => own,
        };
        (before + done, before + own + after)
    }

    /// 🧮️ Retained heap bytes of this checkpoint: the three hypothesis buffers plus the output map.
    #[inline]
    pub fn retained_bytes(&self) -> usize {
        self.depths.capacity() * size_of::<f32>()
            + self.normals.capacity() * size_of::<[f32; 3]>()
            + self.costs.capacity() * size_of::<f32>()
            + self.output.depth.capacity() * size_of::<f32>()
            + self.output.normal.capacity() * size_of::<PackedNormal>()
            + self.output.confidence.capacity() * size_of::<u8>()
            + self.rays.rays.capacity() * size_of::<[f32; 2]>()
            + self.coarse.as_ref().map_or(0, |level| (level.reference.data.capacity() + level.sources.iter().map(|source| source.0.data.capacity()).sum::<usize>()) * size_of::<f32>())
            + self.seeds.as_ref().map_or(0, |seeds| seeds.depths.capacity() * size_of::<f32>() + seeds.normals.capacity() * size_of::<[f32; 3]>())
    }

    pub fn advance(
        &mut self,
        ref_img: &remodeling_image::ImageGray,
        ref_cam: &(remodeling_camera::CameraPose, remodeling_camera::Intrinsics),
        src_views: &[(remodeling_image::ImageGray, remodeling_camera::CameraPose, remodeling_camera::Intrinsics)],
        cfg: &PatchMatchConfig,
        pixel_budget: usize,
    ) -> bool {
        let budget = pixel_budget.max(1);
        if self.width == 0 || self.height == 0 || src_views.is_empty() {
            self.phase = PatchMatchPhase::Done;
            return true;
        }
        if self.two_levels(cfg.iterations) && self.seeds.is_none() && self.coarse.is_none() {
            self.coarse = Some(CoarseLevel { reference: remodeling_image::ImageGray { width: self.full.0 / 2, height: self.full.1 / 2, data: Vec::new() }, camera: (ref_cam.0, halved_intrinsics(ref_cam.1)), sources: Vec::new() });
            self.enter(self.full.0 / 2, self.full.1 / 2);
        }
        if let Some(coarse) = self.coarse.as_mut() {
            let mut pixels = budget.saturating_mul(PATCH_MATCH_BULK_PIXELS_PER_UNIT);
            if !extend_half(ref_img, &mut coarse.reference, &mut pixels) {
                return false;
            }
            for (index, (image, pose, intr)) in src_views.iter().enumerate() {
                if coarse.sources.len() == index {
                    coarse.sources.push((remodeling_image::ImageGray { width: image.width / 2, height: image.height / 2, data: Vec::new() }, *pose, halved_intrinsics(*intr)));
                }
                if !extend_half(image, &mut coarse.sources[index].0, &mut pixels) {
                    return false;
                }
            }
        }
        let coarse = self.coarse.take();
        let (ref_img, ref_cam, src_views) = coarse.as_ref().map_or((ref_img, ref_cam, src_views), |level| (&level.reference, &level.camera, level.sources.as_slice()));
        let pixels = self.width as usize * self.height as usize;
        let fine = self.seeds.is_some();
        let iterations = if fine { PATCH_MATCH_REFINE_ITERATIONS } else { cfg.iterations };
        match self.phase {
            PatchMatchPhase::Allocate => {
                let end = self.cursor.saturating_add(budget.saturating_mul(PATCH_MATCH_BULK_PIXELS_PER_UNIT)).min(pixels);
                if let Some(Seeds { width, height, depths, normals }) = &self.seeds {
                    for index in self.depths.len()..end {
                        let seed = ((index as u32 / self.width / 2).min(height - 1) * width + (index as u32 % self.width / 2).min(width - 1)) as usize;
                        self.depths.push(depths[seed]);
                        self.normals.push(normals[seed]);
                    }
                }
                self.depths.resize(end, 0.0);
                self.normals.resize(end, [0.0, 0.0, -1.0]);
                self.costs.resize(end, -1.0);
                self.output.depth.resize(end, 0.0);
                self.output.normal.resize(end, [0; 3]);
                self.output.confidence.resize(end, 0);
                self.cursor = end;
                if self.rays.extend(&ref_cam.1, budget.saturating_mul(PATCH_MATCH_RAYS_PER_UNIT)) && end == pixels {
                    self.phase = PatchMatchPhase::Initialize;
                    self.cursor = 0;
                }
            }
            PatchMatchPhase::Initialize => {
                let ref_ctx = RefContext::new(ref_img, &self.rays, &ref_cam.0, src_views, cfg.window_radius.clamp(1, PATCH_MATCH_MAX_RADIUS));
                let end = self.cursor.saturating_add(budget).min(pixels);
                for index in self.cursor..end {
                    let x = index as u32 % self.width;
                    let y = index as u32 / self.width;
                    let mut rng = SplitMix64::new(cfg.seed ^ (index as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
                    let (depth, normal) = if fine { (self.depths[index], self.normals[index]) } else { (rng.next_range(cfg.depth_min, cfg.depth_max), random_hemisphere_normal(&mut rng)) };
                    self.depths[index] = depth;
                    self.normals[index] = normal;
                    self.costs[index] = multi_view_cost(&ref_ctx, &reference_window(&ref_ctx, (x, y)), src_views, (x, y), depth, normal, cfg.best_k.min(4), f32::NEG_INFINITY);
                }
                self.cursor = end;
                if end == pixels {
                    self.phase = if iterations == 0 { PatchMatchPhase::Publish } else { PatchMatchPhase::Propagate };
                    self.cursor = 0;
                }
            }
            PatchMatchPhase::Propagate => {
                let ref_ctx = RefContext::new(ref_img, &self.rays, &ref_cam.0, src_views, cfg.window_radius.clamp(1, PATCH_MATCH_MAX_RADIUS));
                let mut consumed = 0;
                while self.cursor < pixels && consumed < budget {
                    let index = self.cursor;
                    self.cursor += 1;
                    let x = index as u32 % self.width;
                    let y = index as u32 / self.width;
                    if (x + y) % 2 != self.parity {
                        continue;
                    }
                    let mut best_depth = self.depths[index];
                    let mut best_normal = self.normals[index];
                    let mut best_cost = self.costs[index];
                    let reference = reference_window(&ref_ctx, (x, y));
                    for (nx, ny) in neighbor_offsets(x, y, self.width, self.height) {
                        let neighbor = depthmap_index(self.width, nx, ny);
                        let (depth, normal) = (self.depths[neighbor], self.normals[neighbor]);
                        if (depth - best_depth).abs() < PATCH_MATCH_SAME_DEPTH * best_depth && (0..3).map(|axis| normal[axis] * best_normal[axis]).sum::<f32>() > PATCH_MATCH_SAME_NORMAL {
                            continue;
                        }
                        let cost = multi_view_cost(&ref_ctx, &reference, src_views, (x, y), depth, normal, cfg.best_k.min(4), best_cost);
                        if cost > best_cost {
                            best_depth = depth;
                            best_normal = normal;
                            best_cost = cost;
                        }
                    }
                    let mut rng = SplitMix64::new(cfg.seed ^ (u64::from(self.iteration) + 1).wrapping_mul(0xD1B5_4A32_9E37_79B9) ^ index as u64);
                    let mut shrink = 0.5f32.powi(self.iteration as i32 + if fine { PATCH_MATCH_REFINE_SHIFT } else { 0 });
                    for _ in 0..if fine { PATCH_MATCH_REFINE_SAMPLES } else { 1 } {
                        let span = (cfg.depth_max - cfg.depth_min).max(1e-6) * 0.5 * shrink;
                        let candidate_depth = (best_depth + rng.next_range(-span, span)).clamp(cfg.depth_min, cfg.depth_max);
                        let candidate_normal = perturb_normal(&mut rng, best_normal, 0.3 * shrink);
                        let candidate_cost = multi_view_cost(&ref_ctx, &reference, src_views, (x, y), candidate_depth, candidate_normal, cfg.best_k.min(4), best_cost);
                        if candidate_cost > best_cost {
                            best_depth = candidate_depth;
                            best_normal = candidate_normal;
                            best_cost = candidate_cost;
                        }
                        shrink *= 0.25;
                    }
                    self.depths[index] = best_depth;
                    self.normals[index] = best_normal;
                    self.costs[index] = best_cost;
                    consumed += 1;
                }
                if self.cursor == pixels {
                    self.cursor = 0;
                    if self.parity == 0 {
                        self.parity = 1;
                    } else {
                        self.parity = 0;
                        self.iteration += 1;
                        if self.iteration >= iterations {
                            self.phase = PatchMatchPhase::Publish;
                        }
                    }
                }
            }
            PatchMatchPhase::Publish => {
                let end = self.cursor.saturating_add(budget.saturating_mul(PATCH_MATCH_BULK_PIXELS_PER_UNIT)).min(pixels);
                for index in self.cursor..end {
                    if self.costs[index] > -1.0 && publishes(self.costs[index], cfg.confidence_floor) {
                        self.output.depth[index] = self.depths[index];
                        self.output.normal[index] = pack_normal(self.normals[index]);
                        self.output.confidence[index] = pack_confidence((self.costs[index] + 1.0) * 0.5);
                    }
                }
                self.cursor = end;
                if end == pixels {
                    self.phase = PatchMatchPhase::Done;
                }
            }
            PatchMatchPhase::Done => {}
        }
        if let Some(level) = coarse {
            if self.phase == PatchMatchPhase::Publish {
                let pixels = self.full.0 as usize * self.full.1 as usize;
                self.seeds = Some(Seeds { width: self.width, height: self.height, depths: std::mem::replace(&mut self.depths, Vec::with_capacity(pixels)), normals: std::mem::replace(&mut self.normals, Vec::with_capacity(pixels)) });
                self.costs = Vec::with_capacity(pixels);
                self.output = DepthMap { width: self.full.0, height: self.full.1, depth: Vec::with_capacity(pixels), normal: Vec::with_capacity(pixels), confidence: Vec::with_capacity(pixels) };
                self.enter(self.full.0, self.full.1);
            } else {
                self.coarse = Some(level);
            }
        }
        self.phase == PatchMatchPhase::Done
    }

    #[inline]
    pub fn finish(self) -> Option<DepthMap> {
        (self.phase == PatchMatchPhase::Done).then_some(self.output)
    }
}
// #endregion 🔖️PatchMatch

// #region 🔖️PlaneSweep
/// 🌫️ Fronto-parallel plane sweep: the faster, lower-fidelity alternative to [`patchmatch_mvs`].
/// Sweeps `num_planes` evenly-spaced inverse-depth hypotheses (a plane at constant reference-camera
/// depth `D`, i.e. `Plane { point: [0, 0, D], normal: [0, 0, 1] }`), accumulates each pixel's
/// average ZNCC across every source view at that depth, and keeps the best-scoring depth per pixel.
/// Recomputes the reference patch for every plane hypothesis rather than caching it once per pixel,
/// which keeps the implementation a straightforward nested loop at the cost of redundant work.
pub fn plane_sweep_depth(
    ref_img: &remodeling_image::ImageGray,
    ref_cam: &(remodeling_camera::CameraPose, remodeling_camera::Intrinsics),
    src_views: &[(remodeling_image::ImageGray, remodeling_camera::CameraPose, remodeling_camera::Intrinsics)],
    depth_min: f32,
    depth_max: f32,
    num_planes: u32,
) -> DepthMap {
    let (width, height) = (ref_img.width, ref_img.height);
    let mut out = DepthMap::new(width, height);
    if width == 0 || height == 0 || src_views.is_empty() || num_planes == 0 || depth_min <= 0.0 || depth_max <= depth_min {
        return out;
    }
    let mut rays = RayTable::new(width, height);
    rays.extend(&ref_cam.1, usize::MAX);
    let ref_ctx = RefContext::new(ref_img, &rays, &ref_cam.0, src_views, 2);
    let inv_min = 1.0 / depth_max;
    let inv_max = 1.0 / depth_min;
    let n = (width as usize) * (height as usize);
    let mut best_cost = vec![-1.0f32; n];

    for plane_idx in 0..num_planes {
        let t = if num_planes == 1 { 0.0 } else { plane_idx as f32 / (num_planes - 1) as f32 };
        let inv_depth = inv_min + (inv_max - inv_min) * t;
        let depth = 1.0 / inv_depth.max(1e-9);
        let plane = Plane { point: [0.0, 0.0, f64::from(depth)], normal: [0.0, 0.0, 1.0] };
        for y in 0..height {
            for x in 0..width {
                let cost = patch_zncc_cost(&ref_ctx, &reference_window(&ref_ctx, (x, y)), src_views, (x, y), &plane, usize::MAX, f32::NEG_INFINITY);
                let i = depthmap_index(width, x, y);
                if cost > best_cost[i] {
                    best_cost[i] = cost;
                    out.depth[i] = depth;
                    out.normal[i] = pack_normal([0.0, 0.0, -1.0]);
                    out.confidence[i] = pack_confidence((cost + 1.0) * 0.5);
                }
            }
        }
    }
    out
}
// #endregion 🔖️PlaneSweep

// #region 🔖️DepthFilter
/// 🔁️ Invalidates reference pixels whose depth does not round-trip consistently into `depth_other`:
/// unprojects each valid `depth_ref` pixel to world space, reprojects into the other view, and
/// invalidates whenever the two camera-frame depths differ by more than `max_diff` (nearest-pixel
/// lookup into `depth_other`, no subpixel interpolation).
pub fn left_right_check(depth_ref: &DepthMap, depth_other: &DepthMap, ref_cam: &(remodeling_camera::CameraPose, remodeling_camera::Intrinsics), other_cam: &(remodeling_camera::CameraPose, remodeling_camera::Intrinsics), max_diff: f32) -> DepthMap {
    let mut out = depth_ref.clone();
    let ref_to_world = ref_cam.0 .0.inverse();
    for y in 0..depth_ref.height {
        for x in 0..depth_ref.width {
            let idx = depthmap_index(depth_ref.width, x, y);
            let Some(d) = depth_ref.get(x, y) else { continue };
            let ray = ref_cam.1.unproject_ray([f64::from(x), f64::from(y)]);
            let point_cam_ref = [ray[0] * f64::from(d), ray[1] * f64::from(d), ray[2] * f64::from(d)];
            let point_world = ref_to_world.act(point_cam_ref);
            let point_cam_other = other_cam.0 .0.act(point_world);
            let predicted_depth = point_cam_other[2];
            let Some(px) = other_cam.1.project(point_cam_other) else {
                depthmap_invalidate(&mut out, idx);
                continue;
            };
            let (ox, oy) = (px[0].round(), px[1].round());
            if ox < 0.0 || oy < 0.0 || ox as u32 >= depth_other.width || oy as u32 >= depth_other.height {
                depthmap_invalidate(&mut out, idx);
                continue;
            }
            match depth_other.get(ox as u32, oy as u32) {
                Some(other_d) if (f64::from(other_d) - predicted_depth).abs() <= f64::from(max_diff) => {}
                _ => depthmap_invalidate(&mut out, idx),
            }
        }
    }
    out
}

/// 🔁️ Connected-component filter over 4-connected valid pixels with similar depth (within
/// `depth_tolerance` of each 4-neighbor step, i.e. a flood fill rather than a global tolerance):
/// components smaller than `min_component_size` are invalidated. Iterative flood fill via an
/// explicit stack, so it stays safe under wasm32's default (small) stack.
pub fn speckle_filter(depth: &DepthMap, min_component_size: u32, depth_tolerance: f32) -> DepthMap {
    let mut out = depth.clone();
    let (w, h) = (depth.width, depth.height);
    let n = (w as usize) * (h as usize);
    let mut visited = vec![false; n];
    let mut stack = Vec::new();
    for start in 0..n {
        if visited[start] {
            continue;
        }
        let (sx, sy) = (start as u32 % w, start as u32 / w);
        visited[start] = true;
        if depth.get(sx, sy).is_none() {
            continue;
        }
        let mut component = vec![start];
        stack.clear();
        stack.push(start);
        while let Some(cur) = stack.pop() {
            let (cx, cy) = (cur as u32 % w, cur as u32 / w);
            let Some(cd) = depth.get(cx, cy) else { continue };
            for (nx, ny) in neighbor_offsets(cx, cy, w, h) {
                let ni = depthmap_index(w, nx, ny);
                if visited[ni] {
                    continue;
                }
                if let Some(nd) = depth.get(nx, ny) {
                    if (nd - cd).abs() <= depth_tolerance {
                        visited[ni] = true;
                        component.push(ni);
                        stack.push(ni);
                    }
                }
            }
        }
        if component.len() < min_component_size as usize {
            for idx in component {
                depthmap_invalidate(&mut out, idx);
            }
        }
    }
    out
}

/// 🩹️ Fills invalid pixels from the median depth of valid pixels in a `(2 window + 1)²` window;
/// pixels with no valid neighbor stay invalid. Normal/confidence at filled pixels are left at the
/// invalid-sentinel zero fill, since a median depth alone gives no basis for either.
pub fn median_fill(depth: &DepthMap, window: u32) -> DepthMap {
    let mut out = depth.clone();
    let (w, h) = (depth.width, depth.height);
    let r = i64::from(window);
    for y in 0..h {
        for x in 0..w {
            if depth.get(x, y).is_some() {
                continue;
            }
            let mut vals = Vec::new();
            for dy in -r..=r {
                for dx in -r..=r {
                    let nx = i64::from(x) + dx;
                    let ny = i64::from(y) + dy;
                    if nx < 0 || ny < 0 || nx as u32 >= w || ny as u32 >= h {
                        continue;
                    }
                    if let Some(v) = depth.get(nx as u32, ny as u32) {
                        vals.push(v);
                    }
                }
            }
            if vals.is_empty() {
                continue;
            }
            vals.sort_by(f32::total_cmp);
            out.depth[depthmap_index(w, x, y)] = vals[vals.len() / 2];
        }
    }
    out
}

/// 📶️ Best/second-best matching-cost margin as a confidence signal, replacing `depth`'s own
/// confidence buffer in place (depth/normal untouched): at every valid pixel, re-scores the
/// accepted hypothesis (`best_cost`, via [`multi_view_cost`] over every source view) against the
/// stronger of two depth-perturbed competitors at `depth ± depth_step` (`second_best_cost`); a wide
/// margin between them means the accepted depth clearly beats its nearest rival, while a narrow
/// margin flags an ambiguous match (low texture, repetitive pattern) independent of the accepted
/// hypothesis's own ZNCC score. Margin is clamped to `[0, 2]` (the maximum possible ZNCC spread) and
/// rescaled to `[0, 1]`.
pub fn margin_confidence(
    depth: &DepthMap,
    ref_img: &remodeling_image::ImageGray,
    ref_cam: &(remodeling_camera::CameraPose, remodeling_camera::Intrinsics),
    src_views: &[(remodeling_image::ImageGray, remodeling_camera::CameraPose, remodeling_camera::Intrinsics)],
    radius: i32,
    depth_step: f32,
) -> DepthMap {
    let mut out = depth.clone();
    if src_views.is_empty() || depth_step <= 0.0 {
        return out;
    }
    let mut rays = RayTable::new(depth.width, depth.height);
    rays.extend(&ref_cam.1, usize::MAX);
    let ref_ctx = RefContext::new(ref_img, &rays, &ref_cam.0, src_views, radius.clamp(1, PATCH_MATCH_MAX_RADIUS));
    let all_views = src_views.len();
    for y in 0..depth.height {
        for x in 0..depth.width {
            let idx = depthmap_index(depth.width, x, y);
            let Some(d) = depth.get(x, y) else { continue };
            let normal = unpack_normal(depth.normal[idx]);
            let reference = reference_window(&ref_ctx, (x, y));
            let best_cost = multi_view_cost(&ref_ctx, &reference, src_views, (x, y), d, normal, all_views, f32::NEG_INFINITY);
            let cost_minus = multi_view_cost(&ref_ctx, &reference, src_views, (x, y), (d - depth_step).max(1e-6), normal, all_views, f32::NEG_INFINITY);
            let cost_plus = multi_view_cost(&ref_ctx, &reference, src_views, (x, y), d + depth_step, normal, all_views, f32::NEG_INFINITY);
            let second_best = cost_minus.max(cost_plus);
            let margin = (best_cost - second_best).clamp(0.0, 2.0);
            out.confidence[idx] = pack_confidence(margin * 0.5);
        }
    }
    out
}
// #endregion 🔖️DepthFilter
