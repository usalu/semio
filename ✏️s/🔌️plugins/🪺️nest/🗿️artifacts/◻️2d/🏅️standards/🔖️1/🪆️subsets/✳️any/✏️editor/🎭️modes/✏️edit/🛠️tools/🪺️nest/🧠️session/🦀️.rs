//! 🧠️ The live state of one nest run, free of jobs and windows: the engine, the committed document it reflects
//! and the edits still to apply. Edits arrive as a new document (`rebind`) or as the uncommitted rows of the
//! user's open gestures (`hold`) and are applied between work units, so the run is never restarted.

use crate::inferences::{conversion, Nest2dViolation};
use crate::mutations::Nest2dMutation;
use crate::schema::snapshot::*;
use semio_s_plugin_nest_engine::planar::{Amendment, InstanceId, NestMetrics, NestPhase, PlanarNester, PlanarNesterPreparation, PlanarPlacement, PlanarPose, PlanarProblem, ProblemMapping};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

#[path = "🗺️mapping/🦀️.rs"]
mod mapping;
use mapping::ProblemMappingPreparation;

#[path = "🔄️rebind/🦀️.rs"]
mod rebind;
use rebind::{RebindStep, RetainedRebind, RetainedReplay, RetiringRebind};

type Rows = BTreeMap<Nest2dInstanceKey, Nest2dPlacement>;

/// ✋️ One copy the user is holding, with what it was before the grab.
#[derive(Clone, Debug)]
struct Grab {
    row: Nest2dPlacement,
    committed: Option<Nest2dPlacement>,
    working: Option<Nest2dPlacement>,
    reserved: bool,
}

/// ✋️ The placements the uncommitted leaves of the open gestures ask for; later leaves win.
pub fn drag_rows(held: &[&Nest2dMutation]) -> Vec<Nest2dPlacement> {
    let mut rows = Rows::new();
    for mutation in held {
        if let Nest2dMutation::MovePlacements(moved) = mutation {
            rows.extend(moved.placements.iter().map(|row| (row.key(), row.clone())));
        }
    }
    rows.into_values().collect()
}

/// 🚨️ Whether publishing `rows` would contradict `head`: a pin would move, appear or vanish, a row names
/// something the document no longer has, or an unpinned copy breaks a rule.
pub fn contradicts(head: &Nest2dSnapshot, rows: &[Nest2dPlacement]) -> bool {
    let published = index(rows);
    let committed = index(&head.placements);
    let moved_pin = head.placements.iter().any(|row| row.pinned && published.get(&row.key()).is_none_or(|next| *next != row));
    let new_pin = rows.iter().any(|row| row.pinned && committed.get(&row.key()).is_none_or(|before| *before != row));
    if rows.iter().any(|row| head.waiting_reservations.binary_search(&row.key()).is_ok()) || moved_pin || new_pin || published.len() != rows.len() || rows.iter().any(|row| conversion::engine_placement(head, row).is_none()) {
        return true;
    }
    let pinned: BTreeSet<Nest2dInstanceKey> = rows.iter().filter(|row| row.pinned).map(Nest2dPlacement::key).collect();
    let engine = conversion::engine_placements(head, rows);
    semio_s_plugin_nest_engine::planar::verify(&conversion::problem(head), &engine)
        .iter()
        .map(|found| conversion::violation(head, found))
        .any(|found| !found.instances.iter().all(|key| pinned.contains(key)))
}

fn index(rows: &[Nest2dPlacement]) -> BTreeMap<Nest2dInstanceKey, &Nest2dPlacement> {
    rows.iter().map(|row| (row.key(), row)).collect()
}

fn owned(rows: &[Nest2dPlacement]) -> Rows {
    rows.iter().map(|row| (row.key(), row.clone())).collect()
}

fn same_part_problem(a: &Nest2dPart, b: &Nest2dPart) -> bool {
    let Nest2dPart { id: _, label: _, outline: _, holes: _, quantity: _, priority: _, value: _, orientation: _, mirrorable: _, grain_degrees: _, material: _, thickness: _, spacing: _, allowed_stock_ids: _, group: _, minimum_grade: _ } = a;
    a.id == b.id && a.outline == b.outline && a.holes == b.holes && a.quantity == b.quantity && a.priority == b.priority && a.value == b.value
        && a.orientation == b.orientation && a.mirrorable == b.mirrorable && a.grain_degrees == b.grain_degrees && a.material == b.material
        && a.thickness == b.thickness && a.spacing == b.spacing && a.allowed_stock_ids == b.allowed_stock_ids && a.group == b.group && a.minimum_grade == b.minimum_grade
}

