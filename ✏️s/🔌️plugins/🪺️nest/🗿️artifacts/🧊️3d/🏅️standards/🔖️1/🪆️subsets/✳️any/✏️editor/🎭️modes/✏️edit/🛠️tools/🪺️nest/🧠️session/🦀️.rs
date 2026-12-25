//! 🧠️ The live state of one nest run, free of jobs and windows: the engine, the committed document it reflects and
//! the edits still to apply. Edits arrive as a new document (`rebind`) or as the uncommitted rows of the user's
//! open gestures (`hold`) and are applied between work units, so an edit never restarts the run by itself; a
//! changed part, container or rule swaps the engine's problem, which keeps every part that still fits.

use crate::problem::{same_pose, Nest3dProblem, Nest3dViolation};
use semio_s_artifact_nest_3d_mut_any::schema::mutations::Nest3dMutation;
use semio_s_artifact_nest_3d_mut_any::schema::snapshot::*;
use semio_s_plugin_nest_spatial::{Advance, Amendment, InstanceId, NestMetrics, NestPhase, SpatialNester, SpatialPose, SpatialReport};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

type Rows = BTreeMap<PlacementKey, Placement3d>;

/// ✋️ One copy the user is holding, with what it was before the grab.
#[derive(Clone, Debug)]
struct Grab {
    row: Placement3d,
    committed: Option<Placement3d>,
    working: Option<Placement3d>,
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
    let published = index(rows);
    let committed = index(&head.placements);
    let moved_pin = head.placements.iter().any(|row| row.pinned && published.get(&row.placement_key()).is_none_or(|next| *next != row));
    let new_pin = rows.iter().any(|row| row.pinned && committed.get(&row.placement_key()).is_none_or(|before| *before != row));
    if moved_pin || new_pin || published.len() != rows.len() || rows.iter().any(|row| !head.admits(row)) {
        return true;
    }
    let pinned: BTreeSet<PlacementKey> = rows.iter().filter(|row| row.pinned).map(Placement3d::placement_key).collect();
    Nest3dProblem::new(head).map_or(true, |problem| problem.verify(rows).iter().any(|found| !found.instances.iter().all(|key| pinned.contains(key))))
}

fn index(rows: &[Placement3d]) -> BTreeMap<PlacementKey, &Placement3d> {
    rows.iter().map(|row| (row.placement_key(), row)).collect()
}

fn owned(rows: &[Placement3d]) -> Rows {
    rows.iter().map(|row| (row.placement_key(), row.clone())).collect()
}

fn same_problem(a: &Nest3dSnapshot, b: &Nest3dSnapshot) -> bool {
    a.parts == b.parts && a.containers == b.containers && a.rules == b.rules
}

/// 🧠️ One live run.
pub struct Nest3dNestSession {
    base: Arc<Nest3dSnapshot>,
    problem: Option<Nest3dProblem>,
    nester: Option<SpatialNester>,
    refusal: Option<&'static str>,
    held: BTreeMap<PlacementKey, Grab>,
    started: BTreeSet<PlacementKey>,
    excluded: BTreeSet<PlacementKey>,
    pending_base: Option<Arc<Nest3dSnapshot>>,
    pending_held: Option<Vec<Placement3d>>,
    done: bool,
}

impl Nest3dNestSession {
    /// 🆕️ Starts from `base`, continuing from the unpinned rows of `warm` where given.
    pub fn new(base: Arc<Nest3dSnapshot>, warm: &[Placement3d]) -> Self {
        let mut rows = owned(&base.placements);
        for row in warm {
            if rows.get(&row.placement_key()).is_none_or(|committed| !committed.pinned) {
                rows.insert(row.placement_key(), Placement3d { pinned: false, ..row.clone() });
            }
        }
        let started = base.placements.iter().map(Placement3d::placement_key).collect();
        let mut session = Self { base, problem: None, nester: None, refusal: None, held: BTreeMap::new(), started, excluded: BTreeSet::new(), pending_base: None, pending_held: None, done: false };
        session.build(&rows);
        session
    }

    fn build(&mut self, rows: &Rows) {
        let rows: Vec<Placement3d> = rows.values().cloned().collect();
        (self.problem, self.nester, self.refusal) = match Nest3dProblem::new(&self.base) {
            Err(error) => (None, None, Some(error.id())),
            Ok(problem) => match SpatialNester::new(problem.problem().clone(), &problem.engine_placements(&rows), self.base.rules.seed) {
                Ok(nester) => (Some(problem), Some(nester), None),
                Err(refusal) => (Some(problem), None, Some(refusal.id())),
            },
        };
    }

    /// 📸️ The committed document the run reflects, including a pending one.
    pub fn base(&self) -> &Arc<Nest3dSnapshot> {
        self.pending_base.as_ref().unwrap_or(&self.base)
    }

    /// 🪢️ The committed document changed.
    pub fn rebind(&mut self, base: Arc<Nest3dSnapshot>) {
        self.pending_base = Some(base);
    }

    /// ✋️ The complete set of held rows; an empty one releases everything.
    pub fn hold(&mut self, rows: Vec<Placement3d>) {
        self.pending_held = Some(rows);
    }

    /// 📥️ Whether edits wait for the next step.
    pub fn has_input(&self) -> bool {
        self.pending_base.is_some() || self.pending_held.is_some()
    }

    /// 🏁️ Whether nothing is left to compute until the next edit.
    pub fn is_exhausted(&self) -> bool {
        !self.has_input() && (self.done || self.nester.is_none())
    }

