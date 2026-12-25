//! 🧮️ The solver's own quick predicates: containment, conflict, support and unloading. Every layout
//! they accept is judged again, independently, before it is published.

use crate::math::{add, sub, Aabb, Quat, V3};
use crate::model::Model;
use crate::problem::LoadingSide;
use crate::shape::{clash, confined, Solid, EPS};
use semio_s_plugin_nest_foundation::{InstanceId, StockId, ViolationKind};
use std::collections::BTreeMap;
use std::sync::Arc;

/// 🤝️ Vertical gap up to which two parts count as touching.
pub const CONTACT: f64 = 0.5;

const BAND: f64 = 1.0;
const PROBES: usize = 12;

/// 🧊️ A placed part with its geometry resolved.
#[derive(Clone, Debug)]
pub struct Body {
    pub instance: InstanceId,
    pub stock: StockId,
    pub rotation: Quat,
    pub position: V3,
    pub solid: Arc<Solid>,
}

impl Body {
    /// 📦️ World bounding box.
    pub fn bounds(&self) -> Aabb {
        self.solid.bounds.shifted(self.position)
    }
}

/// 🫙️ Whether a body stays inside its container and away from its walls.
pub fn inside(model: &Model, body: &Body) -> bool {
    let bin = &model.bins[body.stock.stock as usize];
    let container = &model.problem.containers[body.stock.stock as usize];
    if let Some(hull) = &bin.hull {
        return confined(&body.solid, body.position, hull, container.wall_clearance);
    }
    let b = body.bounds();
    if (0..3).any(|i| b.min[i] < bin.interior.min[i] - EPS || b.max[i] > bin.interior.max[i] + EPS) {
        return false;
    }
    bin.round.is_none_or(|(centre, radius)| {
        body.solid.triangles.iter().flatten().all(|&v| {
            let p = add(v, body.position);
            let (x, y) = (p[0] - centre, p[1] - centre);
            x * x + y * y <= (radius + EPS) * (radius + EPS)
        })
    })
}

/// 💥️ The violation two bodies of one container commit, if any.
pub fn conflict(model: &Model, a: &Body, b: &Body) -> Option<ViolationKind> {
    let gap = model.problem.pair_clearance(a.instance.part, b.instance.part);
    if !clash(&a.solid, a.position, &b.solid, b.position, gap) {
        return None;
    }
    Some(if clash(&a.solid, a.position, &b.solid, b.position, 0.0) { ViolationKind::Overlap } else { ViolationKind::Spacing })
}

/// 🚧️ Whether a body hits an obstacle of its container.
pub fn obstructed(model: &Model, body: &Body) -> bool {
    let gap = model.problem.rules.clearance.max(model.problem.parts[body.instance.part as usize].clearance);
    model.bins[body.stock.stock as usize].obstacles.iter().any(|(s, t)| clash(&body.solid, body.position, s, *t, gap))
}

fn below_matter(model: &Model, stock: StockId, p: V3) -> bool {
    let bin = &model.bins[stock.stock as usize];
    p[2] <= bin.interior.min[2]
        || bin.hull.as_ref().is_some_and(|h| !h.contains(p))
        || bin.obstacles.iter().any(|(s, t)| s.contains(sub(p, *t)))
}

fn lowest(solid: &Solid, x: f64, y: f64) -> Option<f64> {
    let mut best: Option<f64> = None;
    for t in &solid.triangles {
        let d = (t[1][1] - t[2][1]) * (t[0][0] - t[2][0]) + (t[2][0] - t[1][0]) * (t[0][1] - t[2][1]);
        if d.abs() < 1e-12 {
            continue;
        }
        let a = ((t[1][1] - t[2][1]) * (x - t[2][0]) + (t[2][0] - t[1][0]) * (y - t[2][1])) / d;
        let b = ((t[2][1] - t[0][1]) * (x - t[2][0]) + (t[0][0] - t[2][0]) * (y - t[2][1])) / d;
        let c = 1.0 - a - b;
        if a >= -1e-9 && b >= -1e-9 && c >= -1e-9 {
            let z = a * t[0][2] + b * t[1][2] + c * t[2][2];
            best = Some(best.map_or(z, |v| v.min(z)));
        }
    }
    best
}