fn same_stock_problem(a: &Nest2dStock, b: &Nest2dStock) -> bool {
    let Nest2dStock { id: _, label: _, outline: _, holes: _, zones: _, quantity: _, cost: _, material: _, thickness: _, grain_degrees: _, remnant: _, margin: _ } = a;
    a.id == b.id && a.outline == b.outline && a.holes == b.holes && a.zones == b.zones && a.quantity == b.quantity && a.cost == b.cost
        && a.material == b.material && a.thickness == b.thickness && a.grain_degrees == b.grain_degrees && a.remnant == b.remnant && a.margin == b.margin
}

fn same_model_rules(a: &Nest2dRules, b: &Nest2dRules) -> bool {
    let Nest2dRules { spacing, kerf, objective, part_in_hole, common_line, guillotine, start_corner, work_limit: _, seed, search_lanes, curve_tolerance, linear } = a;
    *spacing == b.spacing && *kerf == b.kerf && objective == &b.objective && *part_in_hole == b.part_in_hole
        && *common_line == b.common_line && *guillotine == b.guillotine && start_corner == &b.start_corner
        && *seed == b.seed && *search_lanes == b.search_lanes && *curve_tolerance == b.curve_tolerance && linear == &b.linear
}

fn same_problem(a: &Nest2dSnapshot, b: &Nest2dSnapshot) -> bool {
    same_model_rules(&a.rules, &b.rules) && a.parts.len() == b.parts.len() && a.stock.len() == b.stock.len()
        && a.parts.iter().zip(&b.parts).all(|(old, new)| same_part_problem(old, new))
        && a.stock.iter().zip(&b.stock).all(|(old, new)| same_stock_problem(old, new))
}

/// 🗺️ Where each part and stock index of `old` lies in `new`, matched by id.
fn mapping(old: &Nest2dSnapshot, new: &Nest2dSnapshot) -> ProblemMapping {
    ProblemMappingPreparation::default().advance(old, new, &mut || false).expect("uncapped catalog mapping finishes")
}

/// 🧠️ One live run.
pub struct Nest2dNestSession {
    base: Arc<Nest2dSnapshot>,
    nester: Option<PlanarNester>,
    retained_start: bool,
    retained_rebind: bool,
    replacement: Option<RetainedRebind>,
    replacement_replay: Option<RetainedReplay>,
    replacement_retirement: Option<RetiringRebind>,
    preparing: bool,
    document_preparation: Option<conversion::ProblemPreparation<Arc<Nest2dSnapshot>>>,
    converted_problem: Option<PlanarProblem>,
    preparation: Option<PlanarNesterPreparation<std::vec::IntoIter<PlanarPlacement>>>,
    preparation_units: u64,
    warm: Rows,
    refusal: Option<&'static str>,
    held: BTreeMap<Nest2dInstanceKey, Grab>,
    revoked: BTreeSet<Nest2dInstanceKey>,
    started: BTreeSet<Nest2dInstanceKey>,
    excluded: BTreeSet<Nest2dInstanceKey>,
    pending_base: Option<Arc<Nest2dSnapshot>>,
    pending_held: Option<Vec<Nest2dPlacement>>,
    done: bool,
}

impl Nest2dNestSession {
    /// 🆕️ Starts from `base`, continuing from the unpinned rows of `warm` where given.
    pub fn new(base: Arc<Nest2dSnapshot>, warm: &[Nest2dPlacement]) -> Self {
        let mut session = Self::new_retained(base, warm);
        let rows = session.warm.clone();
        session.retained_start = false;
        session.retained_rebind = false;
        session.preparing = false;
        session.build(&rows);
        session
    }

