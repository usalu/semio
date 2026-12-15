//! 🪣 Edit-mode tool — Fill: the interactive collapse of `s.wfc.grid3d`. A non-mutating framework
//! tool run (`mutating: false`, `ToolRunTraceKind::None`) whose every step advances one preparation
//! unit or one `WfcJob::step`, publishes a partial-assignment payload the preview pane paints, and
//! on completion dispatches the finished payload to the app-local transient. Abort never dispatches it.

use crate::schema::inferences::{Grid3dAssignment, Grid3dInferenceCommit};



use crate::schema::snapshot::Grid3dSnapshot;
use semio_framework_job::{InteractiveJob, InteractiveJobCloseStep, JobOutcomeBorrow, JobOutcomeDescriptor, JobOutcomeKind, JobOutcomeView, Operation, RetainedCloneGrant, RetainedCloneProgress, StepContext};
use semio_plugin::Fault;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::ToolDefinition;
use semio_plugin::ToolRunJob;
use semio_plugin::ToolRunJobPurpose;
use semio_plugin::ToolRunJobRequest;
use semio_framework_tool_run::{
    JobKindId, ToolRunCounter, ToolRunCounterDefinition, ToolRunDefinition, ToolRunIdentity, ToolRunProgress, ToolRunRebasePolicy, ToolRunReasonDefinition, ToolRunReconfigurePolicy, ToolRunSettingsReads,
    ToolRunStageDefinition, ToolRunState, ToolRunId, ToolRunStepArg, ToolRunStepKind, ToolRunTickWriter, ToolRunTraceKind, ToolRunVerdict, TOOL_RUN_ARG_TOOL_ID, TOOL_RUN_START_ACTION_ID,
};
use semio_s_plugin_wfc_engine as wfc;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

//#region 🔖️Constants
pub const TOOL_ID: &str = "fill";
pub const RUN_JOB_KIND: &str = "s.wfc.grid3d.fill.run";
pub const PAYLOAD_SCHEMA: &str = include_str!("🧬️schema/🔣️.json");
/// 🔑 Published ticks between two keyframes; every other tick carries only what changed since the previous one.
pub const KEYFRAME_INTERVAL: u32 = 64;
/// 🧵 Trace events the job and the consumer fold keep.
pub const TRACE_RING: usize = 512;
/// 🏷️ Spacing of the per-run lane epochs: tick revisions of one run stay below it, so lane revisions of different runs never collide.
const LANE_EPOCH_STEP: u64 = 1 << 24;
//#endregion 🔖️Constants

//#region 🔖️Payload
/// 🕳️ One cell a delta tick reopened.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub struct Grid3dFillRemoved {
    pub x: u32,
    pub y: u32,
    pub z: u32,
}

/// 🧩 One cell in a fill tick: `tile_id` is absent while the cell is still open.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub struct Grid3dFillCell {
    pub x: u32,
    pub y: u32,
    pub z: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub tile_id: Option<String>,
}

/// 🧩 One collapse or discard the preview keeps after the search moves on.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub struct Grid3dFillTraceEvent {
    pub x: u32,
    pub y: u32,
    pub z: u32,
    pub tile_id: String,
    pub discarded: bool,
}

/// 📦 The preview payload every fill tick publishes. A keyframe (`delta: false`) lists every decided cell in `assignments` and the whole trace ring; a delta lists only the cells decided or reopened since the previous tick (`base`) and the trace events since then. `run` names the run generation, `revision` numbers its ticks from 1.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub struct Grid3dFillPayload {
    pub source_revision:Vec<u8>,
    pub assignments: Vec<Grid3dFillCell>,
    pub contradiction: bool,
    pub done: bool,
    #[serde(default)]
    #[value(default)]
    pub trace: Vec<Grid3dFillTraceEvent>,
    #[serde(default)]
    #[value(default)]
    pub delta: bool,
    #[serde(default)]
    #[value(default)]
    pub run: u64,
    #[serde(default)]
    #[value(default)]
    pub revision: u64,
    #[serde(default)]
    #[value(default)]
    pub base: u64,
    #[serde(default)]
    #[value(default)]
    pub removed: Vec<Grid3dFillRemoved>,
    #[serde(default)]
    #[value(default)]
    pub decided: u32,
}

impl Grid3dFillPayload {
    /// 🔢 How many cells already carry a tile; a delta states the running total in `decided`.
    pub fn decided_count(&self) -> usize {
        if self.delta {
            return self.decided as usize;
        }
        self.assignments.iter().filter(|cell| cell.tile_id.is_some()).count()
    }

    /// 🏁 Finished assignments the residency stores — only decided cells, matching `solve`.
    pub fn decided_assignments(&self) -> Vec<Grid3dAssignment> {
        self.assignments.iter().filter_map(|cell| cell.tile_id.as_ref().map(|tile| Grid3dAssignment { x: cell.x, y: cell.y, z: cell.z, tile_id: tile.clone() })).collect()
    }

    /// 🏁 The commit shape `solve` returns for the same collapse.
    pub fn as_commit(&self) -> Grid3dInferenceCommit {
        Grid3dInferenceCommit { satisfiable: !self.contradiction, assignments: self.decided_assignments() }
    }

    pub fn encode(&self) -> Vec<u8> {
        serde_json::to_vec(self).unwrap_or_default()
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {
        serde_json::from_slice(bytes).ok()
    }
}

type Cell3 = (u32, u32, u32);

/// 🚚️ What one folded tick changed in the painted instance set, as the renderer's instance lane wants it: whole records for `changed`, cell keys for `removed`. `base` 0 marks a full generation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Grid3dFillLane {
    pub base: u64,
    pub revision: u64,
    pub count: u64,
    pub changed: Vec<(Cell3, String)>,
    pub removed: Vec<Cell3>,
}

/// 🧮 The consumer-side fold of a run's ticks: a keyframe replaces it, a delta whose `base` is the held `revision` extends it, anything else is ignored until the next keyframe. `ghosts` indexes the trace ring per cell so the painted set (decided cells overlaid by the latest trace event of a cell) updates in O(changed).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Grid3dFillFold {
    pub run: u64,
    pub revision: u64,
    pub epoch: u64,
    pub source_revision: Vec<u8>,
    pub cells: BTreeMap<Cell3, String>,
    pub trace: VecDeque<Grid3dFillTraceEvent>,
    ghosts: HashMap<Cell3, VecDeque<String>>,
    painted: u64,
    pub contradiction: bool,
    pub done: bool,
    pub lane: Grid3dFillLane,
}

impl Grid3dFillFold {
    fn painted_at(&self, cell: Cell3) -> Option<&String> {
        if !self.done {
            if let Some(tile) = self.ghosts.get(&cell).and_then(VecDeque::back) {
                return Some(tile);
            }
        }
        self.cells.get(&cell)
    }

