//! 🎛️ The resumable, amendable solver: a portfolio of search lanes with a deterministic reduction
//! into one best layout that always passes the exact judge.

use crate::codec::{fingerprint, Reader, Writer};
use crate::load::{Context, Load};
use crate::math::{Quat, IDENTITY, V3};
use crate::model::Model;
use crate::problem::{SpatialObjective, SpatialProblem};
use crate::search::{better, score, Holds, Lane, LaneRng, Score};
use crate::squeeze::{Shift, Squeeze};
use crate::rules::Body;
use crate::verify::{contacts, judge, loading_sequence, Item, Judge, SpatialReport};
use semio_s_plugin_nest_foundation::{Advance, Amendment, Hold, Improvement, InstanceId, Layout, LiveLayout, NestMetrics, NestPhase, NestRefusal, ProblemMapping, Rng, StockId, Violation};
use std::collections::BTreeSet;

/// 🛤️ Lanes of the portfolio; fixed so results do not depend on the machine.
pub const LANES: usize = 4;

/// 🔢️ Work units a lane runs between two reductions.
pub const QUANTUM: u32 = 4;

const STALL_LIMIT: u64 = 400;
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

fn placement(b: &Body, holds: &Holds) -> SpatialPlacement {
    let hold = if !holds.fixes(b.instance) { Hold::Free } else if holds.pinned.contains(&b.instance) { Hold::Pinned } else { Hold::Dragged };
    SpatialPlacement { instance: b.instance, stock: b.stock, pose: SpatialPose { position: b.position, rotation: b.rotation }, hold }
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

/// 🚫️ Violations of a layout that involve something the solver may move.
fn faults(judge: &mut Judge, bodies: &[Body], holds: &Holds) -> Vec<Violation> {
    let mut out = judge.judge(&items(bodies));
    out.retain(|v| !v.instances.iter().all(|i| holds.fixes(*i)));
    out
}

/// ✂️ Removes free bodies until only what the user fixed can still be at fault.
fn prune(judge: &mut Judge, mut bodies: Vec<Body>, holds: &Holds) -> Vec<Body> {
    loop {
        let bad: BTreeSet<InstanceId> = faults(judge, &bodies, holds).iter().filter_map(|v| v.instances.iter().rev().copied().find(|i| !holds.fixes(*i))).collect();
        if bad.is_empty() {
            return bodies;
        }
        bodies.retain(|b| !bad.contains(&b.instance));
    }
}

/// 🧊️ The 3D nesting solver.
pub struct SpatialNester {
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

impl SpatialNester {
    /// 🆕️ A run over a problem, warm started from an earlier layout.
    pub fn new(problem: SpatialProblem, warm: &[SpatialPlacement], seed: u64) -> Result<Self, NestRefusal> {
        problem.validate()?;
        let context = Context::new(Model::new(problem));
        let mut holds = Holds::default();
        let mut seen = BTreeSet::new();
        let mut free = Vec::new();
        for p in warm {
            known(&context.model.problem, p.instance, p.stock)?;
            if !seen.insert(p.instance) {
                continue;
            }
            let b = body(&context.model, p);
            if p.hold.fixed() {
                if p.hold == Hold::Pinned {
                    holds.pinned.insert(p.instance);
                }
                holds.fixed.push(b);
            } else {
                free.push(b);
            }
        }
        let mut start = holds.fixed.clone();
        free.sort_by(|a, b| a.bounds().min[2].total_cmp(&b.bounds().min[2]).then(a.instance.cmp(&b.instance)));
        start.extend(free);
        let mut judge = Judge::new(context.model.problem.clone());
        let start = prune(&mut judge, start, &holds);
        let instances: Vec<InstanceId> = context.model.problem.instances().collect();
        let lanes = (0..LANES as u8)
            .map(|i| {
                let mut lane = Lane::new(&context, &holds, i, seed, &instances);
                lane.queue.retain(|q| !start.iter().any(|b| b.instance == *q));
                lane.load = Load::replay(&context, start.iter().cloned(), lane.load.resolution);
                lane
            })
            .collect();
        let mut nester = Self {
            context,
            judge,
            holds,
            lanes,
            seed,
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
        nester.publish(start);
        nester.refresh();
        Ok(nester)
    }

    /// 🧵️ Lets native builds run lanes on several threads; the layouts stay the same.
    pub fn set_threads(&mut self, threads: usize) {
        self.threads = threads.max(1);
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
        while !self.exhausted {
            if !self.reducing && self.units >= self.limit() {
                self.reduce();
                self.exhausted = true;
                break;
            } else if !self.reducing && self.parallel() {
                self.round();
            } else if !self.reducing {
                let (lane, unit) = self.cursor;
                let built_before = self.building();
                self.lanes[lane].unit(&self.context, &self.holds);
                self.units += 1;
                let turn_over = unit + 1 >= QUANTUM;
                self.cursor = if turn_over { (lane + 1, 0) } else { (lane, unit + 1) };
                let constructed = built_before && !self.building();
                if constructed || turn_over && (self.cursor.0 >= LANES || self.building()) {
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
        self.refresh();
        if self.exhausted {
            Advance::Exhausted
        } else if better(&self.best_score, &before) {
            Advance::Improved
        } else {
            Advance::Working
        }
    }

    fn parallel(&self) -> bool {
        cfg!(not(target_arch = "wasm32")) && self.threads > 1 && !self.building() && self.cursor == (0, 0) && self.limit() - self.units >= u64::from(QUANTUM) * LANES as u64
    }

    fn round(&mut self) {
        let (context, holds) = (&self.context, &self.holds);
        let per = LANES.div_ceil(self.threads);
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
        self.units += u64::from(QUANTUM) * LANES as u64;
        self.reducing = true;
    }

    /// 🥈️ What a lane offers to the reduction.
    fn candidate(&self, index: usize) -> Option<&[Body]> {
        let lane = &self.lanes[index];
        let candidate = if lane.building { &lane.load.bodies } else { &lane.incumbent };
        let early = lane.building && (index != 0 || !lane.queue.is_empty() && candidate.len() < 2 * self.published.max(1));
        (!early && better(&score(&self.context, candidate), &self.best_score)).then_some(candidate.as_slice())
    }

    /// 🔥️ Readies the judge for a slice of the coming reduction; answers whether it is ready.
    fn prepared(&mut self) -> bool {
        let budget = if self.context.boxes { PREPARED * 256 } else { PREPARED };
        (0..LANES).all(|i| {
            let Some(found) = self.candidate(i).map(items) else { return true };
            self.judge.prepare(&found, budget)
        })
    }

    fn reduce(&mut self) {
        for i in 0..self.lanes.len() {
            if let Some(candidate) = self.candidate(i).map(<[Body]>::to_vec) {
                let candidate = prune(&mut self.judge, candidate, &self.holds);
                if better(&score(&self.context, &candidate), &self.best_score) {
                    self.publish(candidate);
                }
            }
        }
        let proven = !self.building() && self.optimal();
        self.exhausted = proven || !self.building() && self.lanes.iter().all(|l| !l.building && l.stall >= STALL_LIMIT);
    }

    fn optimal(&self) -> bool {
        let problem = &self.context.model.problem;
        if !self.best.unplaced.is_empty() || !matches!(problem.rules.objective, SpatialObjective::MinimiseContainers) || problem.containers.len() != 1 {
            return false;
        }
        let needed: f64 = self.best_bodies.iter().map(|b| b.solid.volume).sum::<f64>() / self.context.model.bins[0].volume;
        self.metrics.used_stock <= needed.ceil().max(1.0) as u32
    }

    fn publish(&mut self, bodies: Vec<Body>) {
        self.published = bodies.len();
        self.best_score = score(&self.context, &bodies);
        let model = &self.context.model;
        let mut placements: Vec<SpatialPlacement> = bodies.iter().map(|b| placement(b, &self.holds)).collect();
        placements.sort_by_key(|p| p.instance);
        let unplaced = model.problem.instances().filter(|i| placements.binary_search_by_key(i, |p| p.instance).is_err()).collect();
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
        let lane = &self.lanes[0];
        self.live = lane.working().iter().map(|b| placement(b, &self.holds)).collect();
        self.live.sort_by_key(|p| p.instance);
        self.live_unplaced = self.context.model.problem.instances().filter(|i| self.live.binary_search_by_key(i, |p| p.instance).is_err()).collect();
        let (overlapping, overlap) = lane.squeeze.as_ref().map_or_else(Default::default, |s| s.overlapping(&self.context));
        self.live_overlapping = overlapping;
        self.metrics.overlap = overlap;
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
                    let found = self.best_bodies.iter().chain(&self.lanes[0].load.bodies).find(|b| b.instance == instance).cloned();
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
            let kept = prune(&mut self.judge, kept, &self.holds);
            self.publish(kept);
            self.refresh();
        }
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
        let kept = prune(&mut self.judge, kept, holds);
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
        problem.validate()?;
        let context = Context::new(Model::reusing(problem, Some(&self.context.model)));
        let model = &context.model;
        let carry = |b: &Body| {
            let (instance, stock) = (mapping.instance(b.instance)?, mapping.stock(b.stock)?);
            (model.problem.has_instance(instance) && model.problem.has_stock(stock)).then(|| Body { instance, stock, solid: model.solid(instance.part, b.rotation), ..b.clone() })
        };
        let carried = |set: &BTreeSet<InstanceId>| set.iter().filter_map(|&i| mapping.instance(i)).filter(|&i| model.problem.has_instance(i)).collect::<BTreeSet<_>>();
        let fixed: Vec<Body> = self.holds.fixed.iter().filter_map(carry).collect();
        let pinned = carried(&self.holds.pinned);
        let removed = carried(&self.holds.removed);
        let best: Vec<Body> = self.best_bodies.iter().filter_map(carry).collect();
        self.holds = Holds { fixed, pinned, removed };
        let mut kept = self.holds.fixed.clone();
        kept.extend(best.into_iter().filter(|b| !self.holds.fixes(b.instance)));
        let mut judge = Judge::new(model.problem.clone());
        let kept = prune(&mut judge, kept, &self.holds);
        let instances: Vec<InstanceId> = model.problem.instances().collect();
        self.lanes = (0..LANES as u8)
            .map(|i| {
                let mut lane = Lane::new(&context, &self.holds, i, self.seed, &instances);
                lane.queue.retain(|q| !kept.iter().any(|b| b.instance == *q));
                lane.load = Load::replay(&context, kept.iter().cloned(), lane.load.resolution);
                lane.incumbent = kept.clone();
                lane.incumbent_score = score(&context, &kept);
                lane
            })
            .collect();
        self.context = context;
        self.judge = judge;
        (self.exhausted, self.reducing) = (false, false);
        self.cursor = (0, 0);
        self.publish(kept);
        self.refresh();
        Ok(())
    }

    /// 🚨️ Rules broken among held parts alone, which no run can repair.
    pub fn conflicts(&self) -> Vec<Violation> {
        judge(&self.context.model.problem, &items(&self.holds.fixed))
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
        nester.cursor = (r.u64()? as usize % LANES, r.u64()? as u32);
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
    let (supports, containers) = contacts(&model.problem, &items(bodies));
    let (sequence, _) = loading_sequence(&model.problem, &items(bodies));
    SpatialReport { supports, containers, sequence }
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

/// ⚖️ Every rule a layout breaks, judged exactly; an invalid problem yields no judgement.
pub fn verify(problem: &SpatialProblem, layout: &[SpatialPlacement]) -> Vec<Violation> {
    if problem.validate().is_err() {
        return Vec::new();
    }
    let model = Model::new(problem.clone());
    let (bodies, mut out) = resolve(&model, layout);
    out.extend(judge(&model.problem, &items(&bodies)));
    out
}

/// 📑️ Support, load, balance and loading order of any layout.
pub fn report(problem: &SpatialProblem, layout: &[SpatialPlacement]) -> Result<SpatialReport, NestRefusal> {
    problem.validate()?;
    let model = Model::new(problem.clone());
    Ok(report_of(&model, &resolve(&model, layout).0))
}
