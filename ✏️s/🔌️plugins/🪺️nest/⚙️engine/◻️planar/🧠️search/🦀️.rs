//! 🧠️ Improvement by overlap minimisation: take a layout, demand more of it (a shorter strip, one
//! sheet less, one part more), let the parts overlap, and separate them again with guided local search
//! (weights grow on stubborn overlaps). Independent lanes run a fixed amount of work per round and are
//! reduced in lane order, so the thread count never changes the result.

use crate::checkpoint::{Reader, Writer};
use crate::collision::{collide, on_stock, overflow, overlap, surrogate};
use crate::compiled::{Model, Oriented};
use crate::construct::{reach, signs, Constructor};
use crate::layout::PlanarPose;
use crate::problem::{Objective, Point};
use crate::world::{Placed, World};
use semio_s_plugin_nest_foundation::{Amendment, Hold, InstanceId, NestRefusal, Rng};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// 🍰️ Relocations per slice: fewer for large problems, so a step yields within a few milliseconds.
fn batch(parts: usize) -> usize {
    (200 / parts.max(1)).clamp(1, 8)
}

const GLOBAL_SAMPLES: usize = 48;
const LOCAL_SAMPLES: usize = 24;
const LEADERS: usize = 3;
const MOVES: u32 = 64;
const POOL: usize = 8;
const DIRECTIONS: [Point; 8] = [[-1.0, 0.0], [0.0, -1.0], [1.0, 0.0], [0.0, 1.0], [-0.7, -0.7], [-0.7, 0.7], [0.7, -0.7], [0.7, 0.7]];
/// ⏳️ Passes without progress before an attempt is given up, for `parts` parts.
fn stall_passes(parts: usize) -> u32 {
    (8 + parts).min(64) as u32
}

/// 🛑️ Failed attempts in a row before a lane stops, for `parts` parts.
fn stall_attempts(parts: usize) -> u32 {
    (if parts <= 8 { 10 + parts * 2 } else { 100 * parts }) as u32
}

const OUTSIDE: u32 = u32::MAX;
/// 🥊️ Returns to the least overlapping state before an attempt counts as failed.
fn strike_limit(parts: usize) -> u32 {
    if parts <= 32 {
        2
    } else {
        3
    }
}

/// 🏊️ Attempts continued from the pool of failed ones before starting afresh: few for small problems,
/// where restarts are cheap, unlimited otherwise.
fn retry_limit(parts: usize) -> u32 {
    if parts <= 32 {
        2
    } else {
        u32::MAX
    }
}

/// 🧵️ Threads the lanes spread over by default.
pub fn default_threads() -> usize {
    if cfg!(target_arch = "wasm32") {
        1
    } else {
        std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get)
    }
}

/// 📊️ How good a feasible layout is; smaller is better, compared in order.
pub fn score(model: &Model, world: &World) -> [f64; 3] {
    let objective = model.problem.rules.objective;
    let mut missing = 0.0;
    let mut far: BTreeMap<usize, f64> = BTreeMap::new();
    for item in &world.items {
        let part = &model.parts[item.instance.part as usize];
        match &item.place {
            Some(placed) => {
                let stock = world.sheets[placed.sheet].id.stock as usize;
                let x = reach(model, stock, &placed.bounds())[0];
                let entry = far.entry(placed.sheet).or_insert(0.0);
                *entry = entry.max(x);
            }
            None if !item.removed => {
                let source = &model.problem.parts[item.instance.part as usize];
                missing += if objective == Objective::MaximiseValue { source.value } else { part.area * f64::from(source.priority.max(0) + 1) };
            }
            None => {}
        }
    }
    let sheets: f64 = far.keys().map(|&s| if objective == Objective::MinimiseCost { model.problem.stock[world.sheets[s].id.stock as usize].cost } else { 1.0 }).sum();
    let length = if objective == Objective::MinimiseExtent {
        far.values().copied().fold(0.0, f64::max)
    } else {
        far.iter().map(|(&s, &x)| x / model.stock[world.sheets[s].id.stock as usize].inner.width()).sum()
    };
    [missing, sheets, length]
}

pub use semio_s_plugin_nest_foundation::better;

#[derive(Clone, Copy)]
struct Value {
    overlap: f64,
    pull: f64,
}

impl Value {
    const WORST: Self = Self { overlap: f64::INFINITY, pull: f64::INFINITY };

    fn beats(self, other: Self) -> bool {
        self.overlap < other.overlap || (self.overlap <= other.overlap && self.pull < other.pull - 1e-9)
    }
}

fn weight_of(weights: &BTreeMap<(u32, u32), f64>, a: usize, b: usize) -> f64 {
    let (a, b) = (a as u32, b as u32);
    weights.get(&(a.min(b), a.max(b))).copied().unwrap_or(1.0)
}

/// 🛤️ One independent searcher.
struct Lane {
    rng: Rng,
    world: Option<World>,
    queue: Vec<usize>,
    weights: BTreeMap<(u32, u32), f64>,
    least: f64,
    stall: u32,
    /// 🧷️ The least overlapping state of the running attempt.
    kept: Option<World>,
    /// 🏊️ Least overlapping states of failed attempts, best first; later ones start from them, mostly
    /// from the best (Gardeyn and Wauters, arXiv 2509.13329).
    pool: Vec<(f64, World)>,
    strikes: u32,
    retries: u32,
    failed: u32,
    shrink: f64,
    compressing: bool,
    work_units: u64,
    passes: u64,
    found: Option<World>,
    terms: Vec<(usize, f64)>,
    doubtful: Vec<(usize, f64)>,
}