    fn ghost_push(&mut self, event: &Grid3dFillTraceEvent) {
        self.ghosts.entry((event.x, event.y, event.z)).or_default().push_back(event.tile_id.clone());
        self.trace.push_back(event.clone());
    }

    fn ghost_pop(&mut self) {
        let Some(event) = self.trace.pop_front() else { return };
        let cell = (event.x, event.y, event.z);
        if let Some(queue) = self.ghosts.get_mut(&cell) {
            queue.pop_front();
            if queue.is_empty() {
                self.ghosts.remove(&cell);
            }
        }
    }

    /// 🧩 Folds one tick; reports whether it was admitted.
    pub fn apply(&mut self, tick: &Grid3dFillPayload) -> bool {
        if !tick.delta {
            self.cells = tick.assignments.iter().filter_map(|cell| cell.tile_id.clone().map(|tile| ((cell.x, cell.y, cell.z), tile))).collect();
            self.trace.clear();
            self.ghosts.clear();
            self.done = tick.done;
            for event in &tick.trace {
                self.ghost_push(event);
            }
            self.run = tick.run;
            self.revision = tick.revision;
            self.source_revision = tick.source_revision.clone();
            self.contradiction = tick.contradiction;
            let mut keys: Vec<Cell3> = self.cells.keys().copied().collect();
            keys.extend(self.ghosts.keys().copied());
            keys.sort_unstable();
            keys.dedup();
            let changed: Vec<(Cell3, String)> = keys.into_iter().filter_map(|key| self.painted_at(key).map(|tile| (key, tile.clone()))).collect();
            self.painted = changed.len() as u64;
            self.lane = Grid3dFillLane { base: 0, revision: self.epoch + tick.revision, count: self.painted, changed, removed: Vec::new() };
            return true;
        }
        if self.revision == 0 || tick.run != self.run || tick.base != self.revision {
            return false;
        }
        let mut touched: Vec<Cell3> = tick.removed.iter().map(|cell| (cell.x, cell.y, cell.z)).chain(tick.assignments.iter().map(|cell| (cell.x, cell.y, cell.z))).chain(tick.trace.iter().map(|event| (event.x, event.y, event.z))).collect();
        let overflow = (self.trace.len() + tick.trace.len()).saturating_sub(TRACE_RING);
        touched.extend(self.trace.iter().take(overflow).map(|event| (event.x, event.y, event.z)));
        touched.sort_unstable();
        touched.dedup();
        let before: Vec<Option<String>> = touched.iter().map(|cell| self.painted_at(*cell).cloned()).collect();
        for cell in &tick.removed {
            self.cells.remove(&(cell.x, cell.y, cell.z));
        }
        for cell in &tick.assignments {
            match &cell.tile_id {
                Some(tile) => self.cells.insert((cell.x, cell.y, cell.z), tile.clone()),
                None => self.cells.remove(&(cell.x, cell.y, cell.z)),
            };
        }
        for event in &tick.trace {
            self.ghost_push(event);
        }
        while self.trace.len() > TRACE_RING {
            self.ghost_pop();
        }
        self.done = tick.done;
        let mut lane = Grid3dFillLane { base: self.epoch + tick.base, revision: self.epoch + tick.revision, ..Default::default() };
        for (cell, old) in touched.into_iter().zip(before) {
            let new = self.painted_at(cell).cloned();
            match (old, new) {
                (None, Some(tile)) => {
                    self.painted += 1;
                    lane.changed.push((cell, tile));
                }
                (Some(old), Some(tile)) if old != tile => lane.changed.push((cell, tile)),
                (Some(_), None) => {
                    self.painted -= 1;
                    lane.removed.push(cell);
                }
                _ => {}
            }
        }
        lane.count = self.painted;
        self.lane = lane;
        self.run = tick.run;
        self.revision = tick.revision;
        self.contradiction = tick.contradiction;
        true
    }

