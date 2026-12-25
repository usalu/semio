//! 🪺️ The resumable, amendable planar solver.

use crate::checkpoint::{Reader, Writer};
use crate::compiled::{grain_aligned, rotation_allowed, stock_usable, Model};
use crate::construct::{reach, Constructor};
use crate::cuts::{leftovers, plan, CutPlan, Remnant};
use crate::layout::{PlanarPlacement, PlanarPose};
use crate::problem::{Objective, PlanarProblem};
use crate::search::{default_threads, Search};
use crate::guillotine::separable;
use crate::snap::snap;
use crate::verify::Auditor;
use crate::world::{Placed, World};
use semio_s_plugin_nest_foundation::{Advance, Amendment, Hold, Improvement, InstanceId, Layout, LiveLayout, NestMetrics, NestPhase, NestRefusal, ProblemMapping, StockId, Violation};
use std::collections::BTreeSet;
use std::sync::Arc;

const MAGIC: u64 = 0x314e_414c_5054_534e;

/// 🪺️ One planar nesting run.
pub struct PlanarNester {
    model: Arc<Model>,
    seed: u64,
    world: World,
    constructor: Constructor,
    search: Search,
    /// 🕵️ The independent check every published layout passes.
    auditor: Auditor,
    rejected: u64,
    threads: usize,
    /// ⏳️ Items still to be constructed, next one last.
    pending: Vec<usize>,
    best: Layout<PlanarPlacement>,
    live: Vec<PlanarPlacement>,
    unplaced: Vec<InstanceId>,
    overlapping: Vec<InstanceId>,
    metrics: NestMetrics,
}

impl PlanarNester {
    /// 🆕️ Compiles the problem; `warm` placements seed the layout, held ones are kept as they are.
    pub fn new(problem: PlanarProblem, warm: &[PlanarPlacement], seed: u64) -> Result<Self, NestRefusal> {
        let mut nester = Self::empty(Model::new(problem)?, seed);
        let mut free = Vec::new();
        for placement in warm {
            let Some(item) = nester.model.index_of(placement.instance) else { continue };
            if !nester.stock_exists(placement.stock) {
                continue;
            }
            if placement.hold.fixed() {
                nester.world.items[item].hold = placement.hold;
                nester.world.put_pose(&nester.model, item, placement.stock, placement.pose);
            } else {
                free.push((item, *placement));
            }
        }
        for (item, placement) in free {
            nester.world.put_pose(&nester.model, item, placement.stock, placement.pose);
            if !nester.item_fits(item) {
                nester.world.take(item);
            }
        }
        nester.requeue();
        nester.publish();
        Ok(nester)
    }

    fn empty(model: Model, seed: u64) -> Self {
        let world = World::new(&model);
        let search = Search::new(&model, seed);
        let threads = default_threads();
        let auditor = Auditor::new(&model.problem);
        Self { auditor, rejected: 0, model: Arc::new(model), seed, world, search, threads, constructor: Constructor::default(), pending: Vec::new(), best: Layout::default(), live: Vec::new(), unplaced: Vec::new(), overlapping: Vec::new(), metrics: NestMetrics::default() }
    }

    fn stock_exists(&self, id: StockId) -> bool {
        self.model.problem.stock.get(id.stock as usize).is_some_and(|s| s.quantity.is_none_or(|q| id.copy < q))
    }

    fn item_fits(&self, item: usize) -> bool {
        self.world.items[item].place.as_ref().is_none_or(|p| self.world.fits(&self.model, p.sheet, item, &p.shape, p.at))
    }

    /// 📋️ Queues every item without a place, the most important and largest ones to be placed first.
    fn requeue(&mut self) {
        let model = &self.model;
        let value = model.problem.rules.objective == Objective::MaximiseValue;
        let key = |i: usize| {
            let part = &model.parts[self.world.items[i].instance.part as usize];
            let size = part.base.bounds.width() * part.base.bounds.height();
            let density = if value { part.source.value / part.area } else { 0.0 };
            (part.source.priority, density, size)
        };
        self.pending = (0..self.world.items.len()).filter(|&i| self.world.items[i].place.is_none() && !self.world.items[i].removed).collect();
        self.pending.sort_by(|&a, &b| {
            let (x, y) = (key(a), key(b));
            x.0.cmp(&y.0).then(x.1.total_cmp(&y.1)).then(x.2.total_cmp(&y.2)).then(b.cmp(&a))
        });
    }

    fn members(&self, item: usize) -> Vec<usize> {
        let group = |i: usize| self.model.parts[self.world.items[i].instance.part as usize].source.group;
        match group(item) {
            Some(g) => (0..self.world.items.len()).filter(|&i| group(i) == Some(g) && !self.world.items[i].removed).collect(),
            None => vec![item],
        }
    }