impl Lane {
    fn new(seed: u64, index: u64) -> Self {
        Self { rng: Rng::from_seed(seed ^ index.wrapping_mul(0x9E37_79B9_7F4A_7C15)), world: None, queue: Vec::new(), weights: BTreeMap::new(), least: f64::INFINITY, stall: 0, kept: None, pool: Vec::new(), strikes: 0, retries: 0, failed: 0, shrink: 0.02 / (1.0 + index as f64 * 0.5), compressing: false, work_units: 0, passes: 0, found: None, terms: Vec::new(), doubtful: Vec::new() }
    }

    fn weight(&self, a: usize, b: usize) -> f64 {
        weight_of(&self.weights, a, b)
    }

    /// 📐️ Weighted overlap of an item at a spot; gives up once it exceeds `bound`.
    fn evaluate(&mut self, model: &Model, world: &World, item: usize, sheet: usize, shape: &Oriented, at: Point, bound: f64) -> Value {
        self.work_units += 1;
        let part = world.items[item].instance.part as usize;
        let compiled = &model.parts[part];
        let stock = world.sheets[sheet].id.stock as usize;
        let far = reach(model, stock, &shape.bounds.at(at));
        let mut total = 0.0;
        let excess = far[0] - world.limits[sheet];
        if !on_stock(shape, at, &model.stock[stock], model.problem.parts[part].minimum_grade, compiled.slack) {
            total += self.weight(item, OUTSIDE as usize) * overflow(shape, at, &model.stock[stock], model.problem.parts[part].minimum_grade);
        }
        if excess > 1e-7 {
            total += self.weight(item, OUTSIDE as usize) * 2.0 * ((excess + 0.01 * shape.bounds.width()) * shape.bounds.height()).sqrt() * compiled.area.sqrt();
        }
        if total <= bound {
            total = self.against(model, world, item, sheet, shape, at, total, bound);
        }
        Value { overlap: total, pull: far[0] * 8.0 + far[1] }
    }

    /// 💥️ Adds the weighted overlap with the neighbours: first those whose discs already overlap, then,
    /// only while the spot still looks worth it, the exact edge test for the rest.
    #[allow(clippy::too_many_arguments)]
    fn against(&mut self, model: &Model, world: &World, item: usize, sheet: usize, shape: &Oriented, at: Point, base: f64, bound: f64) -> f64 {
        let part = world.items[item].instance.part as usize;
        let window = shape.bounds.at(at);
        self.terms.clear();
        self.doubtful.clear();
        let mut running = base;
        let Self { terms, doubtful, weights, .. } = self;
        world.neighbours(sheet, &window, |id| {
            let other = id as usize;
            let Some(placed) = world.items[other].place.as_ref().filter(|_| other != item) else { return true };
            let gap = model.gap(part, world.items[other].instance.part as usize);
            if !window.near(&placed.bounds(), gap) {
                return true;
            }
            let weight = weight_of(weights, item, other);
            let (value, certain) = surrogate(shape, at, &placed.shape, placed.at, gap, (bound - running) / weight);
            if certain {
                running += weight * value;
                terms.push((other, weight * value));
            } else {
                doubtful.push((other, weight * value));
            }
            running <= bound
        });
        for &(other, term) in doubtful.iter() {
            if running > bound {
                break;
            }
            let Some(placed) = world.items[other].place.as_ref() else { continue };
            if collide(shape, at, &placed.shape, placed.at, model.gap(part, world.items[other].instance.part as usize)) {
                running += term;
                terms.push((other, term));
            }
        }
        if running > bound {
            return running;
        }
        terms.sort_unstable_by_key(|&(other, _)| other);
        base + terms.iter().map(|&(_, term)| term).sum::<f64>()
    }

    fn random_spot(&mut self, model: &Model, world: &World, sheet: usize, shape: &Oriented) -> Point {
        let stock = world.sheets[sheet].id.stock as usize;
        let inner = model.stock[stock].inner;
        let sign = signs(model.problem.rules.corner);
        let mut at = [0.0; 2];
        for axis in 0..2 {
            let size = shape.bounds.max[axis] - shape.bounds.min[axis];
            let mut room = inner.max[axis] - inner.min[axis];
            if axis == 0 {
                room = room.min(world.limits[sheet]);
            }
            let slide = (room - size).max(0.0) * self.rng.next_f64();
            at[axis] = if sign[axis] > 0.0 { inner.min[axis] + slide - shape.bounds.min[axis] } else { inner.max[axis] - slide - shape.bounds.max[axis] };
        }
        at
    }

