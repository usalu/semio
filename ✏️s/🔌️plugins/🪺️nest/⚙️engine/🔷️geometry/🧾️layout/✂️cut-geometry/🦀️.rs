//! ✂️ Geometry primitives for cuts and reusable sheet remnants.

use super::{PlanarPlacement, Remnant};
use crate::compiled::{transform, Model};
use crate::problem::Point;
use crate::shape::Aabb;
use semio_s_plugin_nest_foundation::{trig, StockId};
use std::collections::BTreeMap;

/// 📍️ Transforms the compiled outline and holes into the placement's stock frame.
pub fn placed_rings(model: &Model, placement: &PlanarPlacement) -> Vec<Vec<Point>> {
    let Some(part) = model.parts.get(placement.instance.part as usize) else { return Vec::new() };
    let (sin, cos) = trig::sin_cos(placement.pose.angle);
    part.rings.iter().map(|ring| ring.iter().map(|&p| {
        let q = transform(p, sin, cos, placement.pose.mirrored);
        [q[0] + placement.pose.x, q[1] + placement.pose.y]
    }).collect()).collect()
}

/// 📍️ Tests whether the cut-order probe falls inside a ring.
pub fn ring_encloses(ring: &[Point], p: Point) -> bool {
    (0..ring.len()).map(|i| (ring[i], ring[(i + 1) % ring.len()])).filter(|(a, b)| (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0])).count() % 2 == 1
}

/// 📏️ Sums the shared lengths of axis-aligned segments owned by different parts.
pub fn shared_cut_length(segments: &[(usize, Point, Point)], gap: f64) -> f64 {
    let mut lines: BTreeMap<(i64, bool), Vec<(usize, f64, f64, f64)>> = BTreeMap::new();
    for &(owner, a, b) in segments {
        for axis in [0, 1] {
            let other = 1 - axis;
            if (a[other] - b[other]).abs() < 1e-6 {
                lines.entry(((a[other] / (gap + 1.0)).floor() as i64, axis == 0)).or_default().push((owner, a[other], a[axis].min(b[axis]), a[axis].max(b[axis])));
            }
        }
    }
    let mut total = 0.0;
    let empty = Vec::new();
    for (&(bucket, horizontal), list) in &lines {
        for (i, &(owner, level, low, high)) in list.iter().enumerate() {
            let next = bucket.checked_add(1).and_then(|next| lines.get(&(next, horizontal))).unwrap_or(&empty);
            for &(other, other_level, other_low, other_high) in list.iter().skip(i + 1).chain(next) {
                if owner != other && (level - other_level).abs() <= gap + 1e-3 {
                    total += (high.min(other_high) - low.max(other_low)).max(0.0);
                }
            }
        }
    }
    total
}

/// ♻️ The largest free rectangles of every used rectangular sheet: beside and above the parts.
pub fn rectangular_remnants(model: &Model, layout: &[PlanarPlacement], least: f64) -> Vec<Remnant> {
    let mut used: BTreeMap<StockId, Aabb> = BTreeMap::new();
    for placement in layout {
        for p in placed_rings(model, placement).first().into_iter().flatten() {
            used.entry(placement.stock).or_insert(Aabb::EMPTY).add(*p);
        }
    }
    let gap = model.problem.rules.kerf + model.problem.rules.spacing;
    let mut out = Vec::new();
    for (id, filled) in used {
        let Some(stock) = model.stock.get(id.stock as usize) else { continue };
        if stock.border.is_some() || !stock.obstacles.is_empty() {
            continue;
        }
        let inner = stock.inner;
        let mut strips = vec![
            Remnant { stock: id, min: [filled.max[0] + gap, inner.min[1]], max: inner.max },
            Remnant { stock: id, min: inner.min, max: [filled.min[0] - gap, inner.max[1]] },
            Remnant { stock: id, min: [inner.min[0], filled.max[1] + gap], max: inner.max },
            Remnant { stock: id, min: inner.min, max: [inner.max[0], filled.min[1] - gap] },
        ];
        let valid = |r: &Remnant| r.max[0] - r.min[0] >= least && r.max[1] - r.min[1] >= least;
        strips.retain(valid);
        strips.sort_by(|a, b| b.area().total_cmp(&a.area()));
        let mut kept: Vec<Remnant> = Vec::new();
        for mut strip in strips {
            for other in &kept {
                for axis in [0, 1] {
                    if other.min[axis] > inner.min[axis] && other.max[1 - axis] >= inner.max[1 - axis] && other.min[1 - axis] <= inner.min[1 - axis] {
                        strip.max[axis] = strip.max[axis].min(other.min[axis] - gap);
                    }
                    if other.max[axis] < inner.max[axis] && other.max[1 - axis] >= inner.max[1 - axis] && other.min[1 - axis] <= inner.min[1 - axis] {
                        strip.min[axis] = strip.min[axis].max(other.max[axis] + gap);
                    }
                }
            }
            if valid(&strip) {
                kept.push(strip);
            }
        }
        out.extend(kept);
    }
    out
}