    /// 🌱️ Defers compilation and warm replay to successive calls to `step`.
    pub fn new_retained(base: Arc<Nest2dSnapshot>, warm: &[Nest2dPlacement]) -> Self {
        let mut rows = owned(&base.placements);
        for row in warm {
            if !base.waiting_reservations.binary_search(&row.key()).is_ok() && rows.get(&row.key()).is_none_or(|committed| !committed.pinned) {
                rows.insert(row.key(), Nest2dPlacement { pinned: false, ..row.clone() });
            }
        }
        let started = base.placements.iter().map(Nest2dPlacement::key).collect();
        Self { base, nester: None, retained_start: true, retained_rebind: true, replacement: None, replacement_replay: None, replacement_retirement: None, preparing: true, document_preparation: None, converted_problem: None, preparation: None, preparation_units: 0, warm: rows, refusal: None, held: BTreeMap::new(), revoked: BTreeSet::new(), started, excluded: BTreeSet::new(), pending_base: None, pending_held: None, done: false }
    }

    fn build(&mut self, rows: &Rows) {
        let rows: Vec<Nest2dPlacement> = rows.values().cloned().collect();
        match PlanarNester::new(conversion::problem(&self.base), &conversion::engine_placements(&self.base, &rows), self.base.rules.seed) {
            Ok(nester) => {
                self.nester = Some(nester);
                self.refusal = None;
            }
            Err(refusal) => {
                self.nester = None;
                self.refusal = Some(refusal.id());
            }
        }
        let reserved = self.base.waiting_reservations.clone();
        self.amend_exclusions(&reserved, &[]);
    }

    /// 📸️ The committed document the run reflects, including a pending one.
    pub fn base(&self) -> &Arc<Nest2dSnapshot> {
        self.pending_base.as_ref().unwrap_or(&self.base)
    }

    /// 🪢️ The committed document changed.
    pub fn rebind(&mut self, base: Arc<Nest2dSnapshot>) {
        self.pending_base = Some(base);
    }

    /// ✋️ The complete set of held rows; an empty one releases everything.
    pub fn hold(&mut self, rows: Vec<Nest2dPlacement>) -> bool {
        let redundant = match &self.pending_held {
            Some(pending) => pending == &rows,
            None => rows.is_empty() && self.held.is_empty() && self.revoked.is_empty(),
        };
        if redundant { return false; }
        self.pending_held = Some(rows);
        true
    }

    /// 📸️ Whether a committed base waits for the next step.
    pub fn has_pending_base(&self) -> bool { self.pending_base.is_some() }

    /// 📥️ Whether edits wait for the next step.
    pub fn has_input(&self) -> bool {
        self.pending_base.is_some() || self.pending_held.is_some() || self.replacement_retirement.is_some()
    }

    /// 🏁️ Whether nothing is left to compute until the next edit.
    pub fn is_exhausted(&self) -> bool {
        !self.has_input() && !self.preparing && (self.done || self.nester.is_none())
    }

    #[cfg(test)]
    pub(super) fn warm_replay_preparing(&self) -> bool { self.preparation.is_some() }

    /// ⏳️ Completed logical units while an initial or replacement model is being built.
    pub fn preparation_progress(&self) -> Option<u64> {
        self.replacement.as_ref().map(|work| work.units)
            .or_else(|| self.replacement_replay.as_ref().map(|work| work.units))
            .or_else(|| self.replacement_retirement.as_ref().map(|work| work.units))
            .or_else(|| self.preparing.then_some(self.preparation_units))
    }

    fn replacement_needed(&self, target: &Arc<Nest2dSnapshot>) -> bool {
        self.retained_rebind && !self.preparing && self.nester.is_some()
            && self.base.rules.seed == target.rules.seed
            && (self.replacement.as_ref().is_some_and(|work| work.matches(target)) || !same_problem(&self.base, target))
    }

    fn advance_replacement(&mut self, should_yield: &mut dyn FnMut() -> bool) {
        let target = self.pending_base.as_ref().expect("replacement document");
        let mut work = self.replacement.take()
            .unwrap_or_else(|| RetainedRebind::new(Arc::clone(target)));
        work.target = Arc::clone(target);
        let nester = self.nester.as_ref().expect("replacement retains the active solver");
        match work.advance(&self.base, nester, should_yield) {
            RebindStep::Pending(work) => self.replacement = Some(work),
            RebindStep::Finished { result: Ok(prepared), units } => {
                let nester = self.nester.take().expect("replacement retains the active solver");
                match nester.prepare_world_replay(prepared) {
                    Ok(cursor) => self.replacement_replay = Some(RetainedReplay { target: Arc::clone(target), units, ready: false, cursor }),
                    Err((original, stale)) => {
                        self.nester = Some(original);
                        self.replacement_retirement = Some(RetiringRebind::prepared(Arc::clone(target), stale.into_prepared()));
                    }
                }
            }
            RebindStep::Finished { result: Err(refusal), .. } => {
                self.replacement_retirement = self.nester.take().map(|old| RetiringRebind::solver(Arc::clone(&self.base), old.into_world_retirement()));
                self.refusal = Some(refusal.id());
                self.install_replacement_base();
            }
        }
    }

