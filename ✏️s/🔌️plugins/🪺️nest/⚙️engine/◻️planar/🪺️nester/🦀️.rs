//! 🪺️ The resumable, amendable planar solver.

use crate::checkpoint::{Reader, Writer};
use crate::compiled::{grain_aligned, rotation_allowed, stock_usable, Model, ModelPreparation, ModelPreparationRetirement};
use crate::construct::{reach, Constructor};
use crate::cuts::{leftovers, plan, CutPlan, Remnant};
use crate::layout::{PlanarPlacement, PlanarPose};
use crate::problem::{Objective, PlanarProblem};
use crate::search::{default_threads, Search};
use crate::guillotine::separable;
use crate::snap::snap;
use crate::verify::{Auditor, AuditorPreparation, AuditorPreparationRetirement};
use crate::world::{Placed, World, WorldPreparation};
use semio_s_plugin_nest_foundation::{Advance, Amendment, Hold, Improvement, InstanceId, Layout, LiveLayout, NestMetrics, NestPhase, NestRefusal, StockId, Violation};
use std::collections::{BTreeSet, VecDeque};
use std::sync::Arc;

#[path = "🔄️replacement/🦀️.rs"]
mod replacement;
pub use replacement::{PlanarPreparedReplacement, PlanarPreparedReplacementRetirement, PlanarReplacementPreparation, PlanarReplacementReplay, PlanarReplacementRetirement, PlanarReplacementWorldPreparation, PlanarReplacementWorldRetirement, PlanarWorldPreparedReplacement, StalePlanarReplacement, StalePlanarWorldReplacement};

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
    available_unplaced: usize,
    overlapping: Vec<InstanceId>,
    metrics: NestMetrics,
}

/// 🌱️ A solver that is replaying its warm placements before accepting search work.
pub struct PlanarNesterPreparation<I: Iterator> {
    model: Option<ModelPreparation<'static>>,
    compiled: Option<Arc<Model>>,
    world: Option<WorldPreparation>,
    auditor: Option<AuditorPreparation>,
    seed: u64,
    nester: Option<PlanarNester>,
    failed: bool,
    warm: std::iter::Fuse<I>,
    free: VecDeque<(usize, PlanarPlacement)>,
    publication: replacement::FreshPublication,
}

/// 🧹️ Retains a solver while its queue, worlds and auditor geometry are retired incrementally.
/// Dropping this wrapper still releases the model, auditor source and other ownership.
pub struct PlanarNesterWorldRetirement {
    nester: PlanarNester,
    publication: Option<replacement::FreshPublication>,
}

/// 🧹️ Retains an unfinished preparation while any constructed solver worlds are retired. Completion
/// does not release the partial model, warm iterator, replay queue or other solver ownership.
pub struct PlanarNesterPreparationWorldRetirement<I: Iterator> {
    preparation: PlanarNesterPreparation<I>,
    partial_model: Option<ModelPreparationRetirement<'static>>,
    auditor: Option<AuditorPreparationRetirement>,
    solver: Option<PlanarNesterWorldRetirement>,
}

/// 📊️ State of the handed-off model retirement phase.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SolverModelRetirementStatus {
    /// 🌱️ Preparation has not handed a model to a solver.
    Absent,
    /// 🌍️ Working and search worlds must be retired first.
    WorldsPending,
    /// 🤝️ Another strong or weak model owner prevents exclusive retirement.
    Shared,
    /// ⏳️ Model entries remain.
    Working,
    /// ✅️ Logical model entries are retired; allocations and other solver ownership remain.
    Complete,
}

impl PlanarNesterWorldRetirement {
    /// ⏱️ Retires queue, world, search and auditor geometry entries under a logical budget.
    /// Each entry may release an allocation or the last reference to an oriented shape.
    pub fn advance(&mut self, budget: usize) -> (usize, bool) {
        let mut spent = 0;
        while spent < budget && (self.retire_publication_one() || self.nester.pending.pop().is_some()) { spent += 1; }
        if self.publication.is_some() || !self.nester.pending.is_empty() { return (spent, false); }
        let (more, done) = self.nester.retire_worlds(budget - spent);
        spent += more;
        if !done { return (spent, false); }
        while spent < budget && self.nester.auditor.retire_geometry_one() { spent += 1; }
        (spent, self.nester.auditor.geometry_retired())
    }

