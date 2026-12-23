//! 🗺️ Spatial acceleration structures: const-generic k-d trees, hashed voxel grids and point octrees for nearest-neighbour and range queries.
//! Moved wholesale from `🧮️math/🗺️spatial` — 📸️remodeling is its sole repo-wide consumer (verified: symbol-level grep of every exported type/fn across the whole tree outside math and remodeling returned zero hits), per `26/08/12/DISSOLVE-KERNELS-AND-MODULES-INTO-EVENT-SOURCED-ARTIFACTS` wave M3d.

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

// #region 🔖️KdTree
const KD_NONE: u32 = u32::MAX;

fn dist_sq<const D: usize>(a: &[f64; D], b: &[f64; D]) -> f64 {
    a.iter().zip(b.iter()).map(|(x, y)| (x - y) * (x - y)).sum()
}

#[derive(Clone, Copy, Debug, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
struct KdNode<const D: usize> {
    point: [f64; D],
    id: u32,
    axis: usize,
    left: u32,
    right: u32,
}

#[derive(Clone, Copy, Debug)]
struct KdHeapEntry {
    dist: f64,
    id: u32,
}

impl PartialEq for KdHeapEntry {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for KdHeapEntry {}

impl PartialOrd for KdHeapEntry {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for KdHeapEntry {
    #[inline]
    fn cmp(&self, other: &Self) -> Ordering {
        self.dist.total_cmp(&other.dist).then(self.id.cmp(&other.id))
    }
}

/// 🌲️ Balanced k-d tree over `[f64; D]` points with `u32` payload indices, built by iterative median splits (quickselect on `axis = depth % D`) into a flat node vector with children linked by index; all queries run iteratively with an explicit stack and bounding-plane pruning. <https://en.wikipedia.org/wiki/K-d_tree>
#[derive(Clone, Debug, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct KdTree<const D: usize> {
    nodes: Vec<KdNode<D>>,
}

impl<const D: usize> KdTree<D> {
    /// 🏗️ Builds a balanced tree from point copies, remembering each point's original slice index as its payload; empty input yields an empty tree.
    pub fn build(points: &[[f64; D]]) -> Self {
        if D == 0 || points.is_empty() {
            return Self { nodes: Vec::new() };
        }
        let mut items: Vec<([f64; D], u32)> = points.iter().enumerate().map(|(i, &p)| (p, i as u32)).collect();
        let mut nodes: Vec<KdNode<D>> = Vec::with_capacity(points.len());
        let mut stack: Vec<(usize, usize, usize, u32, bool)> = vec![(0, items.len(), 0, KD_NONE, false)];
        while let Some((lo, hi, depth, parent, is_left)) = stack.pop() {
            if lo >= hi {
                continue;
            }
            let axis = depth % D;
            let mid = lo + (hi - lo) / 2;
            items[lo..hi].select_nth_unstable_by(mid - lo, |a, b| a.0[axis].total_cmp(&b.0[axis]).then(a.1.cmp(&b.1)));
            let idx = nodes.len() as u32;
            let (point, id) = items[mid];
            nodes.push(KdNode { point, id, axis, left: KD_NONE, right: KD_NONE });
            if parent != KD_NONE {
                let slot = &mut nodes[parent as usize];
                if is_left {
                    slot.left = idx;
                } else {
                    slot.right = idx;
                }
            }
            stack.push((lo, mid, depth + 1, idx, true));
            stack.push((mid + 1, hi, depth + 1, idx, false));
        }
        Self { nodes }
    }

