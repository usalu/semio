//! 🧊️ Depth fusion and TSDF volumes of the dense reconstruction: the cross-view fusion, the volume and its resumable integration. See [`super`].

use super::*;

// #region 🔖️Fusion
/// ⚙️ Tuning knobs for [`fuse_depth_maps`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FusionConfig {
    pub max_relative_depth_diff: f32,
    pub max_normal_angle_deg: f32,
    pub min_consistent_views: usize,
}

impl Default for FusionConfig {
    #[inline]
    fn default() -> Self {
        Self { max_relative_depth_diff: 0.01, max_normal_angle_deg: 30.0, min_consistent_views: 2 }
    }
}

/// 🌍️ A camera-frame depth-map normal turned into the world frame, where normals of different views are comparable.
fn world_normal(to_world: &semio_s_artifact_remodel_remodeling_lie::standards::v1::subsets::any::schema::lie_internals::Se3, normal: [f32; 3]) -> [f32; 3] {
    to_world.r.act(to_f64_3(normal)).map(|component| component as f32)
}

/// 🧭️ Whether two (not necessarily unit or consistently oriented) normals agree within
/// `cos_thresh`; either normal being zero-length (no data) is treated as "no disagreement".
fn normal_angle_ok(n0: [f32; 3], n1: [f32; 3], cos_thresh: f32) -> bool {
    let len0 = (n0[0] * n0[0] + n0[1] * n0[1] + n0[2] * n0[2]).sqrt();
    let len1 = (n1[0] * n1[0] + n1[1] * n1[1] + n1[2] * n1[2]).sqrt();
    if len0 < 1e-6 || len1 < 1e-6 {
        return true;
    }
    let dot = (n0[0] * n1[0] + n0[1] * n1[1] + n0[2] * n1[2]) / (len0 * len1);
    dot.abs() >= cos_thresh
}

/// 🗳️ Confidence, `(ZNCC + 1) / 2`, a depth needs to count as tight support or to contradict another view's point.
const TIGHT_CONFIDENCE: f32 = 0.75;

/// 🗳️ Share of [`FusionConfig::max_relative_depth_diff`] within which two depths support each other tightly.
const TIGHT_DEPTH_SHARE: f64 = 1.0 / 3.0;

/// 🗳️ Farthest, in pixels, a tightly supporting view's surface point reprojects from the pixel it supports.
const TIGHT_REPROJECTION_PX: f64 = 1.0;

/// 👁️ How many [`FusionConfig::max_relative_depth_diff`] a view has to see behind a point to contradict it.
const SEE_THROUGH_DEPTH_DIFFS: f64 = 2.0;

/// 🏝️ Distance in pixels at which a weakly supported pixel still needs a surface around it: a silhouette that
/// PatchMatch fattened is no wider than its matching window, so its pixels have none on the outer side.
const INTERIOR_REACH_PX: i32 = 4;

/// 🏝️ Relative depth step the surroundings of an interior pixel stay within.
const INTERIOR_DEPTH_STEP: f32 = 0.1;

/// 🗳️ Whether a pixel's evidence keeps it, counting further views only: no more views see through its point than agree
/// with it, and either enough views agree loosely, or two agree tightly, or one does on a pixel inside its map that no
/// view sees through (a concave corner two cameras saw).
fn supported(minimum_views: usize, loose: usize, tight: usize, violations: usize, interior: bool) -> bool {
    violations <= loose && (loose >= minimum_views.saturating_sub(1) || loose >= 1 && (tight >= 2 || tight == 1 && violations == 0 && interior))
}

/// 🏝️ Whether the map holds a surface of a similar depth on all four sides of `(x, y)`.
fn inside_surface(map: &DepthMap, x: u32, y: u32, depth: f32) -> bool {
    [(-INTERIOR_REACH_PX, 0), (INTERIOR_REACH_PX, 0), (0, -INTERIOR_REACH_PX), (0, INTERIOR_REACH_PX)].iter().all(|&(dx, dy)| {
        let (Some(column), Some(row)) = (x.checked_add_signed(dx), y.checked_add_signed(dy)) else { return false };
        map.get(column, row).is_some_and(|other| (other - depth).abs() <= INTERIOR_DEPTH_STEP * depth)
    })
}