    fn construct_one(&mut self) {
        let Some(item) = self.pending.pop() else { return };
        if self.world.items[item].place.is_none() {
            let members = self.members(item);
            self.constructor.place(&self.model, &mut self.world, &members);
            self.pending.retain(|i| !members.contains(i));
            self.metrics.work_units += members.len() as u64;
        }
        self.metrics.iterations += 1;
    }

    /// ⏭️ Works until `should_yield` answers `true` after a quantum, or nothing is left to do.
    pub fn step(&mut self, should_yield: &mut dyn FnMut() -> bool) -> Advance {
        let mut improved = false;
        let outcome = loop {
            let spent = self.model.problem.rules.work_limit.is_some_and(|l| self.metrics.work_units >= l);
            if !self.pending.is_empty() {
                self.construct_one();
                if self.pending.is_empty() {
                    self.search.adopt(&self.model, &self.world);
                }
                improved = true;
            } else if spent || self.search.exhausted() {
                break Advance::Exhausted;
            } else {
                let round = self.search.round(&self.model, &self.world, self.threads);
                self.metrics.work_units += round.work_units;
                self.metrics.iterations += round.passes;
                if let Some(world) = round.better {
                    self.world = world;
                    self.constructor.reset();
                    improved = true;
                }
            }
            if should_yield() {
                break Advance::Working;
            }
        };
        self.publish();
        self.metrics.phase = if outcome == Advance::Exhausted {
            NestPhase::Done
        } else if !self.pending.is_empty() {
            NestPhase::Constructing
        } else if self.search.compressing() {
            NestPhase::Compressing
        } else {
            NestPhase::Improving
        };
        if improved {
            Advance::Improved
        } else {
            outcome
        }
    }

    /// 🧵️ Threads used to run the search lanes; the layout does not depend on it.
    pub fn set_threads(&mut self, threads: usize) {
        self.threads = threads.max(1);
    }

    /// 📣️ Refreshes the live view, best layout and metrics from the working layout.
    fn publish(&mut self) {
        self.publish_best();
        self.overlapping.clear();
        self.metrics.overlap = 0.0;
        if self.pending.is_empty() {
            if let Some((world, overlap)) = self.search.leading(&self.model) {
                self.live = (0..world.items.len()).filter_map(|i| world.placement(i)).collect();
                self.overlapping = overlap.0;
                self.metrics.overlap = overlap.1;
                return;
            }
        }
        self.live.clone_from(&self.best.placements);
    }

    fn publish_best(&mut self) {
        let mut placements = Vec::with_capacity(self.world.items.len());
        let claimed: Vec<PlanarPlacement> = (0..self.world.items.len()).filter_map(|i| self.world.placement(i)).collect();
        let refused = self.auditor.audit(&claimed);
        self.rejected += refused.len() as u64;
        self.unplaced.clear();
        let mut used = BTreeSet::new();
        let (mut area, mut length) = (0.0, 0.0f64);
        for (index, item) in self.world.items.iter().enumerate() {
            match self.world.placement(index).filter(|p| !refused.contains(&p.instance)) {
                Some(placement) => {
                    let part = &self.model.parts[item.instance.part as usize];
                    area += part.area;
                    used.insert(placement.stock);
                    if let Some(placed) = &item.place {
                        length = length.max(reach(&self.model, placement.stock.stock as usize, &placed.bounds())[0]);
                    }
                    placements.push(placement);
                }
                None => self.unplaced.push(item.instance),
            }
        }
        let strip = self.model.problem.rules.objective == Objective::MinimiseExtent;
        let sheets: f64 = used.iter().map(|id| {
            let stock = &self.model.stock[id.stock as usize];
            if strip { length * stock.inner.height() } else { stock.area }
        }).sum();
        let utilization = if sheets > 0.0 { area / sheets } else { 0.0 };
        let changed = self.best.placements != placements || self.best.unplaced != self.unplaced;
        if changed {
            self.best = Layout { placements, unplaced: self.unplaced.clone() };
        }
        self.metrics.utilization = utilization;
        self.metrics.used_stock = used.len() as u32;
        self.metrics.used_length = length;
        self.metrics.placed = self.best.placements.len() as u32;
        self.metrics.unplaced = self.unplaced.len() as u32;
        if changed && !self.best.placements.is_empty() {
            self.metrics.record(Improvement { work_units: self.metrics.work_units, utilization, used_stock: used.len() as u32, used_length: length });
        }
    }

