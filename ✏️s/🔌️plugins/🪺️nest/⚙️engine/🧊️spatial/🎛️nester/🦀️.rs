//! 🎛️ The resumable, amendable solver: a portfolio of search lanes with a deterministic reduction
//! into one best layout that always passes the exact judge.

use crate::codec::{fingerprint, Reader, Writer};
use crate::load::{Context, Load};
use crate::math::{Quat, IDENTITY, V3};
use crate::model::{Model, RetargetModelPreparation};
use crate::problem::{SpatialObjective, SpatialProblem, SpatialRules};
use crate::search::{better, lane_queue::{LaneQueue, LaneQueueInput}, score, Holds, Lane, LaneRng, Score};
use crate::squeeze::{Shift, Squeeze};
use crate::rules::Body;
use crate::verify::{contacts, judge, loading_sequence, Item, Judge, SpatialReport};
use semio_s_plugin_nest_foundation::{Advance, Amendment, Hold, Improvement, InstanceId, Layout, LiveLayout, NestMetrics, NestPhase, NestRefusal, ProblemMapping, Rng, StockId, Violation};
use std::collections::{BTreeMap, BTreeSet};

/// 🛤️ Default number of lanes in the portfolio.
pub const LANES: usize = 4;

/// 🔢️ Work units a lane runs between two reductions.
pub const QUANTUM: u32 = 4;

/// 🔥️ Solids and pairs the judge prepares between two looks at the clock.
const PREPARED: usize = 4;
const MAGIC: u64 = 0x3174_7365_6e70_7331;

/// 🧭️ Translation plus unit quaternion `[w, x, y, z]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpatialPose {
    pub position: V3,
    pub rotation: Quat,
}

impl Default for SpatialPose {
    fn default() -> Self {
        Self { position: [0.0; 3], rotation: IDENTITY }
    }
}

/// 📌️ Where one part copy is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpatialPlacement {
    pub instance: InstanceId,
    pub stock: StockId,
    pub pose: SpatialPose,
    pub hold: Hold,
}

fn body(model: &Model, p: &SpatialPlacement) -> Body {
    let rotation = crate::math::normalized(p.pose.rotation);
    Body { instance: p.instance, stock: p.stock, rotation, position: p.pose.position, solid: model.solid(p.instance.part, rotation) }
}

fn placement_projection(bodies: &[Body], holds: &Holds, inventory: impl Iterator<Item = InstanceId>) -> (Vec<SpatialPlacement>, Vec<InstanceId>) {
    let fixed: BTreeSet<_> = holds.fixed.iter().map(|body| body.instance).collect();
    let mut placements: Vec<_> = bodies.iter().map(|body| {
        let hold = if !fixed.contains(&body.instance) { Hold::Free }
        else if holds.pinned.contains(&body.instance) { Hold::Pinned }
        else { Hold::Dragged };
        SpatialPlacement { instance: body.instance, stock: body.stock, pose: SpatialPose { position: body.position, rotation: body.rotation }, hold }
    }).collect();
    placements.sort_by_key(|row| row.instance);
    let mut placed = placements.iter().map(|row| row.instance).peekable();
    let unplaced = inventory.filter(|id| {
        while placed.peek().is_some_and(|instance| instance < id) { placed.next(); }
        placed.peek() != Some(id)
    }).collect();
    (placements, unplaced)
}

fn known(problem: &SpatialProblem, instance: InstanceId, stock: StockId) -> Result<(), NestRefusal> {
    if !problem.has_instance(instance) {
        return Err(NestRefusal::UnknownInstance(instance));
    }
    if !problem.has_stock(stock) {
        return Err(NestRefusal::UnknownStock(stock));
    }
    Ok(())
}

fn items(bodies: &[Body]) -> Vec<Item> {
    bodies.iter().map(|b| Item { instance: b.instance, stock: b.stock, rotation: b.rotation, position: b.position }).collect()
}

/// ✂️ Removes free bodies until only what the user fixed can still be at fault.
pub(crate) fn prune(judge: &mut Judge, mut bodies: Vec<Body>, holds: &Holds, volume_limit: Option<f64>) -> Vec<Body> {
    let fixed: BTreeSet<_> = holds.fixed.iter().map(|body| body.instance).collect();
    if bodies.len() <= holds.fixed.len() && bodies.iter().all(|body| fixed.contains(&body.instance)) { return bodies; }
    if let Some(limit) = volume_limit {
        let mut volume: f64 = holds.fixed.iter().map(|b| b.solid.volume).sum();
        bodies.retain(|b| {
            if fixed.contains(&b.instance) {
                return true;
            }
            let next = volume + b.solid.volume;
            if crate::subset_sum::exceeds_limit(next, limit) {
                return false;
            }
            volume = next;
            true
        });
    }
    loop {
        let bad: BTreeSet<InstanceId> = judge.judge(&items(&bodies)).iter().filter_map(|v| v.instances.iter().rev().copied().find(|i| !fixed.contains(i))).collect();
        if bad.is_empty() {
            return bodies;
        }
        bodies.retain(|b| !bad.contains(&b.instance));
    }
}

/// 🧵️ Replacement geometry captured against one immutable solver model.
pub struct SpatialModelPreparation {
    source: std::sync::Arc<Model>,
    work: RetargetModelPreparation<std::sync::Arc<Model>>,
}

/// 📦️ A completed replacement tied to the model from which it was prepared.
pub struct SpatialPreparedModel {
    source: std::sync::Arc<Model>,
    model: Model,
    instances: Vec<InstanceId>,
}

