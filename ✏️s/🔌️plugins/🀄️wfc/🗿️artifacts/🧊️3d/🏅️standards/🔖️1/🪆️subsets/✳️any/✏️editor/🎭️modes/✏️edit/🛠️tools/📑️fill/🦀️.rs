//! 🔣️ Edit-mode tool — Fill: interactive WFC collapse as a non-mutating framework tool run.
//! Puzzle 3d supplies the start/pause/resume/step/abort shell; energy supplies the tick-payload
//! channel. The preview paints each tick; completion writes `SetSolve`; abort does not.

use crate::editor::wfc3d::transient::{SetSolve, Wfc3dTransientMutation};
use crate::Wfc3dSnapshot;
use semio_framework_job::{InteractiveJob, InteractiveJobCloseStep, JobOutcomeBorrow, JobOutcomeDescriptor, JobOutcomeKind, JobOutcomeView, Operation, RetainedCloneGrant, RetainedCloneProgress, StepContext};
use semio_plugin::Effect;
use semio_plugin::Fault;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::RequestId;
use semio_plugin::ToolDefinition;
use semio_plugin::ToolRunJobPurpose;
use semio_plugin::ToolRunJobRequest;
use semio_framework_tool_run::{
    JobKindId, ToolRunCounter, ToolRunCounterDefinition, ToolRunDefinition, ToolRunId, ToolRunIdentity, ToolRunProgress, ToolRunReasonDefinition, ToolRunRebasePolicy,
    ToolRunReconfigurePolicy, ToolRunSettingsReads, ToolRunState, ToolRunStepKind, ToolRunStepRing, ToolRunTickWriter, ToolRunTraceKind, ToolRunVerdict,
    TOOL_RUN_ARG_TOOL_ID, TOOL_RUN_START_ACTION_ID,
};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_plugin_wfc_engine::ids::{NodeId, PatternId};
use semio_s_plugin_wfc_engine::job::{WfcFailureKind, WfcJob, WfcStage};
use semio_s_plugin_wfc_engine::model::ModelBuilder;
use semio_s_plugin_wfc_engine::topology::GraphTopologyBuild;
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

//#region 🔖️Constants
pub const TOOL_ID: &str = "fill";
pub const RUN_JOB_KIND: &str = "s.wfc.wfc3d.fill.run";
pub const COMMIT_FILL_ACTION_ID: &str = "commit-fill";
pub const WFC_3D_DEFAULT_RELATION: &str = "adjacent";
pub const FILL_TICK_PAYLOAD_SCHEMA: &str = include_str!("🧬️schema/🔣️.json");
const FILL_HOP_REQUEST: u64 = 0x0077_fc3d_f111;
const MAX_ID_BYTES: usize = 1_024;
/// 🔑 Published ticks between two keyframes; every other tick carries only what changed since the previous one.
pub const KEYFRAME_INTERVAL: u32 = 64;
/// 🧵 Trace events the job and the consumer fold keep.
pub const TRACE_RING: usize = 512;
//#endregion 🔖️Constants