    /// 🎯️ Moves one item to the least overlapping spot found by sampling and coordinate descent.
    fn relocate(&mut self, model: &Model, item: usize, sheets: &[usize]) {
        let Some(mut world) = self.world.take() else { return };
        let Some(current) = world.items[item].place.clone() else {
            self.world = Some(world);
            return;
        };
        let part = world.items[item].instance.part as usize;
        let compiled = &model.parts[part];
        let start = (self.evaluate(model, &world, item, current.sheet, &current.shape, current.at, f64::INFINITY), current.clone());
        let mut leaders: Vec<(Value, Placed)> = vec![start];
        for sample in 0..GLOBAL_SAMPLES + LOCAL_SAMPLES {
            let local = sample >= GLOBAL_SAMPLES;
            let sheet = if local || sheets.is_empty() { current.sheet } else { sheets[self.rng.next_range(0, sheets.len() as u64) as usize] };
            let shapes = &compiled.orientations[world.sheets[sheet].id.stock as usize];
            if shapes.is_empty() {
                continue;
            }
            let shape = if local && self.rng.next_f64() < 0.75 { current.shape.clone() } else { shapes[self.rng.next_range(0, shapes.len() as u64) as usize].clone() };
            let at = if local {
                let span = [shape.bounds.width(), shape.bounds.height()];
                [current.at[0] + (self.rng.next_f64() - 0.5) * span[0], current.at[1] + (self.rng.next_f64() - 0.5) * span[1]]
            } else {
                self.random_spot(model, &world, sheet, &shape)
            };
            let bound = if leaders.len() < LEADERS { f64::INFINITY } else { leaders[LEADERS - 1].0.overlap };
            let value = self.evaluate(model, &world, item, sheet, &shape, at, bound);
            let rank = leaders.iter().position(|leader| value.beats(leader.0)).unwrap_or(leaders.len());
            if rank < LEADERS && value.overlap.is_finite() {
                leaders.insert(rank, (value, Placed { sheet, at, shape }));
                leaders.truncate(LEADERS);
            }
        }
        let mut best: Option<(Value, Placed)> = None;
        for leader in leaders {
            let refined = self.descend(model, &world, item, leader, 0.25, 0.02);
            if best.as_ref().is_none_or(|best| refined.0.beats(best.0)) {
                best = Some(refined);
            }
        }
        let Some(best) = best else {
            self.world = Some(world);
            return;
        };
        let best = self.descend(model, &world, item, best, 0.01, 0.001);
        world.put(item, best.1);
        self.world = Some(world);
    }

    /// 🧭️ Coordinate descent along the axes and diagonals: a step grows while it helps and halves when
    /// no direction does (after Gardeyn and Wauters, arXiv 2509.13329).
    fn descend(&mut self, model: &Model, world: &World, item: usize, mut best: (Value, Placed), from: f64, to: f64) -> (Value, Placed) {
        let compiled = &model.parts[world.items[item].instance.part as usize];
        let size = best.1.shape.bounds.width().min(best.1.shape.bounds.height());
        let mut step = size * from;
        let mut heading = 0;
        let mut moves = 0;
        while step > (size * to).max(1e-4) {
            let mut moved = false;
            for turn in 0..DIRECTIONS.len() {
                let direction = DIRECTIONS[(heading + turn) % DIRECTIONS.len()];
                let at = [best.1.at[0] + direction[0] * step, best.1.at[1] + direction[1] * step];
                let value = self.evaluate(model, world, item, best.1.sheet, &best.1.shape, at, best.0.overlap);
                if value.beats(best.0) {
                    best.0 = value;
                    best.1.at = at;
                    heading = (heading + turn) % DIRECTIONS.len();
                    moved = true;
                    break;
                }
            }
            if moved {
                moves += 1;
                if moves < MOVES {
                    step = (step * 1.1).min(size * from);
                    continue;
                }
            }
            if matches!(model.problem.parts[world.items[item].instance.part as usize].rotation, crate::problem::Rotation::Free) {
                let angle = best.1.shape.angle + (self.rng.next_f64() - 0.5) * 0.2 * (step / (size * from));
                let shape = compiled.orient(angle, best.1.shape.mirrored);
                let value = self.evaluate(model, world, item, best.1.sheet, &shape, best.1.at, best.0.overlap);
                if value.beats(best.0) {
                    best.0 = value;
                    best.1.shape = shape;
                }
            }
            step *= 0.5;
        }
        best
    }

    /// 🫳️ The movable items an edit left overlapping: the edited one and those it covers. Only these are
    /// looked at here; the end of the pass finds everything else.
    fn touched(model: &Model, world: &World, amendment: &Amendment<PlanarPose>) -> Vec<usize> {
        let instance = match *amendment {
            Amendment::Drag { instance, .. } | Amendment::Drop { instance, .. } => instance,
            Amendment::Pin(instance) | Amendment::Unpin(instance) | Amendment::Unplace(instance) | Amendment::Restore(instance) => instance,
        };
        let Some(item) = model.index_of(instance) else { return Vec::new() };
        let Some(placed) = &world.items[item].place else { return Vec::new() };
        let mut movers = vec![item];
        world.colliding(model, placed.sheet, world.items[item].instance.part as usize, &placed.shape, placed.at, item, |other| {
            movers.push(other);
            true
        });
        movers.retain(|&i| !world.items[i].hold.fixed());
        movers.sort_unstable();
        movers
    }