impl SpatialModelPreparation {
    /// 📊️ Completed and total geometry and physical instance units.
    pub fn progress(&self) -> (usize, usize) { self.work.progress() }

    /// 🔺️ Completed and total triangle visits for the active mesh part, when present.
    pub fn mesh_progress(&self) -> Option<(u64, u64)> { self.work.mesh_progress() }

    /// ⏭️ Prepares at most `credits` setup items, mesh triangles or instances.
    pub fn advance(&mut self, credits: usize) -> bool { self.work.advance(credits) }

    /// 🏁️ Produces a source-bound replacement after preparation completes.
    pub fn finish(self) -> Option<SpatialPreparedModel> {
        let (model, instances) = self.work.finish()?;
        Some(SpatialPreparedModel { source: self.source, model, instances })
    }
}

/// 🧊️ The 3D nesting solver.
pub struct SpatialNester {
    epoch: std::sync::Arc<()>,
    context: Context,
    judge: Judge,
    holds: Holds,
    lanes: Vec<Lane>,
    seed: u64,
    cursor: (usize, u32),
    units: u64,
    threads: usize,
    exhausted: bool,
    /// ⚖️ A turn is over and its reduction is being prepared.
    reducing: bool,
    published: usize,
    best: Layout<SpatialPlacement>,
    best_bodies: Vec<Body>,
    best_score: Score,
    live: Vec<SpatialPlacement>,
    live_unplaced: Vec<InstanceId>,
    live_overlapping: Vec<InstanceId>,
    metrics: NestMetrics,
}

#[derive(Clone, Copy)]
struct WarmOrder { z: f64, instance: InstanceId }
impl PartialEq for WarmOrder { fn eq(&self, other: &Self) -> bool { self.cmp(other).is_eq() } }
impl Eq for WarmOrder {}
impl PartialOrd for WarmOrder { fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> { Some(self.cmp(other)) } }
impl Ord for WarmOrder {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering { self.z.total_cmp(&other.z).then(self.instance.cmp(&other.instance)) }
}

/// 🏗️ A resumable portfolio setup for warm poses, physical inventory and lane order.
pub struct SpatialNesterPreparation {
    context: Context,
    judge: Judge,
    holds: Holds,
    warm: Vec<SpatialPlacement>,
    warm_next: usize,
    warm_seen: BTreeSet<InstanceId>,
    free: BTreeMap<WarmOrder, Body>,
    drained_free: usize,
    warm_ready: bool,
    start: Vec<Body>,
    started: BTreeSet<InstanceId>,
    fixed: BTreeSet<InstanceId>,
    seed: u64,
    instances: Vec<InstanceId>,
    part: usize,
    copy: u32,
    lanes: Vec<Lane>,
    pending_lane: Option<Lane>,
    queue: Option<LaneQueue>,
    queued: u64,
    priority: Option<(semio_s_plugin_nest_subset_priority::PriorityWork<InstanceId>, Lane)>,
    priority_completed: u64,
    replay_next: usize,
    replayed: u64,
    total: u64,
}

impl SpatialNesterPreparation {
    /// 🆕️ Validates the problem and retains its warm placements for incremental preparation.
    pub fn new(problem: SpatialProblem, warm: &[SpatialPlacement], seed: u64) -> Result<Self, NestRefusal> {
        problem.validate()?;
        let context = Context::new(Model::new(problem));
        for placement in warm { known(&context.model.problem, placement.instance, placement.stock)?; }
        let judge = Judge::new(context.model.problem.clone());
        let problem = &context.model.problem;
        let instances: u64 = problem.parts.iter().map(|part| u64::from(part.quantity)).sum();
        let lane = LaneQueue::maximum(instances) + 1 + warm.len() as u64;
        let total = 2 * warm.len() as u64 + 1 + instances + problem.parts.len() as u64 + lane * u64::from(problem.rules.search_lanes);
        Ok(Self { context, judge, holds: Holds::default(), warm: warm.to_vec(), warm_next: 0, warm_seen: BTreeSet::new(), free: BTreeMap::new(), drained_free: 0, warm_ready: false, start: Vec::new(), started: BTreeSet::new(), fixed: BTreeSet::new(), seed, instances: Vec::new(), part: 0, copy: 0, lanes: Vec::new(), pending_lane: None, queue: None, queued: 0, priority: None, priority_completed: 0, replay_next: 0, replayed: 0, total })
    }

    /// 📊️ Completed setup units and estimated total, adjusted when warm work is skipped.
    pub fn progress(&self) -> (u64, u64) {
        ((self.warm_next + self.drained_free + usize::from(self.warm_ready) + self.instances.len() + self.part + self.lanes.len() + usize::from(self.pending_lane.is_some() || self.priority.is_some())) as u64 + self.replayed + self.queued + self.priority_completed + self.priority.as_ref().map_or(0, |(work, _)| work.completed_units()), self.total)
    }

    #[cfg(test)]
    pub(crate) fn warm_order(&self) -> Vec<InstanceId> { self.start.iter().map(|body| body.instance).collect() }

    #[cfg(test)]
    pub(crate) fn warm_started_count(&self) -> usize { self.started.len() }