    fn retire_publication_one(&mut self) -> bool {
        if self.publication.as_mut().is_some_and(replacement::FreshPublication::retire_one) { return true; }
        self.publication = None;
        false
    }

    /// ⏱️ Retires the handed-off model after worlds and auditor geometry, only while exclusively owned.
    pub fn advance_model(&mut self, budget: usize) -> (usize, SolverModelRetirementStatus) {
        if self.publication.is_some() || !self.nester.pending.is_empty() || !self.nester.auditor.geometry_retired() { return (0, SolverModelRetirementStatus::WorldsPending); }
        self.nester.retire_model(budget)
    }
}

impl<I: Iterator> PlanarNesterPreparationWorldRetirement<I> {
    /// ⏱️ Retires up to `budget` partial or solver world and auditor geometry entries.
    pub fn advance(&mut self, budget: usize) -> (usize, bool) {
        let (spent, done) = self.auditor.as_mut().map_or((0, true), |auditor| auditor.advance_geometry(budget));
        if !done { return (spent, false); }
        if let Some(world) = &mut self.preparation.world {
            let mut spent = spent;
            while spent < budget && world.retire_one() { spent += 1; }
            return (spent, world.retired());
        }
        let (more, done) = self.solver.as_mut().map_or((0, true), |solver| solver.advance(budget - spent));
        (spent + more, done)
    }

    /// ⏱️ Retires the still-compiling model, if present; a handed-off solver model remains owned.
    pub fn advance_partial_model(&mut self, budget: usize) -> (usize, bool) {
        self.partial_model.as_mut().map_or((0, true), |model| model.advance(budget))
    }

    /// ⏱️ Retires a handed-off solver model, if one exists, after its worlds are retired.
    pub fn advance_solver_model(&mut self, budget: usize) -> (usize, SolverModelRetirementStatus) {
        if self.auditor.as_mut().is_some_and(|auditor| !auditor.advance_geometry(0).1) { return (0, SolverModelRetirementStatus::WorldsPending); }
        if let Some(model) = &mut self.preparation.compiled {
            if self.preparation.world.as_ref().is_some_and(|world| !world.retired()) { return (0, SolverModelRetirementStatus::WorldsPending); }
            let Some(model) = Arc::get_mut(model) else { return (0, SolverModelRetirementStatus::Shared); };
            let (spent, done) = model.retirement().advance(budget);
            return (spent, if done { SolverModelRetirementStatus::Complete } else { SolverModelRetirementStatus::Working });
        }
        self.solver.as_mut().map_or((0, SolverModelRetirementStatus::Absent), |solver| solver.advance_model(budget))
    }
}

impl<I: Iterator<Item = PlanarPlacement>> PlanarNesterPreparation<I> {
    /// 🧹️ Stops preparation and retains it for cooperative solver-world retirement.
    pub fn into_world_retirement(mut self) -> PlanarNesterPreparationWorldRetirement<I> {
        let partial_model = self.model.take().map(ModelPreparation::into_retirement);
        let auditor = self.auditor.take().map(AuditorPreparation::into_retirement);
        let solver = self.nester.take().map(|nester| PlanarNesterWorldRetirement { nester, publication: Some(std::mem::take(&mut self.publication)) });
        PlanarNesterPreparationWorldRetirement { preparation: self, partial_model, auditor, solver }
    }