//#region 🔖️Vocabulary
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FillPrepStage {
    BuildModel,
    BuildTopology,
    ApplyPins,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FillRunStage {
    InitializeDomains,
    FindMinimumEntropySlot,
    ChooseCandidate,
    PropagateCompatibilityEdge,
    DetectContradiction,
    BacktrackTrailEntry,
    CommitSlot,
    MaterializeCheckpoint,
    MaterializeCommit,
    Complete,
}

impl FillRunStage {
    pub const ALL: [Self; 10] = [
        Self::InitializeDomains,
        Self::FindMinimumEntropySlot,
        Self::ChooseCandidate,
        Self::PropagateCompatibilityEdge,
        Self::DetectContradiction,
        Self::BacktrackTrailEntry,
        Self::CommitSlot,
        Self::MaterializeCheckpoint,
        Self::MaterializeCommit,
        Self::Complete,
    ];

    pub fn index(self) -> u16 {
        self as u16
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::InitializeDomains => "wfc.initialize-domains",
            Self::FindMinimumEntropySlot => "wfc.find-minimum-entropy-slot",
            Self::ChooseCandidate => "wfc.choose-candidate",
            Self::PropagateCompatibilityEdge => "wfc.propagate-compatibility-edge",
            Self::DetectContradiction => "wfc.detect-contradiction",
            Self::BacktrackTrailEntry => "wfc.backtrack-trail-entry",
            Self::CommitSlot => "wfc.commit-slot",
            Self::MaterializeCheckpoint => "wfc.materialize-checkpoint",
            Self::MaterializeCommit => "wfc.materialize-commit",
            Self::Complete => "wfc.complete",
        }
    }

    pub fn label(self) -> LocalizedLabel {
        match self {
            Self::InitializeDomains => LocalizedLabel::native("Initializing domains", "Domänen werden initialisiert"),
            Self::FindMinimumEntropySlot => LocalizedLabel::native("Finding minimum entropy slot", "Slot mit minimaler Entropie wird gesucht"),
            Self::ChooseCandidate => LocalizedLabel::native("Choosing a candidate", "Kandidat wird gewählt"),
            Self::PropagateCompatibilityEdge => LocalizedLabel::native("Propagating compatibility", "Kompatibilität wird fortgepflanzt"),
            Self::DetectContradiction => LocalizedLabel::native("Detecting contradiction", "Widerspruch wird erkannt"),
            Self::BacktrackTrailEntry => LocalizedLabel::native("Backtracking", "Zurückverfolgen"),
            Self::CommitSlot => LocalizedLabel::native("Committing a slot", "Slot wird festgeschrieben"),
            Self::MaterializeCheckpoint => LocalizedLabel::native("Materializing checkpoint", "Prüfpunkt wird materialisiert"),
            Self::MaterializeCommit => LocalizedLabel::native("Materializing commit", "Commit wird materialisiert"),
            Self::Complete => LocalizedLabel::native("Complete", "Fertig"),
        }
    }

    fn from_engine(stage: WfcStage) -> Self {
        match stage {
            WfcStage::InitializeDomains => Self::InitializeDomains,
            WfcStage::FindMinimumEntropySlot => Self::FindMinimumEntropySlot,
            WfcStage::ChooseCandidate => Self::ChooseCandidate,
            WfcStage::PropagateCompatibilityEdge => Self::PropagateCompatibilityEdge,
            WfcStage::DetectContradiction => Self::DetectContradiction,
            WfcStage::BacktrackTrailEntry => Self::BacktrackTrailEntry,
            WfcStage::CommitSlot => Self::CommitSlot,
            WfcStage::MaterializeCheckpoint => Self::MaterializeCheckpoint,
            WfcStage::MaterializeCommit => Self::MaterializeCommit,
            WfcStage::Complete => Self::Complete,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FillRunCounter {
    Observations,
    Decided,
    Backtracks,
    Total,
}

impl FillRunCounter {
    pub const ALL: [Self; 4] = [Self::Observations, Self::Decided, Self::Backtracks, Self::Total];

    pub fn index(self) -> u16 {
        self as u16
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Observations => "observations",
            Self::Decided => "decided",
            Self::Backtracks => "backtracks",
            Self::Total => "total",
        }
    }

    pub fn label(self) -> LocalizedLabel {
        match self {
            Self::Observations => LocalizedLabel::native("Observations", "Beobachtungen"),
            Self::Decided => LocalizedLabel::native("Decided", "Festgelegt"),
            Self::Backtracks => LocalizedLabel::native("Backtracks", "Rückschritte"),
            Self::Total => LocalizedLabel::native("Total", "Gesamt"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FillRunReason {
    Collapsed,
    Contradiction,
    Cancelled,
    Fault,
    BacktrackBudgetExhausted,
    AttemptsExhausted,
}

impl FillRunReason {
    pub const ALL: [Self; 6] = [Self::Collapsed, Self::Contradiction, Self::Cancelled, Self::Fault, Self::BacktrackBudgetExhausted, Self::AttemptsExhausted];

    /// 🧯️ The reason of a solve failure the engine reports; `Unsatisfiable` is the proven contradiction.
    pub fn from_failure(kind: WfcFailureKind) -> Self {
        match kind {
            WfcFailureKind::Unsatisfiable => Self::Contradiction,
            WfcFailureKind::BacktrackBudgetExhausted => Self::BacktrackBudgetExhausted,
            WfcFailureKind::AttemptsExhausted => Self::AttemptsExhausted,
        }
    }

    pub fn code(self) -> u16 {
        self as u16
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Collapsed => "collapsed",
            Self::Contradiction => "contradiction",
            Self::Cancelled => "cancelled",
            Self::Fault => "fault",
            Self::BacktrackBudgetExhausted => WfcFailureKind::BacktrackBudgetExhausted.code(),
            Self::AttemptsExhausted => WfcFailureKind::AttemptsExhausted.code(),
        }
    }

    pub fn verdict(self) -> ToolRunVerdict {
        match self {
            Self::Collapsed | Self::Contradiction => ToolRunVerdict::Success,
            Self::Cancelled => ToolRunVerdict::Warning,
            Self::Fault | Self::BacktrackBudgetExhausted | Self::AttemptsExhausted => ToolRunVerdict::Danger,
        }
    }

    pub fn template(self) -> LocalizedLabel {
        match self {
            Self::Collapsed => LocalizedLabel::native("Collapsed", "Kollabiert"),
            Self::Contradiction => LocalizedLabel::native("Contradiction", "Widerspruch"),
            Self::Cancelled => LocalizedLabel::native("Cancelled", "Abgebrochen"),
            Self::Fault => LocalizedLabel::native("Fault", "Fehler"),
            Self::BacktrackBudgetExhausted => LocalizedLabel::native("Backtrack budget exhausted", "Rücksprung-Budget aufgebraucht"),
            Self::AttemptsExhausted => LocalizedLabel::native("Attempts exhausted", "Versuche aufgebraucht"),
        }
    }
}
//#endregion 🔖️Vocabulary

//#region 🧱️Payload
#[derive(Clone, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct Wfc3dFillTraceEvent {
    pub slot_id: String,
    pub tile_id: String,
    pub discarded: bool,
}

/// 🧱️ The preview payload every fill tick publishes. A keyframe (`delta: false`) lists every decided slot in `assignments` and the whole trace ring; a delta lists only the slots decided (`assignments`) or reopened (`removed`) since the previous tick (`base`) and the trace events since then. `run` names the run generation, `revision` numbers its ticks from 1.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct Wfc3dFillTickPayload {
    pub source_revision: Vec<u8>,
    pub assignments: BTreeMap<String, Option<String>>,
    pub contradiction: bool,
    pub done: bool,
    #[value(default)]
    pub trace: Vec<Wfc3dFillTraceEvent>,
    #[value(default)]
    pub delta: bool,
    #[value(default)]
    pub run: u64,
    #[value(default)]
    pub revision: u64,
    #[value(default)]
    pub base: u64,
    #[value(default)]
    pub removed: Vec<String>,
    #[value(default)]
    pub decided: u32,
}

impl Wfc3dFillTickPayload {
    /// 🪪️ Only a finished payload of the current command source may replace the solve cache.
    pub fn completed_for(&self, revision: Option<&[u8;32]>) -> bool { self.done && crate::editor::wfc3d::transient::source_matches(&self.source_revision, revision) }

    /// 🧮 How many slots already carry a tile; a delta states the running total in `decided`.
    pub fn decided_count(&self) -> usize {
        if self.delta {
            return self.decided as usize;
        }
        self.assignments.values().filter(|tile| tile.is_some()).count()
    }

    /// 🏁️ The `SetSolve` mutations a successful (or contradictory) finish publishes.
    pub fn into_transient(&self) -> crate::editor::wfc3d::transient::Wfc3dTransient {
        crate::editor::wfc3d::transient::Wfc3dTransient {
            assignments: self
                .assignments
                .iter()
                .filter_map(|(slot, tile)| {
                    tile.as_ref().map(|tile| crate::editor::wfc3d::transient::Wfc3dAssignment {
                        slot_id: slot.clone(),
                        tile_id: tile.clone(),
                    })
                })
                .collect(),
            contradiction: self.contradiction,
            source_revision: self.source_revision.clone(),
        }
    }

    pub fn set_solve_mutations(&self) -> Vec<Wfc3dTransientMutation> {
        let assignments = self
            .assignments
            .iter()
            .filter_map(|(slot_id, tile_id)| {
                tile_id.as_ref().map(|tile_id| crate::editor::wfc3d::transient::Wfc3dAssignment {
                    slot_id: slot_id.clone(),
                    tile_id: tile_id.clone(),
                })
            })
            .collect();
        vec![SetSolve { assignments, contradiction: self.contradiction, source_revision: self.source_revision.clone() }.into()]
    }
}

/// 📦️ Encodes one fill tick payload as UTF-8 JSON.
pub fn encode_fill_payload(payload: &Wfc3dFillTickPayload) -> Vec<u8> {
    semio_framework_pack_json::to_json_string(payload).into_bytes()
}

/// 🔓️ Decodes a fill tick payload. `None` when the bytes are not a well-formed record.
pub fn decode_fill_payload(bytes: &[u8]) -> Option<Wfc3dFillTickPayload> {
    let text = std::str::from_utf8(bytes).ok()?;
    semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()
}

/// 🏷️ Spacing of the per-run lane epochs: tick revisions of one run stay below it, so lane revisions of different runs never collide.
pub const LANE_EPOCH_STEP: u64 = 1 << 24;

/// 🚚️ What one folded tick changed in the painted instance set, as the renderer's instance lane wants it: slot ids and tiles for `changed`, slot ids for `removed`. `base` 0 marks a full generation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Wfc3dFillLane {
    pub base: u64,
    pub revision: u64,
    pub count: u64,
    pub changed: Vec<(String, String)>,
    pub removed: Vec<String>,
}

/// 🧮 The consumer-side fold of a run's ticks: a keyframe replaces it, a delta whose `base` is the held `revision` extends it, anything else is ignored until the next keyframe. `ghosts` indexes the trace ring per slot so the painted set (decided slots overlaid by the latest trace event of a slot) updates in O(changed).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Wfc3dFillFold {
    pub run: u64,
    pub revision: u64,
    pub epoch: u64,
    pub source_revision: Vec<u8>,
    pub cells: BTreeMap<String, String>,
    pub trace: VecDeque<Wfc3dFillTraceEvent>,
    ghosts: HashMap<String, VecDeque<String>>,
    painted: u64,
    pub contradiction: bool,
    pub done: bool,
    pub lane: Wfc3dFillLane,
}

impl Wfc3dFillFold {
    fn painted_at(&self, slot: &str) -> Option<&String> {
        if !self.done {
            if let Some(tile) = self.ghosts.get(slot).and_then(VecDeque::back) {
                return Some(tile);
            }
        }
        self.cells.get(slot)
    }

    fn ghost_push(&mut self, event: &Wfc3dFillTraceEvent) {
        self.ghosts.entry(event.slot_id.clone()).or_default().push_back(event.tile_id.clone());
        self.trace.push_back(event.clone());
    }

    fn ghost_pop(&mut self) {
        let Some(event) = self.trace.pop_front() else { return };
        if let Some(queue) = self.ghosts.get_mut(&event.slot_id) {
            queue.pop_front();
            if queue.is_empty() {
                self.ghosts.remove(&event.slot_id);
            }
        }
    }

    /// 🧩 Folds one tick; reports whether it was admitted.
    pub fn apply(&mut self, tick: &Wfc3dFillTickPayload) -> bool {
        if !tick.delta {
            self.cells = tick.assignments.iter().filter_map(|(slot, tile)| tile.clone().map(|tile| (slot.clone(), tile))).collect();
            self.trace.clear();
            self.ghosts.clear();
            self.done = tick.done;
            for event in &tick.trace {
                self.ghost_push(event);
            }
            self.run = tick.run;
            self.revision = tick.revision;
            self.source_revision.clone_from(&tick.source_revision);
            self.contradiction = tick.contradiction;
            let mut keys: Vec<&String> = self.cells.keys().chain(self.ghosts.keys()).collect();
            keys.sort_unstable();
            keys.dedup();
            let changed: Vec<(String, String)> = keys.into_iter().filter_map(|slot| self.painted_at(slot).map(|tile| (slot.clone(), tile.clone()))).collect();
            self.painted = changed.len() as u64;
            self.lane = Wfc3dFillLane { base: 0, revision: self.epoch + tick.revision, count: self.painted, changed, removed: Vec::new() };
            return true;
        }
        if self.revision == 0 || tick.run != self.run || tick.base != self.revision {
            return false;
        }
        let mut touched: Vec<String> = tick.removed.iter().cloned().chain(tick.assignments.keys().cloned()).chain(tick.trace.iter().map(|event| event.slot_id.clone())).collect();
        let overflow = (self.trace.len() + tick.trace.len()).saturating_sub(TRACE_RING);
        touched.extend(self.trace.iter().take(overflow).map(|event| event.slot_id.clone()));
        touched.sort_unstable();
        touched.dedup();
        let before: Vec<Option<String>> = touched.iter().map(|slot| self.painted_at(slot).cloned()).collect();
        for slot in &tick.removed {
            self.cells.remove(slot);
        }
        for (slot, tile) in &tick.assignments {
            match tile {
                Some(tile) => self.cells.insert(slot.clone(), tile.clone()),
                None => self.cells.remove(slot),
            };
        }
        for event in &tick.trace {
            self.ghost_push(event);
        }
        while self.trace.len() > TRACE_RING {
            self.ghost_pop();
        }
        self.done = tick.done;
        let mut lane = Wfc3dFillLane { base: self.epoch + tick.base, revision: self.epoch + tick.revision, ..Default::default() };
        for (slot, old) in touched.into_iter().zip(before) {
            let new = self.painted_at(&slot).cloned();
            match (old, new) {
                (None, Some(tile)) => {
                    self.painted += 1;
                    lane.changed.push((slot, tile));
                }
                (Some(old), Some(tile)) if old != tile => lane.changed.push((slot, tile)),
                (Some(_), None) => {
                    self.painted -= 1;
                    lane.removed.push(slot);
                }
                _ => {}
            }
        }
        lane.count = self.painted;
        self.lane = lane;
        self.run = tick.run;
        self.revision = tick.revision;
        self.source_revision.clone_from(&tick.source_revision);
        self.contradiction = tick.contradiction;
        true
    }

    /// 📜 Folds a newline-separated tick log, skipping what does not parse or chain.
    pub fn from_log(log: &str) -> Self {
        let mut fold = Self::default();
        for tick in log.lines().filter_map(|line| decode_fill_payload(line.as_bytes())) {
            fold.apply(&tick);
        }
        fold
    }

    /// 🏁️ The keyframe-shaped payload the fold stands for.
    pub fn as_payload(&self) -> Wfc3dFillTickPayload {
        Wfc3dFillTickPayload {
            source_revision: self.source_revision.clone(),
            assignments: self.cells.iter().map(|(slot, tile)| (slot.clone(), Some(tile.clone()))).collect(),
            contradiction: self.contradiction,
            done: self.done,
            trace: self.trace.iter().cloned().collect(),
            run: self.run,
            revision: self.revision,
            decided: self.cells.len() as u32,
            ..Default::default()
        }
    }
}

/// 📒 The job-side ledger behind the tick stream: the live decided slots, the slots touched since the last published tick (with the value that tick left them at) and the trace events not yet sent. Every operation is O(changed); `resync` is the one O(slots) re-read after a backtrack.
#[derive(Clone, Debug)]
pub struct Wfc3dFillLedger {
    slots: Vec<String>,
    tiles: Vec<String>,
    run: u64,
    interval: u32,
    revision: u64,
    since_key: u32,
    decided: BTreeMap<u32, u32>,
    touched: BTreeMap<u32, Option<u32>>,
    unsent: Vec<Wfc3dFillTraceEvent>,
    ring: VecDeque<Wfc3dFillTraceEvent>,
}

impl Wfc3dFillLedger {
    pub fn new(slots: Vec<String>, tiles: Vec<String>, run: u64, interval: u32) -> Self {
        Self { slots, tiles, run, interval, revision: 0, since_key: 0, decided: BTreeMap::new(), touched: BTreeMap::new(), unsent: Vec::new(), ring: VecDeque::new() }
    }

    pub fn decided(&self) -> &BTreeMap<u32, u32> {
        &self.decided
    }

    /// 👁️ Records one visible collapse (`discarded: false`) or discard of slot `node`; reports whether it named a known slot and tile.
    pub fn flip(&mut self, node: u32, pattern: u32, discarded: bool) -> bool {
        let (Some(slot_id), Some(tile_id)) = (self.slots.get(node as usize).cloned(), self.tiles.get(pattern as usize).cloned()) else {
            return false;
        };
        self.touched.entry(node).or_insert_with(|| self.decided.get(&node).copied());
        if discarded {
            self.decided.remove(&node);
        } else {
            self.decided.insert(node, pattern);
        }
        let event = Wfc3dFillTraceEvent { slot_id, tile_id, discarded };
        if self.ring.len() == TRACE_RING {
            self.ring.pop_front();
        }
        if self.unsent.len() == TRACE_RING {
            self.unsent.remove(0);
        }
        self.unsent.push(event.clone());
        self.ring.push_back(event);
        true
    }

    /// 🔁 Replaces the decided slots by a fresh scan of the child's singletons and marks every slot that differs as touched; returns how many it newly touched.
    pub fn resync(&mut self, next: BTreeMap<u32, u32>) -> usize {
        let before = self.touched.len();
        for (node, old) in &self.decided {
            if next.get(node) != Some(old) {
                self.touched.entry(*node).or_insert(Some(*old));
            }
        }
        for node in next.keys() {
            if !self.decided.contains_key(node) {
                self.touched.entry(*node).or_insert(None);
            }
        }
        self.decided = next;
        self.touched.len().saturating_sub(before)
    }

    fn tile_of(&self, pattern: u32) -> Option<String> {
        self.tiles.get(pattern as usize).cloned()
    }

    /// 🧱️ Stamps `payload` as the next keyframe: it is the new baseline, so nothing stays pending.
    pub fn stamp_key(&mut self, mut payload: Wfc3dFillTickPayload) -> Wfc3dFillTickPayload {
        self.revision += 1;
        payload.delta = false;
        payload.run = self.run;
        payload.revision = self.revision;
        payload.base = 0;
        payload.removed = Vec::new();
        payload.decided = payload.decided_count() as u32;
        payload.trace = self.ring.iter().cloned().collect();
        self.touched.clear();
        self.unsent.clear();
        self.since_key = 0;
        payload
    }

    /// 🎞️ The next live tick: a keyframe first, after `interval` deltas and when `done`; otherwise a delta of the touched slots that did not return to their published state.
    pub fn next_tick(&mut self, contradiction: bool, done: bool) -> Wfc3dFillTickPayload {
        if done || self.revision == 0 || self.since_key >= self.interval {
            let assignments = self.decided.iter().filter_map(|(node, pattern)| Some((self.slots.get(*node as usize)?.clone(), Some(self.tile_of(*pattern)?)))).collect();
            return self.stamp_key(Wfc3dFillTickPayload { assignments, contradiction, done, ..Default::default() });
        }
        let mut payload = Wfc3dFillTickPayload { contradiction, delta: true, run: self.run, base: self.revision, revision: self.revision + 1, decided: self.decided.len() as u32, ..Default::default() };
        for (node, old) in std::mem::take(&mut self.touched) {
            let current = self.decided.get(&node).copied();
            if current == old {
                continue;
            }
            let Some(slot_id) = self.slots.get(node as usize).cloned() else { continue };
            match current.and_then(|pattern| self.tile_of(pattern)) {
                Some(tile) => {
                    payload.assignments.insert(slot_id, Some(tile));
                }
                None => payload.removed.push(slot_id),
            }
        }
        payload.trace = std::mem::take(&mut self.unsent);
        self.revision = payload.revision;
        self.since_key += 1;
        payload
    }
}

static FOLDS: Mutex<BTreeMap<(u32, u64), Wfc3dFillFold>> = Mutex::new(BTreeMap::new());
static EPOCHS: AtomicU64 = AtomicU64::new(LANE_EPOCH_STEP);

/// 🧮 Ephemeral local-only store of each live run's fold: the job folds every tick it publishes (O(changed)), the preview reads it because the framework payload keeps only the latest tick. Never persisted, never shared; one run per app instance, dropped when the job closes.
pub struct Wfc3dFillFolds;

impl Wfc3dFillFolds {
    /// 📥 Folds one published tick of `id`'s run; a new run of the same instance evicts the previous one.
    pub fn publish(id: ToolRunId, tick: &Wfc3dFillTickPayload) {
        let Ok(mut folds) = FOLDS.lock() else { return };
        folds.retain(|(instance, run), _| *instance != id.app_instance_id || *run == id.run);
        let fold = folds.entry((id.app_instance_id, id.run)).or_insert_with(|| Wfc3dFillFold { epoch: EPOCHS.fetch_add(LANE_EPOCH_STEP, Ordering::Relaxed), ..Default::default() });
        fold.apply(tick);
    }

    /// 🔎 The fold of `id`'s run, when it still lives.
    pub fn get(id: ToolRunId) -> Option<Wfc3dFillFold> {
        FOLDS.lock().ok()?.get(&(id.app_instance_id, id.run)).cloned()
    }

    /// 🗑️ Drops `id`'s fold.
    pub fn retire(id: ToolRunId) {
        if let Ok(mut folds) = FOLDS.lock() {
            folds.remove(&(id.app_instance_id, id.run));
        }
    }

    /// 🏁️ A delta tick resolved into the fold its run holds; a keyframe resolves to itself and carries the lane only when the fold sits at that very tick.
    pub fn resolve(id: ToolRunId, tick: Wfc3dFillTickPayload) -> Option<(Wfc3dFillTickPayload, Option<Wfc3dFillLane>)> {
        let fold = Self::get(id).filter(|fold| fold.run == tick.run && fold.revision >= tick.revision);
        if !tick.delta {
            let lane = fold.filter(|fold| fold.revision == tick.revision).map(|fold| fold.lane);
            return Some((tick, lane));
        }
        let fold = fold?;
        Some((fold.as_payload(), Some(fold.lane.clone())))
    }
}

/// 🧮 Slot index → pattern index of every singleton domain of the live child; the dense truth the ledger's decided map must equal.
pub fn singleton_map(job: &WfcJob<semio_s_plugin_wfc_engine::topology::GraphTopology>, slots: usize, tiles: usize) -> BTreeMap<u32, u32> {
    let mut patterns = Vec::new();
    job.write_singleton_patterns(&mut patterns);
    patterns.iter().enumerate().filter(|(index, pattern)| **pattern != u32::MAX && *index < slots && (**pattern as usize) < tiles).map(|(index, pattern)| (index as u32, *pattern)).collect()
}

/// 🧮 Slot id → tile id (or absent) from the live child job. Reads `observed()` and singleton domains
/// through `domain_masks()` — never the truncated published `incomplete_grid`.
pub fn assignments_from_job(job: &WfcJob<semio_s_plugin_wfc_engine::topology::GraphTopology>, tile_ids: &[String], snapshot: &Wfc3dSnapshot) -> BTreeMap<String, Option<String>> {
    let mut assignments: BTreeMap<String, Option<String>> = snapshot.slots.iter().map(|slot| (slot.id.clone(), None)).collect();
    for &(node, pattern) in job.observed() {
        let Some(slot) = snapshot.slots.get(node.index()) else { continue };
        let Some(tile) = tile_ids.get(pattern.index()) else { continue };
        assignments.insert(slot.id.clone(), Some(tile.clone()));
    }
    let masks = job.domain_masks();
    let _preview = job.preview(0);
    for (index, mask) in masks.iter().enumerate() {
        let Some(slot) = snapshot.slots.get(index) else { continue };
        if assignments.get(&slot.id).and_then(|tile| tile.as_ref()).is_some() {
            continue;
        }
        let mut found = None;
        let mut count = 0_u32;
        for pattern_index in 0..mask.len() {
            let pattern = PatternId::from_index(pattern_index);
            if !mask.get(pattern) {
                continue;
            }
            count += 1;
            found = Some(pattern_index);
            if count > 1 {
                break;
            }
        }
        if count == 1 {
            if let Some(pattern_index) = found {
                if let Some(tile) = tile_ids.get(pattern_index) {
                    assignments.insert(slot.id.clone(), Some(tile.clone()));
                }
            }
        }
    }
    assignments
}

/// 🏁 Payload that must match `solve_with_job` for the same snapshot.
pub fn payload_from_commit(snapshot: &Wfc3dSnapshot, commit: &crate::inferences::Wfc3dInferenceCommit) -> Wfc3dFillTickPayload {
    let assignments = snapshot
        .slots
        .iter()
        .filter_map(|slot| commit.assignments.get(&slot.id).map(|tile| (slot.id.clone(), Some(tile.clone()))))
        .collect();
    Wfc3dFillTickPayload { assignments, done: true, ..Default::default() }
}
//#endregion 🧱️Payload

//#region 🔖️Definition
/// 🧱️ Stitched into the editor manifest by `crate::editor::wfc3d::create_wfc3d_editor`.
pub fn definition(preview_window: &str) -> ToolDefinition {
    ToolDefinition { run: Some(run_definition(preview_window)), ..::semio_framework_async::poll::resolve_ready(ToolDefinition::new(TOOL_ID, LocalizedLabel::native("Fill", "Füllen"), "paint-bucket")) }
}

/// ⏯️ Read-only collapse: restart on any base or settings change, no revalidate job, no trace subjects.
pub fn run_definition(preview_window: &str) -> ToolRunDefinition {
    ToolRunDefinition { receiving: semio_framework_tool_run::ToolRunReceivingLimits::REPORTS,
        mutating: false,
        rebase: ToolRunRebasePolicy::Restart,
        reconfigure: ToolRunReconfigurePolicy::Restart,
        unit: LocalizedLabel::native("steps", "Schritte"),
        stages: FillRunStage::ALL.iter().map(|stage| semio_framework_tool_run::ToolRunStageDefinition { id: stage.id().into(), label: stage.label() }).collect(),
        counters: FillRunCounter::ALL.iter().map(|counter| ToolRunCounterDefinition { id: counter.id().into(), label: counter.label() }).collect(),
        reasons: FillRunReason::ALL
            .iter()
            .map(|reason| ToolRunReasonDefinition { code: reason.code(), id: reason.id().into(), verdict: reason.verdict(), template: reason.template() })
            .collect(),
        trace: ToolRunTraceKind::None,
        run_job: JobKindId::new(RUN_JOB_KIND),
        revalidate_job: None,
        settings: ToolRunSettingsReads::default(),
        windows: vec![preview_window.into()],
        member: None,
    }
}

/// ▶️ Effects that start a fill run from the existing `solve` action.
pub fn start_fill_effects() -> Vec<Effect> {
    vec![
        Effect::SetActiveTool { tool_id: TOOL_ID.into() },
        Effect::DispatchAction {
            req: RequestId(FILL_HOP_REQUEST),
            action: TOOL_RUN_START_ACTION_ID.into(),
            args: Some(semio_framework_value::DslValue::object([(TOOL_RUN_ARG_TOOL_ID.to_string(), semio_framework_value::DslValue::String(TOOL_ID.into()))])),
            delay_ms: 0,
        },
    ]
}

fn commit_fill_effect(payload: &Wfc3dFillTickPayload) -> Effect {
    let args = semio_framework::dsl_value!({ "payloadJson": semio_framework_pack_json::to_json_string(payload) });
    Effect::DispatchAction {
        req: RequestId(FILL_HOP_REQUEST ^ 1),
        action: COMMIT_FILL_ACTION_ID.into(),
        args: Some(args),
        delay_ms: 0,
    }
}
//#endregion 🔖️Definition

//#region 🎲️Prepare
fn validate_id(id: &str) -> Result<(), String> {
    if id.is_empty() || id.len() > MAX_ID_BYTES {
        return Err("wfc3d-fill-id-invalid".into());
    }
    Ok(())
}

struct FillPreparation {
    snapshot: Arc<Wfc3dSnapshot>,
    stage: FillPrepStage,
    pattern_of: BTreeMap<String, PatternId>,
    tile_ids: Vec<String>,
    raw_weights: Vec<f64>,
    relation_names: Vec<String>,
    relation_of: BTreeMap<String, semio_s_plugin_wfc_engine::ids::RelationId>,
    builder: Option<ModelBuilder>,
    model: Option<semio_s_plugin_wfc_engine::model::CompiledModel>,
    topology_build: Option<GraphTopologyBuild>,
    topology: Option<semio_s_plugin_wfc_engine::topology::GraphTopology>,
    node_of: BTreeMap<String, NodeId>,
    fixed: Vec<(NodeId, PatternId)>,
}

impl FillPreparation {
    fn new(snapshot: Arc<Wfc3dSnapshot>) -> Self {
        Self {
            snapshot,
            stage: FillPrepStage::BuildModel,
            pattern_of: BTreeMap::new(),
            tile_ids: Vec::new(),
            raw_weights: Vec::new(),
            relation_names: Vec::new(),
            relation_of: BTreeMap::new(),
            builder: None,
            model: None,
            topology_build: None,
            topology: None,
            node_of: BTreeMap::new(),
            fixed: Vec::new(),
        }
    }

    fn build_model(&mut self) -> Result<(), String> {
        for (index, tile) in self.snapshot.tiles.iter().enumerate() {
            validate_id(&tile.id)?;
            self.pattern_of.insert(tile.id.clone(), PatternId::from_index(index));
            self.tile_ids.push(tile.id.clone());
            self.raw_weights.push(if tile.weight.is_finite() && tile.weight > 0.0 { tile.weight } else { 1.0 });
        }
        for edge in &self.snapshot.edges {
            validate_id(&edge.relation)?;
            if !self.relation_names.contains(&edge.relation) {
                self.relation_names.push(edge.relation.clone());
            }
        }
        if self.snapshot.slots.is_empty() || self.raw_weights.is_empty() {
            return Ok(());
        }
        self.relation_names.sort();
        if self.relation_names.is_empty() {
            self.relation_names.push(WFC_3D_DEFAULT_RELATION.to_string());
        }
        let mut builder = ModelBuilder::new();
        for weight in &self.raw_weights {
            builder.add_pattern(*weight);
        }
        for name in &self.relation_names {
            let relation = builder.add_relation(name);
            self.relation_of.insert(name.clone(), relation);
        }
        for rule in &self.snapshot.rules {
            validate_id(&rule.id)?;
            validate_id(&rule.tile_a_id)?;
            validate_id(&rule.tile_b_id)?;
            let Some(&a) = self.pattern_of.get(&rule.tile_a_id) else { continue };
            let Some(&b) = self.pattern_of.get(&rule.tile_b_id) else { continue };
            let relations: Vec<_> = match &rule.relation {
                Some(name) => self.relation_of.get(name).copied().into_iter().collect(),
                None => self.relation_of.values().copied().collect(),
            };
            for relation in relations {
                if rule.allowed {
                    builder.allow(relation, a, b);
                    builder.allow(relation, b, a);
                } else {
                    builder.deny(relation, a, b);
                    builder.deny(relation, b, a);
                }
            }
        }
        self.model = Some(builder.compile().map_err(|error| format!("{error:?}"))?);
        Ok(())
    }

    fn build_topology(&mut self) -> Result<(), String> {
        let mut topology_build = GraphTopologyBuild::new(self.snapshot.slots.len());
        for (index, slot) in self.snapshot.slots.iter().enumerate() {
            validate_id(&slot.id)?;
            if let Some(pinned) = &slot.pinned_tile_id {
                validate_id(pinned)?;
            }
            self.node_of.insert(slot.id.clone(), NodeId::from_index(index));
        }
        for edge in &self.snapshot.edges {
            validate_id(&edge.from_slot_id)?;
            validate_id(&edge.to_slot_id)?;
            if let (Some(&from), Some(&to), Some(&relation)) = (self.node_of.get(&edge.from_slot_id), self.node_of.get(&edge.to_slot_id), self.relation_of.get(&edge.relation)) {
                topology_build.add_arc(from, to, relation).map_err(|error| format!("{error:?}"))?;
                topology_build.add_arc(to, from, relation).map_err(|error| format!("{error:?}"))?;
            }
        }
        loop {
            if let Some(topology) = topology_build.step() {
                self.topology = Some(topology);
                break;
            }
        }
        Ok(())
    }

    fn apply_pins(&mut self, operation: Operation) -> Result<WfcJob<semio_s_plugin_wfc_engine::topology::GraphTopology>, String> {
        for slot in &self.snapshot.slots {
            if let Some(pinned) = &slot.pinned_tile_id {
                if let (Some(&node), Some(&pattern)) = (self.node_of.get(&slot.id), self.pattern_of.get(pinned)) {
                    self.fixed.push((node, pattern));
                }
            }
        }
        let model = self.model.take().ok_or("wfc3d-fill-model-missing")?;
        let topology = self.topology.take().ok_or("wfc3d-fill-topology-missing")?;
        let fixed = std::mem::take(&mut self.fixed);
        Ok(WfcJob::new(operation, model, topology, self.snapshot.solver.job_config(), None, fixed))
    }
}
//#endregion 🎲️Prepare

//#region 🎲️Job
/// 🚦️ What one bounded fill run decided before any outcome is lent.
pub enum FillRun {
    Yield,
    Cancelled,
    Staged,
}

/// 🏁️ The terminal verdict held back until its final tick has been delivered and closed.
enum FillSettled {
    Complete,
    Fault,
}

enum FillPhase {
    Prepare(Box<FillPreparation>),
    Run {
        snapshot: Arc<Wfc3dSnapshot>,
        tile_ids: Arc<[String]>,
        child: Option<Box<WfcJob<semio_s_plugin_wfc_engine::topology::GraphTopology>>>,
    },
    /// 🏁️ The terminal verdict is staged; no further engine step runs.
    Settled,
    Closed,
}

/// 🕰️ Scheduler turns a freshly started run idles before it prepares anything: every edit restarts the run, so a burst of
/// edits cancels each successor before it spends work, and only the run that survives its settle window solves.
pub const FILL_SETTLE_TURNS: u8 = 6;

/// ⏯️ The fill tool's run job: three preparation units, then one engine `WfcJob::step` per framework step.
pub struct Wfc3dFillRunJob {
    identity: ToolRunIdentity,
    writer: ToolRunTickWriter,
    port: semio_plugin::ToolRunJobPort,
    operation: Option<Operation>,
    phase: FillPhase,
    set_solve: Option<Vec<Wfc3dTransientMutation>>,
    pending_tick: Option<(Wfc3dFillTickPayload, FillRunStage)>,
    pending_finish: Option<Wfc3dFillTickPayload>,
    pending_failure: Option<FillRunReason>,
    settled: Option<FillSettled>,
    publication: Option<Box<semio_s_plugin_wfc_engine::job::Publication>>,
    closing: bool,
    steps: u64,
    settle_turns: u8,
    ledger: Wfc3dFillLedger,
    total_slots: u64,
    backtracks_seen: u64,
    visible_turns: u64,
}

impl Wfc3dFillRunJob {
    pub fn new(identity: ToolRunIdentity, snapshot: Arc<Wfc3dSnapshot>, port: semio_plugin::ToolRunJobPort) -> Self {
        let run = ((identity.id.run & 0xFFFF_FFFF) << 20) | (u64::from(identity.generation) & 0xF_FFFF);
        let ledger = Wfc3dFillLedger::new(snapshot.slots.iter().map(|slot| slot.id.clone()).collect(), snapshot.tiles.iter().map(|tile| tile.id.clone()).collect(), run, KEYFRAME_INTERVAL);
        let total_slots = snapshot.slots.len() as u64;
        Self {
            identity,
            writer: ToolRunTickWriter::new(identity),
            port,
            operation: None,
            phase: FillPhase::Prepare(Box::new(FillPreparation::new(snapshot))),
            set_solve: None,
            pending_tick: None,
            pending_finish: None,
            pending_failure: None,
            settled: None,
            publication: None,
            closing: false,
            steps: 0,
            settle_turns: FILL_SETTLE_TURNS,
            ledger,
            total_slots,
            backtracks_seen: 0,
            visible_turns: 0,
        }
    }

    /// 🔗 Binds the child `WfcJob` to the same operation and generation the framework drives this run with.
    fn bind_operation(&mut self, context: &StepContext<'_>) -> Operation {
        if let Some(operation) = self.operation {
            return operation;
        }
        let seed = match &self.phase {
            FillPhase::Prepare(preparation) => preparation.snapshot.seed,
            FillPhase::Run { snapshot, .. } => snapshot.seed,
            FillPhase::Settled | FillPhase::Closed => 0,
        };
        let operation = Operation::new(context.operation(), semio_framework_job::RevisionId(0), context.generation(), seed);
        self.operation = Some(operation);
        operation
    }

    /// 🧪️ The ledger's decided slots beside a fresh dense scan of the live child; a test-law hook, not part of the tool surface.
    #[doc(hidden)]
    pub fn decided_for_laws(&self) -> (BTreeMap<u32, u32>, BTreeMap<u32, u32>) {
        match &self.phase {
            FillPhase::Run { snapshot, tile_ids, child: Some(child) } => (self.ledger.decided().clone(), singleton_map(child, snapshot.slots.len(), tile_ids.len())),
            _ => (BTreeMap::new(), BTreeMap::new()),
        }
    }

    #[cfg(any(test, feature = "testkit"))]
    /// 🔬️ Dense child projection for publication laws.
    #[doc(hidden)]
    pub fn source_for_laws(&self) -> Option<BTreeMap<String, String>> {
        match &self.phase {
            FillPhase::Run { snapshot, tile_ids, child: Some(child) } => Some(singleton_map(child, snapshot.slots.len(), tile_ids.len()).into_iter().map(|(node, pattern)| (snapshot.slots[node as usize].id.clone(), tile_ids[pattern as usize].clone())).collect()),
            _ => None,
        }
    }

    /// 🏁️ `SetSolve` mutations produced on a successful finish; `None` after abort or before commit.
    pub fn take_set_solve(&mut self) -> Option<Vec<Wfc3dTransientMutation>> {
        self.set_solve.take()
    }

    fn publish(&mut self, payload: Wfc3dFillTickPayload, stage: FillRunStage, state: ToolRunState, reason: Option<FillRunReason>, settled: Option<FillSettled>) -> FillRun {
        let decided = payload.decided_count() as u64;
        let (observations, backtracks) = if self.closing {
            (0, 0)
        } else {
            match &self.phase {
                FillPhase::Run { child: Some(child), .. } => {
                    let preview = child.preview(0);
                    (preview.observations, preview.backtracks)
                }
                FillPhase::Run { child: None, .. } => (0, 0),
                _ => (0, 0),
            }
        };
        if let Some(reason) = reason {
            let _ = self.writer.step(ToolRunStepKind::Info, stage.index(), reason.code(), None, &[]);
        }
        self.writer.progress(ToolRunProgress {
            identity: self.identity,
            sequence: self.steps,
            state,
            stage: stage.index(),
            completed: self.visible_turns,
            total: None,
            counters: vec![
                ToolRunCounter { counter: FillRunCounter::Observations.index(), value: observations },
                ToolRunCounter { counter: FillRunCounter::Decided.index(), value: decided },
                ToolRunCounter { counter: FillRunCounter::Backtracks.index(), value: backtracks },
                ToolRunCounter { counter: FillRunCounter::Total.index(), value: self.total_slots },
            ],
            units_per_second: 0.0,
            conflicts: 0,
            steps: ToolRunStepRing::new(),
        });
        let mut payload = payload;
        payload.source_revision = self.identity.base_revision.to_vec();
        self.writer.payload(encode_fill_payload(&payload));
        match self.writer.finish().and_then(|tick| tick.encode().ok()) {
            Some(bytes) => {
                Wfc3dFillFolds::publish(self.identity.id, &payload);
                self.publication = Some(semio_s_plugin_wfc_engine::job::Publication::new(semio_s_plugin_wfc_engine::job::PublicationKind::Preview, bytes, Vec::new()));
                if settled.is_some() {
                    self.phase = FillPhase::Settled;
                }
                self.settled = settled;
            }
            None => {
                self.settled = None;
                self.publication = Some(semio_s_plugin_wfc_engine::job::Publication::new(semio_s_plugin_wfc_engine::job::PublicationKind::Fault, b"wfc3d-fill-payload-capacity".to_vec(), Vec::new()));
            }
        }
        FillRun::Staged
    }

    pub fn finish_success(&mut self, payload: Wfc3dFillTickPayload) -> FillRun {
        let mut payload = self.ledger.stamp_key(payload);
        payload.source_revision = self.identity.base_revision.to_vec();
        let mutations = payload.set_solve_mutations();
        let effect = commit_fill_effect(&payload);
        let reason = if payload.contradiction { FillRunReason::Contradiction } else { FillRunReason::Collapsed };
        let run = self.publish(payload, FillRunStage::Complete, ToolRunState::Complete, Some(reason), Some(FillSettled::Complete));
        if matches!(self.settled, Some(FillSettled::Complete)) { self.set_solve = Some(mutations); self.port.dispatch(effect); }
        run
    }

    fn drain_child(&mut self, cx: &mut StepContext<'_>, snapshot: Arc<Wfc3dSnapshot>, tile_ids: Arc<[String]>, mut child: Box<WfcJob<semio_s_plugin_wfc_engine::topology::GraphTopology>>) -> FillRun {
        let mut flips = Vec::new();
        let mut fresh = 0usize;
        let mut solved = false;
        let mut unsatisfiable = false;
        loop {
            if cx.is_cancelled() {
                if let FillPhase::Run { child: slot, .. } = &mut self.phase {
                    *slot = Some(child);
                }
                return FillRun::Cancelled;
            }
            if cx.fuel_exhausted() || cx.deadline_exceeded() {
                break;
            }
            let previous_visible = fresh;
            let pulse = child.advance_one();
            cx.consume_fuel(1);
            child.drain_visible(&mut flips);
            for flip in flips.drain(..) {
                fresh += usize::from(self.ledger.flip(flip.node, flip.pattern, flip.discarded));
            }
            let (_, _, backtracks) = child.metrics();
            if backtracks != self.backtracks_seen {
                self.backtracks_seen = backtracks;
                fresh += self.ledger.resync(singleton_map(&child, snapshot.slots.len(), tile_ids.len()));
            }
            if fresh > previous_visible {
                self.visible_turns = self.visible_turns.saturating_add(1);
            }
            match pulse {
                semio_s_plugin_wfc_engine::job::SearchPulse::Solved => {
                    solved = true;
                    break;
                }
                semio_s_plugin_wfc_engine::job::SearchPulse::Unsatisfiable => {
                    unsatisfiable = true;
                    break;
                }
                semio_s_plugin_wfc_engine::job::SearchPulse::Collapsed { .. } | semio_s_plugin_wfc_engine::job::SearchPulse::Discarded { .. } | semio_s_plugin_wfc_engine::job::SearchPulse::Worked => {}
            }
            if fresh >= 48 || (fresh > 0 && cx.semantic_step_limit().is_some_and(|limit| self.visible_turns >= limit)) {
                break;
            }
        }
        if solved || unsatisfiable {
            let commit = if solved { child.commit() } else { None };
            let failure = if unsatisfiable { child.failure().map_or(FillRunReason::Contradiction, |failure| FillRunReason::from_failure(failure.kind)) } else { FillRunReason::Collapsed };
            child.begin_close();
            if let FillPhase::Run { child: slot, .. } = &mut self.phase { *slot = Some(child); }
            if matches!(failure, FillRunReason::BacktrackBudgetExhausted | FillRunReason::AttemptsExhausted) {
                self.pending_failure = Some(failure);
                return FillRun::Yield;
            }
            let payload = if let Some(commit) = commit {
                let assignments = snapshot.slots.iter().enumerate().filter_map(|(index, slot)| {
                    let tile = commit.assignment.get(index).and_then(|pattern| tile_ids.get(*pattern as usize).cloned())?;
                    Some((slot.id.clone(), Some(tile)))
                }).collect();
                Wfc3dFillTickPayload { assignments, done: true, ..Default::default() }
            } else {
                Wfc3dFillTickPayload { contradiction: true, done: true, ..Default::default() }
            };
            self.pending_finish = Some(payload);
            return FillRun::Yield;
        }
        let stage = FillRunStage::from_engine(child.preview(0).stage);
        if let FillPhase::Run { child: slot, .. } = &mut self.phase {
            *slot = Some(child);
        }
        if fresh == 0 {
            return FillRun::Yield;
        }
        let payload = self.ledger.next_tick(false, false);
        self.publish(payload, stage, ToolRunState::Running, None, None)
    }

    fn finish_fault(&mut self, _detail: &str) -> FillRun {
        self.finish_failed(FillRunReason::Fault)
    }

    /// 🧯️ Settles the run as failed under `reason`: nothing assigned, the verdict danger, no `SetSolve`.
    fn finish_failed(&mut self, reason: FillRunReason) -> FillRun {
        let payload = self.ledger.stamp_key(Wfc3dFillTickPayload { done: true, ..Default::default() });
        let _ = self.writer.step(ToolRunStepKind::Danger, FillRunStage::Complete.index(), reason.code(), None, &[]);
        self.publish(payload, FillRunStage::Complete, ToolRunState::Faulted, Some(reason), Some(FillSettled::Fault))
    }
}

impl Wfc3dFillRunJob {
    /// ⏭️ Runs one bounded preparation unit or child span; payloads are staged, never lent from here.
    fn run(&mut self, cx: &mut StepContext<'_>) -> FillRun {
        if let Some(payload) = self.pending_finish.take() {
            return self.finish_success(payload);
        }
        if let Some(reason) = self.pending_failure.take() {
            if !matches!(self.phase, FillPhase::Run { .. }) {
                return FillRun::Cancelled;
            }
            return self.finish_failed(reason);
        }
        if let Some((payload, stage)) = self.pending_tick.take() {
            return self.publish(payload, stage, ToolRunState::Running, None, None);
        }
        if self.settle_turns > 0 {
            self.settle_turns -= 1;
            return FillRun::Yield;
        }
        self.steps = self.steps.saturating_add(1);
        let operation = self.bind_operation(cx);
        match &mut self.phase {
            FillPhase::Prepare(preparation) => {
                let snapshot = Arc::clone(&preparation.snapshot);
                let result = match preparation.stage {
                    FillPrepStage::BuildModel => {
                        let built = preparation.build_model();
                        preparation.stage = FillPrepStage::BuildTopology;
                        built.map(|_| None)
                    }
                    FillPrepStage::BuildTopology => {
                        let built = preparation.build_topology();
                        preparation.stage = FillPrepStage::ApplyPins;
                        built.map(|_| None)
                    }
                    FillPrepStage::ApplyPins => preparation.apply_pins(operation).map(Some),
                };
                match result {
                    Ok(None) => {
                        cx.consume_fuel(1);
                        let payload = self.ledger.next_tick(false, false);
                        self.publish(payload, FillRunStage::InitializeDomains, ToolRunState::Running, None, None)
                    }
                    Ok(Some(child)) => {
                        self.ledger.resync(singleton_map(&child, snapshot.slots.len(), preparation.tile_ids.len()));
                        let tile_ids: Arc<[String]> = Arc::from(preparation.tile_ids.as_slice());
                        self.phase = FillPhase::Run { snapshot: Arc::clone(&snapshot), tile_ids, child: Some(Box::new(child)) };
                        cx.consume_fuel(1);
                        let payload = self.ledger.next_tick(false, false);
                        self.publish(payload, FillRunStage::InitializeDomains, ToolRunState::Running, None, None)
                    }
                    Err(error) => {
                        cx.consume_fuel(1);
                        self.finish_fault(&error)
                    }
                }
            }
            FillPhase::Run { .. } => {
                let (snapshot, tile_ids, child) = match &mut self.phase {
                    FillPhase::Run { snapshot, tile_ids, child } => (Arc::clone(snapshot), Arc::clone(tile_ids), child.take().expect("fill child")),
                    _ => unreachable!(),
                };
                self.drain_child(cx, snapshot, tile_ids, child)
            }
            FillPhase::Settled | FillPhase::Closed => FillRun::Cancelled,
        }
    }

    /// 🤝️ Closes the lent tick turn by turn from the next step's own wallet.
    fn retire_delivered<'a>(&'a mut self, cx: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, semio_framework_job::OriginalTurnFailure> {
        semio_s_plugin_wfc_engine::job::close_publication_step(&mut self.publication, cx)?;
        Ok(None)
    }

    /// 📏️ Quotes the next close turn: the staged publication, then the child's own frontier.
    fn close_demands(&self) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        if self.publication.is_some() { return semio_s_plugin_wfc_engine::job::publication_retirement_demands(&self.publication); }
        if let FillPhase::Run { child: Some(child), .. } = &self.phase {
            if child.terminal_is_empty() { return Ok(semio_framework_value::RetirementDemand { release_bytes: std::mem::size_of::<WfcJob<semio_s_plugin_wfc_engine::topology::GraphTopology>>(), depth: 1, ..Default::default() }); }
            return Ok(semio_framework_value::RetirementDemand { copy_bytes: child.next_close_copy_byte_demand()?, capacity_bytes: child.next_close_capacity_byte_demand(0)?, release_bytes: child.next_close_release_byte_demand()?, depth: child.next_close_depth_demand()?.saturating_add(1) });
        }
        Ok(semio_framework_value::RetirementDemand { depth: usize::from(self.settled.is_some() || !matches!(self.phase, FillPhase::Closed)), ..Default::default() })
    }
}