    fn advance_replay(&mut self, mut replay: RetainedReplay, should_yield: &mut dyn FnMut() -> bool) {
        let target = self.pending_base.as_ref().expect("replay document");
        if !replay.matches(target) {
            let (original, successor) = replay.cursor.cancel();
            self.nester = Some(original);
            self.replacement_retirement = Some(RetiringRebind::solver(replay.target, successor));
        } else if replay.ready {
            let (next, old) = replay.cursor.finish();
            self.nester = Some(next);
            self.replacement_retirement = Some(RetiringRebind::solver(Arc::clone(&self.base), old));
            self.install_replacement_base();
        } else {
            replay.target = Arc::clone(target);
            replay.advance(should_yield);
            self.replacement_replay = Some(replay);
        }
    }

    fn install_replacement_base(&mut self) {
        let target = self.pending_base.take().expect("replacement document");
        self.excluded.retain(|key| conversion::instance_id(&target, key).is_some());
        self.held.retain(|_, grab| conversion::engine_placement(&target, &grab.row).is_some());
        self.apply_base(target, false);
    }

    /// ⏭️ Applies pending edits, then works until `should_yield` answers `true`; `true` when anything changed.
    pub fn step(&mut self, should_yield: &mut dyn FnMut() -> bool) -> bool {
        let mut changed = self.has_input();
        if self.replacement.as_ref().is_some_and(|work| self.pending_base.as_ref().is_none_or(|target| !work.matches(target))) {
            self.replacement_retirement = self.replacement.take().and_then(RetainedRebind::retire);
        }
        if let Some(mut retirement) = self.replacement_retirement.take() {
            if !retirement.advance(should_yield) { self.replacement_retirement = Some(retirement); }
            return true;
        }
        if let Some(replay) = self.replacement_replay.take() {
            self.advance_replay(replay, should_yield);
            return true;
        }
        if self.pending_base.as_ref().is_some_and(|base| self.replacement_needed(base)) {
            self.done = false;
            self.advance_replacement(should_yield);
            return true;
        }
        self.replacement = None;
        let same_input = self.pending_base.as_ref().is_some_and(|base| {
            same_problem(&self.base, base) && self.base.placements == base.placements && self.base.waiting_reservations == base.waiting_reservations
        });
        let solver_changed = self.pending_held.is_some() || (self.pending_base.is_some() && !same_input);
        let budget_changed = self.pending_base.as_ref().is_some_and(|base| base.rules.work_limit != self.base.rules.work_limit);
        self.done &= !(solver_changed || budget_changed);
        if solver_changed && self.retained_start { self.preparing = true; self.refusal = None; }
        if let Some(base) = self.pending_base.take() {
            if same_input {
                self.base = base;
            } else {
                let problem_changed = !same_problem(&self.base, &base);
                if self.preparing {
                    if problem_changed {
                        self.document_preparation = None;
                        self.converted_problem = None;
                        self.preparation_units = 0;
                    }
                    self.preparation = None;
                }
                self.apply_base(base, problem_changed);
            }
        }
        if let Some(rows) = self.pending_held.take() {
            if self.preparing && self.preparation.take().is_some() {
                self.preparation_units = 0;
            }
            self.apply_held(rows);
        }
        if self.preparing {
            if self.preparation.is_none() {
                let Some(problem) = self.converted_problem.take() else {
                    let conversion = self.document_preparation.get_or_insert_with(|| conversion::ProblemPreparation::new(Arc::clone(&self.base)));
                    self.converted_problem = conversion.advance_until(&mut || {
                        self.preparation_units += 1;
                        should_yield()
                    });
                    if self.converted_problem.is_some() { self.document_preparation = None; }
                    return true;
                };
                let rows: Vec<_> = self.warm.values().filter(|row| !self.excluded.contains(&row.key()) && self.base.waiting_reservations.binary_search(&row.key()).is_err()).cloned().collect();
                match PlanarNester::prepare(problem, conversion::engine_placements(&self.base, &rows).into_iter(), self.base.rules.seed) {
                    Ok(preparation) => self.preparation = Some(preparation),
                    Err(refusal) => { self.refusal = Some(refusal.id()); self.preparing = false; return true; }
                }
            }
            let result = self.preparation.as_mut().unwrap().advance(&mut || {
                self.preparation_units += 1;
                should_yield()
            });
            match result {
                Ok(Some(nester)) => {
                    self.preparation = None;
                    self.preparing = false;
                    self.retained_start = false;
                    self.nester = Some(nester);
                    self.refusal = None;
                    let mut excluded: Vec<_> = self.excluded.iter().cloned().collect();
                    excluded.extend(self.base.waiting_reservations.iter().filter(|key| !self.held.contains_key(*key)).cloned());
                    self.amend_exclusions(&excluded, &[]);
                    for row in self.held.values().map(|grab| grab.row.clone()).collect::<Vec<_>>() { self.drag(&row); }
                }
                Ok(None) => {}
                Err(refusal) => {
                    self.replacement_retirement = self.preparation.take().map(|work| RetiringRebind::initial(Arc::clone(&self.base), work.into_world_retirement()));
                    self.preparing = false;
                    self.refusal = Some(refusal.id());
                }
            }
            return true;
        }
        if let Some(nester) = self.nester.as_mut().filter(|_| !self.done) {
            nester.step_with_work_limit(self.base.rules.work_limit, should_yield);
            self.done = nester.metrics().phase == NestPhase::Done;
            changed = true;
        }
        changed
    }

