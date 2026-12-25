//! 🫧️ Overlap minimising compression: the load is forced under a lower ceiling, overlapping parts
//! are moved one at a time to where they overlap least, and pairs that stay in conflict grow heavier
//! until the conflict is worth resolving.

use crate::load::{Context, Load};
use crate::math::{Aabb, V3};
use crate::rules::Body;
use crate::search::Holds;
use crate::shape::{clash, EPS};
use semio_s_plugin_nest_foundation::{InstanceId, Rng};
use std::collections::{BTreeMap, BTreeSet};

const NEIGHBOUR_SITES: usize = 48;
const RANDOM_SITES: u32 = 16;
const WEIGHT_STEP: f64 = 0.3;
/// 🍰️ Sites of a voxel load tried per work unit.
const SLICE: usize = 16;

/// 🚚️ A move in progress: the body being moved, the sites still to try and the best so far as
/// overlap, height and position.
#[derive(Clone, Debug)]
pub struct Shift {
    pub index: usize,
    pub sites: Vec<V3>,
    pub best: (f64, f64, V3),
}

/// ⚖️ How much the conflict of two bodies counts.
fn weight(weights: &BTreeMap<(u32, u32), f64>, a: usize, b: usize) -> f64 {
    1.0 + weights.get(&(a.min(b) as u32, a.max(b) as u32)).copied().unwrap_or(0.0)
}

/// 🫧️ A load under compression; bodies may overlap until it is solved.
#[derive(Clone, Debug)]
pub struct Squeeze {
    pub bodies: Vec<Body>,
    pub weights: BTreeMap<(u32, u32), f64>,
    pub ceiling: f64,
    pub moves: u32,
    pub shift: Option<Shift>,
}

/// 🏁️ Where a compression stands.
#[derive(Debug)]
pub enum Progress {
    Working,
    Solved(Load),
    Abandoned,
}

fn inflated(body: &Body, gap: f64) -> Aabb {
    let mut b = body.bounds();
    b.max = b.max.map(|v| v + gap);
    b
}

/// 📏️ Volume two bodies of one container fight over, zero when they respect each other.
pub fn penalty(context: &Context, a: &Body, b: &Body) -> f64 {
    if a.stock != b.stock {
        return 0.0;
    }
    let gap = context.model.problem.pair_clearance(a.instance.part, b.instance.part);
    let shared = inflated(a, gap).intersection_volume(&inflated(b, gap));
    if shared <= EPS || a.solid.boxy && b.solid.boxy {
        return if shared <= EPS { 0.0 } else { shared };
    }
    if clash(&a.solid, a.position, &b.solid, b.position, gap) { shared } else { 0.0 }
}

impl Squeeze {
    /// 🗜️ Lowers the ceiling of an incumbent by a few percent; `None` when some part cannot go lower.
    pub fn start(context: &Context, holds: &Holds, incumbent: &[Body], rng: &mut Rng) -> Option<Self> {
        let top = incumbent.iter().map(|b| b.bounds().max[2]).fold(0.0, f64::max);
        let ceiling = top - (top * (0.005 + 0.035 * rng.next_f64())).max(0.5);
        let mut bodies = incumbent.to_vec();
        for body in &mut bodies {
            let bounds = body.bounds();
            if bounds.max[2] <= ceiling {
                continue;
            }
            let floor = context.model.bins[body.stock.stock as usize].interior.min[2];
            if holds.fixes(body.instance) || bounds.size()[2] > ceiling - floor {
                return None;
            }
            body.position[2] -= bounds.max[2] - ceiling;
        }
        (bodies.len() > 1).then_some(Self { bodies, weights: BTreeMap::new(), ceiling, moves: 0, shift: None })
    }

    fn conflicts(&self, context: &Context) -> Vec<(usize, usize, f64)> {
        let mut sweep: Vec<usize> = (0..self.bodies.len()).collect();
        sweep.sort_by(|&a, &b| self.bodies[a].bounds().min[0].total_cmp(&self.bodies[b].bounds().min[0]).then(a.cmp(&b)));
        let mut out = Vec::new();
        for (k, &i) in sweep.iter().enumerate() {
            let right = self.bodies[i].bounds().max[0] + context.gap;
            for &j in sweep[k + 1..].iter().take_while(|&&j| self.bodies[j].bounds().min[0] <= right) {
                let p = penalty(context, &self.bodies[i], &self.bodies[j]);
                if p > 0.0 {
                    out.push((i.min(j), i.max(j), p));
                }
            }
        }
        out
    }

    /// 👁️ Overlapping instances and the overlapped share of the cargo volume.
    pub fn overlapping(&self, context: &Context) -> (Vec<InstanceId>, f64) {
        let conflicts = self.conflicts(context);
        let ids: BTreeSet<InstanceId> = conflicts.iter().flat_map(|c| [self.bodies[c.0].instance, self.bodies[c.1].instance]).collect();
        let total: f64 = self.bodies.iter().map(|b| b.solid.volume).sum();
        (ids.into_iter().collect(), conflicts.iter().map(|c| c.2).sum::<f64>() / total.max(EPS))
    }