    /// 🎯️ Nearest neighbour of `q` as `(payload index, squared distance)`; ties on distance resolve to the smallest index. `None` on an empty tree.
    pub fn nearest(&self, q: &[f64; D]) -> Option<(u32, f64)> {
        if self.nodes.is_empty() {
            return None;
        }
        let mut best_id = self.nodes[0].id;
        let mut best_d = f64::INFINITY;
        let mut stack: Vec<(u32, f64)> = vec![(0, 0.0)];
        while let Some((idx, bound)) = stack.pop() {
            if bound > best_d {
                continue;
            }
            let node = &self.nodes[idx as usize];
            let d = dist_sq(&node.point, q);
            if d < best_d || (d == best_d && node.id < best_id) {
                best_d = d;
                best_id = node.id;
            }
            let delta = q[node.axis] - node.point[node.axis];
            let (near, far) = if delta < 0.0 { (node.left, node.right) } else { (node.right, node.left) };
            if far != KD_NONE {
                stack.push((far, delta * delta));
            }
            if near != KD_NONE {
                stack.push((near, 0.0));
            }
        }
        Some((best_id, best_d))
    }

    /// 🎯️ The `k` nearest neighbours of `q`, ascending by `(squared distance, payload index)`, found with a bounded max-heap; returns fewer than `k` entries only when the tree holds fewer points.
    pub fn k_nearest(&self, q: &[f64; D], k: usize) -> Vec<(u32, f64)> {
        if k == 0 || self.nodes.is_empty() {
            return Vec::new();
        }
        let mut heap: BinaryHeap<KdHeapEntry> = BinaryHeap::with_capacity(k + 1);
        let mut stack: Vec<(u32, f64)> = vec![(0, 0.0)];
        while let Some((idx, bound)) = stack.pop() {
            let worst = if heap.len() == k { heap.peek().map_or(f64::INFINITY, |e| e.dist) } else { f64::INFINITY };
            if bound > worst {
                continue;
            }
            let node = &self.nodes[idx as usize];
            let entry = KdHeapEntry { dist: dist_sq(&node.point, q), id: node.id };
            if heap.len() < k {
                heap.push(entry);
            } else if let Some(&top) = heap.peek() {
                if entry.cmp(&top) == Ordering::Less {
                    heap.pop();
                    heap.push(entry);
                }
            }
            let delta = q[node.axis] - node.point[node.axis];
            let (near, far) = if delta < 0.0 { (node.left, node.right) } else { (node.right, node.left) };
            if far != KD_NONE {
                stack.push((far, delta * delta));
            }
            if near != KD_NONE {
                stack.push((near, 0.0));
            }
        }
        let mut out: Vec<(u32, f64)> = heap.into_iter().map(|e| (e.id, e.dist)).collect();
        out.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
        out
    }

    /// ⭕️ All points within euclidean distance `r` of `q` as `(payload index, squared distance)`, sorted by payload index for determinism; negative `r` yields no hits.
    pub fn radius(&self, q: &[f64; D], r: f64) -> Vec<(u32, f64)> {
        let mut out = Vec::new();
        if self.nodes.is_empty() || r < 0.0 {
            return out;
        }
        let r_sq = r * r;
        let mut stack: Vec<u32> = vec![0];
        while let Some(idx) = stack.pop() {
            let node = &self.nodes[idx as usize];
            let d = dist_sq(&node.point, q);
            if d <= r_sq {
                out.push((node.id, d));
            }
            let delta = q[node.axis] - node.point[node.axis];
            let (near, far) = if delta < 0.0 { (node.left, node.right) } else { (node.right, node.left) };
            if far != KD_NONE && delta * delta <= r_sq {
                stack.push(far);
            }
            if near != KD_NONE {
                stack.push(near);
            }
        }
        out.sort_unstable_by_key(|e| e.0);
        out
    }