    fn amend(&mut self, amendment: impl FnOnce(&Nest2dSnapshot) -> Option<Amendment<PlanarPose>>) {
        if let (Some(amendment), Some(nester)) = (amendment(&self.base), self.nester.as_mut()) {
            let _ = nester.amend(amendment);
        }
    }

    fn amend_exclusions(&mut self, exclude: &[Nest2dInstanceKey], restore: &[Nest2dInstanceKey]) {
        let exclude: Vec<_> = exclude.iter().filter_map(|key| conversion::instance_id(&self.base, key)).collect();
        let restore: Vec<_> = restore.iter().filter_map(|key| conversion::instance_id(&self.base, key)).collect();
        if let Some(nester) = &mut self.nester { let _ = nester.amend_exclusions(&exclude, &restore); }
    }

    fn drop_row(&mut self, row: &Nest2dPlacement) {
        if self.preparing { self.warm.insert(row.key(), row.clone()); }
        self.amend(|base| Some(Amendment::Drop { instance: conversion::instance_id(base, &row.key())?, stock: conversion::stock_id(base, &row.stock_id, row.stock_copy)?, pose: conversion::engine_pose(&row.pose), pin: row.pinned }));
    }

    fn release_to_solver(&mut self, key: &Nest2dInstanceKey) {
        if self.preparing { self.warm.remove(key); }
        self.amend(|base| Some(Amendment::Unplace(conversion::instance_id(base, key)?)));
        self.amend(|base| Some(Amendment::Restore(conversion::instance_id(base, key)?)));
    }

    fn remove_row(&mut self, key: &Nest2dInstanceKey) {
        if self.preparing { self.warm.remove(key); }
        if self.started.contains(key) {
            self.excluded.insert(key.clone());
            self.amend(|base| Some(Amendment::Unplace(conversion::instance_id(base, key)?)));
        } else {
            self.release_to_solver(key);
        }
    }

