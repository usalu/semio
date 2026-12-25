//! 🧠️ The live state of one nest run, free of jobs and windows: the engine, the committed document it reflects
//! and the edits still to apply. Edits arrive as a new document (`rebind`) or as the uncommitted rows of the
//! user's open gestures (`hold`) and are applied between work units, so the run is never restarted.

use crate::inferences::{conversion, Nest2dViolation};
use crate::mutations::Nest2dMutation;
use crate::schema::snapshot::*;
use semio_s_plugin_nest_engine::planar::{Amendment, InstanceId, NestMetrics, NestPhase, PlanarNester, PlanarPlacement, PlanarPose, ProblemMapping};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

type Rows = BTreeMap<Nest2dInstanceKey, Nest2dPlacement>;

/// ✋️ One copy the user is holding, with what it was before the grab.
#[derive(Clone, Debug)]
struct Grab {
    row: Nest2dPlacement,
    committed: Option<Nest2dPlacement>,
    working: Option<Nest2dPlacement>,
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
    if moved_pin || new_pin || published.len() != rows.len() || rows.iter().any(|row| conversion::engine_placement(head, row).is_none()) {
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

fn same_problem(a: &Nest2dSnapshot, b: &Nest2dSnapshot) -> bool {
    a.parts == b.parts && a.stock == b.stock && a.rules == b.rules
}

/// 🗺️ Where each part and stock index of `old` lies in `new`, matched by id.
fn mapping(old: &Nest2dSnapshot, new: &Nest2dSnapshot) -> ProblemMapping {
    let position = |found: Option<usize>| found.and_then(|index| u32::try_from(index).ok());
    ProblemMapping {
        parts: old.parts.iter().map(|part| position(new.parts.iter().position(|next| next.id == part.id))).collect(),
        stock: old.stock.iter().map(|stock| position(new.stock.iter().position(|next| next.id == stock.id))).collect(),
    }
}

/// 🧠️ One live run.
pub struct Nest2dNestSession {
    base: Arc<Nest2dSnapshot>,
    nester: Option<PlanarNester>,
    refusal: Option<&'static str>,
    held: BTreeMap<Nest2dInstanceKey, Grab>,
    started: BTreeSet<Nest2dInstanceKey>,
    excluded: BTreeSet<Nest2dInstanceKey>,
    pending_base: Option<Arc<Nest2dSnapshot>>,
    pending_held: Option<Vec<Nest2dPlacement>>,
    done: bool,
}

impl Nest2dNestSession {
    /// 🆕️ Starts from `base`, continuing from the unpinned rows of `warm` where given.
    pub fn new(base: Arc<Nest2dSnapshot>, warm: &[Nest2dPlacement]) -> Self {
        let mut rows = owned(&base.placements);
        for row in warm {
            if rows.get(&row.key()).is_none_or(|committed| !committed.pinned) {
                rows.insert(row.key(), Nest2dPlacement { pinned: false, ..row.clone() });
            }
        }
        let started = base.placements.iter().map(Nest2dPlacement::key).collect();
        let mut session = Self { base, nester: None, refusal: None, held: BTreeMap::new(), started, excluded: BTreeSet::new(), pending_base: None, pending_held: None, done: false };
        session.build(&rows);
        session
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
    pub fn hold(&mut self, rows: Vec<Nest2dPlacement>) {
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
        if let Some(nester) = self.nester.as_mut().filter(|_| !self.done) {
            nester.step(should_yield);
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

    fn drop_row(&mut self, row: &Nest2dPlacement) {
        self.amend(|base| Some(Amendment::Drop { instance: conversion::instance_id(base, &row.key())?, stock: conversion::stock_id(base, &row.stock_id, row.stock_copy)?, pose: conversion::engine_pose(&row.pose), pin: row.pinned }));
    }

    fn release_to_solver(&mut self, key: &Nest2dInstanceKey) {
        self.amend(|base| Some(Amendment::Unplace(conversion::instance_id(base, key)?)));
        self.amend(|base| Some(Amendment::Restore(conversion::instance_id(base, key)?)));
    }

    fn remove_row(&mut self, key: &Nest2dInstanceKey) {
        if self.started.contains(key) {
            self.excluded.insert(key.clone());
            self.amend(|base| Some(Amendment::Unplace(conversion::instance_id(base, key)?)));
        } else {
            self.release_to_solver(key);
        }
    }

    fn apply_base(&mut self, next: Arc<Nest2dSnapshot>) {
        let before = owned(&self.base.placements);
        let after = owned(&next.placements);
        if !same_problem(&self.base, &next) {
            self.replace_problem(next);
        } else {
            self.base = next;
        }
        let keys: BTreeSet<&Nest2dInstanceKey> = before.keys().chain(after.keys()).collect();
        for key in keys {
            if self.held.contains_key(key) || conversion::instance_id(&self.base, key).is_none() {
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
    }

    fn replace_problem(&mut self, next: Arc<Nest2dSnapshot>) {
        let rows = owned(&self.live_rows());
        let previous = std::mem::replace(&mut self.base, next);
        self.excluded.retain(|key| conversion::instance_id(&self.base, key).is_some());
        self.held.retain(|_, grab| conversion::engine_placement(&self.base, &grab.row).is_some());
        match self.nester.as_mut().filter(|_| previous.rules.seed == self.base.rules.seed) {
            Some(nester) => {
                if let Err(refusal) = nester.replace_problem(conversion::problem(&self.base), mapping(&previous, &self.base)) {
                    self.nester = None;
                    self.refusal = Some(refusal.id());
                }
            }
            None => {
                self.build(&rows);
                for key in self.excluded.clone() {
                    self.amend(|base| Some(Amendment::Unplace(conversion::instance_id(base, &key)?)));
                }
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
        let next: Rows = owned(&rows).into_iter().filter(|(_, row)| conversion::engine_placement(&self.base, row).is_some()).collect();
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
                    self.held.insert(key, Grab { row: row.clone(), committed, working });
                }
            }
            self.drag(&row);
        }
    }

    fn release(&mut self, key: &Nest2dInstanceKey, grab: Grab) {
        let committed = self.base.placements.iter().find(|placement| placement.key() == *key).cloned();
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
        for committed in &self.base.placements {
            let key = committed.key();
            if committed.pinned || rows.get(&key).is_some_and(|row| conversion::same_pose(row, committed) && !row.pinned) {
                rows.insert(key, committed.clone());
            }
        }
    }

    /// 👁️ The working layout; held copies lie where the user holds them.
    pub fn live_rows(&self) -> Vec<Nest2dPlacement> {
        let Some(nester) = &self.nester else { return self.base.placements.clone() };
        let mut rows = self.document_rows(nester.live().placements);
        self.settle(&mut rows);
        for (key, grab) in &self.held {
            rows.insert(key.clone(), Nest2dPlacement { pinned: grab.committed.as_ref().is_some_and(|row| row.pinned), ..grab.row.clone() });
        }
        rows.into_values().collect()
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