    /// ✍️ Takes a user edit; held parts stay put and the rest is nested around them.
    pub fn amend(&mut self, amendment: Amendment<PlanarPose>) -> Result<(), NestRefusal> {
        let model = self.model.clone();
        let find = |id: InstanceId| model.index_of(id).ok_or(NestRefusal::UnknownInstance(id));
        match amendment {
            Amendment::Drag { instance, stock, pose } | Amendment::Drop { instance, stock, pose, .. } => {
                let item = find(instance)?;
                if !self.stock_exists(stock) {
                    return Err(NestRefusal::UnknownStock(stock));
                }
                let hold = match amendment {
                    Amendment::Drop { pin: true, .. } => Hold::Pinned,
                    Amendment::Drop { .. } => Hold::Free,
                    _ => Hold::Dragged,
                };
                self.world.items[item].hold = hold;
                self.world.items[item].removed = false;
                self.world.put_pose(&model, item, stock, pose);
                if hold == Hold::Free {
                    if !self.item_fits(item) {
                        self.world.take(item);
                    }
                } else {
                    self.displace(item);
                }
            }
            Amendment::Pin(instance) => {
                let item = find(instance)?;
                if self.world.items[item].place.is_some() {
                    self.world.items[item].hold = Hold::Pinned;
                }
            }
            Amendment::Unpin(instance) => {
                let item = find(instance)?;
                self.world.items[item].hold = Hold::Free;
                if !self.item_fits(item) {
                    self.world.take(item);
                }
            }
            Amendment::Unplace(instance) => {
                let item = find(instance)?;
                self.world.take(item);
                self.world.items[item].hold = Hold::Free;
                self.world.items[item].removed = true;
            }
            Amendment::Restore(instance) => {
                let item = find(instance)?;
                self.world.items[item].removed = false;
            }
        }
        self.search.amend(&model, &amendment);
        self.constructor.reset();
        self.requeue();
        self.metrics.phase = NestPhase::Constructing;
        self.publish();
        Ok(())
    }

    /// 🔁️ Continues with a changed problem: kept instances stay where they are, pins included; free
    /// placements that became invalid are nested again. A refused problem leaves the run untouched.
    pub fn replace_problem(&mut self, problem: PlanarProblem, mapping: ProblemMapping) -> Result<(), NestRefusal> {
        let model = Model::compile(problem, Some(&self.model))?;
        let mut kept: Vec<(usize, Hold, bool, Option<PlanarPlacement>)> = Vec::new();
        for (index, item) in self.world.items.iter().enumerate() {
            let Some(instance) = mapping.instance(item.instance) else { continue };
            let Some(target) = model.index_of(instance) else { continue };
            let place = self.world.placement(index).and_then(|p| mapping.stock(p.stock).map(|stock| PlanarPlacement { instance, stock, ..p }));
            kept.push((target, item.hold, item.removed, place));
        }
        let mut next = Self::empty(model, self.seed);
        next.threads = self.threads;
        next.metrics = std::mem::take(&mut self.metrics);
        kept.sort_by_key(|&(_, hold, ..)| !hold.fixed());
        for (item, hold, removed, place) in kept {
            next.world.items[item].removed = removed;
            let Some(place) = place.filter(|p| next.stock_exists(p.stock)) else { continue };
            next.world.items[item].hold = hold;
            next.world.put_pose(&next.model, item, place.stock, place.pose);
            if !hold.fixed() && !next.permitted(item) {
                next.world.take(item);
            }
        }
        next.requeue();
        next.metrics.phase = if next.pending.is_empty() { NestPhase::Improving } else { NestPhase::Constructing };
        next.publish();
        *self = next;
        Ok(())
    }

    /// ✅️ Whether a placed item satisfies every rule that concerns it alone or with its neighbours.
    fn permitted(&self, item: usize) -> bool {
        let Some(placed) = &self.world.items[item].place else { return true };
        let part = self.world.items[item].instance.part as usize;
        let source = &self.model.parts[part].source;
        let sheet = self.world.sheets[placed.sheet].id;
        let stock = sheet.stock as usize;
        let boxes = || (0..self.world.items.len()).filter_map(|i| self.world.items[i].place.as_ref().filter(|p| p.sheet == placed.sheet).map(Placed::bounds)).collect::<Vec<_>>();
        let grouped = source.group.is_none_or(|g| {
            self.world.items.iter().all(|other| self.model.parts[other.instance.part as usize].source.group != Some(g) || other.place.as_ref().is_none_or(|p| p.sheet == placed.sheet))
        });
        stock_usable(&self.model.problem, part, stock)
            && rotation_allowed(source, placed.shape.angle)
            && (!placed.shape.mirrored || source.mirrorable)
            && grain_aligned(source, self.model.problem.stock[stock].grain, placed.shape.angle, placed.shape.mirrored)
            && grouped
            && self.item_fits(item)
            && (!self.model.problem.rules.guillotine || separable(&boxes()))
    }