    fn apply_base(&mut self, next: Arc<Nest2dSnapshot>, problem_changed: bool) {
        let reserved_before: BTreeSet<_> = self.base.waiting_reservations.iter().cloned().collect();
        let reserved_after: BTreeSet<_> = next.waiting_reservations.iter().cloned().collect();
        let before = owned(&self.base.placements);
        let after = owned(&next.placements);
        if self.preparing {
            for key in before.keys().chain(after.keys()) {
                if before.get(key) != after.get(key) {
                    match after.get(key) {
                        Some(row) => { self.warm.insert(key.clone(), row.clone()); }
                        None => { self.warm.remove(key); }
                    }
                }
            }
        }
        if problem_changed {
            self.replace_problem(next);
        } else {
            self.base = next;
        }
        let revoked: Vec<_> = self.held.iter().filter(|(key, grab)| reserved_after.contains(*key) != grab.reserved || after.get(*key) != grab.committed.as_ref()).map(|(key, _)| key.clone()).collect();
        for key in revoked { self.held.remove(&key); self.revoked.insert(key); }
        let keys: BTreeSet<&Nest2dInstanceKey> = before.keys().chain(after.keys()).collect();
        for key in keys {
            if reserved_after.contains(key) || self.held.contains_key(key) || conversion::instance_id(&self.base, key).is_none() {
                continue;
            }
            match (before.get(key), after.get(key)) {
                (old, Some(row)) if old != Some(row) => {
                    self.excluded.remove(key);
                    match old {
                        Some(old) if conversion::same_pose(old, row) && !row.pinned => self.amend(|base| Some(Amendment::Unpin(conversion::instance_id(base, key)?))),
                        _ => self.drop_row(row),
                    }
                }
                (Some(old), None) => {
                    if conversion::stock_id(&self.base, &old.stock_id, old.stock_copy).is_none() {
                        self.release_to_solver(key);
                    } else {
                        self.remove_row(key);
                    }
                }
                _ => {}
            }
        }
        let restored: Vec<_> = reserved_before.difference(&reserved_after).filter(|key| !self.excluded.contains(*key) && !after.contains_key(*key) && !self.held.contains_key(*key)).cloned().collect();
        let reserved: Vec<_> = reserved_after.iter().filter(|key| !self.held.contains_key(*key)).cloned().collect();
        self.amend_exclusions(&reserved, &restored);
    }

    fn replace_problem(&mut self, next: Arc<Nest2dSnapshot>) {
        let rows = owned(&self.live_rows());
        let previous = std::mem::replace(&mut self.base, next);
        self.excluded.retain(|key| conversion::instance_id(&self.base, key).is_some());
        self.held.retain(|_, grab| conversion::engine_placement(&self.base, &grab.row).is_some());
        if self.preparing { return; }
        match self.nester.as_mut().filter(|_| previous.rules.seed == self.base.rules.seed) {
            Some(nester) => {
                if let Err(refusal) = nester.replace_problem(conversion::problem(&self.base), mapping(&previous, &self.base)) {
                    self.nester = None;
                    self.refusal = Some(refusal.id());
                }
            }
            None => {
                self.build(&rows);
                let excluded: Vec<_> = self.excluded.iter().cloned().collect();
                self.amend_exclusions(&excluded, &[]);
                for row in self.held.values().map(|grab| grab.row.clone()).collect::<Vec<_>>() {
                    self.drag(&row);
                }
            }
        }
    }

    fn drag(&mut self, row: &Nest2dPlacement) {
        self.amend(|base| Some(Amendment::Drag { instance: conversion::instance_id(base, &row.key())?, stock: conversion::stock_id(base, &row.stock_id, row.stock_copy)?, pose: conversion::engine_pose(&row.pose) }));
    }