    /// ⏭️ Processes or orders one warm row, expands one instance, builds one lane or replays one body per unit.
    pub fn step(&mut self, should_yield: &mut dyn FnMut() -> bool) -> bool {
        loop {
            if self.warm_next < self.warm.len() {
                let placement = self.warm[self.warm_next];
                self.warm_next += 1;
                if self.warm_seen.insert(placement.instance) {
                    let body = body(&self.context.model, &placement);
                    if placement.hold.fixed() {
                        self.started.insert(placement.instance);
                        self.fixed.insert(placement.instance);
                        if placement.hold == Hold::Pinned { self.holds.pinned.insert(placement.instance); }
                        self.start.push(body.clone());
                        self.holds.fixed.push(body);
                    } else {
                        self.free.insert(WarmOrder { z: body.bounds().min[2], instance: body.instance }, body);
                    }
                }
            } else if !self.warm_ready && !self.free.is_empty() {
                let (_, body) = self.free.pop_first().expect("nonempty warm ordering");
                self.start.push(body);
                self.drained_free += 1;
            } else if !self.warm_ready {
                self.total -= (self.warm.len() - self.drained_free) as u64;
                if self.drained_free != 0 {
                    self.start = prune(&mut self.judge, std::mem::take(&mut self.start), &self.holds, self.context.model.problem.rules.volume_limit());
                    self.started = self.start.iter().map(|body| body.instance).collect();
                }
                self.total -= (self.warm.len() - self.start.len()) as u64 * u64::from(self.context.model.problem.rules.search_lanes);
                self.warm_ready = true;
            } else if self.part < self.context.model.problem.parts.len() {
                let quantity = self.context.model.problem.parts[self.part].quantity;
                if self.copy < quantity {
                    self.instances.push(InstanceId::new(self.part as u32, self.copy));
                    self.copy += 1;
                } else {
                    self.part += 1;
                    self.copy = 0;
                }
            } else if let Some(mut queue) = self.queue.take() {
                let mut lane = self.pending_lane.take().unwrap();
                self.queued += 1;
                if queue.advance(LaneQueueInput { context: &self.context, instances: &self.instances, fixed: &self.fixed, removed: &self.holds.removed, started: &self.started }, &mut lane) {
                    self.total -= LaneQueue::maximum(self.instances.len() as u64) - queue.completed;
                    if lane.index == 0 && self.context.model.problem.rules.volume_limit().is_some() {
                        let work = semio_s_plugin_nest_subset_priority::PriorityWork::new(self.context.model.problem.rules.volume_limit(), self.start.len(), std::mem::take(&mut lane.queue));
                        self.total = self.total.saturating_add(work.maximum_units()); self.priority = Some((work, lane));
                    } else if self.start.is_empty() { self.lanes.push(lane); } else { self.pending_lane = Some(lane); }
                } else {
                    self.pending_lane = Some(lane);
                    self.queue = Some(queue);
                }
            } else if let Some((work, _)) = self.priority.as_mut() {
                work.advance(1, |i| self.start[i].solid.volume, |id| self.context.model.orientations[id.part as usize][0].volume);
                if work.is_complete() {
                    let (work, mut lane) = self.priority.take().unwrap();
                    let completed = work.completed_units(); self.total -= work.maximum_units().saturating_sub(completed); self.priority_completed += completed;
                    lane.queue = work.finish().ok().unwrap();
                    if self.start.is_empty() { self.lanes.push(lane); } else { self.pending_lane = Some(lane); }
                }
            } else if let Some(mut lane) = self.pending_lane.take() {
                let body = &self.start[self.replay_next];
                lane.load.replay_one(&self.context, body.clone());
                if self.fixed.contains(&body.instance) { lane.incumbent.push(body.clone()); }
                self.replay_next += 1;
                self.replayed += 1;
                if self.replay_next == self.start.len() {
                    self.replay_next = 0;
                    self.lanes.push(lane);
                } else { self.pending_lane = Some(lane); }
            } else if self.lanes.len() < self.context.model.problem.rules.search_lanes as usize {
                let index = self.lanes.len() as u8;
                self.pending_lane = Some(Lane::empty(index, self.seed));
                self.queue = Some(LaneQueue::default());
            } else {
                return true;
            }
            if should_yield() { return false; }
        }
    }

    /// 🏁️ Consumes completed setup into a solver, or returns `None` if setup is incomplete.
    pub fn finish(self) -> Option<SpatialNester> {
        if !self.warm_ready || self.part < self.context.model.problem.parts.len() || self.lanes.len() != self.context.model.problem.rules.search_lanes as usize { return None; }
        let mut nester = SpatialNester {
            epoch: std::sync::Arc::new(()),
            context: self.context,
            judge: self.judge,
            holds: self.holds,
            lanes: self.lanes,
            seed: self.seed,
            cursor: (0, 0),
            units: 0,
            threads: 1,
            exhausted: false,
            reducing: false,
            published: 0,
            best: Layout::default(),
            best_bodies: Vec::new(),
            best_score: [f64::INFINITY; 6],
            live: Vec::new(),
            live_unplaced: Vec::new(),
            live_overlapping: Vec::new(),
            metrics: NestMetrics::default(),
        };
        nester.publish(self.start);
        nester.refresh();
        Some(nester)
    }
}

impl SpatialNester {
    /// 🆕️ A run over a problem, warm started from an earlier layout.
    pub fn new(problem: SpatialProblem, warm: &[SpatialPlacement], seed: u64) -> Result<Self, NestRefusal> {
        let mut preparation = SpatialNesterPreparation::new(problem, warm, seed)?;
        preparation.step(&mut || false);
        Ok(preparation.finish().expect("completed spatial preparation"))
    }

    /// 🧵️ Lets native builds run lanes on several threads; the layouts stay the same.
    pub fn set_threads(&mut self, threads: usize) {
        let threads = threads.max(1);
        if threads != self.threads {
            self.epoch = std::sync::Arc::new(());
            self.threads = threads;
        }
    }