    /// ⏱️ Advances warm replay and delivers the initialized solver once.
    pub fn advance(&mut self, should_yield: &mut dyn FnMut() -> bool) -> Result<Option<PlanarNester>, NestRefusal> {
        if self.failed { return Ok(None); }
        if let Some(preparation) = &mut self.model {
            let Some(model) = preparation.advance(should_yield)? else { return Ok(None); };
            self.model = None;
            self.compiled = Some(Arc::new(model));
            self.world = Some(WorldPreparation::new());
            if should_yield() { return Ok(None); }
        }
        if let Some(world) = &mut self.world {
            loop {
                let (spent, done) = world.advance(self.compiled.as_ref().unwrap(), 1);
                if spent > 0 && should_yield() { return Ok(None); }
                if done { break; }
            }
            let auditor = self.auditor.get_or_insert_with(|| AuditorPreparation::from_model(Arc::clone(self.compiled.as_ref().unwrap())));
            loop {
                let (spent, done) = auditor.advance(1);
                if spent > 0 && should_yield() { return Ok(None); }
                if done { break; }
            }
            let auditor = self.auditor.take().unwrap().into_auditor().ok().unwrap();
            let world = self.world.take().unwrap().into_world();
            self.nester = Some(PlanarNester::empty_with_auditor(self.compiled.take().unwrap(), world, auditor, self.seed));
        }
        let Some(nester) = &mut self.nester else { return Ok(None); };
        for placement in self.warm.by_ref() {
            if !placement.pose.finite() {
                self.failed = true;
                return Err(NestRefusal::InvalidPose(placement.instance));
            }
            if let Some(item) = nester.model.index_of(placement.instance).filter(|_| nester.stock_exists(placement.stock)) {
                if placement.hold.fixed() {
                    nester.world.items[item].hold = placement.hold;
                    nester.world.put_pose(&nester.model, item, placement.stock, placement.pose);
                } else {
                    self.free.push_back((item, placement));
                }
            }
            if should_yield() { return Ok(None); }
        }
        while let Some((item, placement)) = self.free.pop_front() {
            nester.world.put_pose(&nester.model, item, placement.stock, placement.pose);
            if !nester.item_fits(item) {
                nester.world.take(item);
            }
            if should_yield() { return Ok(None); }
        }
        loop {
            let (spent, done) = self.publication.advance(nester, 1);
            if spent != 0 && should_yield() { return Ok(None); }
            if done { break; }
        }
        self.publication.finish(nester);
        Ok(self.nester.take())
    }
}

impl PlanarNester {
    /// 🧹️ Stops solving and retains all ownership while working worlds are retired.
    pub fn into_world_retirement(self) -> PlanarNesterWorldRetirement {
        PlanarNesterWorldRetirement { nester: self, publication: None }
    }

    fn retire_worlds(&mut self, budget: usize) -> (usize, bool) {
        let mut spent = 0;
        while spent < budget {
            if !self.world.retire_one() && !self.search.retire_one() { break; }
            spent += 1;
        }
        (spent, self.world.retired() && self.search.retired())
    }

    fn retire_model(&mut self, budget: usize) -> (usize, SolverModelRetirementStatus) {
        if !self.world.retired() || !self.search.retired() { return (0, SolverModelRetirementStatus::WorldsPending); }
        let Some(model) = Arc::get_mut(&mut self.model) else { return (0, SolverModelRetirementStatus::Shared); };
        let (spent, done) = model.retirement().advance(budget);
        (spent, if done { SolverModelRetirementStatus::Complete } else { SolverModelRetirementStatus::Working })
    }

    /// 🆕️ Compiles the problem and replays its warm placements in one call.
    pub fn new(problem: PlanarProblem, warm: &[PlanarPlacement], seed: u64) -> Result<Self, NestRefusal> {
        Ok(Self::prepare(problem, warm.iter().copied(), seed)?.advance(&mut || false)?.expect("uncapped preparation finishes"))
    }

    /// ↪️ Compiles the problem and hands off warm placement replay to a retained caller.
    pub fn prepare<I: Iterator<Item = PlanarPlacement>>(problem: PlanarProblem, warm: I, seed: u64) -> Result<PlanarNesterPreparation<I>, NestRefusal> {
        Ok(PlanarNesterPreparation { model: Some(ModelPreparation::new(problem, None)?), compiled: None, world: None, auditor: None, seed, nester: None, failed: false, warm: warm.fuse(), free: VecDeque::new(), publication: replacement::FreshPublication::default() })
    }

    fn empty(model: Model, seed: u64) -> Self {
        let world = World::new(&model);
        let auditor = Auditor::new(&model.problem);
        Self::empty_with_auditor(Arc::new(model), world, auditor, seed)
    }

    fn empty_with_auditor(model: Arc<Model>, world: World, auditor: Auditor, seed: u64) -> Self {
        let search = Search::new(&model, seed);
        let threads = default_threads();
        Self { auditor, rejected: 0, model, seed, world, search, threads, constructor: Constructor::default(), pending: Vec::new(), best: Layout::default(), live: Vec::new(), unplaced: Vec::new(), available_unplaced: 0, overlapping: Vec::new(), metrics: NestMetrics::default() }
    }