    /// 💥️ Items still breaking a rule, with their total unweighted overlap.
    fn tangles(model: &Model, world: &World) -> (Vec<(usize, u32)>, f64) {
        let mut pairs = Vec::new();
        let mut total = 0.0;
        for (index, item) in world.items.iter().enumerate() {
            let Some(placed) = &item.place else { continue };
            let part = item.instance.part as usize;
            let compiled = &model.parts[part];
            let stock = world.sheets[placed.sheet].id.stock as usize;
            let excess = reach(model, stock, &placed.bounds())[0] - world.limits[placed.sheet];
            if !item.hold.fixed() && (excess > 1e-7 || !on_stock(&placed.shape, placed.at, &model.stock[stock], model.problem.parts[part].minimum_grade, compiled.slack)) {
                pairs.push((index, OUTSIDE));
                total += overflow(&placed.shape, placed.at, &model.stock[stock], model.problem.parts[part].minimum_grade) + 2.0 * (excess.max(0.0) * placed.shape.bounds.height() * compiled.area).sqrt();
            }
            let mut hits = Vec::new();
            world.colliding(model, placed.sheet, part, &placed.shape, placed.at, index, |other| {
                if other > index && !(item.hold.fixed() && world.items[other].hold.fixed()) {
                    hits.push(other);
                }
                true
            });
            hits.sort_unstable();
            for other in hits {
                if let Some(t) = &world.items[other].place {
                    pairs.push((index, other as u32));
                    total += overlap(&placed.shape, placed.at, &t.shape, t.at, model.gap(part, world.items[other].instance.part as usize));
                }
            }
        }
        (pairs, total)
    }

    /// 🧹️ Ends a pass: success, heavier weights, or giving the attempt up.
    fn settle(&mut self, model: &Model) {
        let Some(world) = self.world.take() else { return };
        self.passes += 1;
        let (pairs, total) = Self::tangles(model, &world);
        if pairs.is_empty() {
            self.found = Some(world);
            self.kept = None;
            self.pool.clear();
            self.retries = 0;
            self.shrink = (self.shrink * 1.4).min(0.04);
            return;
        }
        let mut world = world;
        let mut pairs = pairs;
        if total < self.least * 0.98 {
            self.least = total;
            self.stall = 0;
            self.kept = Some(world.clone());
        } else {
            self.stall += 1;
        }
        if self.stall > stall_passes(world.items.len()) {
            self.stall = 0;
            self.strikes += 1;
            let Some(kept) = self.kept.as_ref() else { return };
            if self.strikes >= strike_limit(world.items.len()) {
                self.failed += 1;
                self.strikes = 0;
                self.shrink = (self.shrink * 0.7).max(0.0005);
                if let Some(kept) = self.kept.take() {
                    let rank = self.pool.partition_point(|entry| entry.0 <= self.least);
                    self.pool.insert(rank, (self.least, kept));
                    self.pool.truncate(POOL);
                }
                return;
            }
            world = kept.clone();
            pairs = Self::tangles(model, &world).0;
        }
        let tangled: BTreeSet<(u32, u32)> = pairs.iter().map(|&(a, b)| (a as u32, b)).collect();
        self.weights.retain(|key, weight| {
            if !tangled.contains(key) {
                *weight *= 0.95;
            }
            *weight > 1.0
        });
        for key in &tangled {
            let weight = self.weights.entry(*key).or_insert(1.0);
            *weight = (*weight * 1.4).min(1e6);
        }
        let mut movers: BTreeSet<usize> = BTreeSet::new();
        for (a, b) in pairs {
            for index in [a, b as usize] {
                if index != OUTSIDE as usize && !world.items[index].hold.fixed() {
                    movers.insert(index);
                }
            }
        }
        self.queue = movers.into_iter().collect();
        self.rng.shuffle(&mut self.queue);
        self.world = Some(world);
    }

    /// 🧨️ Takes parts off the incumbent and constructs them again in another order.
    fn recreate(&mut self, model: &Model, incumbent: &World) {
        let mut world = incumbent.clone();
        let used: BTreeSet<usize> = world.items.iter().filter_map(|i| i.place.as_ref().map(|p| p.sheet)).collect();
        let sheets: Vec<usize> = used.into_iter().collect();
        let victim = (!sheets.is_empty()).then(|| sheets[self.rng.next_range(0, sheets.len() as u64) as usize]);
        let share = 0.1 + 0.9 * self.rng.next_f64();
        let mut order = Vec::new();
        for index in 0..world.items.len() {
            let item = &world.items[index];
            let lift = !item.hold.fixed() && !item.removed && item.place.as_ref().is_none_or(|p| Some(p.sheet) == victim || self.rng.next_f64() < share * 0.5);
            if lift {
                world.take(index);
                order.push(index);
            }
        }
        self.rng.shuffle(&mut order);
        if self.rng.next_f64() < 0.7 {
            let noise: Vec<f64> = (0..world.items.len()).map(|_| 0.5 + self.rng.next_f64()).collect();
            let size = |i: usize| {
                let b = model.parts[world.items[i].instance.part as usize].base.bounds;
                b.width() * b.height() * noise[i]
            };
            order.sort_by(|&a, &b| size(b).total_cmp(&size(a)));
        }
        let mut constructor = Constructor::default();
        for &index in &order {
            if world.items[index].place.is_some() {
                continue;
            }
            let group = model.problem.parts[world.items[index].instance.part as usize].group;
            let members: Vec<usize> = match group {
                Some(g) => (0..world.items.len()).filter(|&i| model.problem.parts[world.items[i].instance.part as usize].group == Some(g) && !world.items[i].removed).collect(),
                None => vec![index],
            };
            constructor.place(model, &mut world, &members);
            self.work_units += members.len() as u64 * 32;
        }
        self.passes += 1;
        self.failed += 1;
        self.found = Some(world);
    }