    /// ⏭️ Applies pending edits, then works until `should_yield` answers `true`; `true` when anything changed.
    pub fn step(&mut self, should_yield: &mut dyn FnMut() -> bool) -> bool {
        let mut changed = self.has_input();
        self.done &= !changed;
        if let Some(base) = self.pending_base.take() {
            self.apply_base(base);
        }
        if let Some(rows) = self.pending_held.take() {
            self.apply_held(rows);
        }
        if changed && self.stranded() {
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
        self.amend(|problem| problem.instance(key).map(Amendment::Restore));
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

    fn apply_base(&mut self, next: Arc<Nest3dSnapshot>) {
        let before = owned(&self.base.placements);
        let after = owned(&next.placements);
        if same_problem(&self.base, &next) {
            self.base = next;
        } else {
            self.replace_problem(next);
        }
        let keys: BTreeSet<&PlacementKey> = before.keys().chain(after.keys()).collect();
        for key in keys {
            if self.held.contains_key(key) || !self.exists(key) {
                continue;
            }
            match (before.get(key), after.get(key)) {
                (old, Some(row)) if old != Some(row) => {
                    self.excluded.remove(key);
                    match old {
                        Some(old) if old.pinned && !row.pinned && same_pose(old, row) => self.amend(|problem| problem.instance(key).map(Amendment::Unpin)),
                        _ => self.drop_row(row),
                    }
                }
                (Some(old), None) => {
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

    /// 🪫️ Whether an edit left a copy without a place after the work limit was spent; a fresh engine then gets a
    /// fresh budget. Waits until nothing is held, so a drag never recompiles.
    fn stranded(&self) -> bool {
        let metrics = self.metrics();
        self.held.is_empty() && self.base.rules.work_limit.is_some_and(|limit| metrics.work_units >= limit) && metrics.unplaced as usize > self.excluded.len()
    }

    fn best_so_far(&self) -> Rows {
        self.solved_rows(|nester| nester.best().placements.clone())
    }

    /// 🔁️ Swaps the changed problem into the running engine; a new seed or a refused engine compiles a new one.
    fn replace_problem(&mut self, next: Arc<Nest3dSnapshot>) {
        let rows = self.best_so_far();
        let previous = std::mem::replace(&mut self.base, next);
        self.excluded = std::mem::take(&mut self.excluded).into_iter().filter(|key| self.exists(key)).collect();
        self.held = std::mem::take(&mut self.held).into_iter().filter(|(_, grab)| self.base.admits(&grab.row)).collect();
        match (&self.problem, &mut self.nester, Nest3dProblem::new(&self.base)) {
            (Some(old), Some(nester), Ok(problem)) if previous.rules.seed == self.base.rules.seed => {
                if let Err(refusal) = nester.replace_problem(problem.problem().clone(), &old.mapping(&problem)) {
                    self.nester = None;
                    self.refusal = Some(refusal.id());
                }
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
        for key in self.excluded.clone() {
            self.exclude(&key);
        }
        let pins: Vec<Placement3d> = self.base.placements.iter().filter(|row| row.pinned && !self.held.contains_key(&row.placement_key())).cloned().collect();
        for row in pins {
            self.drop_row(&row);
        }
        for row in self.held.values().map(|grab| grab.row.clone()).collect::<Vec<_>>() {
            self.drag(&row);
        }
    }

    fn apply_held(&mut self, rows: Vec<Placement3d>) {
        let next: Rows = owned(&rows).into_iter().filter(|(_, row)| self.base.admits(row)).collect();
        let released: Vec<PlacementKey> = self.held.keys().filter(|key| !next.contains_key(*key)).cloned().collect();
        for key in released {
            if let Some(grab) = self.held.remove(&key) {
                self.release(&key, grab);
            }
        }
        for (key, row) in next {
            match self.held.get_mut(&key) {
                Some(grab) if grab.row == row => continue,
                Some(grab) => grab.row = row.clone(),
                None => {
                    let committed = self.committed(&key);
                    let working = self.live_rows().into_iter().find(|placement| placement.placement_key() == key);
                    self.excluded.remove(&key);
                    self.held.insert(key, Grab { row: row.clone(), committed, working });
                }
            }
            self.drag(&row);
        }
    }

    /// 🫳️ A released copy goes where the document now says, or back to where the run had it.
    fn release(&mut self, key: &PlacementKey, grab: Grab) {
        match self.committed(key) {
            Some(row) if Some(&row) != grab.committed.as_ref() || row.pinned => self.drop_row(&row),
            None if grab.committed.is_some() => self.remove_row(key),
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
        for committed in &self.base.placements {
            let key = committed.placement_key();
            if committed.pinned || rows.get(&key).is_some_and(|row| !row.pinned && same_pose(row, committed)) {
                rows.insert(key, committed.clone());
            }
        }
        rows
    }

    /// 👁️ The working layout; held copies lie where the user holds them.
    pub fn live_rows(&self) -> Vec<Placement3d> {
        let mut rows = self.solved_rows(|nester| nester.live().placements.to_vec());
        for (key, grab) in &self.held {
            rows.insert(key.clone(), Placement3d { pinned: grab.committed.as_ref().is_some_and(|row| row.pinned), ..grab.row.clone() });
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

    /// 🛑️ Why the current problem is refused.
    pub fn refusal(&self) -> Option<&'static str> {
        self.refusal
    }
}