/// 👁️ Whether the view of `map` sees past a point at depth `point_depth` projected to `(x, y)`: the pixel and its
/// neighbours two away all measure farther, so an edge the projection merely grazes does not count.
fn sees_through(map: &DepthMap, x: u32, y: u32, point_depth: f64, margin: f64) -> bool {
    [(0, 0), (-2, 0), (2, 0), (0, -2), (0, 2)].iter().all(|&(dx, dy)| {
        let (Some(column), Some(row)) = (x.checked_add_signed(dx), y.checked_add_signed(dy)) else { return true };
        map.get(column, row).is_none_or(|depth| f64::from(depth) - point_depth > margin * f64::from(depth))
    })
}

/// 🧩️ Fuses per-view depth maps into one [`PointCloud`] in one call: [`FusionPreparation`] run to its end without a
/// point maximum.
pub fn fuse_depth_maps(views: &[(remodeling_camera::CameraPose, remodeling_camera::Intrinsics)], depth_maps: &[DepthMap], cfg: &FusionConfig) -> PointCloud {
    let mut preparation = FusionPreparation::new(0, usize::MAX);
    while !preparation.advance(views, depth_maps, cfg, usize::MAX) {}
    preparation.finish().unwrap_or_default()
}

/// 🧩️ Per-pixel fusion checkpoint. A source pixel and each cross-view consistency comparison are
/// separate fuel units, so neither camera count nor raster size can create an opaque fusion turn.
#[derive(semio_framework_value::RetireOwned)]
pub struct FusionPreparation {
    view: usize,
    pixel: usize,
    comparison: usize,
    pub(super) point_world: Option<[f64; 3]>,
    agreeing_sum: [f64; 3],
    pub(super) agreeing_count: usize,
    /// 🗳️ Further views agreeing tightly with the active pixel.
    tight_count: usize,
    /// 👁️ Views that see through the active pixel's point.
    violations: usize,
    /// 🏝️ Whether the active pixel has a surface around it in its own map.
    interior: bool,
    source_normal: [f32; 3],
    source_confidence: f32,
    pub(super) output: PointCloud,
    /// ✅️ Per view, one bit per pixel: set when that pixel's evidence keeps its point (see [`supported`]). Every pixel is judged whatever the output cap, so a TSDF integration can keep
    /// exactly the multi-view-consistent depths (see [`TsdfIntegrationPreparation::advance_masked`]).
    consistent: Vec<Vec<u64>>,
    /// 🪢️ Every `stride`-th consistent pixel enters the cloud; it doubles whenever the cloud is full, so a thinned cloud
    /// still spans every view.
    stride: usize,
    max_points: usize,
    accepted: usize,
    complete: bool,
}

impl FusionPreparation {
    /// 🆕️ A fusion over at most `capacity` pixels whose cloud keeps at most `max_points` of the consistent ones.
    pub fn new(capacity: usize, max_points: usize) -> Self {
        let max_points = max_points.max(1);
        let capacity = capacity.min(max_points);
        Self {
            stride: 1,
            max_points,
            accepted: 0,
            view: 0,
            pixel: 0,
            comparison: 0,
            point_world: None,
            agreeing_sum: [0.0; 3],
            agreeing_count: 0,
            tight_count: 0,
            violations: 0,
            interior: false,
            source_normal: [0.0; 3],
            source_confidence: 0.0,
            output: PointCloud { positions: Vec::with_capacity(capacity), normals: Vec::with_capacity(capacity), confidence: Vec::with_capacity(capacity), ..PointCloud::default() },
            consistent: Vec::new(),
            complete: false,
        }
    }

    pub(super) fn finish_pixel(&mut self, minimum: usize) {
        let consistent = supported(minimum, self.agreeing_count.saturating_sub(1), self.tight_count, self.violations, self.interior);
        if consistent {
            self.mark_consistent();
            self.accepted += 1;
        }
        if consistent && (self.accepted - 1).is_multiple_of(self.stride) && self.output.positions.len() == self.max_points {
            self.thin();
        }
        if consistent && (self.accepted - 1).is_multiple_of(self.stride) && self.output.positions.len() < self.max_points {
            let inverse = 1.0 / self.agreeing_count as f64;
            self.output.positions.push(self.agreeing_sum.map(|coordinate| coordinate * inverse));
            self.output.normals.push(self.source_normal);
            self.output.confidence.push(self.source_confidence);
        }
        self.pixel += 1;
        self.comparison = 0;
        self.point_world = None;
    }

    fn thin(&mut self) {
        fn every_other<T>(values: &mut Vec<T>) {
            let mut index = 0usize;
            values.retain(|_| {
                index += 1;
                !index.is_multiple_of(2)
            });
        }
        every_other(&mut self.output.positions);
        every_other(&mut self.output.normals);
        every_other(&mut self.output.confidence);
        self.stride *= 2;
    }