    /// 🏁️ Sets up the next demand on the incumbent.
    fn attempt(&mut self, model: &Model, incumbent: &World) {
        if model.problem.rules.guillotine {
            self.recreate(model, incumbent);
            return;
        }
        self.work_units += 1;
        self.weights.clear();
        self.queue.clear();
        self.least = f64::INFINITY;
        self.stall = 0;
        self.strikes = 0;
        self.kept = None;
        if !self.pool.is_empty() && self.retries < retry_limit(incumbent.items.len()) {
            let draw = self.rng.next_f64();
            let mut world = self.pool[(draw * draw * self.pool.len() as f64) as usize].1.clone();
            self.retries += 1;
            self.disrupt(model, &mut world);
            self.separate(model, world);
            return;
        }
        self.retries = 0;
        self.pool.clear();
        let mut world = incumbent.clone();
        self.compressing = false;
        let mut used: BTreeMap<usize, (f64, f64)> = BTreeMap::new();
        for item in &world.items {
            if let Some(placed) = &item.place {
                let stock = world.sheets[placed.sheet].id.stock as usize;
                let entry = used.entry(placed.sheet).or_insert((0.0, 0.0));
                entry.0 += model.parts[item.instance.part as usize].area;
                entry.1 = entry.1.max(reach(model, stock, &placed.bounds())[0]);
            }
        }
        let strip = model.problem.rules.objective == Objective::MinimiseExtent;
        let missing: Vec<usize> = (0..world.items.len()).filter(|&i| world.items[i].place.is_none() && !world.items[i].removed).collect();
        if !missing.is_empty() && !used.is_empty() && self.rng.next_f64() < 0.7 {
            self.insert(model, &mut world, &missing);
        } else if !strip && used.len() > 1 && self.rng.next_f64() < 0.6 {
            self.eliminate(model, &mut world, &used);
        } else {
            self.compressing = true;
            self.compress(model, &mut world, &used);
        }
        self.perturb(model, &mut world);
        self.separate(model, world);
    }

    /// 🧹️ Queues whatever overlaps and starts separating it.
    fn separate(&mut self, model: &Model, world: World) {
        self.queue = (0..world.items.len()).filter(|&i| world.items[i].place.is_some() && !world.items[i].hold.fixed()).collect();
        self.rng.shuffle(&mut self.queue);
        let (pairs, _) = Self::tangles(model, &world);
        let tangled: BTreeSet<usize> = pairs.iter().flat_map(|&(a, b)| [a, b as usize]).collect();
        self.queue.retain(|i| tangled.contains(i));
        self.world = Some(world);
        if self.queue.is_empty() {
            self.settle(model);
        }
    }

    /// 📏️ Cuts a band out of the middle of one sheet: what lies beyond it slides back, so the overlaps
    /// to resolve spread through the layout (Gardeyn and Wauters, arXiv 2509.13329).
    fn compress(&mut self, model: &Model, world: &mut World, used: &BTreeMap<usize, (f64, f64)>) {
        if used.is_empty() {
            return;
        }
        let keys: Vec<usize> = used.keys().copied().collect();
        let sheet = keys[self.rng.next_range(0, keys.len() as u64) as usize];
        let target = used[&sheet].1 * (1.0 - self.shrink.min(0.004));
        world.limits[sheet] = target;
        let sign = signs(model.problem.rules.corner);
        for index in 0..world.items.len() {
            let Some(placed) = world.items[index].place.clone() else { continue };
            if placed.sheet != sheet || world.items[index].hold.fixed() {
                continue;
            }
            let stock = world.sheets[sheet].id.stock as usize;
            let bounds = placed.bounds();
            let (far, width) = (reach(model, stock, &bounds)[0], bounds.width());
            if far - width * 0.5 > used[&sheet].1 * 0.5 {
                let slide = (used[&sheet].1 - target).min((far - width).max(0.0));
                world.put(index, Placed { at: [placed.at[0] - sign[0] * slide, placed.at[1]], ..placed });
            }
        }
    }