    /// ⏱️ Retunes the current search without replaying lanes or geometry while its model is exclusively held.
    pub fn retune_search_budget(&mut self, work_limit: Option<u64>, stall_rounds: u32) -> bool {
        if !SpatialRules::supports_stall_rounds(stall_rounds) {
            return false;
        }
        let rules = &self.context.model.problem.rules;
        if rules.work_limit == work_limit && rules.stall_rounds == stall_rounds {
            return true;
        }
        let Some(model) = std::sync::Arc::get_mut(&mut self.context.model) else { return false };
        self.epoch = std::sync::Arc::new(());
        if model.problem.rules.stall_rounds != stall_rounds {
            for lane in &mut self.lanes {
                lane.stall = 0;
            }
        }
        model.problem.rules.work_limit = work_limit;
        model.problem.rules.stall_rounds = stall_rounds;
        self.exhausted = false;
        true
    }

    fn building(&self) -> bool {
        self.lanes[0].building
    }

    fn limit(&self) -> u64 {
        self.context.model.problem.rules.work_limit.unwrap_or(u64::MAX)
    }

    /// ⏭️ Runs work units until `should_yield` answers `true` or nothing is left to try.
    pub fn step(&mut self, should_yield: &mut dyn FnMut() -> bool) -> Advance {
        if self.exhausted {
            return Advance::Exhausted;
        }
        let before = self.best_score;
        let mut reuse_overlap = self.lanes[0].pending.is_empty() && self.lanes[0].squeeze.as_ref().is_some_and(|s| s.shift.is_some());
        while !self.exhausted {
            if !self.reducing && self.units >= self.limit() {
                self.reduce();
                self.exhausted = true;
                break;
            } else if !self.reducing && self.parallel() {
                reuse_overlap = false;
                self.round();
            } else if !self.reducing {
                let (lane, unit) = self.cursor;
                let built_before = self.building();
                if lane == 0 {
                    reuse_overlap &= self.lanes[0].pending.is_empty() && self.lanes[0].squeeze.as_ref().is_some_and(|s| s.shift.is_some());
                }
                self.lanes[lane].unit(&self.context, &self.holds);
                if lane == 0 {
                    reuse_overlap &= self.lanes[0].squeeze.as_ref().is_some_and(|s| s.shift.is_some());
                }
                self.units += 1;
                let turn_over = unit + 1 >= QUANTUM;
                self.cursor = if turn_over { (lane + 1, 0) } else { (lane, unit + 1) };
                let constructed = built_before && !self.building();
                if constructed || turn_over && (self.cursor.0 >= self.lanes.len() || self.building()) {
                    self.cursor = (0, 0);
                    self.reducing = true;
                }
            }
            if self.reducing && self.prepared() {
                self.reducing = false;
                self.reduce();
            }
            if should_yield() {
                break;
            }
        }
        self.refresh_with_overlap(reuse_overlap);
        if self.exhausted {
            Advance::Exhausted
        } else if better(&self.context, &self.best_score, &before) {
            Advance::Improved
        } else {
            Advance::Working
        }
    }

    fn parallel(&self) -> bool {
        cfg!(not(target_arch = "wasm32")) && self.threads > 1 && !self.building() && self.cursor == (0, 0) && self.limit() - self.units >= u64::from(QUANTUM) * self.lanes.len() as u64
    }

    fn round(&mut self) {
        let (context, holds) = (&self.context, &self.holds);
        let per = self.lanes.len().div_ceil(self.threads);
        std::thread::scope(|scope| {
            for chunk in self.lanes.chunks_mut(per) {
                scope.spawn(move || {
                    for lane in chunk {
                        for _ in 0..QUANTUM {
                            lane.unit(context, holds);
                        }
                    }
                });
            }
        });
        self.units += u64::from(QUANTUM) * self.lanes.len() as u64;
        self.reducing = true;
    }

    /// 🥈️ What a lane offers to the reduction.
    fn candidate(&self, index: usize) -> Option<&[Body]> {
        let lane = &self.lanes[index];
        let candidate = if lane.building { &lane.load.bodies } else { &lane.incumbent };
        let early = lane.building && (index != 0 || !lane.queue.is_empty() && candidate.len() < 2 * self.published.max(1));
        (!early && better(&self.context, &score(&self.context, candidate), &self.best_score)).then_some(candidate.as_slice())
    }

    /// 🔥️ Readies the judge for a slice of the coming reduction; answers whether it is ready.
    fn prepared(&mut self) -> bool {
        let budget = if self.context.boxes { PREPARED * 256 } else { PREPARED };
        (0..self.lanes.len()).all(|i| {
            let Some(found) = self.candidate(i).map(items) else { return true };
            self.judge.prepare(&found, budget)
        })
    }

    fn reduce(&mut self) {
        for i in 0..self.lanes.len() {
            if let Some(candidate) = self.candidate(i).map(<[Body]>::to_vec) {
                let candidate = prune(&mut self.judge, candidate, &self.holds, self.context.model.problem.rules.volume_limit());
                if better(&self.context, &score(&self.context, &candidate), &self.best_score) {
                    self.publish(candidate);
                }
            }
        }
        let proven = !self.building() && self.optimal();
        self.exhausted = proven || !self.building() && self.lanes.iter().all(|l| !l.building && l.stall >= u64::from(self.context.model.problem.rules.stall_rounds));
    }

