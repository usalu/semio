//! 🗜️ Bit column voxel model for meshes, round and irregular containers. Columns run along z and
//! hold up to 128 cells. Rasters are conservative, so disjoint rasters mean disjoint solids.

use crate::math::{Aabb, V3};
use crate::shape::{Solid, Triangle, EPS};

/// 🪜️ Cells of one column.
pub const LEVELS: usize = 128;

/// 🎭️ The raster of one solid. `origin` is the local position of cell `(0, 0, 0)`.
#[derive(Clone, Debug)]
pub struct Mask {
    pub origin: V3,
    pub nx: usize,
    pub ny: usize,
    pub nz: usize,
    pub columns: Vec<u128>,
    runs: Vec<(u32, u8, u8)>,
}

fn span(from: usize, to: usize) -> u128 {
    if to <= from {
        0
    } else if to - from >= LEVELS {
        u128::MAX
    } else {
        ((1u128 << (to - from)) - 1) << from
    }
}

fn clip(polygon: &mut Vec<V3>, scratch: &mut Vec<V3>, axis: usize, limit: f64, keep_above: bool) {
    scratch.clear();
    let side = |p: &V3| if keep_above { p[axis] - limit } else { limit - p[axis] };
    for (i, a) in polygon.iter().enumerate() {
        let b = &polygon[(i + 1) % polygon.len()];
        let (da, db) = (side(a), side(b));
        if da >= 0.0 {
            scratch.push(*a);
        }
        if (da >= 0.0) != (db >= 0.0) {
            let t = da / (da - db);
            scratch.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]);
        }
    }
    std::mem::swap(polygon, scratch);
}

fn height_at(t: &Triangle, x: f64, y: f64) -> Option<f64> {
    let d = (t[1][1] - t[2][1]) * (t[0][0] - t[2][0]) + (t[2][0] - t[1][0]) * (t[0][1] - t[2][1]);
    if d.abs() < 1e-12 {
        return None;
    }
    let a = ((t[1][1] - t[2][1]) * (x - t[2][0]) + (t[2][0] - t[1][0]) * (y - t[2][1])) / d;
    let b = ((t[2][1] - t[0][1]) * (x - t[2][0]) + (t[0][0] - t[2][0]) * (y - t[2][1])) / d;
    let c = 1.0 - a - b;
    (a >= 0.0 && b >= 0.0 && c >= 0.0).then(|| a * t[0][2] + b * t[1][2] + c * t[2][2])
}

impl Mask {
    /// 🆕️ Rasters a solid grown by `inflate` into cells of edge `h`. `filled` replaces it by its
    /// bounding box, for runs that forbid parts in cavities.
    pub fn new(solid: &Solid, inflate: f64, h: f64, filled: bool) -> Self {
        let bounds = solid.bounds;
        let origin = [bounds.min[0] - inflate, bounds.min[1] - inflate, bounds.min[2] - inflate];
        let cells = |i: usize| (((bounds.size()[i] + 2.0 * inflate - EPS) / h).ceil() as usize).max(1);
        let (nx, ny, nz) = (cells(0), cells(1), cells(2).min(LEVELS));
        let mut columns = vec![0u128; nx * ny];
        if filled || solid.boxy {
            columns.fill(span(0, nz));
        } else {
            let mut hits: Vec<Vec<f64>> = vec![Vec::new(); nx * ny];
            let (mut polygon, mut scratch) = (Vec::with_capacity(8), Vec::with_capacity(8));
            let cell = |v: f64, axis: usize, n: usize| (((v - origin[axis]) / h).floor().max(0.0) as usize).min(n - 1);
            let level = |z: f64| ((z - origin[2]) / h).max(0.0);
            for t in &solid.triangles {
                let mut b = Aabb::EMPTY;
                t.iter().for_each(|&v| b.include(v));
                for j in cell(b.min[1] - inflate, 1, ny)..=cell(b.max[1] + inflate, 1, ny) {
                    for i in cell(b.min[0] - inflate, 0, nx)..=cell(b.max[0] + inflate, 0, nx) {
                        let (x0, y0) = (origin[0] + i as f64 * h, origin[1] + j as f64 * h);
                        polygon.clear();
                        polygon.extend_from_slice(t);
                        clip(&mut polygon, &mut scratch, 0, x0 - inflate + EPS, true);
                        clip(&mut polygon, &mut scratch, 0, x0 + h + inflate - EPS, false);
                        clip(&mut polygon, &mut scratch, 1, y0 - inflate + EPS, true);
                        clip(&mut polygon, &mut scratch, 1, y0 + h + inflate - EPS, false);
                        if polygon.is_empty() {
                            continue;
                        }
                        let (low, high) = polygon.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, z), p| (a.min(p[2]), z.max(p[2])));
                        let from = level(low - inflate + EPS).floor() as usize;
                        let to = (level(high + inflate - EPS).ceil() as usize).max(from + 1);
                        columns[j * nx + i] |= span(from.min(nz), to.min(nz));
                        if let Some(z) = height_at(t, x0 + 0.5 * h + 1.3e-7, y0 + 0.5 * h + 2.9e-7) {
                            hits[j * nx + i].push(z);
                        }
                    }
                }
            }
            for (column, hits) in columns.iter_mut().zip(&mut hits) {
                hits.sort_by(f64::total_cmp);
                for pair in hits.as_chunks::<2>().0 {
                    *column |= span((level(pair[0]).floor() as usize).min(nz), (level(pair[1]).ceil() as usize).min(nz));
                }
            }
        }
        let mut runs = Vec::new();
        for (at, &column) in columns.iter().enumerate() {
            let mut rest = column;
            while rest != 0 {
                let from = rest.trailing_zeros() as usize;
                let length = (rest >> from).trailing_ones() as usize;
                runs.push((at as u32, from as u8, length as u8));
                rest &= !span(from, from + length);
            }
        }
        Self { origin, nx, ny, nz, columns, runs }
    }
}

