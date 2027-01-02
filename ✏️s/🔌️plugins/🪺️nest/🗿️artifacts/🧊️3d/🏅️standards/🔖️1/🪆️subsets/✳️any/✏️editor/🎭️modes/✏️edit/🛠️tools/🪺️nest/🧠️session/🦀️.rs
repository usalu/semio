//! 🧠️ The live state of one nest run, free of jobs and windows: the engine, the committed document it reflects and
//! the edits still to apply. Edits arrive as a new document (`rebind`) or as the uncommitted rows of the user's
//! open gestures (`hold`) and are applied between work units, so an edit never restarts the run by itself; a
//! changed part, container or rule swaps the engine's problem, which keeps every part that still fits.

use crate::problem::children::CapturedLinkedMeshes;
use crate::problem::{same_pose, Nest3dProblem, Nest3dProblemError, Nest3dProblemPreparation, Nest3dViolation};
use super::{REASON_PART_MESH_UNAVAILABLE, REASON_TARGET_MESH_UNAVAILABLE};
use semio_s_artifact_nest_3d_mut_any::schema::mutations::Nest3dMutation;
use semio_s_artifact_nest_3d_mut_any::schema::snapshot::*;
use semio_s_plugin_nest_spatial::{Advance, Amendment, InstanceId, NestMetrics, NestPhase, ProblemMapping, SpatialInstallPreparation, SpatialModelPreparation, SpatialNester, SpatialNesterPreparation, SpatialPose, SpatialReport, SpatialRules};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

pub(super) fn mesh_refusal(document: &Nest3dSnapshot, error: &Nest3dProblemError) -> Option<(u16, u64)> {
    let (id, container) = match error {
        Nest3dProblemError::MeshChild { id, container, .. } => (id, *container),
        Nest3dProblemError::InvalidMesh { id } => (id, true),
    };
    let position = if container { document.containers.iter().position(|item| item.id == *id) } else { document.parts.iter().position(|item| item.id == *id) }?;
    Some((if container { REASON_TARGET_MESH_UNAVAILABLE } else { REASON_PART_MESH_UNAVAILABLE }, position as u64 + 1))
}

type Rows = BTreeMap<PlacementKey, Placement3d>;

/// ✋️ One copy the user is holding, with what it was before the grab.
#[derive(Clone, Debug)]
struct Grab {
    row: Placement3d,
    committed: Option<Placement3d>,
    working: Option<Placement3d>,
    staged_origin: bool,
    reserved_origin: bool,
}

/// ✋️ The placements the uncommitted leaves of the open gestures ask for; later leaves win.
pub fn drag_rows(held: &[&Nest3dMutation]) -> Vec<Placement3d> {
    let mut rows = Rows::new();
    for mutation in held {
        if let Nest3dMutation::MovePlacements(moved) = mutation {
            rows.extend(moved.placements.iter().map(|row| (row.placement_key(), row.clone())));
        }
    }
    rows.into_values().collect()
}

/// 🚨️ Whether publishing `rows` would contradict `head`: a pin would move, appear or vanish, a row names
/// something the document no longer has, or an unpinned copy breaks a rule.
pub fn contradicts(head: &Nest3dSnapshot, rows: &[Placement3d]) -> bool {
    contradicts_with_captured_meshes(head, rows, None)
}

pub(super) fn contradicts_with_captured_meshes(head: &Nest3dSnapshot, rows: &[Placement3d], children: Option<&CapturedLinkedMeshes>) -> bool {
    let published = index(rows);
    let committed = index(&head.placements);
    let moved_pin = head.placements.iter().any(|row| row.pinned && published.get(&row.placement_key()).is_none_or(|next| *next != row));
    let new_pin = rows.iter().any(|row| row.pinned && committed.get(&row.placement_key()).is_none_or(|before| *before != row));
    if moved_pin || new_pin || published.len() != rows.len() || rows.iter().any(|row| !head.admits(row) || head.is_waiting_reserved(&row.placement_key())) {
        return true;
    }
    let pinned: BTreeSet<PlacementKey> = rows.iter().filter(|row| row.pinned).map(Placement3d::placement_key).collect();
    compile_problem(head, children).map_or(true, |problem| problem.verify(rows).iter().any(|found| !found.instances.iter().all(|key| pinned.contains(key))))
}

fn compile_problem(document: &Nest3dSnapshot, children: Option<&CapturedLinkedMeshes>) -> Result<Nest3dProblem, Nest3dProblemError> {
    match children { Some(children) => Nest3dProblem::with_captured_meshes(document, children), None => Nest3dProblem::new(document) }
}