    fn optimal(&self) -> bool {
        let problem = &self.context.model.problem;
        if let Some(limit) = problem.rules.volume_limit() {
            let volume: f64 = self.best_bodies.iter().map(|b| b.solid.volume).sum();
            return (limit - volume).abs() <= crate::subset_sum::epsilon(limit);
        }
        if !self.best.unplaced.is_empty() || !matches!(problem.rules.objective, SpatialObjective::MinimiseContainers) || problem.containers.len() != 1 {
            return false;
        }
        let needed: f64 = self.best_bodies.iter().map(|b| b.solid.volume).sum::<f64>() / self.context.model.bins[0].volume;
        self.metrics.used_stock <= needed.ceil().max(1.0) as u32
    }

    fn publish(&mut self, bodies: Vec<Body>) {
        self.epoch = std::sync::Arc::new(());
        self.published = bodies.len();
        self.best_score = score(&self.context, &bodies);
        let model = &self.context.model;
        let (placements, unplaced) = placement_projection(&bodies, &self.holds, model.problem.instances());
        let used: BTreeSet<StockId> = bodies.iter().map(|b| b.stock).collect();
        let room: f64 = used.iter().map(|s| model.bins[s.stock as usize].volume).sum();
        let volume: f64 = bodies.iter().map(|b| b.solid.volume).sum();
        self.metrics.utilization = if room > 0.0 { volume / room } else { 0.0 };
        self.metrics.used_stock = used.len() as u32;
        self.metrics.used_length = bodies.iter().map(|b| b.bounds().max[2]).fold(0.0, f64::max);
        self.metrics.placed = placements.len() as u32;
        self.best = Layout { placements, unplaced };
        self.best_bodies = bodies;
        self.metrics.unplaced = self.best.unplaced.len() as u32;
        self.metrics.record(Improvement { work_units: self.units, utilization: self.metrics.utilization, used_stock: self.metrics.used_stock, used_length: self.metrics.used_length });
    }

    fn refresh(&mut self) {
        self.refresh_with_overlap(false);
    }

    fn refresh_with_overlap(&mut self, reuse_overlap: bool) {
        let lane = &self.lanes[0];
        (self.live, self.live_unplaced) = placement_projection(lane.working(), &self.holds, self.context.model.problem.instances());
        if !reuse_overlap {
            let (overlapping, overlap) = lane.squeeze.as_ref().map_or_else(Default::default, |s| s.overlapping(&self.context));
            self.live_overlapping = overlapping;
            self.metrics.overlap = overlap;
        }
        self.metrics.work_units = self.units;
        self.metrics.iterations = self.lanes.iter().map(|l| l.iterations).sum();
        self.metrics.phase = if self.exhausted {
            NestPhase::Done
        } else if lane.building {
            NestPhase::Constructing
        } else if self.context.model.problem.rules.objective == SpatialObjective::MinimiseHeight {
            NestPhase::Compressing
        } else {
            NestPhase::Improving
        };
    }

    /// ✍️ Applies a user edit; the search continues around it.
    pub fn amend(&mut self, amendment: Amendment<SpatialPose>) -> Result<(), NestRefusal> {
        let problem = &self.context.model.problem;
        let mut drop_free = false;
        let touched = match amendment {
            Amendment::Drag { instance, stock, pose } | Amendment::Drop { instance, stock, pose, .. } => {
                known(problem, instance, stock)?;
                let dragged = body(&self.context.model, &SpatialPlacement { instance, stock, pose, hold: Hold::Dragged });
                self.holds.removed.remove(&instance);
                self.holds.pinned.remove(&instance);
                self.holds.fixed.retain(|b| b.instance != instance);
                self.holds.fixed.push(dragged);
                match amendment {
                    Amendment::Drop { pin: true, .. } => {
                        self.holds.pinned.insert(instance);
                    }
                    Amendment::Drop { .. } => drop_free = true,
                    _ => {}
                }
                instance
            }
            Amendment::Pin(instance) => {
                if !self.holds.fixes(instance) {
                    let found = self.lanes[0].working().iter().chain(&self.best_bodies).find(|b| b.instance == instance).cloned();
                    self.holds.fixed.push(found.ok_or(NestRefusal::UnknownInstance(instance))?);
                }
                self.holds.pinned.insert(instance);
                instance
            }
            Amendment::Unpin(instance) => {
                if !problem.has_instance(instance) {
                    return Err(NestRefusal::UnknownInstance(instance));
                }
                self.holds.pinned.remove(&instance);
                self.holds.fixed.retain(|b| b.instance != instance);
                self.settle_amendment(None);
                return Ok(());
            }
            Amendment::Unplace(instance) | Amendment::Restore(instance) => {
                if !problem.has_instance(instance) {
                    return Err(NestRefusal::UnknownInstance(instance));
                }
                if matches!(amendment, Amendment::Unplace(_)) {
                    self.holds.removed.insert(instance);
                    self.holds.pinned.remove(&instance);
                    self.holds.fixed.retain(|b| b.instance != instance);
                } else {
                    self.holds.removed.remove(&instance);
                }
                instance
            }
        };
        self.settle_amendment(Some(touched));
        if drop_free {
            self.holds.fixed.retain(|b| b.instance != touched);
            let kept = std::mem::take(&mut self.best_bodies);
            let kept = prune(&mut self.judge, kept, &self.holds, self.context.model.problem.rules.volume_limit());
            let rejected = !kept.iter().any(|body| body.instance == touched);
            self.publish(kept);
            if rejected {
                self.lanes[0].pending.push(touched);
                self.lanes[0].catch_up(&self.context, &self.holds);
            }
            self.refresh();
        }
        Ok(())
    }

