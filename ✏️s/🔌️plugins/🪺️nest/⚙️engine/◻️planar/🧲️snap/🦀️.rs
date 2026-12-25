//! 🧲️ The nearest pose at which a dragged part fits, using the solver's own collision engine.

use crate::compiled::Model;
use crate::layout::{PlanarPlacement, PlanarPose};
use crate::problem::PlanarProblem;
use crate::world::World;
use semio_s_plugin_nest_foundation::trig;

/// 🧲️ Closest pose to `moved` that fits among the other parts of `layout`, for snapping while dragging.
pub fn snap(model: &Model, layout: &[PlanarPlacement], moved: PlanarPlacement) -> Option<PlanarPose> {
    let item = model.index_of(moved.instance)?;
    let stock = moved.stock.stock as usize;
    model.problem.stock.get(stock)?;
    let mut world = World::new(model);
    for placement in layout {
        if let Some(other) = model.index_of(placement.instance) {
            if other != item && model.problem.stock.get(placement.stock.stock as usize).is_some() {
                world.put_pose(model, other, placement.stock, placement.pose);
            }
        }
    }
    let sheet = world.open(model, moved.stock);
    let part = &model.parts[moved.instance.part as usize];
    let shape = part.orient(moved.pose.angle, moved.pose.mirrored);
    let origin = [moved.pose.x, moved.pose.y];
    let pose = |at: [f64; 2]| PlanarPose { x: at[0], y: at[1], ..moved.pose };
    let fits = |at| world.fits(model, sheet, item, &shape, at);
    if fits(origin) {
        return Some(pose(origin));
    }
    let size = shape.bounds.width().max(shape.bounds.height());
    let limit = model.stock[stock].bounds.width().max(model.stock[stock].bounds.height());
    let inner = model.stock[stock].inner;
    let clamped = [origin[0].clamp(inner.min[0] - shape.bounds.min[0], (inner.max[0] - shape.bounds.max[0]).max(inner.min[0] - shape.bounds.min[0])), origin[1].clamp(inner.min[1] - shape.bounds.min[1], (inner.max[1] - shape.bounds.max[1]).max(inner.min[1] - shape.bounds.min[1]))];
    let mut radius = size / 64.0;
    let mut best: Option<([f64; 2], f64)> = None;
    let distance = |at: [f64; 2]| (at[0] - origin[0]).powi(2) + (at[1] - origin[1]).powi(2);
    while radius < limit && best.is_none_or(|(_, d)| radius * radius < d) {
        for k in 0..32 {
            let (s, c) = trig::sin_cos(f64::from(k) * std::f64::consts::TAU / 32.0);
            for centre in [origin, clamped] {
                let mut outer = [centre[0] + radius * c, centre[1] + radius * s];
                if !fits(outer) {
                    continue;
                }
                let mut blocked = origin;
                for _ in 0..16 {
                    let middle = [(outer[0] + blocked[0]) * 0.5, (outer[1] + blocked[1]) * 0.5];
                    if fits(middle) {
                        outer = middle;
                    } else {
                        blocked = middle;
                    }
                }
                if best.is_none_or(|(_, d)| distance(outer) < d) {
                    best = Some((outer, distance(outer)));
                }
            }
        }
        radius *= 1.25;
    }
    best.map(|(at, _)| pose(at))
}

/// 🧲️ Compiles the problem and snaps the dragged placement.
pub fn nearest_valid(problem: &PlanarProblem, layout: &[PlanarPlacement], moved: PlanarPlacement) -> Option<PlanarPose> {
    snap(&Model::new(problem.clone()).ok()?, layout, moved)
}