    /// 🔢️ How many pixels were consistent, kept in the cloud or not.
    #[inline]
    pub fn consistent_points(&self) -> usize {
        self.accepted
    }

    fn mark_consistent(&mut self) {
        if let Some(bits) = self.consistent.get_mut(self.view) {
            if let Some(word) = bits.get_mut(self.pixel / 64) {
                *word |= 1 << (self.pixel % 64);
            }
        }
    }

    pub fn advance(&mut self, views: &[(remodeling_camera::CameraPose, remodeling_camera::Intrinsics)], depth_maps: &[DepthMap], cfg: &FusionConfig, comparison_budget: usize) -> bool {
        let mut remaining = comparison_budget.max(1);
        if self.consistent.is_empty() {
            self.consistent = depth_maps.iter().map(|map| vec![0; map.depth.len().div_ceil(64)]).collect();
        }
        let cosine_threshold = cfg.max_normal_angle_deg.to_radians().cos();
        while remaining > 0 && self.view < views.len().min(depth_maps.len()) {
            let source = &depth_maps[self.view];
            if self.pixel >= source.depth.len() {
                self.view += 1;
                self.pixel = 0;
                self.comparison = 0;
                self.point_world = None;
                continue;
            }
            let x = self.pixel as u32 % source.width;
            let y = self.pixel as u32 / source.width;
            if self.point_world.is_none() {
                remaining -= 1;
                let Some(depth) = source.get(x, y) else {
                    self.pixel += 1;
                    continue;
                };
                let ray = views[self.view].1.unproject_ray([f64::from(x), f64::from(y)]);
                let camera_point = ray.map(|coordinate| coordinate * f64::from(depth));
                let world = views[self.view].0 .0.inverse().act(camera_point);
                self.point_world = Some(world);
                self.agreeing_sum = world;
                self.agreeing_count = 1;
                self.tight_count = 0;
                self.violations = 0;
                self.interior = inside_surface(source, x, y, depth);
                self.source_normal = world_normal(&views[self.view].0 .0.inverse(), unpack_normal(source.normal[self.pixel]));
                self.source_confidence = unpack_confidence(source.confidence[self.pixel]);
                self.comparison = 0;
                continue;
            }
            if self.comparison >= views.len().min(depth_maps.len()) {
                self.finish_pixel(cfg.min_consistent_views);
                continue;
            }
            let compared = self.comparison;
            self.comparison += 1;
            remaining -= 1;
            if compared == self.view {
                continue;
            }
            let world = self.point_world.expect("active fusion point");
            let (pose, intrinsics) = views[compared];
            let camera_point = pose.0.act(world);
            let Some(pixel) = intrinsics.project(camera_point) else { continue };
            let ox = pixel[0].round();
            let oy = pixel[1].round();
            let compared_map = &depth_maps[compared];
            if ox < 0.0 || oy < 0.0 || ox as u32 >= compared_map.width || oy as u32 >= compared_map.height {
                continue;
            }
            let Some(depth) = compared_map.get(ox as u32, oy as u32) else { continue };
            let loose = f64::from(cfg.max_relative_depth_diff);
            let relative_difference = (camera_point[2] - f64::from(depth)).abs() / f64::from(depth).max(1e-6);
            if relative_difference > loose {
                let confident = unpack_confidence(compared_map.confidence[depthmap_index(compared_map.width, ox as u32, oy as u32)]) >= TIGHT_CONFIDENCE;
                if confident && camera_point[2] > 0.0 && sees_through(compared_map, ox as u32, oy as u32, camera_point[2], SEE_THROUGH_DEPTH_DIFFS * loose) {
                    self.violations += 1;
                }
                continue;
            }
            let compared_index = depthmap_index(compared_map.width, ox as u32, oy as u32);
            if !normal_angle_ok(self.source_normal, world_normal(&pose.0.inverse(), unpack_normal(compared_map.normal[compared_index])), cosine_threshold) {
                continue;
            }
            let ray = intrinsics.unproject_ray(pixel);
            let camera_surface = ray.map(|coordinate| coordinate * f64::from(depth));
            let agreeing_world = pose.0.inverse().act(camera_surface);
            for (sum, coordinate) in self.agreeing_sum.iter_mut().zip(agreeing_world) {
                *sum += coordinate;
            }
            self.agreeing_count += 1;
            let confident = self.source_confidence >= TIGHT_CONFIDENCE && unpack_confidence(compared_map.confidence[compared_index]) >= TIGHT_CONFIDENCE;
            if confident && relative_difference <= TIGHT_DEPTH_SHARE * loose {
                let back = views[self.view].1.project(views[self.view].0 .0.act(agreeing_world));
                if back.is_some_and(|back| (back[0] - f64::from(x)).hypot(back[1] - f64::from(y)) <= TIGHT_REPROJECTION_PX) {
                    self.tight_count += 1;
                }
            }
        }
        if self.view >= views.len().min(depth_maps.len()) {
            self.complete = true;
        }
        self.complete
    }