    fn apply_held(&mut self, rows: Vec<Nest2dPlacement>) {
        let incoming = owned(&rows);
        self.revoked.retain(|key| incoming.contains_key(key));
        let next: Rows = incoming.into_iter().filter(|(key, row)| !self.revoked.contains(key) && conversion::engine_placement(&self.base, row).is_some()).collect();
        let released: Vec<Nest2dInstanceKey> = self.held.keys().filter(|key| !next.contains_key(*key)).cloned().collect();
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
                    let committed = self.base.placements.iter().find(|placement| placement.key() == key).cloned();
                    let working = self.live_rows().into_iter().find(|placement| placement.key() == key);
                    self.excluded.remove(&key);
                    let reserved = self.base.waiting_reservations.binary_search(&key).is_ok();
                    self.held.insert(key, Grab { row: row.clone(), committed, working, reserved });
                }
            }
            self.drag(&row);
        }
    }

    fn release(&mut self, key: &Nest2dInstanceKey, grab: Grab) {
        let committed = self.base.placements.iter().find(|placement| placement.key() == *key).cloned();
        if self.base.waiting_reservations.binary_search(key).is_ok() {
            self.amend(|base| Some(Amendment::Unplace(conversion::instance_id(base, key)?)));
            return;
        }
        match committed {
            Some(row) if Some(&row) != grab.committed.as_ref() || row.pinned => self.drop_row(&row),
            None if grab.committed.is_some() => self.remove_row(key),
            _ => match grab.working.filter(|row| conversion::engine_placement(&self.base, row).is_some()) {
                Some(row) => self.drop_row(&Nest2dPlacement { pinned: false, ..row }),
                None => self.release_to_solver(key),
            },
        }
    }

    fn document_rows(&self, placements: &[PlanarPlacement]) -> Rows {
        placements
            .iter()
            .filter_map(|placement| conversion::document_placement(&self.base, placement))
            .map(|row| (row.key(), row))
            .collect()
    }

    fn settle(&self, rows: &mut Rows) {
        rows.retain(|key, _| !self.base.waiting_reservations.binary_search(key).is_ok());
        for committed in &self.base.placements {
            let key = committed.key();
            if committed.pinned || rows.get(&key).is_some_and(|row| conversion::same_pose(row, committed) && !row.pinned) {
                rows.insert(key, committed.clone());
            }
        }
    }

    /// 👁️ The working layout; held copies lie where the user holds them.
    pub fn live_rows(&self) -> Vec<Nest2dPlacement> {
        let mut rows = match &self.nester {
            Some(nester) => self.document_rows(nester.live().placements),
            None if self.preparing => self.warm.iter().filter(|(key, row)| !self.excluded.contains(*key) && conversion::engine_placement(&self.base, row).is_some()).map(|(key, row)| (key.clone(), row.clone())).collect(),
            None => return self.base.placements.clone(),
        };
        self.settle(&mut rows);
        let pins: BTreeSet<_> = self.base.placements.iter().filter(|row| row.pinned).map(Nest2dPlacement::key).collect();
        for (key, grab) in &self.held {
            rows.insert(key.clone(), Nest2dPlacement { pinned: pins.contains(key), ..grab.row.clone() });
        }
        rows.into_values().collect()
    }

    /// ✋️ Reserved copies explicitly held by this run.
    pub fn held_reservations(&self) -> Vec<Nest2dInstanceKey> {
        self.held.iter().filter(|(key, grab)| grab.reserved && self.base.waiting_reservations.binary_search(key).is_ok()).map(|(key, _)| key.clone()).collect()
    }

    /// 🏆️ The rows accepting the run publishes: the best layout with every committed pin exactly where the
    /// document has it; a held copy keeps its committed row, because a gesture is not yet the document.
    pub fn best_rows(&self) -> Vec<Nest2dPlacement> {
        let Some(nester) = &self.nester else { return self.base.placements.clone() };
        let mut rows = self.document_rows(&nester.best().placements);
        self.settle(&mut rows);
        for key in self.held.keys() {
            match self.base.placements.iter().find(|row| row.key() == *key) {
                Some(committed) => rows.insert(key.clone(), committed.clone()),
                None => rows.remove(key),
            };
        }
        rows.into_values().collect()
    }

    fn keys(&self, instances: &[InstanceId]) -> Vec<Nest2dInstanceKey> {
        let mut keys: Vec<Nest2dInstanceKey> = instances.iter().filter_map(|instance| conversion::instance_key(&self.base, *instance)).collect();
        keys.sort();
        keys
    }

    /// 📤️ Copies the working layout has no place for.
    pub fn unplaced(&self) -> Vec<Nest2dInstanceKey> {
        self.nester.as_ref().map_or_else(Vec::new, |nester| self.keys(nester.live().unplaced))
    }

    /// 💥️ Copies overlapping mid-search.
    pub fn overlapping(&self) -> Vec<Nest2dInstanceKey> {
        self.nester.as_ref().map_or_else(Vec::new, |nester| self.keys(nester.live().overlapping))
    }

    /// 🚨️ Rules the pinned and held copies break; the run nests the rest regardless.
    pub fn conflicts(&self) -> Vec<Nest2dViolation> {
        self.nester.as_ref().map_or_else(Vec::new, |nester| nester.conflicts().iter().map(|found| conversion::violation(&self.base, found)).collect())
    }

    /// 📊️ The engine's live numbers; all zero while the problem is refused.
    pub fn metrics(&self) -> NestMetrics {
        self.nester.as_ref().map_or_else(NestMetrics::default, PlanarNester::metrics)
    }

    /// 🛑️ Why the engine refuses the current problem.
    pub fn refusal(&self) -> Option<&'static str> {
        self.refusal
    }
}
