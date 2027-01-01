//! 🔄️ Resumable model preparation for a live planar problem replacement.

use super::{Model, ModelPreparation, NestPhase, NestRefusal, PlanarNester, PlanarNesterWorldRetirement, PlanarPlacement, PlanarProblem, SolverModelRetirementStatus};
use crate::compiled::ModelPreparationRetirement;
use crate::verify::{Auditor, AuditorPreparation, AuditorPreparationRetirement, PlacementAdmission};
use crate::world::{World, WorldPreparation};
use semio_s_plugin_nest_foundation::{ProblemMapping, StockId};
use std::collections::BTreeSet;
use semio_s_plugin_nest_foundation::pending::PendingOrder;
use std::sync::Arc;

/// 🌱️ A replacement model being compiled against a retained prior model.
pub struct PlanarReplacementPreparation {
    base: Arc<Model>,
    mapping: Option<ProblemMapping>,
    preparation: ModelPreparation<'static>,
}

/// 📦️ A prepared model and mapping that can be installed on their original run.
#[derive(Debug)]
pub struct PlanarPreparedReplacement {
    base: Arc<Model>,
    mapping: ProblemMapping,
    model: Model,
}

/// 🌍️ A replacement world and auditor being built from an immutable prepared model.
pub struct PlanarReplacementWorldPreparation {
    base: Option<Arc<Model>>,
    mapping: Option<ProblemMapping>,
    model: Option<Arc<Model>>,
    world: Option<WorldPreparation>,
    auditor: Option<AuditorPreparation>,
}

/// 📦️ A prepared model and empty world awaiting placement replay.
pub struct PlanarWorldPreparedReplacement {
    base: Arc<Model>,
    mapping: ProblemMapping,
    model: Arc<Model>,
    world: World,
    auditor: AuditorPreparation,
}

impl std::fmt::Debug for PlanarWorldPreparedReplacement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.debug_struct("PlanarWorldPreparedReplacement").finish_non_exhaustive() }
}