    #[inline]
    pub fn finish(self) -> Option<PointCloud> {
        self.complete.then_some(self.output)
    }

    /// ✅️ [`Self::finish`] plus the per-view consistency bitsets (one bit per pixel, row-major).
    #[inline]
    pub fn finish_with_consistency(self) -> Option<(PointCloud, Vec<Vec<u64>>)> {
        self.complete.then_some((self.output, self.consistent))
    }
}
// #endregion 🔖️Fusion

// #region 🔖️Tsdf
const TSDF_BLOCK_DIM: i32 = 8;

const TSDF_BLOCK_VOXELS: usize = (TSDF_BLOCK_DIM * TSDF_BLOCK_DIM * TSDF_BLOCK_DIM) as usize;

const TSDF_MAX_WEIGHT: f32 = 100.0;

/// 🧊️ One `8x8x8` chunk of a [`TsdfVolume`]'s hashed sparse grid: per-voxel signed distance and
/// accumulated integration weight, row-major within the block (`(lz * 8 + ly) * 8 + lx`).
#[derive(Clone, Debug, semio_framework_value::RetireOwned)]
struct TsdfBlock {
    pub(super) sdf: Vec<f32>,
    weight: Vec<f32>,
}

impl TsdfBlock {
    #[inline]
    pub(super) fn new() -> Self {
        Self { sdf: vec![0.0; TSDF_BLOCK_VOXELS], weight: vec![0.0; TSDF_BLOCK_VOXELS] }
    }

    fn local_index(local: [i32; 3]) -> usize {
        ((local[2] * TSDF_BLOCK_DIM + local[1]) * TSDF_BLOCK_DIM + local[0]) as usize
    }
}

/// 🧊️ Truncated signed distance field over a hashed grid of `8x8x8` voxel blocks (Curless-Levoy
/// weighted integration), keyed by block coordinate so only blocks actually touched by an
/// integrated depth map ever get allocated.
#[derive(Clone, Debug, semio_framework_value::RetireOwned)]
pub struct TsdfVolume {
    pub voxel_size: f64,
    pub truncation: f64,
    blocks: BTreeMap<[i32; 3], TsdfBlock>,
    /// 🧱️ Optional inclusive global-voxel box outside which [`Self::integrate`] allocates nothing.
    /// `None` (the default) integrates wherever a ray lands, which is only safe when the caller
    /// already knows the depth range is scene-scaled: one 4 KiB block is allocated for every touched
    /// `8³` neighbourhood, so a depth hypothesis range spanning orders of magnitude more than the
    /// scene (PatchMatch initialises in `[depth_min, depth_max]`) scatters hundreds of thousands of
    /// blocks over empty space. A caller that knows which voxels will ever be *read* — a surface
    /// extraction is always run over an explicit `[bounds_min, bounds_max]` lattice — sets the box and
    /// keeps every sample the extraction can see while allocating nothing beyond it.
    bounds: Option<([i32; 3], [i32; 3])>,
}

/// 🧊️ Splits a global voxel coordinate into its block coordinate and within-block local coordinate.
fn tsdf_block_and_local(global: [i32; 3]) -> ([i32; 3], [i32; 3]) {
    let block = global.map(|c| c.div_euclid(TSDF_BLOCK_DIM));
    let local = global.map(|c| c.rem_euclid(TSDF_BLOCK_DIM));
    (block, local)
}

impl TsdfVolume {
    /// 🧊️ Empty volume with the given voxel edge length and truncation distance (both in world
    /// units).
    #[inline]
    pub fn new(voxel_size: f64, truncation: f64) -> Self {
        Self { voxel_size, truncation, blocks: BTreeMap::new(), bounds: None }
    }

    /// 🧱️ The same volume restricted to an inclusive global-voxel box: integration outside it is
    /// dropped instead of allocating a block. Pass a box that *contains every voxel a later surface
    /// extraction samples* (a surface-net extraction over `[min, max]` reads one voxel past each face,
    /// so pad by at least one) and the retained grid shrinks to the meshed neighbourhood without any
    /// sampled value changing. See [`Self::bounds`].
    #[inline]
    pub fn with_voxel_bounds(mut self, minimum: [i32; 3], maximum: [i32; 3]) -> Self {
        self.bounds = Some((minimum, maximum));
        self
    }