    /// 📦️ Updates several waiting exclusions atomically, publishing the working and best layouts once.
    pub fn amend_exclusions(&mut self, exclude: &[InstanceId], restore: &[InstanceId]) -> Result<(), NestRefusal> {
        let problem = &self.context.model.problem;
        if let Some(&unknown) = exclude.iter().chain(restore).find(|&&id| !problem.has_instance(id)) {
            return Err(NestRefusal::UnknownInstance(unknown));
        }
        let exclude: BTreeSet<_> = exclude.iter().copied().collect();
        let mut touched = BTreeSet::new();
        for &instance in restore {
            if !exclude.contains(&instance) && self.holds.removed.remove(&instance) {
                touched.insert(instance);
            }
        }
        for &instance in &exclude {
            let excluded = self.holds.removed.insert(instance);
            let unpinned = self.holds.pinned.remove(&instance);
            if excluded || unpinned {
                touched.insert(instance);
            }
        }
        if touched.is_empty() { return Ok(()); }
        self.holds.fixed.retain(|body| !exclude.contains(&body.instance));
        for lane in &mut self.lanes {
            lane.pending.extend(touched.iter().copied());
        }
        self.lanes[0].catch_up(&self.context, &self.holds);
        self.settle_amendment(None);
        Ok(())
    }

    fn settle_amendment(&mut self, touched: Option<InstanceId>) {
        if let Some(touched) = touched {
            for lane in &mut self.lanes {
                lane.pending.push(touched);
            }
            self.lanes[0].catch_up(&self.context, &self.holds);
        }
        let mut kept: Vec<Body> = self.holds.fixed.clone();
        let holds = &self.holds;
        kept.extend(self.best_bodies.iter().filter(|b| Some(b.instance) != touched && !holds.fixes(b.instance) && !holds.removed.contains(&b.instance)).cloned());
        let kept = prune(&mut self.judge, kept, holds, self.context.model.problem.rules.volume_limit());
        self.publish(kept);
        (self.exhausted, self.reducing) = (false, false);
        self.cursor = (0, 0);
        for lane in &mut self.lanes {
            lane.stall = 0;
        }
        self.refresh();
    }

    /// 🔁️ Swaps the problem mid run: kept parts stay where they are, pins included, and only what
    /// became invalid is unplaced. Geometry of unchanged parts is reused.
    pub fn replace_problem(&mut self, problem: SpatialProblem, mapping: &ProblemMapping) -> Result<(), NestRefusal> {
        let mut preparation = self.prepare_model_replacement(problem)?;
        while !preparation.advance(usize::MAX) {}
        let prepared = preparation.finish().expect("model preparation completed");
        let stale = self.install_model_replacement(prepared, mapping);
        debug_assert!(stale.is_none());
        Ok(())
    }

    /// 🧱️ Validates input and retains the current model for resumable replacement geometry.
    pub fn prepare_model_replacement(&self, problem: SpatialProblem) -> Result<SpatialModelPreparation, NestRefusal> {
        problem.validate()?;
        let source = self.model_source();
        Ok(SpatialModelPreparation { work: RetargetModelPreparation::new(problem, Some(std::sync::Arc::clone(&source))), source })
    }

    /// 📥️ Installs prepared geometry against its original model, returning a stale value for explicit retirement.
    pub fn install_model_replacement(&mut self, prepared: SpatialPreparedModel, mapping: &ProblemMapping) -> Option<SpatialPreparedModel> {
        let mut work = match SpatialInstallPreparation::new(self, prepared, std::sync::Arc::new(mapping.clone())) {
            Ok(work) => work,
            Err(prepared) => return Some(prepared),
        };
        while !work.advance(self, usize::MAX) {}
        assert!(work.install(self));
        None
    }

    /// 🧱️ Retains the current immutable geometry for incremental replacement preparation.
    pub fn model_source(&self) -> std::sync::Arc<Model> { std::sync::Arc::clone(&self.context.model) }

    /// 🚨️ Rules broken among held parts alone, which no run can repair.
    pub fn conflicts(&self) -> Vec<Violation> {
        let problem = &self.context.model.problem;
        let mut out = judge(problem, &items(&self.holds.fixed));
        out.extend(volume_conflict(problem, &self.holds.fixed));
        out
    }