    fn stock_exists(&self, id: StockId) -> bool {
        self.model.problem.stock.get(id.stock as usize).is_some_and(|s| s.quantity.is_none_or(|q| id.copy < q))
    }

    fn item_fits(&self, item: usize) -> bool {
        self.world.items[item].place.as_ref().is_none_or(|p| self.world.fits(&self.model, p.sheet, item, &p.shape, p.at))
    }

    /// 📋️ Queues every item without a place, the most important and largest ones to be placed first.
    fn requeue(&mut self) {
        let mut pending: Vec<_> = (0..self.world.items.len()).filter(|&i| self.world.items[i].place.is_none() && !self.world.items[i].removed).collect();
        pending.sort_by(|&a, &b| {
            let (x, y) = (self.pending_key(a), self.pending_key(b));
            x.0.cmp(&y.0).then(x.1.total_cmp(&y.1)).then(x.2.total_cmp(&y.2)).then(b.cmp(&a))
        });
        self.pending = pending;
    }

    fn pending_key(&self, i: usize) -> (i32, f64, f64) {
        let index = self.world.items[i].instance.part as usize;
        let part = &self.model.parts[index];
        let source = &self.model.problem.parts[index];
        let density = if self.model.problem.rules.objective == Objective::MaximiseValue { source.value / part.area } else { 0.0 };
        (source.priority, density, part.base.bounds.width() * part.base.bounds.height())
    }

    fn members(&self, item: usize) -> Vec<usize> {
        let group = |i: usize| self.model.problem.parts[self.world.items[i].instance.part as usize].group;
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
        self.step_with_work_limit(self.model.problem.rules.work_limit, should_yield)
    }