    /// 🗑️ Empties the least filled sheet into the others.
    fn eliminate(&mut self, model: &Model, world: &mut World, used: &BTreeMap<usize, (f64, f64)>) {
        let held: BTreeSet<usize> = world.items.iter().filter(|i| i.hold.fixed()).filter_map(|i| i.place.as_ref().map(|p| p.sheet)).collect();
        let fill = |s: usize| used[&s].0 / model.stock[world.sheets[s].id.stock as usize].area;
        let Some(victim) = used.keys().copied().filter(|s| !held.contains(s)).min_by(|&a, &b| fill(a).total_cmp(&fill(b)).then(b.cmp(&a))) else { return };
        let others: Vec<usize> = used.keys().copied().filter(|&s| s != victim).collect();
        let mut homes: BTreeMap<u32, usize> = BTreeMap::new();
        for index in 0..world.items.len() {
            if world.items[index].place.as_ref().is_none_or(|p| p.sheet != victim) {
                continue;
            }
            let part = world.items[index].instance.part as usize;
            let group = model.problem.parts[part].group;
            let fitting: Vec<usize> = others.iter().copied().filter(|&s| !model.parts[part].orientations[world.sheets[s].id.stock as usize].is_empty()).collect();
            if fitting.is_empty() {
                continue;
            }
            let sheet = group.and_then(|g| homes.get(&g).copied()).unwrap_or_else(|| fitting[self.rng.next_range(0, fitting.len() as u64) as usize]);
            if let Some(g) = group {
                homes.insert(g, sheet);
            }
            self.drop_in(model, world, index, sheet);
        }
    }

    fn drop_in(&mut self, model: &Model, world: &mut World, item: usize, sheet: usize) {
        let part = world.items[item].instance.part as usize;
        let shapes = &model.parts[part].orientations[world.sheets[sheet].id.stock as usize];
        if shapes.is_empty() {
            return;
        }
        let shape: Arc<Oriented> = shapes[self.rng.next_range(0, shapes.len() as u64) as usize].clone();
        let mut best = (Value::WORST, [0.0; 2]);
        for _ in 0..GLOBAL_SAMPLES {
            let at = self.random_spot(model, world, sheet, &shape);
            let value = self.evaluate(model, world, item, sheet, &shape, at, best.0.overlap);
            if value.beats(best.0) {
                best = (value, at);
            }
        }
        world.put(item, Placed { sheet, at: best.1, shape });
    }

    /// ➕️ Forces a missing part in, sometimes taking a cheaper one out for it.
    fn insert(&mut self, model: &Model, world: &mut World, missing: &[usize]) {
        let item = missing[self.rng.next_range(0, missing.len() as u64) as usize];
        let part = world.items[item].instance.part as usize;
        let sheets: Vec<usize> = (0..world.sheets.len()).filter(|&s| !model.parts[part].orientations[world.sheets[s].id.stock as usize].is_empty()).collect();
        if sheets.is_empty() || model.problem.parts[part].group.is_some() {
            return;
        }
        let sheet = sheets[self.rng.next_range(0, sheets.len() as u64) as usize];
        if model.problem.rules.objective == Objective::MaximiseValue {
            let worth = model.problem.parts[part].value;
            let cheaper: Vec<usize> = (0..world.items.len())
                .filter(|&i| !world.items[i].hold.fixed() && world.items[i].place.as_ref().is_some_and(|p| p.sheet == sheet) && model.problem.parts[world.items[i].instance.part as usize].value < worth)
                .collect();
            if !cheaper.is_empty() {
                let out = cheaper[self.rng.next_range(0, cheaper.len() as u64) as usize];
                world.take(out);
            }
        }
        self.drop_in(model, world, item, sheet);
    }

    /// 🔀️ Swaps two parts when earlier attempts failed, so later ones explore elsewhere.
    fn perturb(&mut self, model: &Model, world: &mut World) {
        if self.failed > 0 {
            self.disrupt(model, world);
        }
    }

    /// 🔀️ Swaps two large parts of different kind.
    fn disrupt(&mut self, model: &Model, world: &mut World) {
        let mut free: Vec<usize> = (0..world.items.len()).filter(|&i| world.items[i].place.is_some() && !world.items[i].hold.fixed() && model.problem.parts[world.items[i].instance.part as usize].group.is_none()).collect();
        free.sort_by(|&a, &b| model.parts[world.items[b].instance.part as usize].area.total_cmp(&model.parts[world.items[a].instance.part as usize].area).then(a.cmp(&b)));
        free.truncate(free.len().div_ceil(2));
        if free.len() < 2 {
            return;
        }
        let a = free[self.rng.next_range(0, free.len() as u64) as usize];
        let b = free[self.rng.next_range(0, free.len() as u64) as usize];
        let (Some(pa), Some(pb)) = (world.items[a].place.clone(), world.items[b].place.clone()) else { return };
        let fits = |item: usize, sheet: usize| !model.parts[world.items[item].instance.part as usize].orientations[world.sheets[sheet].id.stock as usize].is_empty();
        if world.items[a].instance.part == world.items[b].instance.part || !fits(a, pb.sheet) || !fits(b, pa.sheet) {
            return;
        }
        let swap = |from: &Placed, to: &Placed| Placed { sheet: to.sheet, at: [to.bounds().min[0] - from.shape.bounds.min[0], to.bounds().min[1] - from.shape.bounds.min[1]], shape: from.shape.clone() };
        let (first, second) = (swap(&pa, &pb), swap(&pb, &pa));
        world.put(a, first);
        world.put(b, second);
    }

