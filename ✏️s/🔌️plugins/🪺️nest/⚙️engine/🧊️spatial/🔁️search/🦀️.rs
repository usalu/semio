//! 🔁️ One search lane: builds a load part by part, then repeatedly ruins a piece of its incumbent
//! and recreates it, under a lowered ceiling when height is the aim. Every step is one work unit.

use crate::load::{Context, Load};
use crate::math::{add, Aabb};
use crate::place::{best_spot, slide, Spot, Taste};
use crate::problem::SpatialObjective;
use crate::rules::{balanced, Body};
use crate::squeeze::{Progress, Squeeze};
use semio_s_plugin_nest_foundation::{InstanceId, Rng, StockId};
use std::collections::{BTreeMap, BTreeSet};

#[path = "📥️lane-queue.rs"]
pub(crate) mod lane_queue;

/// 🏆️ Lexicographic quality of a load, smaller first.
pub type Score = [f64; 6];

/// 🔢️ Orientations tried per insertion before all of them are.
const TRIED: usize = 6;

/// 🍰️ Orientations of a voxel load searched per work unit.
const SLICE: usize = 2;

/// 🤏️ Bodies compacted per work unit.
const COMPACTED: usize = 2;

/// 🔍️ An insertion in progress: the container candidate, how far through `order` it is and the best
/// position so far.
#[derive(Clone, Debug)]
pub struct Probe {
    pub stock: usize,
    pub next: usize,
    pub order: Vec<usize>,
    best: Option<Spot>,
}

/// ✋️ What the user decided about parts.
#[derive(Clone, Debug, Default)]
pub struct Holds {
    pub fixed: Vec<Body>,
    pub pinned: BTreeSet<InstanceId>,
    pub removed: BTreeSet<InstanceId>,
}

impl Holds {
    /// 🔒️ Whether an instance must stay exactly where it is.
    pub fn fixes(&self, instance: InstanceId) -> bool {
        self.fixed.iter().any(|b| b.instance == instance)
    }
}

/// ⚖️ Compares two scores.
pub fn better(context: &Context, a: &Score, b: &Score) -> bool {
    let compared = if let Some(limit) = context.model.problem.rules.volume_limit() {
        if a[0] != b[0] { return a[0] < b[0]; }
        if (a[1] - b[1]).abs() > crate::subset_sum::epsilon(limit) { return a[1] < b[1]; }
        2
    } else {
        0
    };
    a[compared..].iter().zip(&b[compared..]).find(|(x, y)| (*x - *y).abs() > 1e-7).is_some_and(|(x, y)| x < y)
}

/// 🏆️ Score of a set of bodies under the objective.
pub fn score(context: &Context, bodies: &[Body]) -> Score {
    let problem = &context.model.problem;
    let (mut served, mut volume, mut value, mut moment) = (0.0, 0.0, 0.0, 0.0);
    let mut used: BTreeMap<StockId, (f64, f64)> = BTreeMap::new();
    for b in bodies {
        let part = &problem.parts[b.instance.part as usize];
        let v = b.solid.volume;
        served += f64::from(part.priority) * v;
        volume += v;
        value += part.value;
        let bounds = b.bounds();
        moment += bounds.centre()[2] * v;
        let entry = used.entry(b.stock).or_insert((0.0, 0.0));
        entry.0 = entry.0.max(bounds.max[2]);
        entry.1 += v;
    }
    let containers = used.len() as f64;
    let cost: f64 = used.keys().map(|s| problem.containers[s.stock as usize].cost).sum();
    let height: f64 = used.values().map(|u| u.0).sum();
    let emptiest = used.values().map(|u| u.1).fold(f64::INFINITY, f64::min).min(volume);
    match problem.rules.objective {
        SpatialObjective::MinimiseHeight => [-served, -volume, containers, height, emptiest, moment],
        SpatialObjective::MinimiseContainers => [-served, -volume, containers, emptiest, height, moment],
        SpatialObjective::MinimiseCost => [-served, -volume, cost, emptiest, height, moment],
        SpatialObjective::MaximiseValue => [-served, -value, -volume, containers, height, moment],
        SpatialObjective::SubsetSum => {
            let limit = problem.rules.volume_limit().expect("validated volume limit");
            let overflow = (volume - limit - crate::subset_sum::epsilon(limit)).max(0.0);
            [overflow, -volume, -served, containers, height, moment]
        }
    }
}