    /// 🏁 The keyframe-shaped payload the fold stands for.
    pub fn as_payload(&self) -> Grid3dFillPayload {
        Grid3dFillPayload {
            source_revision: self.source_revision.clone(),
            assignments: self.cells.iter().map(|((x, y, z), tile)| Grid3dFillCell { x: *x, y: *y, z: *z, tile_id: Some(tile.clone()) }).collect(),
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

/// 📒 The job-side ledger behind the tick stream: the live decided cells, the cells touched since the last published tick (with the value that tick left them at) and the trace events not yet sent. Every operation is O(changed); `resync` is the one O(cells) re-read after a backtrack.
#[derive(Clone, Debug)]
pub struct Grid3dFillLedger {
    width: u32,
    height: u32,
    source_revision: Vec<u8>,
    tiles: Vec<String>,
    run: u64,
    interval: u32,
    revision: u64,
    since_key: u32,
    decided: BTreeMap<u32, u32>,
    touched: BTreeMap<u32, Option<u32>>,
    unsent: Vec<Grid3dFillTraceEvent>,
    ring: VecDeque<Grid3dFillTraceEvent>,
}

impl Grid3dFillLedger {
    pub fn new(width: u32, height: u32, source_revision: Vec<u8>, run: u64, interval: u32) -> Self {
        Self { width: width.max(1), height: height.max(1), source_revision, tiles: Vec::new(), run, interval, revision: 0, since_key: 0, decided: BTreeMap::new(), touched: BTreeMap::new(), unsent: Vec::new(), ring: VecDeque::new() }
    }

    pub fn decided(&self) -> &BTreeMap<u32, u32> {
        &self.decided
    }

    pub fn tiles_mut(&mut self) -> &mut Vec<String> {
        &mut self.tiles
    }

    fn cell(&self, node: u32) -> (u32, u32, u32) {
        let plane = self.width * self.height;
        let rest = node % plane;
        (rest % self.width, rest / self.width, node / plane)
    }

    fn tile_cell(&self, node: u32, pattern: u32) -> Grid3dFillCell {
        let (x, y, z) = self.cell(node);
        Grid3dFillCell { x, y, z, tile_id: self.tiles.get(pattern as usize).cloned() }
    }

    fn blank(&self, contradiction: bool, done: bool) -> Grid3dFillPayload {
        Grid3dFillPayload { source_revision: self.source_revision.clone(), contradiction, done, ..Default::default() }
    }

    /// 👁️ Records one visible collapse (`discarded: false`) or discard of `node`; reports whether it named a known tile.
    pub fn flip(&mut self, node: u32, pattern: u32, discarded: bool) -> bool {
        let Some(tile_id) = self.tiles.get(pattern as usize).cloned() else {
            return false;
        };
        self.touched.entry(node).or_insert_with(|| self.decided.get(&node).copied());
        if discarded {
            self.decided.remove(&node);
        } else {
            self.decided.insert(node, pattern);
        }
        let (x, y, z) = self.cell(node);
        let event = Grid3dFillTraceEvent { x, y, z, tile_id, discarded };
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

    /// 🔁 Replaces the decided cells by a fresh scan of the child's singletons and marks every cell that differs as touched; returns how many it newly touched.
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

    /// 🧱 Stamps `payload` as the next keyframe: it is the new baseline, so nothing stays pending.
    pub fn stamp_key(&mut self, mut payload: Grid3dFillPayload) -> Grid3dFillPayload {
        self.revision += 1;
        payload.delta = false;
        payload.run = self.run;
        payload.revision = self.revision;
        payload.base = 0;
        payload.decided = payload.decided_count() as u32;
        payload.trace = self.ring.iter().cloned().collect();
        self.touched.clear();
        self.unsent.clear();
        self.since_key = 0;
        payload
    }

    /// 🎞️ The next live tick: a keyframe first, after `interval` deltas and when `done`; otherwise a delta of the touched cells that did not return to their published state.
    pub fn next_tick(&mut self, contradiction: bool, done: bool) -> Grid3dFillPayload {
        if done || self.revision == 0 || self.since_key >= self.interval {
            let assignments = self.decided.iter().map(|(node, pattern)| self.tile_cell(*node, *pattern)).collect();
            return self.stamp_key(Grid3dFillPayload { assignments, ..self.blank(contradiction, done) });
        }
        let mut payload = Grid3dFillPayload { delta: true, run: self.run, base: self.revision, revision: self.revision + 1, decided: self.decided.len() as u32, ..self.blank(contradiction, false) };
        for (node, old) in std::mem::take(&mut self.touched) {
            let current = self.decided.get(&node).copied();
            match (current, old) {
                (current, old) if current == old => {}
                (Some(pattern), _) => payload.assignments.push(self.tile_cell(node, pattern)),
                (None, _) => {
                    let (x, y, z) = self.cell(node);
                    payload.removed.push(Grid3dFillRemoved { x, y, z });
                }
            }
        }
        payload.trace = std::mem::take(&mut self.unsent);
        self.revision = payload.revision;
        self.since_key += 1;
        payload
    }
}

static FOLDS: Mutex<BTreeMap<(u32, u64), Grid3dFillFold>> = Mutex::new(BTreeMap::new());
static EPOCHS: AtomicU64 = AtomicU64::new(LANE_EPOCH_STEP);

/// 🧮 Ephemeral local-only store of each live run's fold: the job folds every tick it publishes (O(changed)), the preview reads it because the framework payload keeps only the latest tick. Never persisted, never shared; one run per app instance, dropped when the job closes.
pub struct Grid3dFillFolds;

impl Grid3dFillFolds {
    /// 📥 Folds one published tick of `id`'s run; a new run of the same instance evicts the previous one.
    pub fn publish(id: ToolRunId, tick: &Grid3dFillPayload) {
        let Ok(mut folds) = FOLDS.lock() else { return };
        folds.retain(|(instance, run), _| *instance != id.app_instance_id || *run == id.run);
        let fold = folds.entry((id.app_instance_id, id.run)).or_insert_with(|| Grid3dFillFold { epoch: EPOCHS.fetch_add(LANE_EPOCH_STEP, Ordering::Relaxed), ..Default::default() });
        fold.apply(tick);
    }

    /// 🔎 The fold of `id`'s run, when it still lives.
    pub fn get(id: ToolRunId) -> Option<Grid3dFillFold> {
        FOLDS.lock().ok()?.get(&(id.app_instance_id, id.run)).cloned()
    }

    /// 🗑️ Drops `id`'s fold.
    pub fn retire(id: ToolRunId) {
        if let Ok(mut folds) = FOLDS.lock() {
            folds.remove(&(id.app_instance_id, id.run));
        }
    }

    /// 🏁 A delta tick resolved into the fold its run holds; a keyframe resolves to itself and carries the lane only when the fold sits at that very tick.
    pub fn resolve(id: ToolRunId, tick: Grid3dFillPayload) -> Option<(Grid3dFillPayload, Option<Grid3dFillLane>)> {
        let fold = Self::get(id).filter(|fold| fold.run == tick.run && fold.revision >= tick.revision);
        if !tick.delta {
            let lane = fold.filter(|fold| fold.revision == tick.revision).map(|fold| fold.lane);
            return Some((tick, lane));
        }
        let fold = fold?;
        Some((fold.as_payload(), Some(fold.lane.clone())))
    }
}
//#endregion 🔖️Payload

//#region 🔖️Definition
/// 📋 Stitched into the editor manifest by `crate::editor::grid3d::create_grid3d_editor`.
pub fn definition(preview_window: &str) -> ToolDefinition {
    ToolDefinition { run: Some(run_definition(preview_window)), ..::semio_framework_async::poll::resolve_ready(ToolDefinition::new(TOOL_ID, LocalizedLabel::native("Fill", "Füllen"), "paint-bucket")) }
}

/// ▶️ Non-mutating collapse: pause/resume/step/abort are the framework panel's; each tick dirties the preview.
pub fn run_definition(preview_window: &str) -> ToolRunDefinition {
    ToolRunDefinition { receiving: semio_framework_tool_run::ToolRunReceivingLimits::REPORTS,
        mutating: false,
        rebase: ToolRunRebasePolicy::Restart,
        reconfigure: ToolRunReconfigurePolicy::Restart,
        unit: LocalizedLabel::native("steps", "Schritte"),
        stages: FillStage::ALL.iter().map(|stage| ToolRunStageDefinition { id: stage.id().into(), label: stage.label() }).collect(),
        counters: FillCounter::ALL.iter().map(|counter| ToolRunCounterDefinition { id: counter.id().into(), label: counter.label() }).collect(),
        reasons: FillReason::ALL.iter().map(|reason| ToolRunReasonDefinition { code: reason.code(), id: reason.id().into(), verdict: reason.verdict(), template: reason.template() }).collect(),
        trace: ToolRunTraceKind::None,
        run_job: JobKindId::new(RUN_JOB_KIND),
        revalidate_job: None,
        settings: ToolRunSettingsReads::default(),
        windows: vec![preview_window.into()],
        member: None,
    }
}


/// 🎬 `toolRunStart` effect that arms this fill tool.
pub fn start_effect() -> semio_framework::kernel::Effect {
    let args = semio_framework::dsl_value!({ TOOL_RUN_ARG_TOOL_ID: TOOL_ID });
    semio_framework::kernel::Effect::DispatchAction {
        req: semio_plugin::RequestId(semio_framework_job::allocate_operation_id().0),
        action: TOOL_RUN_START_ACTION_ID.into(),
        args: Some(args),
        delay_ms: 0,
    }
}
//#endregion 🔖️Definition

//#region 🏷️Stages
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FillStage {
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

impl FillStage {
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
            Self::InitializeDomains => LocalizedLabel::native("Initialize domains", "Domänen initialisieren"),
            Self::FindMinimumEntropySlot => LocalizedLabel::native("Find minimum entropy", "Minimale Entropie finden"),
            Self::ChooseCandidate => LocalizedLabel::native("Choose candidate", "Kandidat wählen"),
            Self::PropagateCompatibilityEdge => LocalizedLabel::native("Propagate compatibility", "Kompatibilität propagieren"),
            Self::DetectContradiction => LocalizedLabel::native("Detect contradiction", "Widerspruch erkennen"),
            Self::BacktrackTrailEntry => LocalizedLabel::native("Backtrack", "Zurückverfolgen"),
            Self::CommitSlot => LocalizedLabel::native("Commit slot", "Zelle festlegen"),
            Self::MaterializeCheckpoint => LocalizedLabel::native("Materialize checkpoint", "Checkpoint materialisieren"),
            Self::MaterializeCommit => LocalizedLabel::native("Materialize commit", "Ergebnis materialisieren"),
            Self::Complete => LocalizedLabel::native("Complete", "Abschließen"),
        }
    }

    pub fn of(stage: wfc::job::WfcStage) -> Self {
        match stage {
            wfc::job::WfcStage::InitializeDomains => Self::InitializeDomains,
            wfc::job::WfcStage::FindMinimumEntropySlot => Self::FindMinimumEntropySlot,
            wfc::job::WfcStage::ChooseCandidate => Self::ChooseCandidate,
            wfc::job::WfcStage::PropagateCompatibilityEdge => Self::PropagateCompatibilityEdge,
            wfc::job::WfcStage::DetectContradiction => Self::DetectContradiction,
            wfc::job::WfcStage::BacktrackTrailEntry => Self::BacktrackTrailEntry,
            wfc::job::WfcStage::CommitSlot => Self::CommitSlot,
            wfc::job::WfcStage::MaterializeCheckpoint => Self::MaterializeCheckpoint,
            wfc::job::WfcStage::MaterializeCommit => Self::MaterializeCommit,
            wfc::job::WfcStage::Complete => Self::Complete,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FillCounter {
    Observations,
    Decided,
    Backtracks,
}

impl FillCounter {
    pub const ALL: [Self; 3] = [Self::Observations, Self::Decided, Self::Backtracks];

    pub fn index(self) -> u16 {
        self as u16
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Observations => "observations",
            Self::Decided => "decided",
            Self::Backtracks => "backtracks",
        }
    }

    pub fn label(self) -> LocalizedLabel {
        match self {
            Self::Observations => LocalizedLabel::native("Observations", "Beobachtungen"),
            Self::Decided => LocalizedLabel::native("Decided", "Festgelegt"),
            Self::Backtracks => LocalizedLabel::native("Backtracks", "Rückschritte"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FillReason {
    Collapsed,
    Contradiction,
    Cancelled,
    Fault,
    BacktrackBudgetExhausted,
    AttemptsExhausted,
}

impl FillReason {
    pub const ALL: [Self; 6] = [Self::Collapsed, Self::Contradiction, Self::Cancelled, Self::Fault, Self::BacktrackBudgetExhausted, Self::AttemptsExhausted];

    /// 🧯️ The reason a typed engine failure is reported under — the engine's own `WfcFailureKind`, localized here.
    pub fn of(kind: wfc::job::WfcFailureKind) -> Self {
        match kind {
            wfc::job::WfcFailureKind::Unsatisfiable => Self::Contradiction,
            wfc::job::WfcFailureKind::BacktrackBudgetExhausted => Self::BacktrackBudgetExhausted,
            wfc::job::WfcFailureKind::AttemptsExhausted => Self::AttemptsExhausted,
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
            Self::BacktrackBudgetExhausted => "backtrack-budget-exhausted",
            Self::AttemptsExhausted => "attempts-exhausted",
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
            Self::Collapsed => LocalizedLabel::native("Collapsed with {0} decided cells", "Kollabiert mit {0} festgelegten Zellen"),
            Self::Contradiction => LocalizedLabel::native("Contradiction: the grid is unsatisfiable", "Widerspruch: das Raster ist unerfüllbar"),
            Self::Cancelled => LocalizedLabel::native("Cancelled", "Abgebrochen"),
            Self::Fault => LocalizedLabel::native("Fault: {0}", "Fehler: {0}"),
            Self::BacktrackBudgetExhausted => LocalizedLabel::native("Backtrack budget exhausted after {0} backtracks", "Rückschritt-Budget nach {0} Rückschritten aufgebraucht"),
            Self::AttemptsExhausted => LocalizedLabel::native("Gave up after {0} attempts", "Nach {0} Versuchen aufgegeben"),
        }
    }
}
//#endregion 🏷️Stages

//#region 🧵️Job
const MISSING_BUILDER: &str = "wfc-grid3d-fill-missing-builder";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PrepStage {
    Tiles,
    Rules,
    Model,
    Mask,
    Topology,
    Fixed,
    Solve,
}

/// 🚦️ What one bounded fill run decided before any outcome is lent.
enum FillRun {
    Yield,
    Cancelled,
    Staged,
}

/// 🏁️ The terminal verdict held back until its final tick has been delivered and closed.
enum FillSettled {
    Complete,
    Fault(Vec<u8>),
}

/// 🀄️ Interactive fill run: preparation and search advance within the caller’s turn budget.
pub struct Grid3dFillRunJob {
    identity: ToolRunIdentity,
    writer: ToolRunTickWriter,
    port:semio_plugin::ToolRunJobPort,
    snapshot: Arc<Grid3dSnapshot>,
    operation: Option<Operation>,
    prep: PrepStage,
    cursor: usize,
    tile_of: BTreeMap<String, usize>,
    tile_ids: Vec<String>,
    builder: Option<wfc::tiled::TiledModelBuilder>,
    relations: Vec<wfc::ids::RelationId>,
    model: Option<wfc::model::CompiledModel>,
    mask: Vec<bool>,
    masked_bits: Vec<u64>,
    open_cells: Vec<u32>,
    topology: Option<wfc::grid3d::Grid3dTopology>,
    fixed: Vec<(wfc::ids::NodeId, wfc::ids::PatternId)>,
    child: Option<wfc::job::WfcJob<wfc::grid3d::Grid3dTopology>>,
    stage: FillStage,
    observations: u64,
    backtracks: u64,
    last_payload: Grid3dFillPayload,
    ledger: Grid3dFillLedger,
    settled: Option<FillSettled>,
    publication: Option<Box<wfc::job::Publication>>,
    closing: bool,
    committed: bool,
}

impl Grid3dFillRunJob {
    pub fn new(identity: ToolRunIdentity, snapshot: Arc<Grid3dSnapshot>, port:semio_plugin::ToolRunJobPort) -> Self {
        let (masked_bits, open_cells) = Self::mask_index(&snapshot);
        let ledger = Grid3dFillLedger::new(snapshot.width, snapshot.height, identity.base_revision.to_vec(), identity.id.run.wrapping_shl(32) | u64::from(identity.generation), KEYFRAME_INTERVAL);
        Self {
            identity,
            writer: ToolRunTickWriter::new(identity),
            port,
            snapshot,
            operation: None,
            prep: PrepStage::Tiles,
            cursor: 0,
            tile_of: BTreeMap::new(),
            tile_ids: Vec::new(),
            builder: Some(wfc::tiled::TiledModelBuilder::new()),
            relations: Vec::new(),
            model: None,
            mask: Vec::new(),
            masked_bits,
            open_cells,
            topology: None,
            fixed: Vec::new(),
            child: None,
            stage: FillStage::InitializeDomains,
            observations: 0,
            backtracks: 0,
            last_payload: Grid3dFillPayload::default(),
            ledger,
            settled: None,
            publication: None,
            closing: false,
            committed: false,
        }
    }

    fn cell_count(snapshot: &Grid3dSnapshot) -> usize {
        (snapshot.width as usize).saturating_mul(snapshot.height as usize).saturating_mul(snapshot.depth as usize)
    }

    fn boundary(periodic: bool) -> wfc::grid2d::Boundary {
        if periodic {
            wfc::grid2d::Boundary::Wrap
        } else {
            wfc::grid2d::Boundary::Open
        }
    }

    fn xyz(snapshot: &Grid3dSnapshot, index: usize) -> (u32, u32, u32) {
        let width = snapshot.width as usize;
        let height = snapshot.height as usize;
        let plane = width * height;
        let z = index / plane;
        let rest = index % plane;
        ((rest % width) as u32, (rest / width) as u32, z as u32)
    }

    fn linear(snapshot: &Grid3dSnapshot, x: u32, y: u32, z: u32) -> usize {
        ((z as usize) * snapshot.height as usize + y as usize) * snapshot.width as usize + x as usize
    }

    /// 🧮️ The masked bitset and the ascending linear indices of every open cell, built once per run so no per-cell lookup scans the mask list.
    fn mask_index(snapshot: &Grid3dSnapshot) -> (Vec<u64>, Vec<u32>) {
        let cells = Self::cell_count(snapshot);
        let mut bits = vec![0u64; cells.div_ceil(64)];
        for cell in &snapshot.masked {
            if cell.x < snapshot.width && cell.y < snapshot.height && cell.z < snapshot.depth {
                let index = Self::linear(snapshot, cell.x, cell.y, cell.z);
                bits[index / 64] |= 1 << (index % 64);
            }
        }
        let open = (0..cells).filter(|index| bits[index / 64] & (1 << (index % 64)) == 0).map(|index| index as u32).collect();
        (bits, open)
    }

    fn is_masked_index(&self, index: usize) -> bool {
        self.masked_bits.get(index / 64).is_some_and(|word| word & (1 << (index % 64)) != 0)
    }

    fn is_masked(&self, x: u32, y: u32, z: u32) -> bool {
        x < self.snapshot.width && y < self.snapshot.height && z < self.snapshot.depth && self.is_masked_index(Self::linear(&self.snapshot, x, y, z))
    }

    fn empty_payload(&self, contradiction: bool, done: bool) -> Grid3dFillPayload {
        Grid3dFillPayload { source_revision: self.identity.base_revision.to_vec(), contradiction, done, ..Default::default() }
    }

    /// 🏁 Builds the finished payload from the child's dense assignment vector; only decided cells are listed.
    fn payload_from_commit(&self, commit: &wfc::job::WfcCommit, done: bool) -> Grid3dFillPayload {
        let mut assignments = Vec::new();
        for (index, pattern) in commit.assignment.iter().enumerate() {
            if self.is_masked_index(index) {
                continue;
            }
            let (x, y, z) = Self::xyz(&self.snapshot, index);
            if let Some(tile_id) = self.tile_ids.get(*pattern as usize).cloned() {
                assignments.push(Grid3dFillCell { x, y, z, tile_id: Some(tile_id) });
            }
        }
        Grid3dFillPayload { assignments, ..self.empty_payload(false, done) }
    }

    /// 🧮 Reference scan of the live singletons, the dense truth the incremental `decided` map must equal.
    pub fn singleton_map(&self) -> BTreeMap<u32, u32> {
        let Some(child) = self.child.as_ref() else {
            return BTreeMap::new();
        };
        let mut patterns = Vec::new();
        child.write_singleton_patterns(&mut patterns);
        self.open_cells.iter().filter_map(|index| patterns.get(*index as usize).copied().filter(|pattern| *pattern != u32::MAX && self.tile_ids.get(*pattern as usize).is_some()).map(|pattern| (*index, pattern))).collect()
    }

    fn resync(&mut self) -> usize {
        let next = self.singleton_map();
        self.ledger.resync(next)
    }

    fn tile_cell(&self, node: u32, pattern: u32) -> Grid3dFillCell {
        let (x, y, z) = Self::xyz(&self.snapshot, node as usize);
        Grid3dFillCell { x, y, z, tile_id: self.tile_ids.get(pattern as usize).cloned() }
    }

    fn stage_key(&mut self, payload: Grid3dFillPayload) {
        self.last_payload = self.ledger.stamp_key(payload);
    }

    fn stage_live(&mut self) {
        self.last_payload = self.ledger.next_tick(false, false);
    }

    fn note_visible_flip(&mut self, index: usize, pattern: u32, discarded: bool) -> bool {
        let (x, y, z) = Self::xyz(&self.snapshot, index);
        if z >= self.snapshot.depth || self.is_masked(x, y, z) {
            return false;
        }
        self.ledger.flip(index as u32, pattern, discarded)
    }

    /// 🧪️ The ledger's decided cells beside a fresh dense scan; a test-law hook, not part of the tool surface.
    #[doc(hidden)]
    pub fn decided_for_laws(&self) -> (BTreeMap<u32, u32>, BTreeMap<u32, u32>) {
        (self.ledger.decided().clone(), self.singleton_map())
    }

    fn drain_child(&mut self, context: &mut StepContext<'_>) -> FillRun {
        if self.child.is_none() {
            return self.fault("wfc-grid3d-fill-missing-child");
        }
        let cells = Self::cell_count(&self.snapshot);
        let mut flips = Vec::new();
        let mut fresh = 0usize;
        let mut solved = false;
        let mut unsatisfiable = false;
        loop {
            if context.is_cancelled() {
                return FillRun::Cancelled;
            }
            if context.fuel_exhausted() || context.deadline_exceeded() {
                break;
            }
            let Some(child) = self.child.as_mut() else {
                return self.fault("wfc-grid3d-fill-missing-child");
            };
            let pulse = child.advance_one();
            context.consume_fuel(1);
            child.drain_visible(&mut flips);
            for flip in flips.drain(..) {
                if (flip.node as usize) >= cells {
                    continue;
                }
                fresh += usize::from(self.note_visible_flip(flip.node as usize, flip.pattern, flip.discarded));
            }
            let Some(child) = self.child.as_ref() else {
                return self.fault("wfc-grid3d-fill-missing-child");
            };
            let (observations, _, backtracks) = child.metrics();
            self.observations = observations;
            if backtracks != self.backtracks {
                self.backtracks = backtracks;
                fresh += self.resync();
            }
            match pulse {
                wfc::job::SearchPulse::Solved => {
                    solved = true;
                    break;
                }
                wfc::job::SearchPulse::Unsatisfiable => {
                    unsatisfiable = true;
                    break;
                }
                wfc::job::SearchPulse::Collapsed { .. } | wfc::job::SearchPulse::Discarded { .. } | wfc::job::SearchPulse::Worked => {}
            }
            if fresh >= 48 {
                break;
            }
        }
        if solved {
            let commit = self.child.as_ref().and_then(|child| child.commit());
            if let Some(child) = self.child.as_mut() {
                child.begin_close();
            }
            let contradiction = commit.is_none();
            let payload = match commit {
                Some(commit) => self.payload_from_commit(&commit, true),
                None => self.empty_payload(true, true),
            };
            return self.finish_success(contradiction, Some(payload));
        }
        if unsatisfiable {
            let failure = self.child.as_ref().and_then(|child| child.failure());
            if let Some(child) = self.child.as_mut() {
                child.begin_close();
            }
            return match failure {
                Some(failure) if failure.kind != wfc::job::WfcFailureKind::Unsatisfiable => self.fail(failure),
                _ => self.finish_success(true, Some(self.empty_payload(true, true))),
            };
        }
        if fresh == 0 {
            return FillRun::Yield;
        }
        if let Some(child) = self.child.as_ref() {
            self.stage = FillStage::of(child.preview(0).stage);
        }
        self.stage_live();
        self.publish_tick(ToolRunState::Running, None, None)
    }

    fn publish_tick(&mut self, state: ToolRunState, reason: Option<(FillReason, &[ToolRunStepArg])>, settled: Option<FillSettled>) -> FillRun {
        if let Some((reason, args)) = reason {
            let _ = self.writer.step(ToolRunStepKind::Info, self.stage.index(), reason.code(), None, args);
        }
        let decided = self.last_payload.decided_count() as u64;
        self.writer.progress(ToolRunProgress {
            identity: self.identity,
            sequence: 0,
            state,
            stage: self.stage.index(),
            completed: decided,
            total: Some(self.open_cells.len() as u64),
            counters: vec![
                ToolRunCounter { counter: FillCounter::Observations.index(), value: self.observations },
                ToolRunCounter { counter: FillCounter::Decided.index(), value: decided },
                ToolRunCounter { counter: FillCounter::Backtracks.index(), value: self.backtracks },
            ],
            units_per_second: 0.0,
            conflicts: 0,
            steps: semio_framework_tool_run::ToolRunStepRing::new(),
        });
        self.writer.payload(self.last_payload.encode());
        match self.writer.finish().and_then(|tick| tick.encode().ok()) {
            Some(bytes) => {
                Grid3dFillFolds::publish(self.identity.id, &self.last_payload);
                self.publication = Some(wfc::job::Publication::new(wfc::job::PublicationKind::Preview, bytes, Vec::new()));
                self.settled = settled;
            }
            None => {
                self.settled = None;
                self.publication = Some(wfc::job::Publication::new(wfc::job::PublicationKind::Fault, Vec::new(), Vec::new()));
            }
        }
        FillRun::Staged
    }

    fn fault(&mut self, message: &str) -> FillRun {
        let _ = self.writer.step(ToolRunStepKind::Danger, self.stage.index(), FillReason::Fault.code(), None, &[]);
        let payload = self.empty_payload(false, true);
        self.stage_key(payload);
        self.publish_tick(ToolRunState::Faulted, Some((FillReason::Fault, &[])), Some(FillSettled::Fault(message.as_bytes().to_vec())))
    }

    /// 🧯️ Ends the run on a typed engine failure: the reason is the localized twin of `failure.kind`, the fault detail is the engine's stable `code()`.
    fn fail(&mut self, failure: wfc::job::WfcFailure) -> FillRun {
        let reason = FillReason::of(failure.kind);
        let spent = [ToolRunStepArg::Unsigned(if failure.kind == wfc::job::WfcFailureKind::AttemptsExhausted { u64::from(failure.attempts) } else { failure.backtracks })];
        let _ = self.writer.step(ToolRunStepKind::Danger, self.stage.index(), reason.code(), None, &spent[..]);
        let payload = self.empty_payload(false, true);
        self.stage_key(payload);
        self.publish_tick(ToolRunState::Faulted, Some((reason, &spent[..])), Some(FillSettled::Fault(failure.kind.code().as_bytes().to_vec())))
    }

    fn finish_success(&mut self, contradiction: bool, payload: Option<Grid3dFillPayload>) -> FillRun {
        let payload = payload.unwrap_or_else(|| {
            if contradiction || self.child.is_none() {
                self.empty_payload(true, true)
            } else {
                let assignments = self.singleton_map().into_iter().map(|(node, pattern)| self.tile_cell(node, pattern)).collect();
                Grid3dFillPayload { assignments, ..self.empty_payload(false, true) }
            }
        });
        self.stage_key(payload);
        let reason = if contradiction || self.last_payload.contradiction { FillReason::Contradiction } else { FillReason::Collapsed };
        let decided = ToolRunStepArg::Unsigned(self.last_payload.decided_count() as u64);
                self.stage = FillStage::Complete;
        let run=self.publish_tick(ToolRunState::Complete, Some((reason, &[decided])), Some(FillSettled::Complete));
        if !self.committed && matches!(self.settled,Some(FillSettled::Complete)) {
            let args=semio_framework::dsl_value!({"payloadJson":String::from_utf8(self.last_payload.encode()).unwrap_or_default()});
            self.port.dispatch(semio_framework::kernel::Effect::DispatchAction{req:semio_plugin::RequestId(semio_framework_job::allocate_operation_id().0),action:"commit-fill".into(),args:Some(args),delay_ms:0});
            self.committed=true;
        }
        run
    }

    /// 🔗 Binds the child `WfcJob` to the same operation and generation the framework drives this run with.
    fn bind_operation(&mut self, context: &StepContext<'_>) -> Operation {
        if let Some(operation) = self.operation {
            return operation;
        }
        let operation = Operation::new(context.operation(), semio_framework_job::RevisionId(0), context.generation(), self.snapshot.seed);
        self.operation = Some(operation);
        operation
    }

    fn advance_prep(&mut self, operation: Operation) -> Result<(), String> {
        match self.prep {
            PrepStage::Tiles => {
                if let Some(tile) = self.snapshot.tiles.get(self.cursor) {
                    let weight = if tile.weight.is_finite() && tile.weight > 0.0 { tile.weight } else { 1.0 };
                    let builder = self.builder.as_mut().ok_or(MISSING_BUILDER)?;
                    let _id = builder.tile(weight);
                    self.tile_of.insert(tile.id.clone(), self.cursor);
                    self.tile_ids.push(tile.id.clone());
                    self.ledger.tiles_mut().push(tile.id.clone());
                    self.cursor += 1;
                } else if self.snapshot.tiles.is_empty() {
                    self.prep = PrepStage::Solve;
                } else {
                    let builder = self.builder.as_mut().ok_or(MISSING_BUILDER)?;
                    self.relations = wfc::grid3d::declare_stencil_relations_3d_tiled(builder, &wfc::grid3d::Stencil3d::Face6).map_err(|error| format!("{error:?}"))?;
                    self.cursor = 0;
                    self.prep = PrepStage::Rules;
                }
            }
            PrepStage::Rules => {
                if let Some(rule) = self.snapshot.rules.get(self.cursor) {
                    if let (Some(&a), Some(&b)) = (self.tile_of.get(&rule.tile_a_id), self.tile_of.get(&rule.tile_b_id)) {
                        let builder = self.builder.as_mut().ok_or(MISSING_BUILDER)?;
                        let forward = self.relations[rule.direction.stencil_index()];
                        let backward = self.relations[rule.direction.opposite().stencil_index()];
                        let (a, b) = (wfc::ids::TileId::from_index(a), wfc::ids::TileId::from_index(b));
                        if rule.allowed {
                            builder.allow(forward, a, b);
                            builder.allow(backward, b, a);
                        } else {
                            builder.deny(forward, a, b);
                            builder.deny(backward, b, a);
                        }
                    }
                    self.cursor += 1;
                } else {
                    self.prep = PrepStage::Model;
                }
            }
            PrepStage::Model => {
                let builder = self.builder.take().ok_or(MISSING_BUILDER)?;
                self.model = Some(builder.compile().map_err(|error| format!("{error:?}"))?);
                self.mask = vec![true; Self::cell_count(&self.snapshot)];
                self.cursor = 0;
                self.prep = PrepStage::Mask;
            }
            PrepStage::Mask => {
                if let Some(cell) = self.snapshot.masked.get(self.cursor) {
                    if cell.x < self.snapshot.width && cell.y < self.snapshot.height && cell.z < self.snapshot.depth {
                        let index = (cell.z as usize) * (self.snapshot.width as usize) * (self.snapshot.height as usize) + (cell.y as usize) * (self.snapshot.width as usize) + cell.x as usize;
                        self.mask[index] = false;
                    }
                    self.cursor += 1;
                } else {
                    self.cursor = 0;
                    self.prep = PrepStage::Topology;
                }
            }
            PrepStage::Topology => {
                let mask = (!self.snapshot.masked.is_empty()).then(|| std::mem::take(&mut self.mask));
                self.topology = Some(
                    wfc::grid3d::Grid3dTopology::new(
                        self.snapshot.width as usize,
                        self.snapshot.height as usize,
                        self.snapshot.depth as usize,
                        &wfc::grid3d::Stencil3d::Face6,
                        self.relations.clone(),
                        Self::boundary(self.snapshot.periodic_x),
                        Self::boundary(self.snapshot.periodic_y),
                        Self::boundary(self.snapshot.periodic_z),
                        mask,
                    )
                    .map_err(|error| format!("{error:?}"))?,
                );
                self.cursor = 0;
                self.prep = PrepStage::Fixed;
            }
            PrepStage::Fixed => {
                if let Some(cell) = self.snapshot.pinned.get(self.cursor) {
                    if let (Some(topology), Some(&tile)) = (self.topology.as_ref(), self.tile_of.get(&cell.tile_id)) {
                        if let Some(node) = topology.node_at(cell.x as usize, cell.y as usize, cell.z as usize) {
                            self.fixed.push((node, wfc::ids::PatternId::from_index(tile)));
                        }
                    }
                    self.cursor += 1;
                } else {
                    let model = self.model.take().ok_or("wfc-grid3d-fill-missing-model")?;
                    let topology = self.topology.take().ok_or("wfc-grid3d-fill-missing-topology")?;
                    let fixed = std::mem::take(&mut self.fixed);
                    self.child = Some(wfc::job::WfcJob::new(operation, model, topology, self.snapshot.solver.job_config(), None, fixed));
                    self.resync();
                    self.prep = PrepStage::Solve;
                }
            }
            PrepStage::Solve => {}
        }
        Ok(())
    }
}

impl Grid3dFillRunJob {
    /// ⏭️ Stages the initial preview, then spends admitted turns on preparation and search.
    fn run(&mut self, context: &mut StepContext<'_>) -> FillRun {
        if self.snapshot.tiles.is_empty() || self.snapshot.width == 0 || self.snapshot.height == 0 || self.snapshot.depth == 0 {
            return self.finish_success(true, None);
        }
        if let Some(code) = self.snapshot.solver.refusal() {
            return self.fault(code);
        }
        let starting = self.operation.is_none();
        let operation = self.bind_operation(context);
        if starting {
            let payload = self.empty_payload(false, false);
            self.stage_key(payload);
            context.consume_fuel(1);
            return self.publish_tick(ToolRunState::Running, None, None);
        }
        while self.prep != PrepStage::Solve {
            if context.is_cancelled() {
                return FillRun::Cancelled;
            }
            if context.should_yield() {
                return FillRun::Yield;
            }
            context.consume_fuel(1);
            if let Err(error) = self.advance_prep(operation) {
                return self.fault(&error);
            }
        }
        self.drain_child(context)
    }

    /// 🤝️ Closes the lent tick turn by turn from the next step's own wallet.
    fn retire_delivered<'a>(&'a mut self, context: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, semio_framework_job::OriginalTurnFailure> {
        wfc::job::close_publication_step(&mut self.publication,context)?;
        Ok(None)
    }

    /// 📏️ Quotes the next close turn: the staged publication, the held verdict, then the child's own frontier.
    fn close_demands(&self) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        if self.publication.is_some() {
            return wfc::job::publication_retirement_demands(&self.publication);
        }
        if let Some(FillSettled::Fault(message)) = self.settled.as_ref() {
            return Ok(semio_framework_value::RetirementDemand { release_bytes: message.capacity(), depth: 1, ..Default::default() });
        }
        if self.settled.is_some() {
            return Ok(semio_framework_value::RetirementDemand { depth: 1, ..Default::default() });
        }
        if let Some(child) = self.child.as_ref() {
            return Ok(semio_framework_value::RetirementDemand { copy_bytes: child.next_close_copy_byte_demand()?, capacity_bytes: child.next_close_capacity_byte_demand(0)?, release_bytes: child.next_close_release_byte_demand()?, depth: child.next_close_depth_demand()?.saturating_add(1) });
        }
        Ok(semio_framework_value::RetirementDemand::default())
    }
}

impl Grid3dFillRunJob {
    /// 🪜️ The step body; its value refusals are lifted into the original failure at the trait boundary.
    fn step_value<'a>(&'a mut self, context: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, semio_framework_job::OriginalTurnFailure> {
        if self.publication.as_ref().is_some_and(|publication| publication.needs_retirement()) {
            return self.retire_delivered(context);
        }
        if self.closing || context.is_cancelled() {
            let _ = self.writer.step(ToolRunStepKind::Warning, self.stage.index(), FillReason::Cancelled.code(), None, &[]);
            return JobOutcomeBorrow::admit_cancelled(context).map_err(Into::into);
        }
        if self.publication.is_none() {
            match self.settled.take() {
                Some(FillSettled::Complete) => {
                    let result = JobOutcomeBorrow::admit_complete(context, None, None)?;
                    if result.is_none() {
                        self.settled = Some(FillSettled::Complete);
                    }
                    return Ok(result);
                }
                Some(FillSettled::Fault(message)) => {
                    self.publication = Some(wfc::job::Publication::new(wfc::job::PublicationKind::Fault, message, Vec::new()));
                }
                None => {}
            }
        }
        if self.publication.is_some() {
            let Some(publication) = self.publication.as_mut() else {
                return Ok(None);
            };
            return publication.poll(context);
        }
        match self.run(context) {
            FillRun::Yield | FillRun::Staged => Ok(None),
            FillRun::Cancelled => JobOutcomeBorrow::admit_cancelled(context).map_err(Into::into),
        }
    }
}

impl InteractiveJob for Grid3dFillRunJob {
    fn step<'a>(&'a mut self,context:&mut StepContext<'_>,_return_claim:&mut semio_framework_job::OriginalJobReturnClaim<'_>)->semio_framework_job::InteractiveJobStep<'a>{semio_framework_job::InteractiveJobStep::from_callback(self.step_value(context))}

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
        if let Some(child) = self.child.as_mut() {
            InteractiveJob::begin_close(child);
        }
    }

    fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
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
                let step=wfc::job::close_publication_step(&mut self.publication,cx)?;
                return Ok(match step {InteractiveJobCloseStep::Complete {progress}=>InteractiveJobCloseStep::Pending {progress},step=>step});
            }
            if self.settled.is_some() {
                return semio_framework_job::close_original_granted_step(cx,|_|{let released_bytes=match self.settled.take() {Some(FillSettled::Fault(message))=>message.capacity(),Some(FillSettled::Complete)|None=>0};semio_framework_value::RetainedWorkOutcome::<InteractiveJobCloseStep,semio_framework_value::ValueError> {result:Ok(InteractiveJobCloseStep::Pending {progress:RetainedCloneProgress {copied_items:1,released_bytes,..Default::default()}}),work:1}});
            }
            if self.child.as_ref().is_some_and(InteractiveJob::terminal_is_empty) {
                return semio_framework_job::close_original_granted_step(cx,|_|{self.child=None;Grid3dFillFolds::retire(self.identity.id);semio_framework_value::RetainedWorkOutcome::<InteractiveJobCloseStep,semio_framework_value::ValueError> {result:Ok(InteractiveJobCloseStep::Pending {progress:RetainedCloneProgress {copied_items:1,..Default::default()}}),work:1}});
            }
            if let Some(child) = self.child.as_mut() {
                let child_grant = RetainedCloneGrant { maximum_depth: grant.maximum_depth.saturating_sub(1), ..grant };
                let step = cx.with_retained_loan(child_grant, |same| InteractiveJob::close_step(child, same))?;
                return Ok(match step {
                    InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress },
                    step => step,
                });
            }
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
        self.settled.is_none() && self.publication.is_none() && self.child.is_none()
    }
}

/// 🏭 Builds the fill run job for the framework ledger.
pub fn build_run_job<A: semio_plugin::ArtifactApp<Snapshot = Grid3dSnapshot>>(request: ToolRunJobRequest<'_, A>) -> Result<Option<ToolRunJob>, Fault> {
    if request.tool_id != TOOL_ID || request.purpose != ToolRunJobPurpose::Run {
        return Ok(None);
    }
    Ok(Some(Box::new(Grid3dFillRunJob::new(request.identity, request.snapshot, request.port.clone()))))
}
//#endregion 🧵️Job

//#region 🧪️Tests

//#endregion 🧪️Tests

#[cfg(test)]
mod publication_laws {
    use super::*;
    #[test]
    fn an_oversized_terminal_tick_never_dispatches_a_completed_result() {
        let identity=ToolRunIdentity::new(semio_framework_tool_run::ToolRunId{app_instance_id:1,run:1},[7;32]);
        let port=semio_plugin::ToolRunJobPort::default();
        let mut job=Grid3dFillRunJob::new(identity,Arc::new(crate::examples::blocks::snapshot()),port.clone());
        let payload=Grid3dFillPayload{source_revision:vec![7;32],assignments:vec![Grid3dFillCell{x:0,y:0,z:0,tile_id:Some("x".repeat(semio_framework_tool_run::TOOL_RUN_TICK_BYTES_MAX))}],done:true,..Default::default()};
        job.finish_success(false,Some(payload));
        assert!(!port.has_effects());
        assert!(!job.committed);
        let mut driver=semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(semio_framework_job::allocate_operation_id(),semio_framework_job::Generation(1));
        driver.close(&mut job);
    }
}