    /// ⚙️ A fixed slice of work: a few relocations.
    fn advance(&mut self, model: &Model, incumbent: &World) {
        for _ in 0..batch(model.instances.len()) {
            if self.found.is_some() {
                return;
            }
            if self.world.is_none() {
                self.attempt(model, incumbent);
                continue;
            }
            let Some(item) = self.queue.pop() else {
                self.settle(model);
                continue;
            };
            let sheets: Vec<usize> = match self.world.as_ref() {
                Some(world) if model.problem.parts[world.items[item].instance.part as usize].group.is_none() => (0..world.sheets.len()).filter(|&s| world.items.iter().any(|i| i.place.as_ref().is_some_and(|p| p.sheet == s))).collect(),
                _ => Vec::new(),
            };
            self.relocate(model, item, &sheets);
        }
    }
}

/// 📤️ What one round brought.
pub struct Round {
    pub better: Option<World>,
    pub work_units: u64,
    pub passes: u64,
}

/// 🧠️ The portfolio of lanes.
pub struct Search {
    lanes: Vec<Lane>,
    /// 🫱️ After a user edit the leading picture becomes the layout unless it loses parts or sheets.
    settling: bool,
    patience: u32,
}

impl Search {
    pub(crate) fn retired(&self) -> bool { self.lanes.is_empty() }

    pub(crate) fn retire_one(&mut self) -> bool {
        let Some(lane) = self.lanes.last_mut() else { return false; };
        for world in [&mut lane.world, &mut lane.kept, &mut lane.found] {
            if let Some(value) = world {
                if value.retire_one() { return true; }
                *world = None;
                return true;
            }
        }
        if let Some((_, world)) = lane.pool.last_mut() {
            if world.retire_one() { return true; }
            lane.pool.pop();
            return true;
        }
        if lane.queue.pop().is_some() || lane.weights.pop_first().is_some() || lane.terms.pop().is_some() || lane.doubtful.pop().is_some() { return true; }
        self.lanes.pop();
        true
    }

    /// 🆕️ One lane per `rules.lanes`, each with its own random stream.
    pub fn new(model: &Model, seed: u64) -> Self {
        Self { lanes: (0..u64::from(model.problem.rules.lanes.clamp(1, 64))).map(|i| Lane::new(seed, i)).collect(), settling: false, patience: stall_attempts(model.instances.len()) }
    }

    /// 🛑️ Whether every lane gave up often enough.
    pub fn exhausted(&self) -> bool {
        self.lanes.iter().all(|l| l.failed >= self.patience)
    }

    /// 🗜️ Whether the leading lane is shortening a layout.
    pub fn compressing(&self) -> bool {
        self.lanes.first().is_some_and(|l| l.compressing)
    }

    /// 👁️ The working layout of the first lane with its overlapping instances and total overlap.
    pub fn leading(&self, model: &Model) -> Option<(&World, (Vec<InstanceId>, f64))> {
        let world = self.lanes.first()?.world.as_ref()?;
        let (pairs, total) = Lane::tangles(model, world);
        let names: BTreeSet<InstanceId> = pairs.iter().flat_map(|&(a, b)| [a, b as usize]).filter_map(|i| world.items.get(i).map(|x| x.instance)).collect();
        Some((world, (names.into_iter().collect(), total)))
    }

    /// 🔁️ Runs every lane once and reduces: the best find wins, ties by lane order.
    pub fn round(&mut self, model: &Model, incumbent: &World, threads: usize) -> Round {
        let threads = threads.min(self.lanes.len()).max(1);
        if threads == 1 || cfg!(target_arch = "wasm32") {
            for lane in &mut self.lanes {
                lane.advance(model, incumbent);
            }
        } else {
            let share = self.lanes.len().div_ceil(threads);
            std::thread::scope(|scope| {
                for chunk in self.lanes.chunks_mut(share) {
                    scope.spawn(move || {
                        for lane in chunk {
                            lane.advance(model, incumbent);
                        }
                    });
                }
            });
        }
        let mut round = Round { better: None, work_units: 0, passes: 0 };
        let mut mark = score(model, incumbent);
        for (index, lane) in self.lanes.iter_mut().enumerate() {
            round.work_units += std::mem::take(&mut lane.work_units);
            round.passes += std::mem::take(&mut lane.passes);
            if let Some(mut world) = lane.found.take() {
                world.limits.fill(f64::INFINITY);
                let found = score(model, &world);
                let adopted = index == 0 && self.settling && !better([mark[0], mark[1], 0.0], [found[0], found[1], 0.0]);
                if index == 0 {
                    self.settling = false;
                }
                if adopted || better(found, mark) {
                    mark = found;
                    round.better = Some(world);
                } else if !model.problem.rules.guillotine {
                    lane.failed += 1;
                }
            }
        }
        if round.better.is_some() {
            for lane in &mut self.lanes {
                lane.world = None;
                lane.kept = None;
                lane.pool.clear();
                lane.retries = 0;
                lane.failed = 0;
            }
        }
        round
    }

