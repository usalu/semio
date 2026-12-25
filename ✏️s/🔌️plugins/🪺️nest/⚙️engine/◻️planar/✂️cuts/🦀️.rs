//! ✂️ Production results of a layout: cut length, pierces, cut order and reusable remnants.

use crate::compiled::{transform, Model};
use crate::layout::PlanarPlacement;
use crate::problem::{PlanarProblem, Point};
use crate::shape::Aabb;
use semio_s_plugin_nest_foundation::{trig, InstanceId, StockId};
use std::collections::BTreeMap;

/// 🔪️ How a layout is cut.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CutPlan {
    /// 📏️ Total cutter travel along contours, with shared straight edges counted once under common-line cutting.
    pub length: f64,
    pub shared_length: f64,
    pub pierces: u32,
    /// 📋️ Sheet by sheet, nearest part next; holes are cut before the outline of their part.
    pub order: Vec<InstanceId>,
}

/// ♻️ A rectangle of sheet left over for later jobs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Remnant {
    pub stock: StockId,
    pub min: Point,
    pub max: Point,
}

impl Remnant {
    /// 📐️ Area of the leftover.
    pub fn area(&self) -> f64 {
        (self.max[0] - self.min[0]) * (self.max[1] - self.min[1])
    }
}

fn placed_rings(model: &Model, placement: &PlanarPlacement) -> Vec<Vec<Point>> {
    let Some(part) = model.parts.get(placement.instance.part as usize) else { return Vec::new() };
    let (sin, cos) = trig::sin_cos(placement.pose.angle);
    part.rings.iter().map(|ring| ring.iter().map(|&p| {
        let q = transform(p, sin, cos, placement.pose.mirrored);
        [q[0] + placement.pose.x, q[1] + placement.pose.y]
    }).collect()).collect()
}

fn encloses(ring: &[Point], p: Point) -> bool {
    (0..ring.len()).map(|i| (ring[i], ring[(i + 1) % ring.len()])).filter(|(a, b)| (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0])).count() % 2 == 1
}

fn shared(segments: &[(usize, Point, Point)], gap: f64) -> f64 {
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
            let next = lines.get(&(bucket + 1, horizontal)).unwrap_or(&empty);
            for &(other, other_level, other_low, other_high) in list.iter().skip(i + 1).chain(next) {
                if owner != other && (level - other_level).abs() <= gap + 1e-3 {
                    total += (high.min(other_high) - low.max(other_low)).max(0.0);
                }
            }
        }
    }
    total
}

/// ✂️ Plans the cutting of a layout.
pub fn plan(model: &Model, layout: &[PlanarPlacement]) -> CutPlan {
    let mut out = CutPlan::default();
    let mut sheets: BTreeMap<StockId, Vec<(InstanceId, Aabb)>> = BTreeMap::new();
    let mut segments: BTreeMap<StockId, Vec<(usize, Point, Point)>> = BTreeMap::new();
    let mut shapes: BTreeMap<InstanceId, Vec<Vec<Point>>> = BTreeMap::new();
    for (index, placement) in layout.iter().enumerate() {
        let rings = placed_rings(model, placement);
        let Some(outline) = rings.first() else { continue };
        let part = &model.parts[placement.instance.part as usize];
        out.length += part.cut_length;
        out.pierces += rings.len() as u32;
        sheets.entry(placement.stock).or_default().push((placement.instance, Aabb::of(outline)));
        if model.problem.rules.common_line {
            let list = segments.entry(placement.stock).or_default();
            for ring in &rings {
                list.extend((0..ring.len()).map(|i| (index, ring[i], ring[(i + 1) % ring.len()])));
            }
        }
        shapes.insert(placement.instance, rings);
    }
    out.shared_length = segments.values().map(|list| shared(list, model.problem.rules.kerf)).sum();
    out.length -= out.shared_length;
    for (_, mut parts) in sheets {
        let hosts: BTreeMap<InstanceId, Vec<InstanceId>> = parts
            .iter()
            .map(|&(guest, bounds)| {
                let probe = shapes[&guest][0][0];
                let hosts = parts.iter().filter(|&&(host, outer)| host != guest && outer.min[0] <= bounds.min[0] && outer.min[1] <= bounds.min[1] && outer.max[0] >= bounds.max[0] && outer.max[1] >= bounds.max[1] && shapes[&host].iter().skip(1).any(|hole| encloses(hole, probe))).map(|&(host, _)| host).collect();
                (guest, hosts)
            })
            .collect();
        let mut head = [0.0, 0.0];
        while !parts.is_empty() {
            let distance = |b: &Aabb| (b.min[0] - head[0]).powi(2) + (b.min[1] - head[1]).powi(2);
            let ready = |id: InstanceId| parts.iter().all(|(other, _)| !hosts[other].contains(&id));
            let best = (0..parts.len()).filter(|&i| ready(parts[i].0)).min_by(|&a, &b| distance(&parts[a].1).total_cmp(&distance(&parts[b].1))).unwrap_or(0);
            let (instance, bounds) = parts.swap_remove(best);
            head = bounds.min;
            out.order.push(instance);
        }
    }
    out
}

/// ♻️ The largest free rectangles of every used rectangular sheet: beside and above the parts.
pub fn leftovers(model: &Model, layout: &[PlanarPlacement], least: f64) -> Vec<Remnant> {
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

/// ✂️ Compiles the problem and plans the cutting.
pub fn cut_plan(problem: &PlanarProblem, layout: &[PlanarPlacement]) -> CutPlan {
    Model::new(problem.clone()).map(|model| plan(&model, layout)).unwrap_or_default()
}

/// ♻️ Compiles the problem and lists leftovers at least `least` millimetres wide and high.
pub fn remnants(problem: &PlanarProblem, layout: &[PlanarPlacement], least: f64) -> Vec<Remnant> {
    Model::new(problem.clone()).map(|model| leftovers(&model, layout, least)).unwrap_or_default()
}