    /// 🧱️ The integration box, if this volume is bounded.
    #[inline]
    pub fn voxel_bounds(&self) -> Option<([i32; 3], [i32; 3])> {
        self.bounds
    }

    fn voxel_coord(&self, p: [f64; 3]) -> [i32; 3] {
        p.map(|c| (c / self.voxel_size).floor() as i32)
    }

    /// 🧱️ Whether this global voxel coordinate is inside the integration box (always, when unbounded).
    fn admits_voxel(&self, voxel: [i32; 3]) -> bool {
        self.bounds.is_none_or(|(minimum, maximum)| (0..3).all(|axis| voxel[axis] >= minimum[axis] && voxel[axis] <= maximum[axis]))
    }

    /// 🧱️ Allocates the blocks the truncation band of one masked depth pixel passes through, sampled
    /// every half block so the rays of neighbouring pixels leave no block of the band out.
    fn reserve_sample(&mut self, depth: f64, ray: [f64; 3], step: i64, to_world: &semio_s_artifact_remodel_remodeling_lie::standards::v1::subsets::any::schema::lie_internals::Se3) {
        let distance = (depth - self.truncation + step as f64 * self.reservation_step()).min(depth + self.truncation);
        if distance <= 0.0 {
            return;
        }
        let voxel = self.voxel_coord(to_world.act(ray.map(|coordinate| coordinate * distance)));
        if self.admits_voxel(voxel) {
            self.blocks.entry(tsdf_block_and_local(voxel).0).or_insert_with(TsdfBlock::new);
        }
    }

    fn reservation_step(&self) -> f64 {
        self.voxel_size * f64::from(TSDF_BLOCK_DIM / 2)
    }

    fn reservation_steps(&self) -> i64 {
        (2.0 * self.truncation / self.reservation_step()).ceil() as i64
    }

    /// 🎯️ One view's observation of one voxel: the voxel centre is projected into the depth map and
    /// its depth-axis distance in front of the measured surface, clamped to the truncation, enters the
    /// running average, weighted by the depth's confidence and grazing angle. A voxel far in front is carved as free space; one more than a
    /// truncation behind the surface is not observed. Behind the surface the weight falls off towards
    /// the truncation, so one view's hidden side does not overrule the views that look at it.
    fn observe_voxel(&mut self, block_coord: [i32; 3], index: usize, depth: &DepthMap, mask: Option<&[u64]>, camera: &(remodeling_camera::CameraPose, remodeling_camera::Intrinsics), weight_by_grazing_angle: bool) {
        let local = [index as i32 % TSDF_BLOCK_DIM, index as i32 / TSDF_BLOCK_DIM % TSDF_BLOCK_DIM, index as i32 / (TSDF_BLOCK_DIM * TSDF_BLOCK_DIM)];
        let voxel: [i32; 3] = std::array::from_fn(|axis| block_coord[axis] * TSDF_BLOCK_DIM + local[axis]);
        if !self.admits_voxel(voxel) {
            return;
        }
        let point = camera.0 .0.act(voxel.map(|coordinate| (f64::from(coordinate) + 0.5) * self.voxel_size));
        if point[2] <= 0.0 {
            return;
        }
        let Some(pixel) = camera.1.project(point) else { return };
        let Some((measured, nearest)) = measured_depth(depth, mask, pixel, self.truncation) else { return };
        let signed = measured - point[2];
        if signed < -self.truncation {
            return;
        }
        let mut weight = 1.0;
        if weight_by_grazing_angle {
            let confidence = f64::from(unpack_confidence(depth.confidence[nearest])).max(0.05);
            let normal = to_f64_3(unpack_normal(depth.normal[nearest]));
            let ray = camera.1.unproject_ray(pixel);
            let lengths = (normal.iter().map(|c| c * c).sum::<f64>() * ray.iter().map(|c| c * c).sum::<f64>()).sqrt();
            if lengths > 1e-6 {
                weight = ((normal[0] * ray[0] + normal[1] * ray[1] + normal[2] * ray[2]) / lengths).abs().max(0.05);
            }
            weight *= confidence;
        }
        if signed < -self.voxel_size && self.truncation > self.voxel_size {
            weight *= (self.truncation + signed) / (self.truncation - self.voxel_size);
        }
        let weight = weight as f32;
        if weight <= 0.0 {
            return;
        }
        let Some(block) = self.blocks.get_mut(&block_coord) else { return };
        let old = block.weight[index];
        block.sdf[index] = (block.sdf[index] * old + signed.min(self.truncation) as f32 * weight) / (old + weight);
        block.weight[index] = (old + weight).min(TSDF_MAX_WEIGHT);
    }