    /// 🎚️ Advances this run under the current search limit without replacing its compiled model.
    pub fn step_with_work_limit(&mut self, work_limit: Option<u64>, should_yield: &mut dyn FnMut() -> bool) -> Advance {
        let mut improved = false;
        let outcome = loop {
            let spent = work_limit.is_some_and(|limit| self.metrics.work_units >= limit);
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
        if improved { self.publish_best(); }
        self.publish_live();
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
        self.publish_live();
    }

    fn publish_live(&mut self) {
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
        self.available_unplaced = 0;
        let mut used = BTreeSet::new();
        let (mut area, mut length) = (0.0, 0.0f64);
        for (index, item) in self.world.items.iter().enumerate() {
            match self.world.placement(index).filter(|p| !refused.contains(&p.instance)) {
                Some(placement) => {
                    let (placed_area, extent) = self.placement_totals(index, placement);
                    area += placed_area;
                    used.insert(placement.stock);
                    length = length.max(extent);
                    placements.push(placement);
                }
                None => {
                    self.unplaced.push(item.instance);
                    self.available_unplaced += usize::from(!item.removed && !item.hold.fixed());
                }
            }
        }
        let sheets: f64 = used.iter().map(|&id| self.publication_stock_area(id, length)).sum();
        let changed = self.best.placements != placements || self.best.unplaced != self.unplaced;
        if changed {
            self.best = Layout { placements, unplaced: self.unplaced.clone() };
        }
        self.record_publication(area, sheets, length, used.len() as u32, changed);
    }

    fn placement_totals(&self, index: usize, placement: PlanarPlacement) -> (f64, f64) {
        let area = self.model.parts[placement.instance.part as usize].area;
        let extent = self.world.items[index].place.as_ref().map_or(0.0, |placed| reach(&self.model, placement.stock.stock as usize, &placed.bounds())[0]);
        (area, extent)
    }

    fn publication_stock_area(&self, id: StockId, length: f64) -> f64 {
        let stock = &self.model.stock[id.stock as usize];
        if self.model.problem.rules.objective == Objective::MinimiseExtent { length * stock.inner.height() } else { stock.area }
    }

    fn record_publication(&mut self, area: f64, sheets: f64, length: f64, used_stock: u32, changed: bool) {
        let utilization = if sheets > 0.0 { area / sheets } else { 0.0 };
        self.metrics.utilization = utilization;
        self.metrics.used_stock = used_stock;
        self.metrics.used_length = length;
        self.metrics.placed = self.best.placements.len() as u32;
        self.metrics.unplaced = self.unplaced.len() as u32;
        if changed && !self.best.placements.is_empty() {
            self.metrics.record(Improvement { work_units: self.metrics.work_units, utilization, used_stock, used_length: length });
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
                if !pose.finite() {
                    return Err(NestRefusal::InvalidPose(instance));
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
        self.refresh_after_amendment();
        Ok(())
    }

    /// 🧷️ Excludes or restores known copies in one publication, with exclusion taking precedence.
    pub fn amend_exclusions(&mut self, exclude: &[InstanceId], restore: &[InstanceId]) -> Result<(), NestRefusal> {
        let find = |&id| self.model.index_of(id).ok_or(NestRefusal::UnknownInstance(id));
        let exclude = exclude.iter().map(find).collect::<Result<BTreeSet<_>, _>>()?;
        let restore = restore.iter().map(find).collect::<Result<BTreeSet<_>, _>>()?;
        let restore: Vec<_> = restore.difference(&exclude).copied().filter(|&item| self.world.items[item].removed).collect();
        let exclude: Vec<_> = exclude.into_iter().filter(|&item| !self.world.items[item].removed).collect();
        if exclude.is_empty() && restore.is_empty() { return Ok(()); }
        self.world.amend_exclusions(&exclude, &restore);
        self.search.amend_exclusions(&exclude, &restore);
        self.refresh_after_amendment();
        Ok(())
    }

    fn refresh_after_amendment(&mut self) {
        self.constructor.reset();
        self.requeue();
        self.metrics.phase = NestPhase::Constructing;
        self.publish();
    }

    /// ✅️ Whether a placed item satisfies every rule that concerns it alone or with its neighbours.
    fn permitted(&self, item: usize) -> bool {
        let Some(placed) = &self.world.items[item].place else { return true };
        let part = self.world.items[item].instance.part as usize;
        let source = &self.model.problem.parts[part];
        let sheet = self.world.sheets[placed.sheet].id;
        let stock = sheet.stock as usize;
        let boxes = || (0..self.world.items.len()).filter_map(|i| self.world.items[i].place.as_ref().filter(|p| p.sheet == placed.sheet).map(Placed::bounds)).collect::<Vec<_>>();
        let grouped = source.group.is_none_or(|g| {
            self.world.items.iter().all(|other| self.model.problem.parts[other.instance.part as usize].group != Some(g) || other.place.as_ref().is_none_or(|p| p.sheet == placed.sheet))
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

    /// ⏳️ Unplaced copies the solver can still place, excluding user holds and reservations.
    pub fn available_unplaced(&self) -> usize {
        self.available_unplaced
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

#[cfg(test)]
mod retirement_tests {
    use super::*;
    use crate::problem::{Contour, PlanarPart, PlanarRules, PlanarStock};

    #[test]
    fn model_retirement_waits_for_worlds_and_shared_owners() {
        let problem = PlanarProblem { parts: vec![PlanarPart { outline: Contour::rectangle(10.0, 10.0), ..PlanarPart::default() }], stock: vec![PlanarStock::rectangle(50.0, 50.0)], rules: PlanarRules::default() };
        let nester = PlanarNester::new(problem, &[], 1).unwrap();
        let shared = nester.model.clone();
        let weak = Arc::downgrade(&shared);
        let mut retirement = nester.into_world_retirement();
        assert_eq!(retirement.advance_model(1), (0, SolverModelRetirementStatus::WorldsPending));
        while !retirement.advance(16).1 {}
        assert_eq!(retirement.advance_model(1), (0, SolverModelRetirementStatus::Shared));
        drop(shared);
        assert_eq!(retirement.advance_model(1), (0, SolverModelRetirementStatus::Shared));
        drop(weak);
        assert_eq!(retirement.advance_model(0), (0, SolverModelRetirementStatus::Working));
        loop {
            let (spent, status) = retirement.advance_model(2);
            assert!(spent <= 2);
            if status == SolverModelRetirementStatus::Complete { break; }
            assert_eq!(status, SolverModelRetirementStatus::Working);
            assert!(spent > 0);
        }
        assert_eq!(retirement.advance_model(1), (0, SolverModelRetirementStatus::Complete));
    }
}