    /// 📦️ Calls `f` with the payload index of every point inside the closed axis-aligned box `[min, max]`, pruning subtrees by the splitting plane.
    pub fn for_each_in_aabb(&self, min: &[f64; D], max: &[f64; D], mut f: impl FnMut(u32)) {
        if self.nodes.is_empty() {
            return;
        }
        let mut stack: Vec<u32> = vec![0];
        while let Some(idx) = stack.pop() {
            let node = &self.nodes[idx as usize];
            if node.point.iter().zip(min.iter().zip(max.iter())).all(|(p, (lo, hi))| (*lo..=*hi).contains(p)) {
                f(node.id);
            }
            let axis = node.axis;
            if node.left != KD_NONE && node.point[axis] >= min[axis] {
                stack.push(node.left);
            }
            if node.right != KD_NONE && node.point[axis] <= max[axis] {
                stack.push(node.right);
            }
        }
    }
}
// #endregion 🔖️KdTree

// #region 🔖️VoxelGrid
/// 🧊️ Uniform hashed voxel grid over 3D points: buckets `u32` ids by integer cell, with 27-cell neighbourhood gathering for broad-phase proximity. <https://en.wikipedia.org/wiki/Bin_(computational_geometry)>
#[derive(Clone, Debug)]
pub struct VoxelGrid3 {
    cell: f64,
    map: HashMap<(i32, i32, i32), Vec<u32>>,
}

impl VoxelGrid3 {
    /// 🧊️ Creates an empty grid with the given positive cell edge length.
    #[inline]
    pub fn new(cell: f64) -> Self {
        assert!(cell > 0.0, "voxel cell size must be positive");
        Self { cell, map: HashMap::new() }
    }

    /// 🧭️ Integer cell containing `p`, via floor division that stays correct for negative coordinates.
    #[inline]
    pub fn cell_of(&self, p: [f64; 3]) -> (i32, i32, i32) {
        ((p[0] / self.cell).floor() as i32, (p[1] / self.cell).floor() as i32, (p[2] / self.cell).floor() as i32)
    }

    /// ➕️ Buckets `id` into the cell containing `p`.
    #[inline]
    pub fn insert(&mut self, p: [f64; 3], id: u32) {
        let key = self.cell_of(p);
        self.map.entry(key).or_default().push(id);
    }

    /// 🔍️ All ids bucketed in the 27 cells surrounding (and including) the cell of `p`, sorted ascending for determinism.
    pub fn neighbors27(&self, p: [f64; 3]) -> Vec<u32> {
        let (cx, cy, cz) = self.cell_of(p);
        let mut out = Vec::new();
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    if let Some(ids) = self.map.get(&(cx + dx, cy + dy, cz + dz)) {
                        out.extend_from_slice(ids);
                    }
                }
            }
        }
        out.sort_unstable();
        out
    }
}

/// 🖼️ Uniform hashed 2D grid for image-space bucketing: buckets `u32` ids by integer cell, with 9-cell neighbourhood gathering.
#[derive(Clone, Debug)]
pub struct Grid2 {
    cell: f64,
    map: HashMap<(i32, i32), Vec<u32>>,
}

impl Grid2 {
    /// 🖼️ Creates an empty grid with the given positive cell edge length.
    #[inline]
    pub fn new(cell: f64) -> Self {
        assert!(cell > 0.0, "grid cell size must be positive");
        Self { cell, map: HashMap::new() }
    }

    /// 🧭️ Integer cell containing `p`, via floor division that stays correct for negative coordinates.
    #[inline]
    pub fn cell_of(&self, p: [f64; 2]) -> (i32, i32) {
        ((p[0] / self.cell).floor() as i32, (p[1] / self.cell).floor() as i32)
    }

    /// ➕️ Buckets `id` into the cell containing `p`.
    #[inline]
    pub fn insert(&mut self, p: [f64; 2], id: u32) {
        let key = self.cell_of(p);
        self.map.entry(key).or_default().push(id);
    }

    /// 🔍️ All ids bucketed in the 9 cells surrounding (and including) the cell of `p`, sorted ascending for determinism.
    pub fn neighbors9(&self, p: [f64; 2]) -> Vec<u32> {
        let (cx, cy) = self.cell_of(p);
        let mut out = Vec::new();
        for dx in -1..=1 {
            for dy in -1..=1 {
                if let Some(ids) = self.map.get(&(cx + dx, cy + dy)) {
                    out.extend_from_slice(ids);
                }
            }
        }
        out.sort_unstable();
        out
    }
}
// #endregion 🔖️VoxelGrid

// #region 🔖️Octree
const MORTON_BITS: u32 = 21;
const MORTON_COORD_MAX: i64 = (1 << MORTON_BITS) - 1;