    /// 🧊️ Integrates one depth map in one call: reserves the blocks of its truncation band, then lets
    /// it observe every voxel of every allocated block. Several views give an order-independent volume
    /// only when all of them are reserved first (see [`TsdfIntegrationPreparation::reserve`]).
    #[inline]
    pub fn integrate(&mut self, depth: &DepthMap, cam: &(remodeling_camera::CameraPose, remodeling_camera::Intrinsics), weight_by_grazing_angle: bool) {
        let mut preparation = TsdfIntegrationPreparation::new();
        while !preparation.advance(self, depth, cam, weight_by_grazing_angle, usize::MAX) {}
    }

    /// 🔍️ Signed distance and accumulated weight at the global integer voxel coordinate
    /// `(ix, iy, iz)` — the cross-block query surface `remodeling_mesh`'s crack-free marching cubes
    /// depends on (Amendment 2 of `remodeling-must-offer-a-vivid-gem`): resolves to the owning `8x8x8`
    /// block via [`tsdf_block_and_local`], so any two neighboring blocks that both border this
    /// coordinate report bit-identical results regardless of integration order or which block was
    /// touched first — it is a pure hash lookup keyed by block coordinate, with no block-local state
    /// that integration order could leave inconsistent. `None` distinguishes a voxel that was never
    /// observed/allocated (unknown) from a genuine zero signed distance.
    #[inline]
    pub fn sample(&self, ix: i32, iy: i32, iz: i32) -> Option<(f64, f64)> {
        let (block_coord, local) = tsdf_block_and_local([ix, iy, iz]);
        let block = self.blocks.get(&block_coord)?;
        let li = TsdfBlock::local_index(local);
        (block.weight[li] > 0.0).then(|| (f64::from(block.sdf[li]), f64::from(block.weight[li])))
    }

    /// 🔍️ [`Self::sample`] at the voxel containing world-space point `p`, keeping just the signed
    /// distance.
    #[inline]
    pub fn sample_tsdf(&self, p: [f64; 3]) -> Option<f64> {
        let v = self.voxel_coord(p);
        self.sample(v[0], v[1], v[2]).map(|(sdf, _)| sdf)
    }

    /// 🔍️ [`Self::sample`] at the voxel containing world-space point `p`, keeping just the weight.
    #[inline]
    pub fn sample_weight(&self, p: [f64; 3]) -> Option<f64> {
        let v = self.voxel_coord(p);
        self.sample(v[0], v[1], v[2]).map(|(_, w)| w)
    }

    /// 🔢️ How many `8x8x8` blocks are currently allocated — the volume's whole retained footprint is
    /// this count times [`TSDF_BLOCK_RETAINED_BYTES`], so a caller (or a memory probe) can see the
    /// sparse grid's real cost without walking it.
    #[inline]
    pub fn block_count(&self) -> usize {
        self.blocks.len()
    }

    /// 🧮️ Retained heap bytes of the hashed grid: one dense `sdf`/`weight` pair per allocated block.
    #[inline]
    pub fn retained_bytes(&self) -> usize {
        self.blocks.len() * TSDF_BLOCK_RETAINED_BYTES
    }
}

/// 🧮️ Heap bytes one allocated [`TsdfBlock`] costs: two dense `f32` buffers of `8³` voxels each,
/// plus the ordered map's own node share. Any voxel a depth ray touches allocates the whole block,
/// which is why an unbounded integration extent is a memory hazard rather than a mere slowdown.
pub const TSDF_BLOCK_RETAINED_BYTES: usize = TSDF_BLOCK_VOXELS * 2 * size_of::<f32>() + 64;

/// 👣️ Radius in pixels a voxel gathers admitted depths from: a mask keeping one pixel in seven still
/// puts some sixteen samples into the disc.
const TSDF_GATHER_RADIUS_PX: i32 = 6;