fn index(rows: &[Placement3d]) -> BTreeMap<PlacementKey, &Placement3d> {
    rows.iter().map(|row| (row.placement_key(), row)).collect()
}

fn owned(rows: &[Placement3d]) -> Rows {
    rows.iter().map(|row| (row.placement_key(), row.clone())).collect()
}

fn same_part_problem(a: &Part3d, b: &Part3d) -> bool {
    let Part3d { id: _, label: _, shape: _, quantity: _, priority: _, value: _, mass: _, centre_of_mass: _, orientation: _, stackable: _, max_load: _, fragile: _, group: _, unload_order: _, clearance: _, allowed_container_ids: _, material: _, color: _ } = a;
    a.id == b.id && a.shape == b.shape && a.quantity == b.quantity && a.priority == b.priority && a.value == b.value && a.mass == b.mass
        && a.centre_of_mass == b.centre_of_mass && a.orientation == b.orientation && a.stackable == b.stackable && a.max_load == b.max_load
        && a.fragile == b.fragile && a.group == b.group && a.unload_order == b.unload_order && a.clearance == b.clearance
        && a.allowed_container_ids == b.allowed_container_ids
}

fn same_container_problem(a: &Container3d, b: &Container3d) -> bool {
    let Container3d { id: _, label: _, shape: _, obstacles: _, quantity: _, cost: _, max_mass: _, wall_clearance: _, loading_side: _, material: _ } = a;
    a.id == b.id && a.shape == b.shape && a.obstacles == b.obstacles && a.quantity == b.quantity && a.cost == b.cost
        && a.max_mass == b.max_mass && a.wall_clearance == b.wall_clearance && a.loading_side == b.loading_side
}

fn same_inventory(a: &Nest3dSnapshot, b: &Nest3dSnapshot) -> bool {
    let scaled_target_changed = a.containers.iter().zip(&b.containers).any(|(old, new)| {
        matches!((&old.shape, &new.shape),
            (ContainerShape3d::Mesh { source_id: before_id, scale: before, .. }, ContainerShape3d::Mesh { source_id: after_id, scale: after, .. })
                if before_id != after_id || before != after)
    });
    if scaled_target_changed || a.containers.len() != b.containers.len() || a.parts.len() != b.parts.len()
        || !a.containers.iter().zip(&b.containers).all(|(old, new)| same_container_problem(old, new))
        || !a.parts.iter().zip(&b.parts).all(|(old, new)| same_part_problem(old, new)) { return false; }
    let same_owner = |old: &store::os_store::artifact_child::ArtifactChild<SemioMeshSnapshot>, new: &store::os_store::artifact_child::ArtifactChild<SemioMeshSnapshot>| {
        match (&old.local_owner, &new.local_owner) {
            (Some(old), Some(new)) => Arc::ptr_eq(old, new),
            (None, None) => true,
            _ => false,
        }
    };
    a.parts.iter().zip(&b.parts).all(|(old, new)| match (&old.shape, &new.shape) {
        (Shape3d::MeshChild { child: old }, Shape3d::MeshChild { child: new }) => same_owner(old, new),
        _ => true,
    }) && a.containers.iter().zip(&b.containers).all(|(old, new)| match (&old.shape, &new.shape) {
        (ContainerShape3d::MeshChild { child: old, .. }, ContainerShape3d::MeshChild { child: new, .. }) => same_owner(old, new),
        _ => true,
    })
}

/// 🧠️ One live run.
pub struct Nest3dNestSession {
    base: Arc<Nest3dSnapshot>,
    children: Option<CapturedLinkedMeshes>,
    problem: Option<Nest3dProblem>,
    nester: Option<SpatialNester>,
    preparation: Option<SpatialNesterPreparation>,
    conversion: Option<Nest3dProblemPreparation>,
    replacement: Option<(Nest3dProblem, SpatialModelPreparation)>,
    installation: Option<(Nest3dProblem, Arc<ProblemMapping>, SpatialInstallPreparation)>,
    preparation_rows: Option<Rows>,
    #[cfg(test)]
    builds: usize,
    yield_setup: bool,
    refusal: Option<&'static str>,
    mesh_refusal: Option<(u16, u64)>,
    held: BTreeMap<PlacementKey, Grab>,
    cancelled_reservation_grabs: BTreeSet<PlacementKey>,
    started: BTreeSet<PlacementKey>,
    excluded: BTreeSet<PlacementKey>,
    pending_base: Option<Arc<Nest3dSnapshot>>,
    pending_held: Option<Vec<Placement3d>>,
    pending_staged: BTreeSet<PlacementKey>,
    done: bool,
}