    /// 👁️ The working layout of the leading lane.
    pub fn live(&self) -> LiveLayout<'_, SpatialPlacement> {
        LiveLayout { placements: &self.live, unplaced: &self.live_unplaced, overlapping: &self.live_overlapping }
    }

    /// 🏆️ The best layout found; it passes [`verify`] except for conflicts among held parts.
    pub fn best(&self) -> &Layout<SpatialPlacement> {
        &self.best
    }

    /// 📊️ Live numbers.
    pub fn metrics(&self) -> NestMetrics {
        self.metrics.clone()
    }

    /// 📑️ Support, load, balance and loading order of the best layout.
    pub fn report(&self) -> SpatialReport {
        report_of(&self.context.model, &self.best_bodies)
    }

    /// 💾️ A checkpoint that continues exactly where this run stands.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = Writer::default();
        w.u64(MAGIC);
        w.u64(fingerprint(format!("{:?}", self.context.model.problem).as_bytes()));
        for v in [self.seed, self.units, self.cursor.0 as u64, u64::from(self.cursor.1), u64::from(self.exhausted), u64::from(self.reducing), self.published as u64] {
            w.u64(v);
        }
        write_bodies(&mut w, &self.holds.fixed);
        write_ids(&mut w, &self.holds.pinned.iter().copied().collect::<Vec<_>>());
        write_ids(&mut w, &self.holds.removed.iter().copied().collect::<Vec<_>>());
        write_bodies(&mut w, &self.best_bodies);
        w.u64(self.metrics.history.len() as u64);
        for h in &self.metrics.history {
            w.u64(h.work_units);
            w.f64(h.utilization);
            w.u64(u64::from(h.used_stock));
            w.f64(h.used_length);
        }
        for lane in &self.lanes {
            lane.rng.0.state().into_iter().for_each(|v| w.u64(v));
            write_bodies(&mut w, &lane.load.bodies);
            write_ids(&mut w, &lane.queue);
            write_ids(&mut w, &lane.failed);
            write_ids(&mut w, &lane.pending);
            write_bodies(&mut w, &lane.incumbent);
            lane.incumbent_score.iter().for_each(|&v| w.f64(v));
            for v in [u64::from(lane.building), lane.stall, lane.iterations, u64::from(lane.load.resolution)] {
                w.u64(v);
            }
            w.f64(lane.ceiling);
            w.u64(lane.compacted.map_or(0, |i| i as u64 + 1));
            w.u64(u64::from(lane.probe.is_some()));
            if let Some(p) = &lane.probe {
                for v in [p.stock, p.next, p.order.len()].into_iter().chain(p.order.iter().copied()) {
                    w.u64(v as u64);
                }
            }
            w.u64(u64::from(lane.squeeze.is_some()));
            if let Some(s) = &lane.squeeze {
                write_bodies(&mut w, &s.bodies);
                w.f64(s.ceiling);
                w.u64(u64::from(s.moves));
                w.u64(s.weights.len() as u64);
                for (&(a, b), &v) in &s.weights {
                    w.u64(u64::from(a) << 32 | u64::from(b));
                    w.f64(v);
                }
                w.u64(u64::from(s.shift.is_some()));
                if let Some(m) = &s.shift {
                    w.u64(m.index as u64);
                    w.u64(m.sites.len() as u64);
                    m.sites.iter().flatten().chain([&m.best.0, &m.best.1]).chain(&m.best.2).for_each(|&v| w.f64(v));
                }
            }
        }
        w.0
    }

    /// 📂️ Resumes a checkpoint of the same problem.
    pub fn restore(problem: SpatialProblem, bytes: &[u8]) -> Result<Self, NestRefusal> {
        let mut r = Reader(bytes);
        let refused = |reason| NestRefusal::Checkpoint { reason };
        if r.u64()? != MAGIC {
            return Err(refused("not a spatial checkpoint"));
        }
        problem.validate()?;
        if r.u64()? != fingerprint(format!("{problem:?}").as_bytes()) {
            return Err(refused("checkpoint of another problem"));
        }
        let seed = r.u64()?;
        let mut nester = Self::new(problem, &[], seed)?;
        nester.units = r.u64()?;
        nester.cursor = (r.u64()? as usize % nester.lanes.len(), r.u64()? as u32);
        nester.exhausted = r.u64()? != 0;
        nester.reducing = r.u64()? != 0;
        let published = r.u64()? as usize;
        let model = &nester.context.model;
        nester.holds.fixed = read_bodies(&mut r, model)?;
        nester.holds.pinned = read_ids(&mut r, model)?.into_iter().collect();
        nester.holds.removed = read_ids(&mut r, model)?.into_iter().collect();
        let best = read_bodies(&mut r, model)?;
        let history = (0..r.count()?).map(|_| Ok(Improvement { work_units: r.u64()?, utilization: r.f64()?, used_stock: r.u64()? as u32, used_length: r.f64()? })).collect::<Result<Vec<_>, NestRefusal>>()?;
        for lane in &mut nester.lanes {
            let state = [r.u64()?, r.u64()?, r.u64()?, r.u64()?];
            if state == [0; 4] {
                return Err(refused("random state"));
            }
            lane.rng = LaneRng(Rng::from_state(state));
            let bodies = read_bodies(&mut r, model)?;
            lane.queue = read_ids(&mut r, model)?;
            lane.failed = read_ids(&mut r, model)?;
            lane.pending = read_ids(&mut r, model)?;
            lane.incumbent = read_bodies(&mut r, model)?;
            for v in &mut lane.incumbent_score {
                *v = r.f64()?;
            }
            lane.building = r.u64()? != 0;
            lane.stall = r.u64()?;
            lane.iterations = r.u64()?;
            let resolution = r.u64()?.clamp(8, 128) as u32;
            lane.ceiling = r.f64()?;
            lane.load = Load::replay(&nester.context, bodies, resolution);
            lane.compacted = (r.u64()? as usize).checked_sub(1);
            lane.probe = None;
            if r.u64()? != 0 {
                let (stock, next) = (r.u64()? as usize, r.u64()? as usize);
                let order = (0..r.count()?).map(|_| r.u64().map(|v| v as usize)).collect::<Result<Vec<_>, _>>()?;
                let part = lane.queue.last().map(|i| i.part as usize);
                if part.is_none_or(|p| order.iter().any(|&o| o >= nester.context.model.orientations[p].len())) {
                    return Err(refused("insertion state"));
                }
                lane.resume(&nester.context, stock, next, order);
            }
            lane.squeeze = None;
            if r.u64()? != 0 {
                let bodies = read_bodies(&mut r, model)?;
                let ceiling = r.f64()?;
                let moves = r.u64()? as u32;
                let weights = (0..r.count()?).map(|_| r.u64().and_then(|k| r.f64().map(|v| (((k >> 32) as u32, k as u32), v)))).collect::<Result<_, _>>()?;
                let shift = if r.u64()? == 0 {
                    None
                } else {
                    let index = r.u64()? as usize;
                    if index >= bodies.len() {
                        return Err(refused("move state"));
                    }
                    let sites = (0..r.count()?).map(|_| Ok([r.f64()?, r.f64()?, r.f64()?])).collect::<Result<_, NestRefusal>>()?;
                    Some(Shift { index, sites, best: (r.f64()?, r.f64()?, [r.f64()?, r.f64()?, r.f64()?]) })
                };
                lane.squeeze = Some(Squeeze { bodies, weights, ceiling, moves, shift });
            }
        }
        nester.publish(best);
        nester.published = published;
        nester.metrics.history = history;
        nester.refresh();
        Ok(nester)
    }
}