/// 🧊️ Occupancy of one container. Cell `(0, 0, 0)` starts at `origin`.
#[derive(Clone, Debug)]
pub struct Grid {
    pub origin: V3,
    pub h: f64,
    pub nx: usize,
    pub ny: usize,
    pub nz: usize,
    pub columns: Vec<u128>,
}

impl Grid {
    /// 🆕️ An empty grid covering `bounds` with cells of edge `h`.
    #[inline]
    pub fn new(bounds: &Aabb, h: f64) -> Self {
        let cells = |i: usize| (((bounds.size()[i]) / h + EPS).ceil() as usize).max(1);
        let (nx, ny, nz) = (cells(0), cells(1), cells(2).min(LEVELS));
        Self { origin: bounds.min, h, nx, ny, nz, columns: vec![0; nx * ny] }
    }

    /// 🚧️ Blocks every cell `outside` rejects; it receives the cell's box.
    #[inline]
    pub fn block(&mut self, outside: &dyn Fn(&Aabb) -> bool) {
        for j in 0..self.ny {
            for i in 0..self.nx {
                for k in 0..self.nz {
                    let min = [self.origin[0] + i as f64 * self.h, self.origin[1] + j as f64 * self.h, self.origin[2] + k as f64 * self.h];
                    if outside(&Aabb { min, max: [min[0] + self.h, min[1] + self.h, min[2] + self.h] }) {
                        self.columns[j * self.nx + i] |= 1u128 << k;
                    }
                }
            }
        }
    }

    /// 🖨️ Marks a mask whose solid sits at `position`, rounding outwards when off the lattice.
    pub fn stamp(&mut self, mask: &Mask, position: V3) {
        let at = |a: usize| (position[a] + mask.origin[a] - self.origin[a]) / self.h;
        let aligned = |a: usize| (at(a) - at(a).round()).abs() <= 1e-4;
        let lattice = |a: usize| if aligned(a) { at(a).round() } else { at(a).floor() } as i64;
        let extra = |a: usize| i64::from(!aligned(a));
        let (bi, bj, bk) = (lattice(0), lattice(1), lattice(2));
        for &(column, from, length) in &mask.runs {
            let (a, b) = ((column as usize % mask.nx) as i64, (column as usize / mask.nx) as i64);
            let low = (bk + i64::from(from)).clamp(0, self.nz as i64) as usize;
            let high = (bk + i64::from(from) + i64::from(length) + extra(2)).clamp(0, self.nz as i64) as usize;
            let bits = span(low, high);
            for j in bj + b..=bj + b + extra(1) {
                for i in bi + a..=bi + a + extra(0) {
                    if i >= 0 && j >= 0 && (i as usize) < self.nx && (j as usize) < self.ny {
                        self.columns[j as usize * self.nx + i as usize] |= bits;
                    }
                }
            }
        }
    }

    /// 🔎️ Lowest free level at or above `lowest` and at most `highest` for a mask whose first cell
    /// is at column `(i, j)`; cells outside the grid are free.
    pub fn drop_level(&self, mask: &Mask, i: i64, j: i64, lowest: i64, highest: i64) -> Option<i64> {
        let mut forbidden: u128 = 0;
        let mut level = lowest.max(0);
        for &(column, from, length) in &mask.runs {
            let x = i + (column as usize % mask.nx) as i64;
            let y = j + (column as usize / mask.nx) as i64;
            if x < 0 || y < 0 || x as usize >= self.nx || y as usize >= self.ny {
                continue;
            }
            let occupied = self.columns[y as usize * self.nx + x as usize];
            if occupied == 0 {
                continue;
            }
            let mut hit = occupied >> from;
            let mut reach = 1u32;
            while reach < u32::from(length) {
                let step = reach.min(u32::from(length) - reach);
                hit |= hit >> step;
                reach += step;
            }
            forbidden |= hit;
            if forbidden >> level.min(127) & 1 == 1 {
                level += i64::from((forbidden >> level.min(127)).trailing_ones());
                if level > highest {
                    return None;
                }
            }
        }
        let free = if level >= 128 { level } else { level + i64::from((forbidden >> level).trailing_ones()) };
        (free <= highest).then_some(free)
    }
}