impl Nest3dNestSession {
    /// 🆕️ Starts from `base`, continuing from the unpinned rows of `warm` where given.
    pub fn new(base: Arc<Nest3dSnapshot>, warm: &[Placement3d]) -> Self {
        Self::with_children(base, warm, None)
    }

    pub(super) fn with_children(base: Arc<Nest3dSnapshot>, warm: &[Placement3d], children: Option<&semio_plugin::ChildContentView>) -> Self {
        Self::start(base, warm, children, false)
    }

    pub(super) fn with_children_preparing(base: Arc<Nest3dSnapshot>, warm: &[Placement3d], children: Option<&semio_plugin::ChildContentView>) -> Self {
        Self::start(base, warm, children, true)
    }

    fn start(base: Arc<Nest3dSnapshot>, warm: &[Placement3d], children: Option<&semio_plugin::ChildContentView>, yield_setup: bool) -> Self {
        let mut rows = owned(&base.placements);
        for row in warm {
            if rows.get(&row.placement_key()).is_none_or(|committed| !committed.pinned) {
                rows.insert(row.placement_key(), Placement3d { pinned: false, ..row.clone() });
            }
        }
        let started = base.placements.iter().map(Placement3d::placement_key).collect();
        let children = children.map(|children| CapturedLinkedMeshes::capture(&base, children));
        let mut session = Self { base, children, problem: None, nester: None, preparation: None, conversion: None, replacement: None, installation: None, preparation_rows: None, #[cfg(test)] builds: 0, yield_setup, refusal: None, mesh_refusal: None, held: BTreeMap::new(), cancelled_reservation_grabs: BTreeSet::new(), started, excluded: BTreeSet::new(), pending_base: None, pending_held: None, pending_staged: BTreeSet::new(), done: false };
        session.build(&rows);
        session.reconcile_reservations(&[]);
        session
    }

    fn build(&mut self, rows: &Rows) {
        #[cfg(test)]
        { self.builds += 1; }
        let rows: Vec<Placement3d> = rows.iter().filter(|(key, _)| !self.base.is_waiting_reserved(key)).map(|(_, row)| row.clone()).collect();
        self.mesh_refusal = None;
        self.nester = None;
        self.preparation = None;
        self.preparation_rows = None;
        self.refusal = None;
        self.problem = match compile_problem(&self.base, self.children.as_ref()) {
            Ok(problem) => Some(problem),
            Err(error) => {
                self.mesh_refusal = mesh_refusal(&self.base, &error);
                self.refusal = Some(error.id());
                None
            }
        };
        let Some(problem) = &self.problem else { return };
        let warm = problem.engine_placements(&rows);
        let seed = self.base.rules.seed;
        if self.yield_setup {
            match SpatialNesterPreparation::new(problem.problem().clone(), &warm, seed) {
                Ok(preparation) => { self.preparation_rows = Some(owned(&rows)); self.preparation = Some(preparation); },
                Err(refusal) => self.refusal = Some(refusal.id()),
            }
        } else {
            match SpatialNester::new(problem.problem().clone(), &warm, seed) {
                Ok(nester) => self.nester = Some(nester),
                Err(refusal) => self.refusal = Some(refusal.id()),
            }
        }
    }

    #[cfg(test)]
    pub(super) fn build_count(&self) -> usize { self.builds }

    /// 📊️ Published setup progress while the search lanes are being prepared.
    pub(super) fn preparation_progress(&self) -> Option<(u64, u64)> {
        self.preparation.as_ref().map(SpatialNesterPreparation::progress).or_else(|| self.conversion.as_ref().map(Nest3dProblemPreparation::progress)).or_else(|| self.replacement.as_ref().map(|(_, work)| { let (done, total) = work.progress(); (done as u64, total as u64) })).or_else(|| self.installation.as_ref().map(|(_, _, work)| work.progress()))
    }

    #[cfg(test)]
    pub(super) fn preparing_installation(&self) -> bool { self.installation.is_some() }

    pub(super) fn preparing_replacement(&self) -> bool { self.conversion.is_some() || self.replacement.is_some() || self.installation.is_some() }

    /// 📸️ The committed document the run reflects, including a pending one.
    pub fn base(&self) -> &Arc<Nest3dSnapshot> {
        self.pending_base.as_ref().unwrap_or(&self.base)
    }

    /// 🪢️ The committed document changed.
    pub fn rebind(&mut self, base: Arc<Nest3dSnapshot>) {
        self.conversion = None;
        self.replacement = None;
        self.installation = None;
        self.pending_base = Some(base);
    }

    /// ✋️ Queues changed held rows and reports whether the displayed hold needs updating.
    pub fn hold(&mut self, rows: Vec<Placement3d>) -> bool {
        let redundant = match &self.pending_held {
            Some(pending) => pending == &rows,
            None => rows.is_empty() && self.held.is_empty() && self.pending_staged.is_empty() && self.cancelled_reservation_grabs.is_empty(),
        };
        if redundant { return false; }
        let keys: BTreeSet<_> = rows.iter().map(Placement3d::placement_key).collect();
        self.cancelled_reservation_grabs.retain(|key| keys.contains(key));
        self.pending_staged.retain(|key| keys.contains(key));
        self.pending_staged.extend(rows.iter().filter(|row| row.container_id.is_empty()).map(Placement3d::placement_key));
        self.pending_held = Some(rows);
        true
    }

    /// 📸️ Whether a committed base waits for the next step.
    pub(super) fn has_pending_base(&self) -> bool { self.pending_base.is_some() }

    /// 📥️ Whether edits wait for the next step.
    pub fn has_input(&self) -> bool {
        self.pending_base.is_some() || self.pending_held.is_some()
    }

    /// 🏁️ Whether nothing is left to compute until the next edit.
    pub fn is_exhausted(&self) -> bool {
        !self.has_input() && self.preparation.is_none() && (self.done || self.nester.is_none())
    }

    /// ⏭️ Applies pending edits, then works until `should_yield` answers `true`; `true` when anything changed.
    pub fn step(&mut self, should_yield: &mut dyn FnMut() -> bool) -> bool {
        let mut changed = self.has_input();
        let mut reconsider_stranded = self.pending_held.is_some();
        self.done &= !changed;
        if self.conversion.is_none() && self.replacement.is_none() && self.installation.is_none() && self.yield_setup && self.preparation.is_none() {
            if let (Some(next), Some(_)) = (&self.pending_base, &self.nester) {
                let mut rules = self.base.rules.clone();
                rules.work_limit = next.rules.work_limit;
                rules.stall_rounds = next.rules.stall_rounds;
                if self.base.rules.seed == next.rules.seed && (!same_inventory(&self.base, next) || rules != next.rules) {
                    self.conversion = Some(Nest3dProblemPreparation::new(Arc::clone(next)));
                }
            }
        }
        while let Some(conversion) = &mut self.conversion {
            match conversion.advance(self.children.as_ref()) {
                Ok(true) => {
                    let problem = self.conversion.take().and_then(Nest3dProblemPreparation::finish);
                    if let (Some(problem), Some(nester)) = (problem, &self.nester) {
                        if let Ok(work) = nester.prepare_model_replacement(problem.problem().clone()) { self.replacement = Some((problem, work)); }
                    }
                    break;
                }
                Ok(false) if should_yield() => return true,
                Ok(false) => {}
                Err(_) => { self.conversion = None; break; }
            }
        }
        while let Some((_, work)) = &mut self.replacement {
            if work.advance(1) {
                let (problem, work) = self.replacement.take().expect("replacement exists");
                if let (Some(model), Some(old), Some(nester)) = (work.finish(), &self.problem, &self.nester) {
                    let mapping = Arc::new(old.mapping(&problem));
                    let exclusions = self.pending_base.as_ref().map(|next| self.held.iter()
                        .filter(|(key, grab)| next.is_waiting_reserved(key) != grab.reserved_origin)
                        .filter_map(|(key, _)| old.instance(key)).collect()).unwrap_or_default();
                    if let Ok(installation) = SpatialInstallPreparation::with_exclusions(nester, model, Arc::clone(&mapping), exclusions) {
                        self.installation = Some((problem, mapping, installation));
                    } else { return true; }
                }
                break;
            }
            if should_yield() { return true; }
        }
        while let Some((_, mapping, work)) = &mut self.installation {
            let Some(nester) = &self.nester else { self.installation = None; return true; };
            if !work.owns_mapping(mapping) { self.installation = None; return true; }
            if !work.is_current(nester) {
                if !work.restart(nester) { self.installation = None; return true; }
            }
            if work.advance(nester, 1) { break; }
            if should_yield() { return true; }
        }
        if let Some((problem, mapping, work)) = &self.installation {
            let valid = self.problem.as_ref().zip(self.nester.as_ref()).is_some_and(|(old, nester)| {
                work.owns_mapping(mapping) && work.matches_mapping(&old.mapping(problem)) && work.is_current(nester)
            });
            if !valid { self.installation = None; return true; }
        }
        let prepared = self.installation.take().map(|(problem, _, work)| (problem, work));
        if let Some(base) = self.pending_base.take() {
            let rebuild_warm = self.preparation.is_some() && self.base.placements != base.placements;
            reconsider_stranded |= self.apply_base(base, rebuild_warm, prepared);
        }
        if let Some(rows) = self.pending_held.take() {
            self.apply_held(rows);
        }
        if let Some(preparation) = &mut self.preparation {
            if preparation.step(should_yield) {
                self.nester = self.preparation.take().and_then(SpatialNesterPreparation::finish);
                self.preparation_rows = None;
                if self.held.is_empty() && self.excluded.is_empty() {
                    self.reconcile_reservations(&[]);
                } else {
                    self.restate_holds();
                }
            }
            return true;
        }
        if reconsider_stranded && self.stranded() {
            let rows = self.best_so_far();
            self.rebuild(rows);
        }
        if let Some(nester) = self.nester.as_mut().filter(|_| !self.done) {
            self.done = nester.step(should_yield) == Advance::Exhausted;
            changed = true;
        }
        changed
    }

    fn amend(&mut self, amendment: impl FnOnce(&Nest3dProblem) -> Option<Amendment<SpatialPose>>) {
        if let (Some(amendment), Some(nester)) = (self.problem.as_ref().and_then(amendment), self.nester.as_mut()) {
            let _ = nester.amend(amendment);
        }
    }

    fn drag(&mut self, row: &Placement3d) {
        self.amend(|problem| problem.engine_placement(row).map(|p| Amendment::Drag { instance: p.instance, stock: p.stock, pose: p.pose }));
    }

    fn drop_row(&mut self, row: &Placement3d) {
        self.amend(|problem| problem.engine_placement(row).map(|p| Amendment::Drop { instance: p.instance, stock: p.stock, pose: p.pose, pin: row.pinned }));
    }

    fn exclude(&mut self, key: &PlacementKey) {
        self.amend(|problem| problem.instance(key).map(Amendment::Unplace));
    }

    fn release_to_solver(&mut self, key: &PlacementKey) {
        self.exclude(key);
        if !self.base.is_waiting_reserved(key) {
            self.amend(|problem| problem.instance(key).map(Amendment::Restore));
        }
    }

    fn amend_exclusions(&mut self, exclude: &[PlacementKey], restore: &[PlacementKey]) {
        let (Some(problem), Some(nester)) = (&self.problem, &mut self.nester) else { return };
        let ids = |keys: &[PlacementKey]| keys.iter().filter_map(|key| problem.instance(key)).collect::<Vec<_>>();
        let _ = nester.amend_exclusions(&ids(exclude), &ids(restore));
    }

    fn reconcile_reservations(&mut self, previous: &[PlacementKey]) {
        let current = &self.base.waiting_reservations;
        if previous == current { return; }
        let added: Vec<_> = current.iter().filter(|key| previous.binary_search(key).is_err()).cloned().collect();
        let removed: Vec<_> = previous.iter().filter(|key| !self.base.is_waiting_reserved(key)).cloned().collect();
        for key in added.iter().chain(&removed) {
            self.excluded.remove(key);
        }
        self.amend_exclusions(&added, &removed);
    }

    fn remove_row(&mut self, key: &PlacementKey) {
        if self.started.contains(key) {
            self.excluded.insert(key.clone());
            self.exclude(key);
        } else {
            self.release_to_solver(key);
        }
    }

    fn exists(&self, key: &PlacementKey) -> bool {
        self.base.part(&key.part_id).is_some_and(|part| key.copy < part.quantity)
    }

    fn accepts_held(&self, row: &Placement3d) -> bool {
        self.base.admits(row) || (row.container_id.is_empty() && self.exists(&row.placement_key()) && self.committed(&row.placement_key()).is_none())
    }

    fn prune_held(&mut self, amend: bool) {
        let mut cancelled = Vec::new();
        self.held = std::mem::take(&mut self.held).into_iter().filter(|(key, grab)| {
            if self.base.is_waiting_reserved(key) != grab.reserved_origin {
                cancelled.push(key.clone());
                return false;
            }
            self.accepts_held(&grab.row) && (!grab.staged_origin || self.committed(key).is_none())
        }).collect();
        self.cancelled_reservation_grabs.extend(cancelled.iter().cloned());
        if amend { self.amend_exclusions(&cancelled, &[]); }
    }

    fn retune_search_budget(&mut self, next: &Rules3d) -> bool {
        let mut rules = self.base.rules.clone();
        rules.work_limit = next.work_limit;
        rules.stall_rounds = next.stall_rounds;
        if rules != *next {
            return false;
        }
        let (Some(problem), Some(nester)) = (&mut self.problem, &mut self.nester) else { return false };
        let stall_rounds = next.stall_rounds.unwrap_or(SpatialRules::default().stall_rounds);
        if !nester.retune_search_budget(next.work_limit, stall_rounds) {
            return false;
        }
        problem.set_search_budget(next.work_limit, stall_rounds);
        true
    }

    fn apply_base(&mut self, next: Arc<Nest3dSnapshot>, defer_preparation: bool, prepared: Option<(Nest3dProblem, SpatialInstallPreparation)>) -> bool {
        let previous = Arc::clone(&self.base);
        let placements_changed = previous.placements != next.placements;
        let inventory_matches = same_inventory(&previous, &next);
        let rules_match = previous.rules == next.rules;
        let retuned = inventory_matches && !rules_match && self.retune_search_budget(&next.rules);
        let reservations_changed = previous.waiting_reservations != next.waiting_reservations;
        let allow_rebuild = !retuned || placements_changed || reservations_changed;
        let mut warm = (defer_preparation && allow_rebuild).then(|| self.best_so_far());
        if retuned || (inventory_matches && rules_match) {
            self.base = Arc::clone(&next);
            self.prune_held(true);
        } else {
            self.replace_problem(Arc::clone(&next), defer_preparation, prepared);
        }
        self.reconcile_reservations(&previous.waiting_reservations);
        if placements_changed {
            let before: BTreeMap<_, _> = previous.placements.iter().map(|row| (row.placement_key(), row)).collect();
            let after: BTreeMap<_, _> = next.placements.iter().map(|row| (row.placement_key(), row)).collect();
            let keys: BTreeSet<&PlacementKey> = before.keys().chain(after.keys()).collect();
            for key in keys {
                let old = before.get(key).copied();
                let current = after.get(key).copied();
                if old != current {
                    if let Some(rows) = &mut warm {
                        match current {
                            Some(row) => { rows.insert(key.clone(), row.clone()); }
                            None => { rows.remove(key); }
                        }
                    }
                }
                if self.held.contains_key(key) || !self.exists(key) {
                    continue;
                }
                match (old, current) {
                    (old, Some(row)) if old != Some(row) => {
                        self.excluded.remove(key);
                        match old {
                            Some(old) if old.pinned && !row.pinned && same_pose(old, row) => self.amend(|problem| problem.instance(key).map(Amendment::Unpin)),
                            _ => self.drop_row(row),
                        }
                    }
                    (Some(old), None) => {
                        if self.base.is_waiting_reserved(key) { continue; }
                        if self.base.admits(old) {
                            self.remove_row(key);
                        } else {
                            self.release_to_solver(key);
                        }
                    }
                    _ => {}
                }
            }
        }
        if let Some(rows) = warm { self.rebuild(rows); }
        allow_rebuild
    }

    /// 🪫️ Whether an edit left a copy without a place after the work limit was spent; a fresh engine then gets a
    /// fresh budget. Waits until nothing is held, so a drag never recompiles.
    fn stranded(&self) -> bool {
        let metrics = self.metrics();
        let excluded = self.excluded.len() + self.base.waiting_reservations.iter().filter(|key| !self.excluded.contains(*key)).count();
        self.held.is_empty() && self.base.rules.work_limit.is_some_and(|limit| metrics.work_units >= limit) && metrics.unplaced as usize > excluded
    }

    fn best_so_far(&self) -> Rows {
        self.preparation_rows.clone().unwrap_or_else(|| self.solved_rows(|nester| nester.best().placements.clone()))
    }

    /// 🔁️ Swaps the changed problem into the running engine; a new seed or a refused engine compiles a new one.
    fn replace_problem(&mut self, next: Arc<Nest3dSnapshot>, defer_preparation: bool, prepared: Option<(Nest3dProblem, SpatialInstallPreparation)>) {
        let (replacement, model) = if let Some((problem, model)) = prepared { (Some(problem), Some(model)) } else { (if self.preparation.is_none() && self.problem.is_some() && self.nester.is_some() && self.base.rules.seed == next.rules.seed {
            compile_problem(&next, self.children.as_ref()).ok()
        } else {
            None
        }, None) };
        let rows = if defer_preparation || replacement.is_some() { Rows::new() } else { self.best_so_far() };
        self.base = next;
        self.excluded = std::mem::take(&mut self.excluded).into_iter().filter(|key| self.exists(key)).collect();
        self.prune_held(model.is_none());
        if self.preparation.is_some() {
            if !defer_preparation { self.rebuild(rows); }
            return;
        }
        match (&self.problem, &mut self.nester, replacement) {
            (Some(old), Some(nester), Some(problem)) => {
                let mapping = old.mapping(&problem);
                let result = if let Some(model) = model {
                    if model.matches_mapping(&mapping) && model.install(nester) { Ok(()) } else { nester.replace_problem(problem.problem().clone(), &mapping) }
                } else { nester.replace_problem(problem.problem().clone(), &mapping) };
                if let Err(refusal) = result {
                    self.nester = None;
                    self.refusal = Some(refusal.id());
                }
                self.mesh_refusal = None;
                self.problem = Some(problem);
                self.restate_holds();
            }
            _ => self.rebuild(rows),
        }
    }

    /// 🆕️ A new engine, warm started from `rows` with the committed pins on top.
    fn rebuild(&mut self, mut rows: Rows) {
        rows.retain(|key, row| self.base.admits(row) && !self.excluded.contains(key) && !self.held.contains_key(key));
        for row in &self.base.placements {
            let key = row.placement_key();
            if !self.held.contains_key(&key) && (row.pinned || !rows.contains_key(&key)) {
                rows.insert(key, row.clone());
            }
        }
        self.build(&rows);
        self.restate_holds();
    }

    /// 📌️ States exclusions, committed pins and held copies again: a pin keeps its document corner even when its
    /// part changed size.
    fn restate_holds(&mut self) {
        let excluded: Vec<_> = self.excluded.iter().chain(&self.base.waiting_reservations).cloned().collect();
        self.amend_exclusions(&excluded, &[]);
        let pins: Vec<Placement3d> = self.base.placements.iter().filter(|row| row.pinned && !self.held.contains_key(&row.placement_key())).cloned().collect();
        for row in pins {
            self.drop_row(&row);
        }
        for row in self.held.values().map(|grab| grab.row.clone()).collect::<Vec<_>>() {
            if row.container_id.is_empty() { self.exclude(&row.placement_key()); } else { self.drag(&row); }
        }
    }

    fn apply_held(&mut self, rows: Vec<Placement3d>) {
        let staged_origins = std::mem::take(&mut self.pending_staged);
        let next: Rows = owned(&rows).into_iter().filter(|(key, row)| {
            !self.cancelled_reservation_grabs.contains(key)
                && self.accepts_held(row)
                && (!staged_origins.contains(key) || self.committed(key).is_none())
        }).collect();
        let released: Vec<PlacementKey> = self.held.keys().filter(|key| !next.contains_key(*key)).cloned().collect();
        for key in released {
            if let Some(grab) = self.held.remove(&key) {
                self.release(&key, grab);
            }
        }
        let is_new = |key: &PlacementKey| next.contains_key(key) && !self.held.contains_key(key);
        let mut working = Rows::new();
        let mut committed = Rows::new();
        if next.keys().any(&is_new) {
            working.extend(self.live_rows().into_iter().map(|row| (row.placement_key(), row)).filter(|(key, _)| is_new(key)));
            committed.extend(self.base.placements.iter().filter_map(|row| {
                let key = row.placement_key();
                is_new(&key).then(|| (key, row.clone()))
            }));
        }
        for (key, row) in next {
            let already_staged = self.held.get(&key).is_some_and(|grab| grab.row.container_id.is_empty());
            match self.held.get_mut(&key) {
                Some(grab) if grab.row == row => continue,
                Some(grab) => grab.row = row.clone(),
                None => {
                    let committed = committed.remove(&key);
                    let staged_origin = committed.is_none() && (row.container_id.is_empty() || staged_origins.contains(&key));
                    let reserved_origin = self.base.is_waiting_reserved(&key);
                    let grab = Grab { row: row.clone(), committed, working: working.remove(&key), staged_origin, reserved_origin };
                    self.excluded.remove(&key);
                    self.held.insert(key, grab);
                }
            }
            if row.container_id.is_empty() {
                if !already_staged { self.exclude(&row.placement_key()); }
            } else {
                self.drag(&row);
            }
        }
    }

    /// 🫳️ A released copy goes where the document now says, or back to where the run had it.
    fn release(&mut self, key: &PlacementKey, grab: Grab) {
        if self.base.is_waiting_reserved(key) {
            self.exclude(key);
            return;
        }
        match self.committed(key) {
            Some(row) if Some(&row) != grab.committed.as_ref() || row.pinned => self.drop_row(&row),
            None if grab.committed.is_some() => self.remove_row(key),
            None if grab.staged_origin => self.release_to_solver(key),
            _ => match grab.working.filter(|row| self.base.admits(row)) {
                Some(row) => self.drop_row(&Placement3d { pinned: false, ..row }),
                None => self.release_to_solver(key),
            },
        }
    }

    fn committed(&self, key: &PlacementKey) -> Option<Placement3d> {
        self.base.placements.iter().find(|row| row.placement_key() == *key).cloned()
    }

    /// 📤️ Engine rows in document terms, with every row the run has not moved exactly as committed.
    fn solved_rows(&self, pick: impl FnOnce(&SpatialNester) -> Vec<semio_s_plugin_nest_spatial::SpatialPlacement>) -> Rows {
        let (Some(problem), Some(nester)) = (&self.problem, &self.nester) else { return owned(&self.base.placements) };
        let mut rows = problem.rows(&pick(nester));
        rows.retain(|key, _| !self.base.is_waiting_reserved(key));
        for committed in &self.base.placements {
            let key = committed.placement_key();
            if committed.pinned || rows.get(&key).is_some_and(|row| !row.pinned && same_pose(row, committed)) {
                rows.insert(key, committed.clone());
            }
        }
        rows
    }

    /// 🤏️ The live poses supplied by the open gestures.
    pub fn held_rows(&self) -> impl Iterator<Item = &Placement3d> {
        self.held.values().map(|grab| &grab.row)
    }

    /// 🧤️ Current display holds, including new poses received during replacement setup.
    pub(super) fn preparing_held_rows(&self) -> impl Iterator<Item = &Placement3d> {
        self.pending_held.iter().flatten()
            .chain(self.held_rows().filter(|_| self.pending_held.is_none()))
            .filter(|row| !self.cancelled_reservation_grabs.contains(&row.placement_key()))
    }

    /// 👁️ The working layout; held copies lie where the user holds them.
    pub fn live_rows(&self) -> Vec<Placement3d> {
        let mut rows = self.solved_rows(|nester| nester.live().placements.to_vec());
        for (key, grab) in &self.held {
            if !grab.row.container_id.is_empty() {
                rows.insert(key.clone(), Placement3d { pinned: self.committed(key).is_some_and(|row| row.pinned), ..grab.row.clone() });
            }
        }
        rows.into_values().collect()
    }

    /// 🏆️ The rows accepting the run publishes: the best layout with every committed pin exactly where the
    /// document has it; a held copy keeps its committed row, because a gesture is not yet the document.
    pub fn best_rows(&self) -> Vec<Placement3d> {
        let mut rows = self.solved_rows(|nester| nester.best().placements.clone());
        for key in self.held.keys() {
            match self.committed(key) {
                Some(committed) => rows.insert(key.clone(), committed),
                None => rows.remove(key),
            };
        }
        rows.into_values().collect()
    }

    /// 📤️ Copies the best layout has no place for.
    pub fn unplaced(&self) -> Vec<PlacementKey> {
        match (&self.problem, &self.nester) {
            (Some(problem), Some(nester)) => problem.keys(&nester.best().unplaced),
            _ => Vec::new(),
        }
    }

    /// 💥️ Copies overlapping mid-search.
    pub fn overlapping(&self) -> Vec<PlacementKey> {
        match (&self.problem, &self.nester) {
            (Some(problem), Some(nester)) => problem.keys(nester.live().overlapping),
            _ => Vec::new(),
        }
    }

    /// 🚨️ Rules the pinned and held copies break among themselves; the run nests the rest regardless.
    pub fn conflicts(&self) -> Vec<Nest3dViolation> {
        match (&self.problem, &self.nester) {
            (Some(problem), Some(nester)) => nester.conflicts().iter().map(|found| problem.violation(found)).collect(),
            _ => Vec::new(),
        }
    }

    /// 📑️ Cargo and loading order of the best layout.
    pub fn report(&self) -> Option<SpatialReport> {
        self.nester.as_ref().map(SpatialNester::report)
    }

    /// 🔑️ The document key of an engine instance.
    pub fn key(&self, instance: InstanceId) -> Option<PlacementKey> {
        self.problem.as_ref().and_then(|problem| problem.key(instance))
    }

    /// 📊️ The engine's live numbers; all zero while the problem is refused.
    pub fn metrics(&self) -> NestMetrics {
        self.nester.as_ref().map_or_else(NestMetrics::default, SpatialNester::metrics)
    }

    /// 🚦️ The engine's phase.
    pub fn phase(&self) -> NestPhase {
        self.metrics().phase
    }

    /// 🗳️ The localized reason and list position of an unusable mesh.
    pub fn mesh_refusal(&self) -> Option<(u16, u64)> {
        self.mesh_refusal
    }

    /// 🛑️ Why the current problem is refused.
    pub fn refusal(&self) -> Option<&'static str> {
        self.refusal
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