/// 🔁️ Replays a frozen solver into its replacement in stable fixed and free passes.
pub struct PlanarReplacementReplay { old: PlanarNester, next: PlanarNester, mapping: ProblemMapping, replayed: usize, publication: FreshPublication }

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum PublicationPhase { #[default] AuditFixed, AuditFree, Collect, Drain, Done }

#[derive(Default)]
pub(super) struct FreshPublication {
    phase: PublicationPhase, index: usize, order: PendingOrder, admission: Option<PlacementAdmission>,
    used: BTreeSet<StockId>, used_count: u32, area: f64, length: f64, sheets: f64,
}

impl FreshPublication {
    fn collect(&mut self, next: &mut PlanarNester, index: usize) {
        let item = &next.world.items[index];
        if let Some(placement) = next.world.placement(index).filter(|p| next.auditor.admitted(p.instance)) {
            let (area, extent) = next.placement_totals(index, placement);
            self.area += area;
            self.length = self.length.max(extent);
            self.used_count += u32::from(self.used.insert(placement.stock));
            next.best.placements.push(placement);
            next.live.push(placement);
        } else {
            next.unplaced.push(item.instance);
            next.best.unplaced.push(item.instance);
            next.available_unplaced += usize::from(!item.removed && !item.hold.fixed());
        }
    }

    pub(super) fn advance(&mut self, next: &mut PlanarNester, budget: usize) -> (usize, bool) {
        use PublicationPhase::*;
        let mut spent = 0;
        while spent < budget && self.phase != Done {
            if let Some(admission) = &mut self.admission {
                if let Some(admitted) = admission.advance(&mut next.auditor) {
                    next.rejected += u64::from(!admitted);
                    self.admission = None;
                    self.index += 1;
                }
                spent += 1;
                continue;
            }
            if self.index == next.world.items.len() && self.phase != Drain {
                self.phase = match self.phase { AuditFixed => AuditFree, AuditFree => Collect, Collect => Drain, _ => unreachable!() };
                self.index = 0;
                continue;
            }
            match self.phase {
                AuditFixed | AuditFree => {
                    if let Some(placement) = next.world.placement(self.index).filter(|p| p.hold.fixed() == (self.phase == AuditFixed)) {
                        self.admission = next.auditor.prepare_admission(placement);
                        if self.admission.is_some() { spent += 1; continue; }
                        next.rejected += 1;
                    }
                }
                Collect => {
                    let item = &next.world.items[self.index];
                    if item.place.is_none() && !item.removed {
                        let (priority, density, size) = next.pending_key(self.index);
                        self.order.insert(self.index, priority, density, size);
                    }
                    self.collect(next, self.index);
                }
                Drain => {
                    if let Some(index) = self.order.pop() { next.pending.push(index); }
                    else if let Some(id) = self.used.pop_first() { self.sheets += next.publication_stock_area(id, self.length); }
                    else { self.phase = Done; continue; }
                }
                Done => unreachable!(),
            }
            if self.phase != Drain { self.index += 1; }
            spent += 1;
        }
        if self.phase == Drain && self.order.is_empty() && self.used.is_empty() { self.phase = Done; }
        (spent, self.phase == Done)
    }

    pub(super) fn retire_one(&mut self) -> bool {
        self.admission.as_mut().is_some_and(PlacementAdmission::retire_one) || self.order.pop().is_some() || self.used.pop_first().is_some()
    }

    pub(super) fn finish(&self, next: &mut PlanarNester) {
        assert!(self.phase == PublicationPhase::Done);
        next.metrics.overlap = 0.0;
        next.record_publication(self.area, self.sheets, self.length, self.used_count, true);
    }
}

impl PlanarReplacementReplay {
    /// ⏱️ Replays items, audits the replacement and stages its publication under a logical budget.
    pub fn advance(&mut self, budget: usize) -> (usize, bool) {
        let count = self.old.world.items.len();
        let mut spent = 0;
        while spent < budget && self.replayed < count * 2 {
            let item = self.replayed % count;
            if self.old.world.items[item].hold.fixed() == (self.replayed < count) {
                replay_item(&self.old, &mut self.next, &self.mapping, item);
            }
            self.replayed += 1;
            spent += 1;
        }
        if self.replayed < count * 2 { return (spent, false); }
        let (more, done) = self.publication.advance(&mut self.next, budget - spent);
        (spent + more, done)
    }

    /// 🛑️ Returns the unchanged old solver and retains the partial successor for retirement.
    pub fn cancel(self) -> (PlanarNester, PlanarNesterWorldRetirement) {
        let mut retirement = self.next.into_world_retirement(); retirement.publication = Some(self.publication); (self.old, retirement)
    }

    /// 📥️ Completes replay and returns the successor and a retained old solver for retirement.
    pub fn finish(mut self) -> (PlanarNester, PlanarNesterWorldRetirement) {
        self.next.metrics.phase = replacement_phase(&self.next);
        self.publication.finish(&mut self.next);
        (self.next, self.old.into_world_retirement())
    }
}

fn replay_item(old: &PlanarNester, next: &mut PlanarNester, mapping: &ProblemMapping, index: usize) {
    let item = &old.world.items[index];
    let Some(instance) = mapping.instance(item.instance) else { return };
    let Some(target) = next.model.index_of(instance) else { return };
    next.world.items[target].removed = item.removed;
    let Some(place) = old.world.placement(index).and_then(|p| mapping.stock(p.stock).map(|stock| PlanarPlacement { instance, stock, ..p })).filter(|p| next.stock_exists(p.stock)) else { return };
    next.world.items[target].hold = item.hold;
    next.world.put_pose(&next.model, target, place.stock, place.pose);
    if !item.hold.fixed() && !next.permitted(target) { next.world.take(target); }
}

fn finish_replacement(next: &mut PlanarNester) {
    next.requeue();
    next.metrics.phase = replacement_phase(next);
    next.publish();
}

fn replacement_phase(next: &PlanarNester) -> NestPhase {
    if next.pending.is_empty() { NestPhase::Improving } else { NestPhase::Constructing }
}

/// 🧹️ Retains a stopped replacement world and its owners during logical retirement.
pub struct PlanarReplacementWorldRetirement {
    _base: Option<Arc<Model>>,
    _mapping: Option<ProblemMapping>,
    model: Option<Arc<Model>>,
    partial: Option<WorldPreparation>,
    world: Option<World>,
    auditor: Option<AuditorPreparationRetirement>,
}

impl PlanarReplacementWorldRetirement {
    /// ⏱️ Retires up to `budget` auditor geometry or world entries while retaining the model and mapping.
    pub fn advance(&mut self, budget: usize) -> (usize, bool) {
        let (mut spent, done) = self.auditor.as_mut().map_or((0, true), |auditor| auditor.advance_geometry(budget));
        if !done { return (spent, false); }
        while spent < budget {
            let retired = self.partial.as_mut().is_some_and(WorldPreparation::retire_one) || self.world.as_mut().is_some_and(World::retire_one);
            if !retired { break; }
            spent += 1;
        }
        (spent, self.partial.as_ref().is_none_or(WorldPreparation::retired) && self.world.as_ref().is_none_or(World::retired))
    }

    /// ⏱️ Retires model entries after the world, provided the model has no other owners.
    pub fn advance_model(&mut self, budget: usize) -> (usize, SolverModelRetirementStatus) {
        if self.auditor.as_mut().is_some_and(|auditor| !auditor.advance_geometry(0).1) { return (0, SolverModelRetirementStatus::WorldsPending); }
        if !self.partial.as_ref().is_none_or(WorldPreparation::retired) || !self.world.as_ref().is_none_or(World::retired) { return (0, SolverModelRetirementStatus::WorldsPending); }
        let Some(model) = &mut self.model else { return (0, SolverModelRetirementStatus::Absent); };
        let Some(model) = Arc::get_mut(model) else { return (0, SolverModelRetirementStatus::Shared); };
        let (spent, done) = model.retirement().advance(budget);
        (spent, if done { SolverModelRetirementStatus::Complete } else { SolverModelRetirementStatus::Working })
    }
}

impl PlanarWorldPreparedReplacement {
    /// 🛑️ Retains a completed unused world for logical retirement.
    pub fn into_retirement(self) -> PlanarReplacementWorldRetirement {
        PlanarReplacementWorldRetirement { _base: Some(self.base), _mapping: Some(self.mapping), model: Some(self.model), partial: None, world: Some(self.world), auditor: Some(self.auditor.into_retirement()) }
    }
}

/// ⏰️ The run changed models before its prepared replacement world was applied.
#[derive(Debug)]
pub struct StalePlanarWorldReplacement { replacement: PlanarWorldPreparedReplacement }

impl StalePlanarWorldReplacement {
    /// 📦️ Recovers the unused replacement and world for caller-managed ownership.
    pub fn into_prepared(self) -> PlanarWorldPreparedReplacement { self.replacement }
}

/// 🧹️ Retains a stopped replacement compilation while its logical model entries are retired.
pub struct PlanarReplacementRetirement {
    _base: Arc<Model>,
    _mapping: Option<ProblemMapping>,
    preparation: ModelPreparationRetirement<'static>,
}

/// 🧹️ Retains an unused prepared replacement while its compiled model entries are retired.
pub struct PlanarPreparedReplacementRetirement {
    _base: Arc<Model>,
    _mapping: ProblemMapping,
    model: Model,
}

impl PlanarReplacementRetirement {
    /// ⏱️ Retires up to `budget` partial model entries; the prior model and mapping remain owned.
    pub fn advance(&mut self, budget: usize) -> (usize, bool) { self.preparation.advance(budget) }
}

impl PlanarPreparedReplacementRetirement {
    /// ⏱️ Retires up to `budget` compiled model entries; the prior model and mapping remain owned.
    pub fn advance(&mut self, budget: usize) -> (usize, bool) { self.model.retirement().advance(budget) }
}

impl PlanarPreparedReplacement {
    /// 🌍️ Starts building the replacement world and auditor without reading active placements.
    pub fn prepare_world(self) -> PlanarReplacementWorldPreparation {
        PlanarReplacementWorldPreparation { base: Some(self.base), mapping: Some(self.mapping), model: Some(Arc::new(self.model)), world: Some(WorldPreparation::new()), auditor: None }
    }

    /// 🛑️ Retains an unused prepared replacement for logical model retirement.
    pub fn into_retirement(self) -> PlanarPreparedReplacementRetirement {
        PlanarPreparedReplacementRetirement { _base: self.base, _mapping: self.mapping, model: self.model }
    }
}

impl PlanarReplacementWorldPreparation {
    /// 🛑️ Stops building and retains the partial world for logical retirement.
    pub fn into_retirement(self) -> PlanarReplacementWorldRetirement {
        PlanarReplacementWorldRetirement { _base: self.base, _mapping: self.mapping, model: self.model, partial: self.world, world: None, auditor: self.auditor.map(AuditorPreparation::into_retirement) }
    }

    /// ⏱️ Builds up to `budget` world or auditor units and returns the completed result once.
    pub fn advance(&mut self, budget: usize) -> (usize, Option<PlanarWorldPreparedReplacement>) {
        let Some(world) = &mut self.world else { return (0, None); };
        let (spent, done) = world.advance(self.model.as_ref().unwrap(), budget);
        if !done || spent == budget { return (spent, None); }
        let auditor = self.auditor.get_or_insert_with(|| AuditorPreparation::from_model(Arc::clone(self.model.as_ref().unwrap())));
        let (more, done) = auditor.advance(budget - spent);
        let spent = spent + more;
        if !done { return (spent, None); }
        let world = self.world.take().unwrap().into_world();
        (spent, Some(PlanarWorldPreparedReplacement { base: self.base.take().unwrap(), mapping: self.mapping.take().unwrap(), model: self.model.take().unwrap(), world, auditor: self.auditor.take().unwrap() }))
    }
}

/// ⏰️ The run's model changed after preparation began.
#[derive(Debug)]
pub struct StalePlanarReplacement { replacement: PlanarPreparedReplacement }

impl StalePlanarReplacement {
    /// 📦️ Recovers the unused replacement for caller-managed ownership.
    pub fn into_prepared(self) -> PlanarPreparedReplacement { self.replacement }
}

impl PlanarReplacementPreparation {
    /// 🛑️ Stops compilation and retains the partial replacement for logical model retirement.
    pub fn into_retirement(self) -> PlanarReplacementRetirement {
        PlanarReplacementRetirement { _base: self.base, _mapping: self.mapping, preparation: self.preparation.into_retirement() }
    }

    /// ⏱️ Advances stock or part compilation and returns the prepared replacement once.
    pub fn advance(&mut self, should_yield: &mut dyn FnMut() -> bool) -> Result<Option<PlanarPreparedReplacement>, NestRefusal> {
        let Some(model) = self.preparation.advance(should_yield)? else { return Ok(None); };
        Ok(Some(PlanarPreparedReplacement { base: Arc::clone(&self.base), mapping: self.mapping.take().expect("model is delivered once"), model }))
    }
}

impl PlanarNester {
    /// 🔁️ Starts replay without mutating the old solver, rejecting an obsolete model.
    pub fn prepare_world_replay(self, replacement: PlanarWorldPreparedReplacement) -> Result<PlanarReplacementReplay, (Self, StalePlanarWorldReplacement)> {
        if !Arc::ptr_eq(&self.model, &replacement.base) { return Err((self, StalePlanarWorldReplacement { replacement })); }
        let auditor = replacement.auditor.into_auditor().ok().unwrap();
        let mut next = Self::empty_with_auditor(replacement.model, replacement.world, auditor, self.seed);
        next.threads = self.threads;
        next.metrics = self.metrics.clone();
        Ok(PlanarReplacementReplay { old: self, next, mapping: replacement.mapping, replayed: 0, publication: FreshPublication::default() })
    }

    /// 🌱️ Starts compiling a replacement without changing the active run.
    pub fn prepare_replacement(&self, problem: PlanarProblem, mapping: ProblemMapping) -> Result<PlanarReplacementPreparation, NestRefusal> {
        let base = Arc::clone(&self.model);
        let preparation = ModelPreparation::with_shared_previous(problem, Arc::clone(&base), &mapping)?;
        Ok(PlanarReplacementPreparation { base, mapping: Some(mapping), preparation })
    }

    /// 📥️ Installs a prepared replacement if its prior model is still current.
    pub fn apply_prepared_replacement(&mut self, replacement: PlanarPreparedReplacement) -> Result<(), StalePlanarReplacement> {
        if !Arc::ptr_eq(&self.model, &replacement.base) { return Err(StalePlanarReplacement { replacement }); }
        self.replace_compiled(replacement.model, replacement.mapping);
        Ok(())
    }

    /// 📥️ Applies a prepared world against the latest live placements if its prior model is still current.
    pub fn apply_world_prepared_replacement(&mut self, replacement: PlanarWorldPreparedReplacement) -> Result<(), StalePlanarWorldReplacement> {
        if !Arc::ptr_eq(&self.model, &replacement.base) { return Err(StalePlanarWorldReplacement { replacement }); }
        let auditor = replacement.auditor.into_auditor().ok().unwrap();
        self.replace_compiled_world(replacement.model, replacement.world, replacement.mapping, auditor);
        Ok(())
    }

    /// 🔁️ Replaces the problem in one call, keeping the valid mapped placements and holds.
    pub fn replace_problem(&mut self, problem: PlanarProblem, mapping: ProblemMapping) -> Result<(), NestRefusal> {
        let mut preparation = self.prepare_replacement(problem, mapping)?;
        let replacement = preparation.advance(&mut || false)?.expect("uncapped replacement preparation finishes");
        self.apply_prepared_replacement(replacement).expect("the prior model is unchanged");
        Ok(())
    }

    fn replace_compiled(&mut self, model: Model, mapping: ProblemMapping) {
        let world = World::new(&model);
        let auditor = Auditor::new(&model.problem);
        self.replace_compiled_world(Arc::new(model), world, mapping, auditor);
    }

    fn replace_compiled_world(&mut self, model: Arc<Model>, world: World, mapping: ProblemMapping, auditor: Auditor) {
        let mut next = Self::empty_with_auditor(model, world, auditor, self.seed);
        next.threads = self.threads;
        next.metrics = std::mem::take(&mut self.metrics);
        for fixed in [true, false] { for index in 0..self.world.items.len() {
            if self.world.items[index].hold.fixed() == fixed { replay_item(self, &mut next, &mapping, index); }
        }}
        finish_replacement(&mut next);
        *self = next;
    }
}