/// 📐️ The depth a projected voxel centre measures, with the index of the pixel it rests on. The
/// bilinear blend of the four surrounding depths where all are admitted and lie within one truncation
/// of each other, else the nearest pixel's. Where the nearest pixel is not admitted, the admitted
/// depths around it answer, so a sparse consistency mask leaves no voxel unobserved (see
/// [`surrounding_depth`]).
fn measured_depth(depth: &DepthMap, mask: Option<&[u64]>, pixel: [f64; 2], truncation: f64) -> Option<(f64, usize)> {
    let at = |x: f64, y: f64| -> Option<(f64, usize)> {
        if x < 0.0 || y < 0.0 || x >= f64::from(depth.width) || y >= f64::from(depth.height) {
            return None;
        }
        let index = depthmap_index(depth.width, x as u32, y as u32);
        if mask.is_some_and(|bits| bits.get(index / 64).is_none_or(|word| word >> (index % 64) & 1 == 0)) {
            return None;
        }
        depth.get(x as u32, y as u32).map(|value| (f64::from(value), index))
    };
    let centre = [pixel[0].round(), pixel[1].round()];
    let Some((nearest, index)) = at(centre[0], centre[1]) else {
        return surrounding_depth(|dx, dy| at(centre[0] + f64::from(dx), centre[1] + f64::from(dy)), [pixel[0] - centre[0], pixel[1] - centre[1]], truncation);
    };
    let (x, y) = (pixel[0].floor(), pixel[1].floor());
    let (Some(a), Some(b), Some(c), Some(d)) = (at(x, y), at(x + 1.0, y), at(x, y + 1.0), at(x + 1.0, y + 1.0)) else { return Some((nearest, index)) };
    let values = [a.0, b.0, c.0, d.0];
    let spread = values.iter().fold(f64::MIN, |high, &value| high.max(value)) - values.iter().fold(f64::MAX, |low, &value| low.min(value));
    if spread > truncation {
        return Some((nearest, index));
    }
    let (tx, ty) = (pixel[0] - x, pixel[1] - y);
    Some(((a.0 * (1.0 - tx) + b.0 * tx) * (1.0 - ty) + (c.0 * (1.0 - tx) + d.0 * tx) * ty, index))
}

/// 🪟️ The depth at `offset` from the centre pixel of a disc of radius [`TSDF_GATHER_RADIUS_PX`], read from the
/// admitted depths on the surface of the closest one: a least-squares plane in inverse depth, which
/// is exact for a plane seen in perspective, never leaving the range of its samples. Samples have to
/// surround the centre (three of its four quadrants), so no surface grows past its outline.
fn surrounding_depth(at: impl Fn(i32, i32) -> Option<(f64, usize)>, offset: [f64; 2], truncation: f64) -> Option<(f64, usize)> {
    let radius = TSDF_GATHER_RADIUS_PX;
    let disc = || (-radius..=radius).flat_map(move |dy| (-radius..=radius).map(move |dx| (dx, dy))).filter(move |&(dx, dy)| dx * dx + dy * dy <= radius * radius);
    let (anchor, index, _) = disc().filter_map(|(dx, dy)| at(dx, dy).map(|(value, index)| (value, index, dx * dx + dy * dy))).min_by_key(|sample| sample.2)?;
    let mut quadrants = 0u8;
    let mut moments = [0.0f64; 9];
    let (mut low, mut high) = (f64::MAX, f64::MIN);
    for (dx, dy) in disc() {
        let Some((value, _)) = at(dx, dy).filter(|(value, _)| (value - anchor).abs() <= truncation) else { continue };
        quadrants |= 1 << if dx > 0 && dy >= 0 { 0 } else if dx <= 0 && dy > 0 { 1 } else if dx < 0 && dy <= 0 { 2 } else { 3 };
        let (x, y, inverse) = (f64::from(dx) - offset[0], f64::from(dy) - offset[1], value.recip());
        let weight = 1.0 / (1.0 + x * x + y * y);
        (low, high) = (low.min(inverse), high.max(inverse));
        for (moment, term) in moments.iter_mut().zip([1.0, x, y, x * x, x * y, y * y, inverse, x * inverse, y * inverse]) {
            *moment += weight * term;
        }
    }
    if quadrants.count_ones() < 3 {
        return None;
    }
    let [s, x, y, xx, xy, yy, v, xv, yv] = moments;
    let determinant = s * (xx * yy - xy * xy) - x * (x * yy - xy * y) + y * (x * xy - xx * y);
    let inverse = if determinant > 1e-9 * s * s * s { (v * (xx * yy - xy * xy) - x * (xv * yy - xy * yv) + y * (xv * xy - xx * yv)) / determinant } else { v / s };
    Some((inverse.clamp(low, high).recip(), index))
}