impl Wfc3dFillRunJob {
    /// 🪜️ The step body; its value refusals are lifted into the original failure at the trait boundary.
    fn step_value<'a>(&'a mut self, cx: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, semio_framework_job::OriginalTurnFailure> {
        if self.publication.as_ref().is_some_and(|publication| publication.needs_retirement()) {
            return self.retire_delivered(cx);
        }
        if self.closing || cx.is_cancelled() {
            return Ok(JobOutcomeBorrow::admit_cancelled(cx)?);
        }
        if self.publication.is_none() {
            match self.settled.take() {
                Some(FillSettled::Complete) => {
                    let result = JobOutcomeBorrow::admit_complete(cx, None, None)?;
                    if result.is_none() {
                        self.settled = Some(FillSettled::Complete);
                    }
                    return Ok(result);
                }
                Some(FillSettled::Fault) => {
                    self.publication = Some(semio_s_plugin_wfc_engine::job::Publication::new(semio_s_plugin_wfc_engine::job::PublicationKind::Fault, Vec::new(), Vec::new()));
                }
                None => {}
            }
        }
        if self.publication.is_some() {
            return self.publication.as_mut().expect("a staged fill publication").poll(cx);
        }
        match self.run(cx) {
            FillRun::Yield | FillRun::Staged => Ok(None),
            FillRun::Cancelled => Ok(JobOutcomeBorrow::admit_cancelled(cx)?),
        }
    }
}