/// 🛤️ A lane of the portfolio.
#[derive(Clone, Debug)]
pub struct Lane {
    pub rng: LaneRng,
    pub index: u8,
    pub load: Load,
    /// 📥️ Parts still to insert; the next one is last.
    pub queue: Vec<InstanceId>,
    pub failed: Vec<InstanceId>,
    pub incumbent: Vec<Body>,
    pub incumbent_score: Score,
    pub building: bool,
    pub stall: u64,
    pub iterations: u64,
    pub ceiling: f64,
    pub squeeze: Option<Squeeze>,
    /// ⏳️ Edits this lane has yet to make room for.
    pub pending: Vec<InstanceId>,
    pub probe: Option<Probe>,
    /// 🤏️ Next body to compact before the round settles.
    pub compacted: Option<usize>,
}

/// 🎲️ A random generator that can be cloned and checkpointed.
#[derive(Debug)]
pub struct LaneRng(pub Rng);

impl Clone for LaneRng {
    fn clone(&self) -> Self {
        Self(Rng::from_state(self.0.state()))
    }
}

fn resolution(index: u8) -> u32 {
    [64, 96, 48, 80][usize::from(index) % 4]
}

pub(crate) struct LaneOrderKey(u32, i32, bool, f64, u32, pub(crate) InstanceId);

impl Ord for LaneOrderKey {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.cmp(&other.0).then(self.1.cmp(&other.1)).then(self.2.cmp(&other.2))
            .then(self.3.total_cmp(&other.3)).then(other.4.cmp(&self.4)).then(other.5.cmp(&self.5))
    }
}
impl PartialOrd for LaneOrderKey { fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> { Some(self.cmp(other)) } }
impl PartialEq for LaneOrderKey { fn eq(&self, other: &Self) -> bool { self.cmp(other).is_eq() } }
impl Eq for LaneOrderKey {}

fn order_measure(context: &Context, part: usize, rule: u8) -> f64 {
    let solid = &context.model.orientations[part][0];
    let size = solid.bounds.size();
    match rule % 3 {
        0 => solid.volume,
        1 => size[0].max(size[1]).max(size[2]),
        _ => size[0] * size[1],
    }
}

pub(crate) fn lane_order_group(context: &Context, i: InstanceId, rule: u8, groups: &mut BTreeMap<u32, f64>) {
    if let Some(group) = context.model.problem.parts[i.part as usize].group {
        let size = groups.entry(group).or_insert(0.0);
        *size = size.max(order_measure(context, i.part as usize, rule));
    }
}

pub(crate) fn lane_order_key(context: &Context, i: InstanceId, rule: u8, noise: f64, rng: &mut Rng, groups: &BTreeMap<u32, f64>) -> LaneOrderKey {
    let problem = &context.model.problem;
    let part = &problem.parts[i.part as usize];
    let stop = if problem.rules.unload_order { part.stop.unwrap_or(u32::MAX) } else { 0 };
    let sturdy = !part.fragile && part.stackable;
    let size = part.group.map_or_else(|| order_measure(context, i.part as usize, rule), |group| groups[&group]) * (1.0 + noise * (rng.next_f64() - 0.5));
    LaneOrderKey(stop, part.priority, sturdy, size, part.group.unwrap_or(u32::MAX), i)
}

/// 🔀️ Order in which parts enter: later stops first, then priority, sturdiness, group and size.
/// The lane noise perturbs size.
pub fn order(context: &Context, instances: &mut [InstanceId], rule: u8, noise: f64, rng: &mut Rng) {
    let mut groups = BTreeMap::new();
    for &i in instances.iter() { lane_order_group(context, i, rule, &mut groups); }
    let mut keyed: Vec<_> = instances.iter().map(|&i| lane_order_key(context, i, rule, noise, rng, &groups)).collect();
    keyed.sort();
    for (slot, key) in instances.iter_mut().zip(keyed) { *slot = key.5; }
}