/// 🧊️ Cursor for one depth-map integration, in two resumable passes: reserving the blocks of the
/// truncation band (one band sample per unit) and observing the voxels of the allocated blocks (one
/// voxel per unit). Sparse blocks use an ordered map so insertion never triggers a whole-table rehash.
#[derive(semio_framework_value::RetireOwned)]
pub struct TsdfIntegrationPreparation {
    pixel: usize,
    ray_step: i64,
    reserved: bool,
    block: Option<[i32; 3]>,
    voxel: usize,
    complete: bool,
}

impl Default for TsdfIntegrationPreparation {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl TsdfIntegrationPreparation {
    #[inline]
    pub fn new() -> Self {
        Self { pixel: 0, ray_step: 0, reserved: false, block: None, voxel: 0, complete: false }
    }

    /// 🔭️ The second pass alone, over a volume whose blocks every view has already reserved.
    #[inline]
    pub fn observing() -> Self {
        Self { reserved: true, ..Self::new() }
    }

    /// 🧱️ Reserves the blocks the admitted pixels' truncation bands pass through; `true` once done.
    pub fn reserve(&mut self, volume: &mut TsdfVolume, depth: &DepthMap, mask: Option<&[u64]>, camera: &(remodeling_camera::CameraPose, remodeling_camera::Intrinsics), sample_budget: usize) -> bool {
        if volume.voxel_size <= 0.0 || volume.truncation <= 0.0 {
            return true;
        }
        let mut remaining = sample_budget.max(1);
        let to_world = camera.0 .0.inverse();
        let steps = volume.reservation_steps();
        while remaining > 0 && self.pixel < depth.depth.len() {
            remaining -= 1;
            let x = self.pixel as u32 % depth.width;
            let y = self.pixel as u32 / depth.width;
            let admitted = mask.is_none_or(|bits| bits.get(self.pixel / 64).is_some_and(|word| word >> (self.pixel % 64) & 1 == 1));
            let Some(measured) = depth.get(x, y).filter(|_| admitted && self.ray_step <= steps) else {
                self.pixel += 1;
                self.ray_step = 0;
                continue;
            };
            volume.reserve_sample(f64::from(measured), camera.1.unproject_ray([f64::from(x), f64::from(y)]), self.ray_step, &to_world);
            self.ray_step += 1;
        }
        self.pixel >= depth.depth.len()
    }

    #[inline]
    pub fn advance(&mut self, volume: &mut TsdfVolume, depth: &DepthMap, camera: &(remodeling_camera::CameraPose, remodeling_camera::Intrinsics), weight_by_grazing_angle: bool, sample_budget: usize) -> bool {
        self.advance_masked(volume, depth, None, camera, weight_by_grazing_angle, sample_budget)
    }

    /// 🧊️ [`Self::advance`] integrating only the pixels whose bit is set in `mask` (one bit per
    /// pixel, row-major, as [`FusionPreparation::finish_with_consistency`] answers). A single view's
    /// PatchMatch outliers would otherwise carve free space through the surface and paint wrong
    /// signs; the multi-view consistency mask keeps them out.
    pub fn advance_masked(&mut self, volume: &mut TsdfVolume, depth: &DepthMap, mask: Option<&[u64]>, camera: &(remodeling_camera::CameraPose, remodeling_camera::Intrinsics), weight_by_grazing_angle: bool, sample_budget: usize) -> bool {
        if volume.voxel_size <= 0.0 || volume.truncation <= 0.0 {
            self.complete = true;
            return true;
        }
        if !self.reserved {
            self.reserved = self.reserve(volume, depth, mask, camera, sample_budget);
            return false;
        }
        let mut remaining = sample_budget.max(1);
        while remaining > 0 && !self.complete {
            let next = match self.block {
                Some(block) if self.voxel < TSDF_BLOCK_VOXELS => Some(block),
                Some(block) => volume.blocks.range((std::ops::Bound::Excluded(block), std::ops::Bound::Unbounded)).next().map(|(&key, _)| key),
                None => volume.blocks.keys().next().copied(),
            };
            let Some(block) = next else {
                self.complete = true;
                break;
            };
            if self.block != Some(block) {
                self.block = Some(block);
                self.voxel = 0;
            }
            while remaining > 0 && self.voxel < TSDF_BLOCK_VOXELS {
                volume.observe_voxel(block, self.voxel, depth, mask, camera, weight_by_grazing_angle);
                self.voxel += 1;
                remaining -= 1;
            }
        }
        self.complete
    }
}
// #endregion 🔖️Tsdf
