//! 🧲️ The valid pose closest to where the user is holding a part.

use crate::load::{Context, Load};
use crate::math::{length, sub, V3};
use crate::model::Model;
use crate::nester::{SpatialPlacement, SpatialPose};
use crate::problem::SpatialProblem;
use crate::rules::{Body, CONTACT};
use std::collections::BTreeSet;

const CANDIDATES: usize = 4096;

/// 🧲️ The nearest pose at which `moved` neither collides, leaves its container nor breaks a support
/// or stacking rule among `layout`; `None` when none is close.
pub fn nearest_valid(problem: &SpatialProblem, layout: &[SpatialPlacement], moved: SpatialPlacement) -> Option<SpatialPose> {
    problem.validate().ok()?;
    if !problem.has_instance(moved.instance) || !problem.has_stock(moved.stock) {
        return None;
    }
    let context = Context::new(Model::new(problem.clone()));
    let body = |p: &SpatialPlacement| {
        let rotation = crate::math::normalized(p.pose.rotation);
        Body { instance: p.instance, stock: p.stock, rotation, position: p.pose.position, solid: context.model.solid(p.instance.part, rotation) }
    };
    let mut others: Vec<Body> = layout.iter().filter(|p| p.instance != moved.instance && problem.has_instance(p.instance) && problem.has_stock(p.stock)).map(body).collect();
    others.sort_by(|a, b| a.bounds().min[2].total_cmp(&b.bounds().min[2]).then(a.instance.cmp(&b.instance)));
    let load = Load::replay(&context, others, 64);
    let start = body(&moved);
    let local = start.solid.bounds;
    let interior = context.model.bins[moved.stock.stock as usize].interior;
    let gap = context.gap;
    let clamp = |mut p: V3| {
        for i in 0..3 {
            p[i] = p[i].min(interior.max[i] - local.max[i]).max(interior.min[i] - local.min[i]);
        }
        p
    };
    let mut axes: [Vec<f64>; 3] = Default::default();
    let home = clamp(start.position);
    for (i, axis) in axes.iter_mut().enumerate() {
        axis.extend([home[i], interior.min[i] - local.min[i], interior.max[i] - local.max[i]]);
        for o in load.bodies.iter().filter(|o| o.stock == moved.stock) {
            let b = o.bounds();
            axis.extend([b.max[i] + gap - local.min[i], b.min[i] - gap - local.max[i], b.min[i] - local.min[i]]);
        }
        axis.sort_by(|a, b| (a - home[i]).abs().total_cmp(&(b - home[i]).abs()).then(a.total_cmp(b)));
        axis.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
        axis.truncate(24);
    }
    let mut candidates: Vec<V3> = Vec::new();
    for &x in &axes[0] {
        for &y in &axes[1] {
            candidates.extend(axes[2].iter().map(|&z| clamp([x, y, z])));
        }
    }
    candidates.sort_by(|a, b| length(sub(*a, moved.pose.position)).total_cmp(&length(sub(*b, moved.pose.position))));
    let mut tried = BTreeSet::new();
    candidates
        .into_iter()
        .filter(|p| tried.insert(p.map(|v| (v / CONTACT).round() as i64)))
        .take(CANDIDATES)
        .find_map(|position| {
            let body = Body { position, ..start.clone() };
            (load.free_of_clashes(&context, &body) && load.admit(&context, &body, f64::INFINITY).is_some()).then_some(SpatialPose { position, rotation: body.rotation })
        })
}