/// 🪵️ Share of a body's base resting on something, and the contact area per supporting body.
pub fn support(model: &Model, bodies: &[Body], body: &Body) -> (f64, Vec<(usize, f64)>) {
    let b = body.bounds();
    let floor = &model.bins[body.stock.stock as usize];
    let on_floor = floor.hull.is_none() && b.min[2] <= floor.interior.min[2] + CONTACT;
    let under: Vec<usize> = (0..bodies.len())
        .filter(|&i| {
            if bodies[i].stock != body.stock || bodies[i].instance == body.instance {
                return false;
            }
            let o = bodies[i].bounds();
            o.min[0] < b.max[0] && b.min[0] < o.max[0] && o.min[1] < b.max[1] && b.min[1] < o.max[1] && o.min[2] < b.min[2] + CONTACT && o.max[2] > b.min[2] - CONTACT
        })
        .collect();
    let exact = body.solid.boxy && floor.hull.is_none() && floor.obstacles.iter().all(|(s, _)| s.boxy) && under.iter().all(|&i| bodies[i].solid.boxy);
    if exact {
        let base = (b.max[0] - b.min[0]) * (b.max[1] - b.min[1]);
        let flat = |o: &Aabb| {
            if (o.max[2] - b.min[2]).abs() > CONTACT {
                return 0.0;
            }
            (o.max[0].min(b.max[0]) - o.min[0].max(b.min[0])).max(0.0) * (o.max[1].min(b.max[1]) - o.min[1].max(b.min[1])).max(0.0)
        };
        let contacts: Vec<(usize, f64)> = under.iter().map(|&i| (i, flat(&bodies[i].bounds()))).filter(|&(_, a)| a > EPS).collect();
        if on_floor {
            return (1.0, contacts);
        }
        let resting: f64 = contacts.iter().map(|c| c.1).sum::<f64>() + floor.obstacles.iter().map(|(s, t)| flat(&s.bounds.shifted(*t))).sum::<f64>();
        return ((resting / base).min(1.0), contacts);
    }
    let size = b.size();
    let (mut base, mut held) = (0u32, 0u32);
    let mut touch: BTreeMap<usize, f64> = BTreeMap::new();
    let cell = size[0] * size[1] / (PROBES * PROBES) as f64;
    for i in 0..PROBES {
        for j in 0..PROBES {
            let x = b.min[0] + size[0] * (i as f64 + 0.5) / PROBES as f64;
            let y = b.min[1] + size[1] * (j as f64 + 0.5) / PROBES as f64;
            let Some(z) = lowest(&body.solid, x - body.position[0], y - body.position[1]) else { continue };
            let world = z + body.position[2];
            let probe = [x, y, world - CONTACT];
            let matter = below_matter(model, body.stock, probe);
            let carrier = under.iter().copied().find(|&k| bodies[k].solid.contains(sub(probe, bodies[k].position)));
            if let Some(k) = carrier {
                *touch.entry(k).or_insert(0.0) += cell;
            }
            if world <= b.min[2] + BAND {
                base += 1;
                held += u32::from(matter || carrier.is_some());
            }
        }
    }
    let ratio = if on_floor { 1.0 } else if base == 0 { 0.0 } else { f64::from(held) / f64::from(base) };
    (ratio, touch.into_iter().collect())
}

/// 🚏️ Whether `blocker`, unloaded later, stands in the way of `first`.
pub fn blocks_unloading(side: LoadingSide, first: &Aabb, blocker: &Aabb) -> bool {
    let (axis, sign) = side.direction();
    let shares = |i: usize| first.min[i] < blocker.max[i] - EPS && blocker.min[i] < first.max[i] - EPS;
    let ahead = if sign > 0.0 { blocker.min[axis] >= first.max[axis] - EPS } else { blocker.max[axis] <= first.min[axis] + EPS };
    let above = shares(0) && shares(1) && blocker.min[2] >= first.max[2] - EPS;
    (ahead && (0..3).filter(|&i| i != axis).all(shares)) || above
}

/// 🚪️ Whether `body` can leave its container along one axis past the `present` bodies.
pub fn slides_out(model: &Model, bodies: &[Body], present: &dyn Fn(usize) -> bool, body: &Body, axis: usize, sign: f64) -> bool {
    let start = body.bounds();
    let limit = &model.bins[body.stock.stock as usize].interior;
    let mut swept = start;
    if sign > 0.0 {
        swept.max[axis] = limit.max[axis];
    } else {
        swept.min[axis] = limit.min[axis];
    }
    let in_the_way = |solid: &Solid, at: V3| {
        if !swept.overlaps(&solid.bounds.shifted(at), EPS) {
            return false;
        }
        if body.solid.boxy && solid.boxy {
            return true;
        }
        let travel = if sign > 0.0 { limit.max[axis] - start.min[axis] } else { start.max[axis] - limit.min[axis] };
        let stride = (start.size()[axis].min(solid.bounds.size()[axis]) * 0.25).max(travel / 256.0).max(EPS);
        (1..=(travel / stride).ceil() as u32).any(|k| {
            let mut moved = body.position;
            moved[axis] += sign * stride * f64::from(k);
            clash(&body.solid, moved, solid, at, 0.0)
        })
    };
    !bodies.iter().enumerate().any(|(i, o)| o.instance != body.instance && present(i) && o.stock == body.stock && in_the_way(&o.solid, o.position))
        && !model.bins[body.stock.stock as usize].obstacles.iter().any(|(s, t)| in_the_way(s, *t))
}

/// ⚖️ Whether a cargo centre of mass respects the balance rule of its container.
pub fn balanced(model: &Model, stock: StockId, centre: V3) -> bool {
    model.problem.rules.balance.is_none_or(|limit| {
        let b = &model.bins[stock.stock as usize].interior;
        let middle = b.centre();
        let size = b.size();
        (centre[0] - middle[0]).abs() <= limit.x * size[0] + EPS && (centre[1] - middle[1]).abs() <= limit.y * size[1] + EPS
    })
}