impl Lane {
    pub(crate) fn empty(index: u8, seed: u64) -> Self {
        let rng = Rng::from_seed(seed ^ (u64::from(index) + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let load = Load::new(resolution(index));
        Self { rng: LaneRng(rng), index, load, queue: Vec::new(), failed: Vec::new(), incumbent: Vec::new(), incumbent_score: [f64::INFINITY; 6], building: true, stall: 0, iterations: 0, ceiling: f64::INFINITY, squeeze: None, pending: Vec::new(), probe: None, compacted: None }
    }

    /// 📥️ The bulk lane constructor used to check incremental ordering parity.
    #[cfg(test)]
    pub fn unloaded(context: &Context, holds: &Holds, index: u8, seed: u64, instances: &[InstanceId]) -> Self {
        let mut lane = Self::empty(index, seed);
        let fixed: BTreeSet<_> = holds.fixed.iter().map(|body| body.instance).collect();
        lane.queue = instances.iter().copied().filter(|i| !fixed.contains(i) && !holds.removed.contains(i)).collect();
        order(context, &mut lane.queue, index, if index == 0 { 0.0 } else { 0.4 }, &mut lane.rng.0);
        lane.incumbent = holds.fixed.clone();
        lane
    }

    /// ⏭️ One work unit.
    pub fn unit(&mut self, context: &Context, holds: &Holds) {
        self.catch_up(context, holds);
        if self.squeeze.is_some() {
            return self.press(context, holds);
        }
        match self.queue.last().copied() {
            Some(instance) => self.insert(context, holds, instance),
            None if self.building => {
                self.rebalance(context, holds);
                self.settle_round(context);
            }
            None => self.finish(context, holds),
        }
    }

    fn press(&mut self, context: &Context, holds: &Holds) {
        let Some(squeeze) = &mut self.squeeze else { return };
        match squeeze.step(context, holds, &mut self.rng.0) {
            Progress::Working => {}
            Progress::Abandoned => self.squeeze = None,
            Progress::Solved(load) => {
                self.squeeze = None;
                self.load = load;
                self.failed.retain(|&f| !self.load.bodies.iter().any(|b| b.instance == f));
            }
        }
    }

    /// 👁️ What this lane is working on.
    pub fn working(&self) -> &[Body] {
        self.squeeze.as_ref().map_or(&self.load.bodies, |s| &s.bodies)
    }

    /// 📦️ Containers to try, open ones first, then one unopened copy per kind by cost.
    fn candidates(&self, context: &Context, instance: InstanceId) -> Vec<StockId> {
        let problem = &context.model.problem;
        let group = problem.parts[instance.part as usize].group;
        if let Some(home) = group.and_then(|g| self.load.bodies.iter().find(|b| problem.parts[b.instance.part as usize].group == Some(g)).map(|b| b.stock)) {
            return vec![home].into_iter().filter(|s| problem.allows(instance.part, s.stock)).collect();
        }
        let opened: BTreeSet<StockId> = self.load.bodies.iter().map(|b| b.stock).collect();
        let mut out: Vec<StockId> = opened.iter().copied().filter(|s| problem.allows(instance.part, s.stock)).collect();
        let mut fresh: Vec<StockId> = problem
            .containers
            .iter()
            .enumerate()
            .filter(|(kind, _)| problem.allows(instance.part, *kind as u32))
            .filter_map(|(kind, c)| (0..c.quantity).map(|copy| StockId::new(kind as u32, copy)).find(|s| !opened.contains(s)))
            .collect();
        fresh.sort_by(|a, b| problem.containers[a.stock as usize].cost.total_cmp(&problem.containers[b.stock as usize].cost).then(a.cmp(b)));
        out.extend(fresh);
        out
    }

    fn orientations(&mut self, context: &Context, part: u32) -> Vec<usize> {
        let all = &context.model.orientations[part as usize];
        let mut order: Vec<usize> = (0..all.len()).collect();
        let height = |i: &usize| all[*i].bounds.size()[2];
        order.sort_by(|a, b| height(a).total_cmp(&height(b)).then(a.cmp(b)));
        if !self.building {
            self.rng.0.shuffle(&mut order);
        }
        order
    }

    /// 🥇️ How many orientations are searched before the others are considered.
    fn tried(context: &Context, order: &[usize]) -> usize {
        if context.boxes { order.len() } else { order.len().min(TRIED) }
    }

    /// 🔍️ One slice of the search for a place for `instance`, the last of the queue.
    fn insert(&mut self, context: &Context, holds: &Holds, instance: InstanceId) {
        if let Some(limit) = context.model.problem.rules.volume_limit() {
            let volume = context.model.orientations[instance.part as usize][0].volume;
            if crate::subset_sum::exceeds_limit(self.load.volume + volume, limit) {
                self.queue.pop();
                self.probe = None;
                self.failed.push(instance);
                return;
            }
        }
        let mut probe = self.probe.take().unwrap_or_else(|| Probe { stock: 0, next: 0, order: self.orientations(context, instance.part), best: None });
        let candidates = self.candidates(context, instance);
        let tried = Self::tried(context, &probe.order);
        if let Some(&stock) = candidates.get(probe.stock) {
            let mut end = if probe.next < tried { tried } else { probe.order.len() };
            if !context.boxes {
                end = end.min(probe.next + SLICE);
            }
            let taste = Taste { rule: self.index, ceiling: self.ceiling };
            best_spot(context, &mut self.load, instance, stock, &probe.order[probe.next..end], taste, &mut probe.best);
            probe.next = end;
            let done = probe.best.is_some() && (end == tried || end == probe.order.len());
            if !done {
                if end == probe.order.len() {
                    (probe.stock, probe.next) = (probe.stock + 1, 0);
                }
                if probe.stock < candidates.len() {
                    self.probe = Some(probe);
                    return;
                }
            }
        }
        self.queue.pop();
        if let Some(spot) = probe.best {
            self.load.push(context, spot.body, spot.rests);
            return;
        }
        self.failed.push(instance);
        if context.model.problem.parts[instance.part as usize].group.is_some() {
            self.drop_group(context, holds, instance);
        }
    }

    /// 📂️ Resumes a checkpointed insertion, searching again what it had already seen.
    pub fn resume(&mut self, context: &Context, stock: usize, next: usize, order: Vec<usize>) {
        let Some(&instance) = self.queue.last() else { return };
        let mut probe = Probe { stock, next: next.min(order.len()), order, best: None };
        let tried = Self::tried(context, &probe.order);
        let from = if probe.next > tried { tried } else { 0 };
        if let Some(&home) = self.candidates(context, instance).get(stock) {
            let taste = Taste { rule: self.index, ceiling: self.ceiling };
            best_spot(context, &mut self.load, instance, home, &probe.order[from..probe.next], taste, &mut probe.best);
        }
        self.probe = Some(probe);
    }

    fn drop_group(&mut self, context: &Context, holds: &Holds, instance: InstanceId) {
        let parts = &context.model.problem.parts;
        let group = parts[instance.part as usize].group;
        let same = |i: InstanceId| parts[i.part as usize].group == group;
        let (kept, removed) = self.load.without(&|b| same(b.instance), &|i| holds.fixes(i));
        if !removed.is_empty() {
            self.load = Load::replay(context, kept, self.load.resolution);
        }
        self.queue.retain(|&i| {
            let member = same(i);
            if member {
                self.failed.push(i);
            }
            !member
        });
        let (others, mine): (Vec<InstanceId>, Vec<InstanceId>) = removed.into_iter().partition(|&i| !same(i));
        self.failed.extend(mine);
        self.queue.extend(others);
    }

    /// 🎯️ Centres each container's cargo, then unloads from the top until it is balanced.
    fn rebalance(&mut self, context: &Context, holds: &Holds) {
        if context.model.problem.rules.balance.is_none() {
            return;
        }
        let stocks: BTreeSet<StockId> = self.load.bodies.iter().map(|b| b.stock).collect();
        let mut bodies = self.load.bodies.clone();
        for stock in stocks {
            let bin = &context.model.bins[stock.stock as usize];
            let movable = bin.obstacles.is_empty() && bin.hull.is_none() && bin.round.is_none() && !holds.fixed.iter().any(|b| b.stock == stock);
            let Some(com) = self.load.centre_of_mass(context, stock) else { continue };
            if !movable {
                continue;
            }
            let span = bodies.iter().filter(|b| b.stock == stock).fold(Aabb::EMPTY, |a, b| a.union(b.bounds()));
            let middle = bin.interior.centre();
            let shift = [0, 1].map(|i| (middle[i] - com[i]).clamp((bin.interior.min[i] - span.min[i]).min(0.0), (bin.interior.max[i] - span.max[i]).max(0.0)));
            for b in bodies.iter_mut().filter(|b| b.stock == stock) {
                b.position = add(b.position, [shift[0], shift[1], 0.0]);
            }
        }
        self.load = Load::replay(context, bodies, self.load.resolution);
        loop {
            let unbalanced = self.load.rooms.keys().copied().find(|&s| self.load.centre_of_mass(context, s).is_some_and(|c| !balanced(&context.model, s, c)));
            let Some(stock) = unbalanced else { break };
            let top = self.load.bodies.iter().filter(|b| b.stock == stock && !holds.fixes(b.instance)).max_by(|a, b| a.bounds().max[2].total_cmp(&b.bounds().max[2]).then(a.instance.cmp(&b.instance))).map(|b| b.instance);
            let Some(top) = top else { break };
            let (kept, removed) = self.load.without(&|b| b.instance == top, &|i| holds.fixes(i));
            self.load = Load::replay(context, kept, self.load.resolution);
            self.failed.extend(removed);
        }
    }

    /// 🗜️ Pushes the next free bodies that carry nothing towards the floor and the far corner,
    /// keeping a push only when every rule still holds; answers where to continue.
    fn compact(&mut self, context: &Context, holds: &Holds, from: usize) -> usize {
        let rules = &context.model.problem.rules;
        let axes: &[usize] = if rules.gravity { &[2, 1, 0] } else { &[2] };
        let carriers: BTreeSet<usize> = self.load.rests.iter().flatten().map(|c| c.0).collect();
        let reach = 2.0 * context.cell(0, self.load.resolution) + context.gap;
        let mut bodies = self.load.bodies.clone();
        let (mut index, mut pushed, mut moved) = (from, 0, false);
        while index < bodies.len() && pushed < COMPACTED {
            if !carriers.contains(&index) && !holds.fixes(bodies[index].instance) {
                let others = Load::replay(context, bodies.iter().enumerate().filter(|b| b.0 != index).map(|b| b.1.clone()), self.load.resolution);
                let mut body = bodies[index].clone();
                for &axis in axes {
                    body = slide(context, &others, body, axis, -1.0, reach, 0.25);
                }
                if body.position != bodies[index].position && others.admit(context, &body, self.ceiling).is_some() {
                    bodies[index] = body;
                    moved = true;
                }
                pushed += 1;
            }
            index += 1;
        }
        if moved {
            self.load = Load::replay(context, bodies, self.load.resolution);
        }
        index
    }

    /// 🏁️ Compacts a recreated load slice by slice, then starts the next ruin.
    fn finish(&mut self, context: &Context, holds: &Holds) {
        let from = self.compacted.take().unwrap_or_else(|| {
            self.rebalance(context, holds);
            let worthwhile = !context.boxes && self.load.bodies.len() <= 256 && !better(context, &self.incumbent_score, &score(context, &self.load.bodies));
            if worthwhile { 0 } else { self.load.bodies.len() }
        });
        if from < self.load.bodies.len() {
            self.compacted = Some(self.compact(context, holds, from));
        } else {
            self.ruin(context, holds);
        }
    }

    fn settle_round(&mut self, context: &Context) {
        let now = score(context, &self.load.bodies);
        self.stall = if better(context, &now, &self.incumbent_score) { 0 } else { self.stall + 1 };
        if !better(context, &self.incumbent_score, &now) {
            self.incumbent = self.load.bodies.clone();
            self.incumbent_score = now;
        }
        self.building = false;
        self.ceiling = f64::INFINITY;
    }

    fn ruin(&mut self, context: &Context, holds: &Holds) {
        self.settle_round(context);
        self.iterations += 1;
        if context.model.problem.rules.objective == SpatialObjective::MinimiseHeight && (self.iterations + u64::from(self.index)).is_multiple_of(4) {
            self.squeeze = Squeeze::start(context, holds, &self.incumbent, &mut self.rng.0);
            if self.squeeze.is_some() {
                return;
            }
        }
        if self.iterations.is_multiple_of(64) {
            self.load.resolution = resolution((self.iterations / 64) as u8 + self.index);
        }
        let incumbent = Load::replay(context, self.incumbent.iter().cloned(), self.load.resolution);
        let count = incumbent.bodies.len();
        let span = (count / 6).clamp(3, 24) as u64;
        let amount = self.rng.0.next_range(1, span + 1) as usize;
        let mut chosen: BTreeSet<InstanceId> = BTreeSet::new();
        let mode = self.rng.0.next_range(0, 4);
        if count > 0 {
            let mut ranked: Vec<&Body> = incumbent.bodies.iter().collect();
            let seed = incumbent.bodies[self.rng.0.next_range(0, count as u64) as usize].clone();
            match mode {
                0 => ranked.sort_by(|a, b| b.bounds().max[2].total_cmp(&a.bounds().max[2])),
                1 => ranked.sort_by(|a, b| (a.stock != seed.stock).cmp(&(b.stock != seed.stock)).then(a.bounds().distance(&seed.bounds()).total_cmp(&b.bounds().distance(&seed.bounds())))),
                2 => self.rng.0.shuffle(&mut ranked),
                _ => {
                    let mut fill: BTreeMap<StockId, f64> = BTreeMap::new();
                    ranked.iter().for_each(|b| *fill.entry(b.stock).or_insert(0.0) += b.solid.volume);
                    ranked.sort_by(|a, b| fill[&a.stock].total_cmp(&fill[&b.stock]).then(a.stock.cmp(&b.stock)));
                }
            }
            chosen.extend(ranked.iter().take(amount).map(|b| b.instance));
        }
        let (kept, _) = incumbent.without(&|b| chosen.contains(&b.instance), &|i| holds.fixes(i));
        let lower = context.model.problem.rules.objective == SpatialObjective::MinimiseHeight && self.rng.0.next_range(0, 2) == 1;
        if lower {
            let height = self.incumbent.iter().map(|b| b.bounds().max[2]).fold(0.0, f64::max);
            self.ceiling = height - 1e-3;
        }
        self.load = Load::replay(context, kept, self.load.resolution);
        let present: BTreeSet<InstanceId> = self.load.bodies.iter().map(|b| b.instance).collect();
        let mut pool: Vec<InstanceId> = context.model.problem.instances().filter(|i| !present.contains(i) && !holds.removed.contains(i) && !holds.fixes(*i)).collect();
        self.failed.clear();
        order(context, &mut pool, self.rng.0.next_range(0, 3) as u8, 0.8, &mut self.rng.0);
        if self.index == 0 && self.iterations.is_multiple_of(8) {
            crate::subset_sum::prioritize(context, &self.load.bodies, &mut pool);
        }
        self.queue = pool;
    }

    /// ⏳️ Makes room for every edit the lane has not seen yet.
    pub fn catch_up(&mut self, context: &Context, holds: &Holds) {
        for touched in std::mem::take(&mut self.pending) {
            self.yield_to(context, holds, touched);
        }
    }

    /// ✂️ Makes room for held or removed parts without restarting.
    fn yield_to(&mut self, context: &Context, holds: &Holds, touched: InstanceId) {
        let model = &context.model;
        (self.squeeze, self.probe, self.compacted) = (None, None, None);
        let clashes = |b: &Body| holds.fixed.iter().any(|f| f.stock == b.stock && f.instance != b.instance && crate::rules::conflict(model, f, b).is_some());
        let (kept, mut freed) = self.load.without(&|b| b.instance == touched || clashes(b), &|i| i != touched && holds.fixes(i));
        let held = |b: &Body| !holds.fixes(b.instance) && b.instance != touched;
        let mut load = holds.fixed.clone();
        load.extend(kept.into_iter().filter(held));
        let mut incumbent = holds.fixed.clone();
        incumbent.extend(std::mem::take(&mut self.incumbent).into_iter().filter(|b| held(b) && !clashes(b)));
        if !load.iter().any(|b| b.instance == touched) && !self.queue.contains(&touched) && !self.failed.contains(&touched) && !freed.contains(&touched) {
            freed.push(touched);
        }
        self.load = Load::replay(context, load, self.load.resolution);
        self.incumbent_score = score(context, &incumbent);
        self.incumbent = incumbent;
        self.queue.retain(|&i| !holds.fixes(i) && !holds.removed.contains(&i));
        self.failed.retain(|&i| !holds.fixes(i) && !holds.removed.contains(&i));
        freed.retain(|&i| !holds.fixes(i) && !holds.removed.contains(&i) && !self.queue.contains(&i));
        self.queue.extend(freed);
        self.stall = 0;
    }
}