    /// 🫸️ Lifts the free parts a held one now covers.
    fn displace(&mut self, held: usize) {
        let Some(placed) = self.world.items[held].place.clone() else { return };
        let mut hit = Vec::new();
        self.world.colliding(&self.model, placed.sheet, self.world.items[held].instance.part as usize, &placed.shape, placed.at, held, |other| {
            hit.push(other);
            true
        });
        for other in hit {
            if !self.world.items[other].hold.fixed() {
                self.world.take(other);
            }
        }
    }

    /// 👁️ The working layout.
    pub fn live(&self) -> LiveLayout<'_, PlanarPlacement> {
        LiveLayout { placements: &self.live, unplaced: &self.unplaced, overlapping: &self.overlapping }
    }

    /// 🏆️ The best layout found, valid except for conflicts among held parts.
    pub fn best(&self) -> &Layout<PlanarPlacement> {
        &self.best
    }

    /// 📊️ Live numbers.
    pub fn metrics(&self) -> NestMetrics {
        self.metrics.clone()
    }

    /// ⚠️ Rules broken by held parts, which the solver may not move.
    pub fn conflicts(&self) -> Vec<Violation> {
        let held: Vec<PlanarPlacement> = self.best.placements.iter().filter(|p| p.hold.fixed()).copied().collect();
        self.auditor.check(&held)
    }

    /// 🚨️ Solver placements the independent check refused to publish; anything but zero is a solver defect.
    pub fn audit_rejections(&self) -> u64 {
        self.rejected
    }

    /// ✅️ Every rule `layout` breaks, without compiling the problem again.
    pub fn verify(&self, layout: &[PlanarPlacement]) -> Vec<Violation> {
        self.auditor.check(layout)
    }

    /// 💥️ Parts of the layout the given placement would collide with, for live feedback while dragging.
    pub fn collisions(&self, moved: PlanarPlacement) -> Vec<InstanceId> {
        let (Some(item), Some(sheet)) = (self.model.index_of(moved.instance), self.world.sheet_of(moved.stock)) else { return Vec::new() };
        let part = moved.instance.part as usize;
        let shape = self.model.parts[part].orient(moved.pose.angle, moved.pose.mirrored);
        let mut hit = Vec::new();
        self.world.colliding(&self.model, sheet, part, &shape, [moved.pose.x, moved.pose.y], item, |other| {
            hit.push(self.world.items[other].instance);
            true
        });
        hit.sort_unstable();
        hit
    }

    /// 🧲️ Closest valid pose for a part being dragged over the working layout.
    pub fn nearest_valid(&self, moved: PlanarPlacement) -> Option<PlanarPose> {
        snap(&self.model, &self.live, moved)
    }

    /// ✂️ Cut plan of the best layout.
    pub fn cut_plan(&self) -> CutPlan {
        plan(&self.model, &self.best.placements)
    }

    /// ♻️ Leftovers of the best layout.
    pub fn remnants(&self, least: f64) -> Vec<Remnant> {
        leftovers(&self.model, &self.best.placements, least)
    }

    /// 💾️ A checkpoint from which [`Self::restore`] continues identically.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = Writer::default();
        w.int(MAGIC);
        w.int(self.seed);
        w.int(self.metrics.work_units);
        w.int(self.metrics.iterations);
        self.world.encode(&mut w);
        w.size(self.pending.len());
        for &item in &self.pending {
            w.size(item);
        }
        self.constructor.encode(&mut w);
        self.search.encode(&mut w);
        w.size(self.metrics.history.len());
        for h in &self.metrics.history {
            w.int(h.work_units);
            w.real(h.utilization);
            w.int(u64::from(h.used_stock));
            w.real(h.used_length);
        }
        w.0
    }

    /// ♻️ Rebuilds a run from a checkpoint of the same problem.
    pub fn restore(problem: PlanarProblem, bytes: &[u8]) -> Result<Self, NestRefusal> {
        let mut r = Reader(bytes);
        if r.int()? != MAGIC {
            return Err(NestRefusal::Checkpoint { reason: "format" });
        }
        let mut nester = Self::empty(Model::new(problem)?, r.int()?);
        nester.metrics.work_units = r.int()?;
        nester.metrics.iterations = r.int()?;
        nester.world = World::decode(&nester.model, &mut r)?;
        let items = nester.world.items.len();
        for _ in 0..r.size(items + 1)? {
            let item = r.size(items)?;
            nester.pending.push(item);
        }
        nester.constructor = Constructor::decode(&mut r)?;
        nester.search = Search::decode(&nester.model, nester.seed, &mut r)?;
        let history = r.size(1 << 16)?;
        let mut records = Vec::with_capacity(history);
        for _ in 0..history {
            records.push(Improvement { work_units: r.int()?, utilization: r.real()?, used_stock: r.int()? as u32, used_length: r.real()? });
        }
        nester.publish();
        nester.metrics.history = records;
        nester.metrics.phase = if nester.pending.is_empty() { NestPhase::Done } else { NestPhase::Constructing };
        Ok(nester)
    }
}