fn morton3_spread(v: u32) -> u64 {
    let mut x = u64::from(v) & 0x1F_FFFF;
    x = (x | (x << 32)) & 0x001F_0000_0000_FFFF;
    x = (x | (x << 16)) & 0x001F_0000_FF00_00FF;
    x = (x | (x << 8)) & 0x100F_00F0_0F00_F00F;
    x = (x | (x << 4)) & 0x10C3_0C30_C30C_30C3;
    x = (x | (x << 2)) & 0x1249_2492_4924_9249;
    x
}

fn morton3_compact(v: u64) -> u32 {
    let mut x = v & 0x1249_2492_4924_9249;
    x = (x | (x >> 2)) & 0x10C3_0C30_C30C_30C3;
    x = (x | (x >> 4)) & 0x100F_00F0_0F00_F00F;
    x = (x | (x >> 8)) & 0x001F_0000_FF00_00FF;
    x = (x | (x >> 16)) & 0x001F_0000_0000_FFFF;
    x = (x | (x >> 32)) & 0x1F_FFFF;
    x as u32
}

/// 🧬️ Interleaves the low 21 bits of `x`, `y`, `z` into a 63-bit Morton code (`x` in bit 0, `y` in bit 1, `z` in bit 2 of each triple). <https://en.wikipedia.org/wiki/Z-order_curve>
#[inline]
pub fn morton3_encode(x: u32, y: u32, z: u32) -> u64 {
    morton3_spread(x) | (morton3_spread(y) << 1) | (morton3_spread(z) << 2)
}

/// 🧬️ Recovers the 21-bit `(x, y, z)` coordinates interleaved by [`morton3_encode`].
#[inline]
pub fn morton3_decode(code: u64) -> (u32, u32, u32) {
    (morton3_compact(code), morton3_compact(code >> 1), morton3_compact(code >> 2))
}

fn octree_grid_coord(origin: f64, size: f64, cells: f64, v: f64) -> i64 {
    (((v - origin) / size) * cells).floor() as i64
}

/// 🐙️ Linear point octree: points hashed to 63-bit Morton codes on a `2^max_depth` grid over the computed bounding cube, stored as a code-sorted array for iterative octant range queries and voxel downsampling. <https://en.wikipedia.org/wiki/Octree>
#[derive(Clone, Debug)]
pub struct PointOctree {
    origin: [f64; 3],
    size: f64,
    max_depth: u32,
    entries: Vec<(u64, u32)>,
    points: Vec<[f64; 3]>,
}

