//! 📥️ Retained, epoch-fenced spatial model installation.

use super::*;
use crate::search::lane_queue::{LaneQueue, LaneQueueInput};
use semio_s_plugin_nest_subset_priority::PriorityWork;
use std::{ops::Bound::{Excluded, Unbounded}, sync::Arc};

enum CarryPhase {
    Pins(Option<InstanceId>),
    Removed(Option<InstanceId>),
    Fixed(usize),
    Best(usize),
    Prune,
}

struct Carry {
    phase: CarryPhase,
    pins: BTreeSet<InstanceId>,
    fixed: BTreeSet<InstanceId>,
    remaining: u64,
}

struct SourceExclusions {
    holds: Holds,
    best: Option<Vec<Body>>,
}

fn next_instance(rows: &BTreeSet<InstanceId>, after: Option<InstanceId>) -> Option<InstanceId> {
    match after {
        Some(id) => rows.range((Excluded(id), Unbounded)).next().copied(),
        None => rows.first().copied(),
    }
}

/// 🧵️ Replacement lanes built against one exact solver state and problem mapping.
pub struct SpatialInstallPreparation {
    source: Arc<Model>,
    epoch: Arc<()>,
    mapping: Arc<ProblemMapping>,
    context: Context,
    instances: Vec<InstanceId>,
    exclusions: Vec<InstanceId>,
    source_exclusions: Option<SourceExclusions>,
    carry: Option<Carry>,
    judge: Judge,
    holds: Holds,
    kept: Vec<Body>,
    started: BTreeSet<InstanceId>,
    fixed: BTreeSet<InstanceId>,
    incumbent_score: Score,
    lanes: Vec<Lane>,
    pending: Option<Lane>,
    queue: Option<LaneQueue>,
    priority: Option<PriorityWork<InstanceId>>,
    replay_next: usize,
    completed: u64,
}

impl SpatialInstallPreparation {
    /// 🆕️ Captures the exact source model, mapping, holds and best layout.
    pub fn new(nester: &SpatialNester, prepared: SpatialPreparedModel, mapping: Arc<ProblemMapping>) -> Result<Self, SpatialPreparedModel> {
        Self::with_exclusions(nester, prepared, mapping, Vec::new())
    }

    /// 🚫️ Captures exclusions which the session will apply at the installation boundary.
    pub fn with_exclusions(nester: &SpatialNester, prepared: SpatialPreparedModel, mapping: Arc<ProblemMapping>, exclusions: Vec<InstanceId>) -> Result<Self, SpatialPreparedModel> {
        if !Arc::ptr_eq(&prepared.source, &nester.context.model) || exclusions.iter().any(|id| !nester.context.model.problem.has_instance(*id)) { return Err(prepared); }
        let context = Context::new(prepared.model);
        let judge = Judge::new(context.model.problem.clone());
        let mut work = Self {
            source: prepared.source, epoch: Arc::clone(&nester.epoch), mapping, context,
            instances: prepared.instances, exclusions, source_exclusions: None, carry: None, judge, holds: Holds::default(), kept: Vec::new(),
            started: BTreeSet::new(), fixed: BTreeSet::new(), incumbent_score: [f64::INFINITY; 6], lanes: Vec::new(),
            pending: None, queue: None, priority: None, replay_next: 0, completed: 0,
        };
        assert!(work.restart(nester));
        Ok(work)
    }

    /// 🔄️ Restarts against the current solver while retaining the prepared geometry and mapping.
    pub fn restart(&mut self, nester: &SpatialNester) -> bool {
        if !Arc::ptr_eq(&self.source, &nester.context.model) { return false; }
        self.source_exclusions = self.capture_exclusions(nester);
        let (holds, best) = self.source_rows(nester);
        self.carry = Some(Carry {
            phase: CarryPhase::Pins(None), pins: BTreeSet::new(), fixed: BTreeSet::new(),
            remaining: (holds.pinned.len() + holds.removed.len() + holds.fixed.len() + best.len()) as u64 + 5,
        });
        self.holds = Holds::default();
        self.kept.clear();
        self.started.clear();
        self.fixed.clear();
        self.lanes.clear();
        self.pending = None;
        self.queue = None;
        self.priority = None;
        self.replay_next = 0;
        self.completed = 0;
        self.epoch = Arc::clone(&nester.epoch);
        true
    }