impl InteractiveJob for Wfc3dFillRunJob {
    fn step<'a>(&'a mut self, context:&mut semio_framework_job::StepContext<'_>, _claim:&mut semio_framework_job::OriginalJobReturnClaim)->semio_framework_job::InteractiveJobStep<'a>{semio_framework_job::InteractiveJobStep::from_callback(self.step_value(context))}

    fn borrow_outcome<'a>(&'a self, descriptor: &'a JobOutcomeDescriptor) -> Result<JobOutcomeView<'a>, semio_framework_value::ValueError> {
        match descriptor.kind() {
            JobOutcomeKind::Yield => descriptor.yielded(),
            JobOutcomeKind::Cancelled => descriptor.cancelled(),
            JobOutcomeKind::Complete => descriptor.complete(None, None),
            _ => self.publication.as_ref().ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "fill outcome has no staged publication"))?.borrow_outcome(descriptor),
        }
    }

    fn begin_close(&mut self) {
        self.closing = true;
        self.pending_tick = None;
        self.pending_finish = None;
        if let FillPhase::Run { child: Some(child), .. } = &mut self.phase {
            InteractiveJob::begin_close(child.as_mut());
        }
    }

    fn close_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
        semio_framework_job::close_original_nested_step(cx,|cx,grant|{
            self.begin_close();
            let demand = match self.close_demands() {
                Ok(demand) => demand,
                Err(error) => return Err(semio_framework_job::OriginalTurnFailure::debit_original(error,cx)),
            };
            if self.terminal_is_empty() {
                return Ok(InteractiveJobCloseStep::Complete { progress: RetainedCloneProgress::default() });
            }
            if grant.maximum_items == 0 || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_capacity_bytes < demand.capacity_bytes || grant.maximum_release_bytes < demand.release_bytes || grant.maximum_depth < demand.depth {
                return Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress::default() });
            }
            if self.publication.is_some() {
                let step = semio_s_plugin_wfc_engine::job::close_publication_step(&mut self.publication, cx)?;
                return Ok(match step { InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress }, step => step });
            }
            if self.settled.take().is_some() {
                cx.consume_fuel(1);
                return Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress { copied_items: 1, ..Default::default() } });
            }
            if let FillPhase::Run { child, .. } = &mut self.phase {
                if let Some(child_job) = child.as_mut() {
                    let child_grant = RetainedCloneGrant { maximum_depth: grant.maximum_depth.saturating_sub(1), ..grant };
                    if child_job.terminal_is_empty() {
                        cx.consume_fuel(1);
                        *child = None;
                        Wfc3dFillFolds::retire(self.identity.id);
                        self.phase = FillPhase::Closed;
                        return Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress { copied_items: 1, released_bytes: std::mem::size_of::<WfcJob<semio_s_plugin_wfc_engine::topology::GraphTopology>>(), ..Default::default() } });
                    }
                    let step = cx.with_retained_loan(child_grant, |same| InteractiveJob::close_step(child_job.as_mut(), same))?;
                    return Ok(match step {
                        InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress },
                        step => step,
                    });
                }
            }
            Wfc3dFillFolds::retire(self.identity.id);
            self.phase = FillPhase::Closed;
            Ok(InteractiveJobCloseStep::Complete { progress: RetainedCloneProgress::default() })
        })
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.close_demands()?.copy_bytes)
    }

    fn next_close_capacity_byte_demand(&self, _maximum_copy_bytes: usize) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.close_demands()?.capacity_bytes)
    }

    fn next_close_release_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.close_demands()?.release_bytes)
    }

    fn next_close_depth_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.close_demands()?.depth)
    }

    fn terminal_is_empty(&self) -> bool {
        self.settled.is_none() && self.publication.is_none() && matches!(self.phase, FillPhase::Closed)
    }
}
//#endregion 🎲️Job

//#region 🏗️Factory
/// 🏗️ Builds the fill run job for the framework ledger.
pub fn build_tool_run_job<A: semio_plugin::ArtifactApp<Snapshot = Wfc3dSnapshot>>(request: ToolRunJobRequest<'_, A>) -> Result<Option<semio_plugin::ToolRunJob>, Fault> {
    if request.tool_id != TOOL_ID || request.purpose != ToolRunJobPurpose::Run {
        return Ok(None);
    }
    Ok(Some(Box::new(Wfc3dFillRunJob::new(request.identity, request.snapshot.clone(), request.port.clone()))))
}
//#endregion 🏗️Factory