    fn sites(&self, context: &Context, index: usize, rng: &mut Rng) -> Vec<V3> {
        let body = &self.bodies[index];
        let local = body.solid.bounds;
        let interior = context.model.bins[body.stock.stock as usize].interior;
        let gap = context.gap;
        let low: V3 = std::array::from_fn(|i| interior.min[i] - local.min[i]);
        let high: V3 = std::array::from_fn(|i| if i == 2 { self.ceiling.min(interior.max[i]) - local.max[i] } else { interior.max[i] - local.max[i] });
        let clamp = |p: V3| -> V3 { std::array::from_fn(|i| p[i].min(high[i]).max(low[i])) };
        let neighbours: Vec<usize> = (0..self.bodies.len()).filter(|&j| j != index && self.bodies[j].stock == body.stock).collect();
        let mut sites = vec![body.position];
        for _ in 0..NEIGHBOUR_SITES.min(neighbours.len() * 6) {
            let other = self.bodies[neighbours[rng.next_range(0, neighbours.len() as u64) as usize]].bounds();
            let axis = rng.next_range(0, 3) as usize;
            let mut p: V3 = std::array::from_fn(|i| other.min[i] - local.min[i]);
            p[axis] = if rng.next_range(0, 2) == 0 { other.max[axis] + gap - local.min[axis] } else { other.min[axis] - gap - local.max[axis] };
            sites.push(clamp(p));
            let mut slid = body.position;
            slid[axis] = p[axis];
            sites.push(clamp(slid));
        }
        for _ in 0..RANDOM_SITES {
            sites.push(clamp(std::array::from_fn(|i| low[i] + (high[i] - low[i]).max(0.0) * rng.next_f64())));
        }
        sites
    }

    /// ⏭️ Tries some sites for the worst offender, or finishes.
    pub fn step(&mut self, context: &Context, holds: &Holds, rng: &mut Rng) -> Progress {
        let mut shift = match self.shift.take() {
            Some(shift) => shift,
            None => match self.pick(context, holds, rng) {
                Ok(shift) => shift,
                Err(progress) => return progress,
            },
        };
        let count = if context.boxes { shift.sites.len() } else { SLICE.min(shift.sites.len()) };
        let mut body = self.bodies[shift.index].clone();
        for site in shift.sites.drain(..count) {
            body.position = site;
            let mut cost = 0.0;
            for (j, other) in self.bodies.iter().enumerate() {
                if j != shift.index {
                    cost += weight(&self.weights, shift.index, j) * penalty(context, &body, other);
                    if cost > shift.best.0 {
                        break;
                    }
                }
            }
            if cost < shift.best.0 || cost == shift.best.0 && site[2] < shift.best.1 {
                shift.best = (cost, site[2], site);
            }
        }
        if shift.sites.is_empty() {
            self.bodies[shift.index].position = shift.best.2;
        } else {
            self.shift = Some(shift);
        }
        Progress::Working
    }

    /// 🎯️ Chooses whom to move next and makes its conflicts heavier.
    fn pick(&mut self, context: &Context, holds: &Holds, rng: &mut Rng) -> Result<Shift, Progress> {
        let conflicts = self.conflicts(context);
        if conflicts.is_empty() {
            return Err(self.finish(context, holds));
        }
        if self.moves as usize >= 4 * self.bodies.len() + 64 {
            return Err(Progress::Abandoned);
        }
        self.moves += 1;
        let mut load: BTreeMap<usize, f64> = BTreeMap::new();
        for &(a, b, p) in &conflicts {
            for i in [a, b] {
                if !holds.fixes(self.bodies[i].instance) {
                    *load.entry(i).or_insert(0.0) += p * weight(&self.weights, a, b);
                }
            }
        }
        if load.is_empty() {
            return Err(Progress::Abandoned);
        }
        let total: f64 = load.values().sum();
        let mut pick = rng.next_f64() * total;
        let index = load.iter().find(|(_, &v)| {
            pick -= v;
            pick <= 0.0
        });
        let index = *index.or_else(|| load.iter().next_back()).map(|e| e.0).expect("non empty");
        let sites = self.sites(context, index, rng);
        for (a, b, _) in conflicts {
            *self.weights.entry((a as u32, b as u32)).or_insert(0.0) += WEIGHT_STEP;
        }
        Ok(Shift { index, sites, best: (f64::INFINITY, f64::INFINITY, self.bodies[index].position) })
    }

    fn finish(&self, context: &Context, holds: &Holds) -> Progress {
        let mut bodies = self.bodies.clone();
        bodies.sort_by(|a, b| a.bounds().min[2].total_cmp(&b.bounds().min[2]).then(a.instance.cmp(&b.instance)));
        bodies.sort_by_key(|b| !holds.fixes(b.instance));
        let mut load = Load::new(64);
        for mut body in bodies {
            if holds.fixes(body.instance) {
                let rests = if context.contacts { crate::rules::support(&context.model, &load.bodies, &body).1 } else { Vec::new() };
                load.push(context, body, rests);
                continue;
            }
            if context.model.problem.rules.gravity {
                let reach = body.bounds().min[2] - context.model.bins[body.stock.stock as usize].interior.min[2];
                if reach > EPS {
                    body = crate::place::slide(context, &load, body, 2, -1.0, reach, 0.01);
                }
            }
            match load.admit(context, &body, f64::INFINITY) {
                Some(rests) if load.free_of_clashes(context, &body) => load.push(context, body, rests),
                _ => return Progress::Abandoned,
            }
        }
        Progress::Solved(load)
    }
}