    /// ✍️ Applies a user edit to every working layout so the picture continues from where it is.
    pub fn amend(&mut self, model: &Model, amendment: &Amendment<PlanarPose>) {
        self.amend_layouts(|world| {
            match *amendment {
                Amendment::Drag { instance, stock, pose } | Amendment::Drop { instance, stock, pose, .. } => {
                    if let Some(item) = model.index_of(instance) {
                        world.items[item].removed = false;
                        world.items[item].hold = match amendment {
                            Amendment::Drop { pin: true, .. } => Hold::Pinned,
                            Amendment::Drop { .. } => Hold::Free,
                            _ => Hold::Dragged,
                        };
                        world.put_pose(model, item, stock, pose);
                    }
                }
                Amendment::Pin(instance) => {
                    if let Some(item) = model.index_of(instance) {
                        world.items[item].hold = Hold::Pinned;
                    }
                }
                Amendment::Unpin(instance) => {
                    if let Some(item) = model.index_of(instance) {
                        world.items[item].hold = Hold::Free;
                    }
                }
                Amendment::Unplace(instance) => {
                    if let Some(item) = model.index_of(instance) {
                        world.take(item);
                        world.items[item].hold = Hold::Free;
                        world.items[item].removed = true;
                    }
                }
                Amendment::Restore(instance) => {
                    if let Some(item) = model.index_of(instance) {
                        world.items[item].removed = false;
                    }
                }
            }
            Lane::touched(model, world, amendment)
        });
    }

    /// 🧺️ Applies a reservation edit to each working layout with one reset of its search queue.
    pub(crate) fn amend_exclusions(&mut self, exclude: &[usize], restore: &[usize]) {
        self.amend_layouts(|world| {
            world.amend_exclusions(exclude, restore);
            Vec::new()
        });
    }

    fn amend_layouts(&mut self, mut amend: impl FnMut(&mut World) -> Vec<usize>) {
        self.settling = self.lanes.first().is_some_and(|l| l.world.is_some());
        for lane in &mut self.lanes {
            lane.failed = 0;
            lane.queue.clear();
            lane.weights.clear();
            lane.least = f64::INFINITY;
            lane.stall = 0;
            lane.kept = None;
            lane.pool.clear();
            lane.retries = 0;
            lane.strikes = 0;
            let Some(world) = lane.world.as_mut() else { continue };
            lane.queue = amend(world);
        }
    }

    /// 🤝️ Gives working layouts the parts the layout gained since they started.
    pub fn adopt(&mut self, model: &Model, incumbent: &World) {
        for lane in &mut self.lanes {
            lane.kept = None;
            lane.pool.clear();
            let Some(world) = lane.world.as_mut() else { continue };
            for (index, item) in incumbent.items.iter().enumerate() {
                if let (Some(placed), None) = (&item.place, &world.items[index].place) {
                    let sheet = world.open(model, incumbent.sheets[placed.sheet].id);
                    world.items[index].removed = false;
                    world.put(index, Placed { sheet, ..placed.clone() });
                    lane.queue.push(index);
                }
            }
        }
    }

    /// 💾️ Writes every lane.
    pub fn encode(&self, w: &mut Writer) {
        w.byte(u8::from(self.settling));
        w.size(self.lanes.len());
        for lane in &self.lanes {
            for word in lane.rng.state() {
                w.int(word);
            }
            w.byte(u8::from(lane.world.is_some()));
            if let Some(world) = &lane.world {
                world.encode(w);
            }
            w.size(lane.queue.len());
            for &item in &lane.queue {
                w.size(item);
            }
            w.size(lane.weights.len());
            for (&(a, b), &weight) in &lane.weights {
                w.int(u64::from(a));
                w.int(u64::from(b));
                w.real(weight);
            }
            w.real(lane.least);
            w.int(u64::from(lane.stall));
            w.int(u64::from(lane.failed));
            w.real(lane.shrink);
            w.int(u64::from(lane.strikes));
            w.int(u64::from(lane.retries));
            w.byte(u8::from(lane.kept.is_some()));
            if let Some(world) = &lane.kept {
                world.encode(w);
            }
            w.byte(u8::from(lane.compressing));
            w.size(lane.pool.len());
            for (total, world) in &lane.pool {
                w.real(*total);
                world.encode(w);
            }
        }
    }

    /// 📖️ Reads [`Self::encode`] back.
    pub fn decode(model: &Model, seed: u64, r: &mut Reader<'_>) -> Result<Self, NestRefusal> {
        let mut search = Self::new(model, seed);
        search.settling = r.byte()? != 0;
        if r.size(65)? != search.lanes.len() {
            return Err(NestRefusal::Checkpoint { reason: "problem-changed" });
        }
        let items = model.instances.len();
        for lane in &mut search.lanes {
            lane.rng = Rng::from_state([r.int()?, r.int()?, r.int()?, r.int()?]);
            if r.byte()? != 0 {
                lane.world = Some(World::decode(model, r)?);
            }
            for _ in 0..r.size(items + 1)? {
                lane.queue.push(r.size(items)?);
            }
            for _ in 0..r.size(1 << 24)? {
                let key = (r.int()? as u32, r.int()? as u32);
                lane.weights.insert(key, r.real()?);
            }
            lane.least = r.real()?;
            lane.stall = r.int()? as u32;
            lane.failed = r.int()? as u32;
            lane.shrink = r.real()?;
            lane.strikes = r.int()? as u32;
            lane.retries = r.int()? as u32;
            if r.byte()? != 0 {
                lane.kept = Some(World::decode(model, r)?);
            }
            lane.compressing = r.byte()? != 0;
            for _ in 0..r.size(POOL + 1)? {
                let total = r.real()?;
                lane.pool.push((total, World::decode(model, r)?));
            }
        }
        Ok(search)
    }
}