fn report_of(model: &Model, bodies: &[Body]) -> SpatialReport {
    let items = items(bodies);
    let (supports, containers) = contacts(&model.problem, &items);
    let (sequence, _) = loading_sequence(&model.problem, &items);
    let packed_volume = bodies.iter().map(|body| body.solid.volume).sum();
    SpatialReport { supports, containers, packed_volume, sequence }
}

fn write_bodies(w: &mut Writer, bodies: &[Body]) {
    w.u64(bodies.len() as u64);
    for b in bodies {
        w.instance(b.instance);
        w.stock(b.stock);
        b.rotation.iter().chain(&b.position).for_each(|&v| w.f64(v));
    }
}

fn read_bodies(r: &mut Reader<'_>, model: &Model) -> Result<Vec<Body>, NestRefusal> {
    (0..r.count()?)
        .map(|_| {
            let (instance, stock) = (r.instance()?, r.stock()?);
            known(&model.problem, instance, stock)?;
            let rotation = [r.f64()?, r.f64()?, r.f64()?, r.f64()?];
            let position = [r.f64()?, r.f64()?, r.f64()?];
            Ok(Body { instance, stock, rotation, position, solid: model.solid(instance.part, rotation) })
        })
        .collect()
}

fn write_ids(w: &mut Writer, ids: &[InstanceId]) {
    w.u64(ids.len() as u64);
    ids.iter().for_each(|&i| w.instance(i));
}

fn read_ids(r: &mut Reader<'_>, model: &Model) -> Result<Vec<InstanceId>, NestRefusal> {
    (0..r.count()?)
        .map(|_| {
            let id = r.instance()?;
            model.problem.has_instance(id).then_some(id).ok_or(NestRefusal::UnknownInstance(id))
        })
        .collect()
}

fn resolve(model: &Model, layout: &[SpatialPlacement]) -> (Vec<Body>, Vec<Violation>) {
    use semio_s_plugin_nest_foundation::ViolationKind;
    let mut seen = BTreeSet::new();
    let (mut bodies, mut out) = (Vec::new(), Vec::new());
    for p in layout {
        let mut refuse = |kind| out.push(Violation { kind, instances: vec![p.instance], stock: Some(p.stock) });
        if !model.problem.has_instance(p.instance) {
            refuse(ViolationKind::UnknownInstance);
        } else if !model.problem.has_stock(p.stock) {
            refuse(ViolationKind::UnknownStock);
        } else if !seen.insert(p.instance) {
            refuse(ViolationKind::Duplicate);
        } else {
            bodies.push(body(model, p));
        }
    }
    (bodies, out)
}

fn volume_conflict(problem: &SpatialProblem, bodies: &[Body]) -> Option<Violation> {
    let limit = problem.rules.volume_limit()?;
    let volume: f64 = bodies.iter().map(|b| b.solid.volume).sum();
    (crate::subset_sum::exceeds_limit(volume, limit)).then(|| Violation {
        kind: semio_s_plugin_nest_foundation::ViolationKind::Volume,
        instances: bodies.iter().map(|b| b.instance).collect(),
        stock: None,
    })
}

/// ⚖️ Every rule a layout breaks, judged exactly; an invalid problem yields no judgement.
pub fn verify(problem: &SpatialProblem, layout: &[SpatialPlacement]) -> Vec<Violation> {
    if problem.validate().is_err() {
        return Vec::new();
    }
    let model = Model::new(problem.clone());
    let (bodies, unresolved) = resolve(&model, layout);
    layout_violations(&model, &bodies, unresolved)
}

fn layout_violations(model: &Model, bodies: &[Body], mut unresolved: Vec<Violation>) -> Vec<Violation> {
    unresolved.extend(judge(&model.problem, &items(bodies)));
    unresolved.extend(volume_conflict(&model.problem, bodies));
    unresolved
}

/// 🔍️ Computes cargo and violations against the same compiled geometry.
pub fn inspect_layout(problem: &SpatialProblem, layout: &[SpatialPlacement]) -> Result<(SpatialReport, Vec<Violation>), NestRefusal> {
    problem.validate()?;
    let model = Model::new(problem.clone());
    let (bodies, unresolved) = resolve(&model, layout);
    Ok((report_of(&model, &bodies), layout_violations(&model, &bodies, unresolved)))
}

/// 📑️ Support, load, balance and loading order of any layout.
pub fn report(problem: &SpatialProblem, layout: &[SpatialPlacement]) -> Result<SpatialReport, NestRefusal> {
    problem.validate()?;
    let model = Model::new(problem.clone());
    Ok(report_of(&model, &resolve(&model, layout).0))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/partial-shift.rs"]
mod partial_shift_tests;

#[path = "📥️replacement.rs"]
mod replacement;
pub use replacement::SpatialInstallPreparation;
