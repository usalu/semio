//! ✂️ Production results of a layout: cut length, pierces, cut order and reusable remnants.

use crate::compiled::Model;
use crate::layout::PlanarPlacement;
use crate::problem::{PlanarProblem, Point};
use crate::shape::Aabb;
use semio_s_plugin_nest_foundation::{InstanceId, StockId};
use semio_s_plugin_nest_geometry::layout::{placed_rings, ring_encloses, shared_cut_length};
use std::collections::BTreeMap;

pub use semio_s_plugin_nest_geometry::layout::{rectangular_remnants as leftovers, CutPlan, Remnant};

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
    out.shared_length = segments.values().map(|list| shared_cut_length(list, model.problem.rules.kerf)).sum();
    out.length -= out.shared_length;
    for (_, mut parts) in sheets {
        let hosts: BTreeMap<InstanceId, Vec<InstanceId>> = parts
            .iter()
            .map(|&(guest, bounds)| {
                let probe = shapes[&guest][0][0];
                let hosts = parts.iter().filter(|&&(host, outer)| host != guest && outer.min[0] <= bounds.min[0] && outer.min[1] <= bounds.min[1] && outer.max[0] >= bounds.max[0] && outer.max[1] >= bounds.max[1] && shapes[&host].iter().skip(1).any(|hole| ring_encloses(hole, probe))).map(|&(host, _)| host).collect();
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

/// ✂️ Compiles the problem and plans the cutting.
pub fn cut_plan(problem: &PlanarProblem, layout: &[PlanarPlacement]) -> CutPlan {
    Model::new(problem.clone()).map(|model| plan(&model, layout)).unwrap_or_default()
}

/// ♻️ Compiles the problem and lists leftovers at least `least` millimetres wide and high.
pub fn remnants(problem: &PlanarProblem, layout: &[PlanarPlacement], least: f64) -> Vec<Remnant> {
    Model::new(problem.clone()).map(|model| leftovers(&model, layout, least)).unwrap_or_default()
}