    fn capture_exclusions(&self, nester: &SpatialNester) -> Option<SourceExclusions> {
        if self.exclusions.is_empty() { return None; }
        let exclusions: BTreeSet<_> = self.exclusions.iter().copied().collect();
        let mut holds = nester.holds.clone();
        let mut touched = false;
        for &instance in &exclusions {
            touched |= holds.removed.insert(instance);
            holds.pinned.remove(&instance);
        }
        let best = touched.then(|| {
            holds.fixed.retain(|body| !exclusions.contains(&body.instance));
            let fixed: BTreeSet<_> = holds.fixed.iter().map(|body| body.instance).collect();
            let mut kept = holds.fixed.clone();
            kept.extend(nester.best_bodies.iter().filter(|body| !fixed.contains(&body.instance) && !holds.removed.contains(&body.instance)).cloned());
            let mut judge = Judge::new(nester.context.model.problem.clone());
            prune(&mut judge, kept, &holds, nester.context.model.problem.rules.volume_limit())
        });
        Some(SourceExclusions { holds, best })
    }

    fn source_rows<'a>(&'a self, nester: &'a SpatialNester) -> (&'a Holds, &'a [Body]) {
        self.source_exclusions.as_ref().map_or((&nester.holds, nester.best_bodies.as_slice()), |source|
            (&source.holds, source.best.as_deref().unwrap_or(&nester.best_bodies)))
    }

    fn map_instance(&self, id: InstanceId) -> Option<InstanceId> {
        self.mapping.instance(id).filter(|id| self.context.model.problem.has_instance(*id))
    }

    fn map_body(&self, body: &Body) -> Option<Body> {
        let model = &self.context.model;
        let (instance, stock) = (self.map_instance(body.instance)?, self.mapping.stock(body.stock)?);
        model.problem.has_stock(stock).then(|| Body { instance, stock, solid: model.solid(instance.part, body.rotation), ..body.clone() })
    }

    fn carry_unit(&mut self, nester: &SpatialNester, mut carry: Carry) {
        let (holds, best) = self.source_rows(nester);
        carry.phase = match carry.phase {
            CarryPhase::Pins(after) => {
                if let Some(id) = next_instance(&holds.pinned, after) {
                    if let Some(mapped) = self.map_instance(id) { carry.pins.insert(mapped); }
                    CarryPhase::Pins(Some(id))
                } else { CarryPhase::Removed(None) }
            }
            CarryPhase::Removed(after) => {
                if let Some(id) = next_instance(&holds.removed, after) {
                    if let Some(mapped) = self.map_instance(id) { self.holds.removed.insert(mapped); }
                    CarryPhase::Removed(Some(id))
                } else { CarryPhase::Fixed(0) }
            }
            CarryPhase::Fixed(index) => {
                if let Some(body) = holds.fixed.get(index) {
                    if let Some(body) = self.map_body(body) {
                        if carry.pins.contains(&body.instance) { self.holds.pinned.insert(body.instance); }
                        carry.fixed.insert(body.instance);
                        self.kept.push(body.clone());
                        self.holds.fixed.push(body);
                    }
                    CarryPhase::Fixed(index + 1)
                } else { CarryPhase::Best(0) }
            }
            CarryPhase::Best(index) => {
                if let Some(body) = best.get(index) {
                    if let Some(body) = self.map_body(body).filter(|body| !carry.fixed.contains(&body.instance)) { self.kept.push(body); }
                    CarryPhase::Best(index + 1)
                } else { CarryPhase::Prune }
            }
            CarryPhase::Prune => {
                self.fixed = carry.fixed;
                self.kept = prune(&mut self.judge, std::mem::take(&mut self.kept), &self.holds, self.context.model.problem.rules.volume_limit());
                self.started = self.kept.iter().map(|body| body.instance).collect();
                self.incumbent_score = score(&self.context, &self.kept);
                return;
            }
        };
        carry.remaining -= 1;
        self.carry = Some(carry);
    }

    /// 🔒️ Checks the source and effective held/best epoch before each resume or installation.
    pub fn is_current(&self, nester: &SpatialNester) -> bool {
        Arc::ptr_eq(&self.source, &nester.context.model) && Arc::ptr_eq(&self.epoch, &nester.epoch)
    }

    /// 🗺️ Checks the exact physical old-to-new mapping captured at admission.
    pub fn matches_mapping(&self, mapping: &ProblemMapping) -> bool { *self.mapping == *mapping }

    /// 🧷️ Checks the immutable mapping identity retained by the session.
    pub fn owns_mapping(&self, mapping: &Arc<ProblemMapping>) -> bool { Arc::ptr_eq(&self.mapping, mapping) }

    /// 📊️ Completed checks and a conservative total for the current queue.
    pub fn progress(&self) -> (u64, u64) {
        let (done, total) = self.priority.as_ref().map_or((0, 0), |work| (work.completed_units(), work.maximum_units()));
        let remaining_lanes = u64::from(self.context.model.problem.rules.search_lanes).saturating_sub(self.lanes.len() as u64);
        let carrying = self.carry.as_ref().map_or(0, |carry| carry.remaining);
        let replay = remaining_lanes.saturating_mul(5 + self.kept.len() as u64 + carrying + 3 * self.instances.len() as u64);
        (self.completed.saturating_add(done), self.completed.saturating_add(total).saturating_add(carrying).saturating_add(replay))
    }

    /// ⏭️ Advances at most the requested priority, lane or replay units.
    pub fn advance(&mut self, nester: &SpatialNester, budget: usize) -> bool {
        if !self.is_current(nester) { return false; }
        for _ in 0..budget {
            if let Some(carry) = self.carry.take() {
                self.carry_unit(nester, carry);
                self.completed = self.completed.saturating_add(1);
            } else if let Some(mut queue) = self.queue.take() {
                let mut lane = self.pending.take().unwrap();
                if queue.advance(LaneQueueInput { context: &self.context, instances: &self.instances, fixed: &self.fixed, removed: &self.holds.removed, started: &self.started }, &mut lane) {
                    if lane.index == 0 {
                        self.priority = Some(PriorityWork::new(self.context.model.problem.rules.volume_limit(), self.kept.len(), std::mem::take(&mut lane.queue)));
                    }
                } else { self.queue = Some(queue); }
                self.pending = Some(lane);
                self.completed = self.completed.saturating_add(1);
            } else if let Some(work) = &mut self.priority {
                work.advance(1, |i| self.kept[i].solid.volume, |id| self.context.model.orientations[id.part as usize][0].volume);
                if work.is_complete() {
                    let work = self.priority.take().unwrap();
                    self.completed = self.completed.saturating_add(work.completed_units());
                    self.pending.as_mut().unwrap().queue = work.finish().ok().unwrap();
                }
            } else if let Some(mut lane) = self.pending.take() {
                if self.replay_next < self.kept.len() {
                    let body = self.kept[self.replay_next].clone();
                    lane.load.replay_one(&self.context, body.clone());
                    lane.incumbent.push(body);
                    self.replay_next += 1;
                }
                if self.replay_next == self.kept.len() {
                    lane.incumbent_score = self.incumbent_score;
                    self.lanes.push(lane);
                    self.replay_next = 0;
                } else { self.pending = Some(lane); }
                self.completed = self.completed.saturating_add(1);
            } else if self.lanes.len() < self.context.model.problem.rules.search_lanes as usize {
                let index = self.lanes.len() as u8;
                self.pending = Some(Lane::empty(index, nester.seed));
                self.queue = Some(LaneQueue::default());
                self.completed = self.completed.saturating_add(1);
            } else { return true; }
        }
        self.carry.is_none() && self.priority.is_none() && self.pending.is_none() && self.lanes.len() == self.context.model.problem.rules.search_lanes as usize
    }

    /// 🏁️ Atomically installs a completed preparation if its source and state remain current.
    pub fn install(self, nester: &mut SpatialNester) -> bool {
        if !self.is_current(nester) || self.carry.is_some() || self.priority.is_some() || self.pending.is_some() || self.lanes.len() != self.context.model.problem.rules.search_lanes as usize { return false; }
        if let Some(SourceExclusions { holds, best: Some(best) }) = self.source_exclusions {
            nester.holds = holds;
            nester.publish(best);
        }
        nester.holds = self.holds;
        nester.lanes = self.lanes;
        nester.context = self.context;
        nester.judge = self.judge;
        (nester.exhausted, nester.reducing) = (false, false);
        nester.cursor = (0, 0);
        nester.publish(self.kept);
        nester.refresh();
        true
    }
}