impl PointOctree {
    /// 🏗️ Builds the octree over the axis-aligned bounding cube of `points` (`max_depth` clamped to 21, degenerate clouds get a unit cube); point ids are their original slice indices.
    pub fn build(points: &[[f64; 3]], max_depth: u32) -> Self {
        let max_depth = max_depth.min(MORTON_BITS);
        if points.is_empty() {
            return Self { origin: [0.0; 3], size: 1.0, max_depth, entries: Vec::new(), points: Vec::new() };
        }
        let mut origin = points[0];
        let mut hi = points[0];
        for p in points {
            for a in 0..3 {
                origin[a] = origin[a].min(p[a]);
                hi[a] = hi[a].max(p[a]);
            }
        }
        let extent = (hi[0] - origin[0]).max(hi[1] - origin[1]).max(hi[2] - origin[2]);
        let size = if extent > 0.0 { extent } else { 1.0 };
        let cells = (1u64 << max_depth) as f64;
        let coord_max = (1i64 << max_depth) - 1;
        let mut entries: Vec<(u64, u32)> = points
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let cx = octree_grid_coord(origin[0], size, cells, p[0]).clamp(0, coord_max) as u32;
                let cy = octree_grid_coord(origin[1], size, cells, p[1]).clamp(0, coord_max) as u32;
                let cz = octree_grid_coord(origin[2], size, cells, p[2]).clamp(0, coord_max) as u32;
                (morton3_encode(cx, cy, cz), i as u32)
            })
            .collect();
        entries.sort_unstable();
        Self { origin, size, max_depth, entries, points: points.to_vec() }
    }

    /// 🧊️ Voxel-downsample primitive: per occupied cell of edge length `cell` (anchored at the cube origin), the point count and centroid, sorted by the cell's Morton code for determinism.
    pub fn downsample(&self, cell: f64) -> Vec<(usize, [f64; 3])> {
        if cell <= 0.0 || self.points.is_empty() {
            return Vec::new();
        }
        let mut cells: HashMap<u64, (usize, [f64; 3])> = HashMap::new();
        for p in &self.points {
            let cx = (((p[0] - self.origin[0]) / cell).floor() as i64).clamp(0, MORTON_COORD_MAX) as u32;
            let cy = (((p[1] - self.origin[1]) / cell).floor() as i64).clamp(0, MORTON_COORD_MAX) as u32;
            let cz = (((p[2] - self.origin[2]) / cell).floor() as i64).clamp(0, MORTON_COORD_MAX) as u32;
            let slot = cells.entry(morton3_encode(cx, cy, cz)).or_insert((0, [0.0; 3]));
            slot.0 += 1;
            for (acc, v) in slot.1.iter_mut().zip(p.iter()) {
                *acc += v;
            }
        }
        let mut keyed: Vec<(u64, usize, [f64; 3])> = cells.into_iter().map(|(code, (count, sum))| (code, count, sum)).collect();
        keyed.sort_unstable_by_key(|e| e.0);
        keyed
            .into_iter()
            .map(|(_, count, sum)| {
                let inv = 1.0 / count as f64;
                (count, [sum[0] * inv, sum[1] * inv, sum[2] * inv])
            })
            .collect()
    }

    /// 📦️ Ids of all points inside the closed box `[min, max]`, sorted ascending; iterative octant descent over Morton-code intervals with exact per-point filtering at the leaves.
    pub fn range(&self, min: [f64; 3], max: [f64; 3]) -> Vec<u32> {
        let mut out = Vec::new();
        if self.entries.is_empty() {
            return out;
        }
        let cells = (1u64 << self.max_depth) as f64;
        let coord_max = (1i64 << self.max_depth) - 1;
        let mut lo_c = [0i64; 3];
        let mut hi_c = [0i64; 3];
        for a in 0..3 {
            lo_c[a] = octree_grid_coord(self.origin[a], self.size, cells, min[a]).clamp(0, coord_max);
            hi_c[a] = octree_grid_coord(self.origin[a], self.size, cells, max[a]).clamp(0, coord_max);
        }
        let mut stack: Vec<(u32, u64, u64, u64)> = vec![(0, 0, 0, 0)];
        while let Some((level, cx, cy, cz)) = stack.pop() {
            let shift = self.max_depth - level;
            let span = 1i64 << shift;
            let base = [(cx << shift) as i64, (cy << shift) as i64, (cz << shift) as i64];
            if (0..3).any(|a| base[a] > hi_c[a] || base[a] + span - 1 < lo_c[a]) {
                continue;
            }
            let code_lo = morton3_encode(cx as u32, cy as u32, cz as u32) << (3 * shift);
            let code_hi = code_lo + (1u64 << (3 * shift));
            let start = self.entries.partition_point(|e| e.0 < code_lo);
            let end = start + self.entries[start..].partition_point(|e| e.0 < code_hi);
            if start == end {
                continue;
            }
            if level == self.max_depth {
                for &(_, id) in &self.entries[start..end] {
                    let p = self.points[id as usize];
                    if (0..3).all(|a| (min[a]..=max[a]).contains(&p[a])) {
                        out.push(id);
                    }
                }
            } else {
                for oct in 0..8u64 {
                    stack.push((level + 1, (cx << 1) | (oct & 1), (cy << 1) | ((oct >> 1) & 1), (cz << 1) | (oct >> 2)));
                }
            }
        }
        out.sort_unstable();
        out
    }
}
// #endregion 🔖️Octree

// #region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
// #endregion 🔖️Tests
