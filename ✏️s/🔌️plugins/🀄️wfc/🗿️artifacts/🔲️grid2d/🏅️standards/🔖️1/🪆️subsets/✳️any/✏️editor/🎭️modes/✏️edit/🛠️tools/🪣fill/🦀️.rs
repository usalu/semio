//! 🪣 Edit-mode tool — Fill: the interactive collapse of `s.wfc.grid2d`. A non-mutating framework
//! tool run (`mutating: false`, `ToolRunTraceKind::None`) whose every step advances one preparation
//! unit or one `WfcJob::step`, publishes a partial-assignment payload the preview pane paints, and
//! on completion dispatches `commit-fill` so `the app transient state` receives the finished
//! cache. Abort never writes that cache.

use crate::editor::grid2d::modes::edit::windows::preview;
use crate::schema::inferences::{Grid2dInferenceCommit};


use crate::schema::snapshot::{Grid2dSnapshot, WfcDirection2d};
use semio_framework_job::{InteractiveJob, InteractiveJobCloseStep, JobOutcomeBorrow, JobOutcomeDescriptor, JobOutcomeKind, JobOutcomeView, Operation, RetainedCloneGrant, RetainedCloneProgress, StepContext};
use semio_ui_locale::LocalizedLabel;
use semio_plugin::ToolDefinition;
use semio_plugin::ToolRunJobPort;
use semio_framework_tool_run::{
    JobKindId, ToolRunCounter, ToolRunCounterDefinition, ToolRunDefinition, ToolRunIdentity, ToolRunProgress, ToolRunRebasePolicy, ToolRunReasonDefinition, ToolRunReconfigurePolicy, ToolRunSettingsReads,
    ToolRunStageDefinition, ToolRunState, ToolRunId, ToolRunStepArg, ToolRunStepKind, ToolRunTickWriter, ToolRunTraceKind, ToolRunVerdict, TOOL_RUN_ARG_TOOL_ID, TOOL_RUN_ARG_WINDOW_ID, TOOL_RUN_START_ACTION_ID,
};
use semio_s_plugin_wfc_engine as wfc;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet, VecDeque};
use std::sync::{Arc, Mutex};

//#region 🔖️Constants
pub const TOOL_ID: &str = "fill";
pub const RUN_JOB_KIND: &str = "s.wfc.grid2d.fill.run";
pub const COMMIT_FILL_ACTION_ID: &str = "commit-fill";
/// 🔑 Published ticks between two keyframes; every other tick carries only what changed since the previous one.
pub const KEYFRAME_INTERVAL: u32 = 64;
/// 🧵 Trace events the job and the consumer fold keep.
pub const TRACE_RING: usize = 512;
pub const PAYLOAD_SCHEMA: &str = include_str!("🧬️schema/🔣️.json");
/// 📏️ The fault code a solve too large for one tick or commit publishes; the editor maps it to a localized notice.
pub const TOOL_TOO_LARGE_FAULT: &str = "wfc.grid2d.solve.too-large";
//#endregion 🔖️Constants

//#region 🔖️Payload
/// 🧩 One collapse or discard the preview keeps on screen after the search moves on.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub struct Grid2dFillTraceEvent {
    pub x: u32,
    pub y: u32,
    pub tile_id: String,
    pub discarded: bool,
}

/// 🕳️ One cell a delta tick reopened.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub struct Grid2dFillRemoved {
    pub x: u32,
    pub y: u32,
}

/// 🧩 One cell in a fill tick: `tile_id` is absent while the cell is still open.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub struct Grid2dFillCell {
    pub x: u32,
    pub y: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub tile_id: Option<String>,
}

/// 📦 The preview payload every fill tick publishes. A keyframe (`delta: false`) lists every decided cell in `assignments` and the whole trace ring; a delta lists only the cells decided or reopened since the previous tick (`base`) and the trace events since then. `run` names the run generation, `revision` numbers its ticks from 1.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub struct Grid2dFillPayload {
    pub assignments: Vec<Grid2dFillCell>,
    pub contradiction: bool,
    pub done: bool,
    #[serde(default)]
    #[value(default)]
    pub trace: Vec<Grid2dFillTraceEvent>,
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
    pub removed: Vec<Grid2dFillRemoved>,
    #[serde(default)]
    #[value(default)]
    pub decided: u32,
}

/// 🔗️ A completed solve bound to the canonical document revision it read.
#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue)]
#[value(rename_all = "camelCase")]
pub struct Grid2dCachedSolve {
    pub source_revision: Vec<u8>,
    pub commit: Grid2dInferenceCommit,
}

impl Grid2dFillPayload {
    /// 🔢 How many cells already carry a tile; a delta states the running total in `decided`.
    pub fn decided_count(&self) -> usize {
        if self.delta {
            return self.decided as usize;
        }
        self.assignments.iter().filter(|cell| cell.tile_id.is_some()).count()
    }

    /// 🏁 The finished cache shape the preview pane already paints from `solve_json`.
    pub fn as_commit(&self) -> Grid2dInferenceCommit {
        Grid2dInferenceCommit {
            assignments: self.assignments.iter().filter_map(|cell| cell.tile_id.as_ref().map(|tile| (cell.x, cell.y, tile.clone()))).collect(),
            contradiction: self.contradiction,
            entropy: Vec::new(),
        }
    }

    pub fn encode(&self) -> Vec<u8> {
        serde_json::to_vec(self).unwrap_or_default()
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {
        serde_json::from_slice(bytes).ok()
    }
}

/// 🧮 The consumer-side fold of a run's ticks: a keyframe replaces it, a delta whose `base` is the held `revision` extends it, anything else is ignored until the next keyframe.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Grid2dFillFold {
    pub run: u64,
    pub revision: u64,
    pub cells: BTreeMap<(u32, u32), String>,
    pub trace: VecDeque<Grid2dFillTraceEvent>,
    pub contradiction: bool,
    pub done: bool,
}

impl Grid2dFillFold {
    /// 🧩 Folds one tick; reports whether it was admitted.
    pub fn apply(&mut self, tick: &Grid2dFillPayload) -> bool {
        if !tick.delta {
            self.cells = tick.assignments.iter().filter_map(|cell| cell.tile_id.clone().map(|tile| ((cell.x, cell.y), tile))).collect();
            self.trace = tick.trace.iter().cloned().collect();
        } else {
            if self.revision == 0 || tick.run != self.run || tick.base != self.revision {
                return false;
            }
            for cell in &tick.removed {
                self.cells.remove(&(cell.x, cell.y));
            }
            for cell in &tick.assignments {
                match &cell.tile_id {
                    Some(tile) => self.cells.insert((cell.x, cell.y), tile.clone()),
                    None => self.cells.remove(&(cell.x, cell.y)),
                };
            }
            self.trace.extend(tick.trace.iter().cloned());
            while self.trace.len() > TRACE_RING {
                self.trace.pop_front();
            }
        }
        self.run = tick.run;
        self.revision = tick.revision;
        self.contradiction = tick.contradiction;
        self.done = tick.done;
        true
    }

    /// 📜 Folds a newline-separated tick log, skipping what does not parse or chain.
    pub fn from_log(log: &str) -> Self {
        let mut fold = Self::default();
        for tick in log.lines().filter_map(|line| Grid2dFillPayload::decode(line.as_bytes())) {
            fold.apply(&tick);
        }
        fold
    }

    /// 🏁 The keyframe-shaped payload the fold stands for.
    pub fn as_payload(&self) -> Grid2dFillPayload {
        Grid2dFillPayload {
            assignments: self.cells.iter().map(|((x, y), tile)| Grid2dFillCell { x: *x, y: *y, tile_id: Some(tile.clone()) }).collect(),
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
pub struct Grid2dFillLedger {
    width: u32,
    tiles: Vec<String>,
    run: u64,
    interval: u32,
    revision: u64,
    since_key: u32,
    decided: BTreeMap<u32, u32>,
    touched: BTreeMap<u32, Option<u32>>,
    unsent: Vec<Grid2dFillTraceEvent>,
    ring: VecDeque<Grid2dFillTraceEvent>,
}

impl Grid2dFillLedger {
    pub fn new(width: u32, tiles: Vec<String>, run: u64, interval: u32) -> Self {
        Self { width: width.max(1), tiles, run, interval, revision: 0, since_key: 0, decided: BTreeMap::new(), touched: BTreeMap::new(), unsent: Vec::new(), ring: VecDeque::new() }
    }

    pub fn decided(&self) -> &BTreeMap<u32, u32> {
        &self.decided
    }

    pub fn tiles_mut(&mut self) -> &mut Vec<String> {
        &mut self.tiles
    }

    fn cell(&self, node: u32) -> (u32, u32) {
        (node % self.width, node / self.width)
    }

    fn tile_cell(&self, node: u32, pattern: Option<u32>) -> Grid2dFillCell {
        let (x, y) = self.cell(node);
        Grid2dFillCell { x, y, tile_id: pattern.and_then(|pattern| self.tiles.get(pattern as usize).cloned()) }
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
        let (x, y) = self.cell(node);
        let event = Grid2dFillTraceEvent { x, y, tile_id, discarded };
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
    pub fn stamp_key(&mut self, mut payload: Grid2dFillPayload) -> Grid2dFillPayload {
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
    pub fn next_tick(&mut self, contradiction: bool, done: bool) -> Grid2dFillPayload {
        if done || self.revision == 0 || self.since_key >= self.interval {
            let assignments = self.decided.iter().map(|(node, pattern)| self.tile_cell(*node, Some(*pattern))).collect();
            return self.stamp_key(Grid2dFillPayload { assignments, contradiction, done, ..Default::default() });
        }
        let mut payload = Grid2dFillPayload { contradiction, delta: true, run: self.run, base: self.revision, revision: self.revision + 1, decided: self.decided.len() as u32, ..Default::default() };
        for (node, old) in std::mem::take(&mut self.touched) {
            let current = self.decided.get(&node).copied();
            match (current, old) {
                (current, old) if current == old => {}
                (Some(pattern), _) => payload.assignments.push(self.tile_cell(node, Some(pattern))),
                (None, _) => {
                    let (x, y) = self.cell(node);
                    payload.removed.push(Grid2dFillRemoved { x, y });
                }
            }
        }
        payload.trace = std::mem::take(&mut self.unsent);
        self.revision = payload.revision;
        self.since_key += 1;
        payload
    }
}

static FOLDS: Mutex<BTreeMap<(u32, u64), Grid2dFillFold>> = Mutex::new(BTreeMap::new());

/// 🧮 Ephemeral local-only store of each live run's fold: the job folds every tick it publishes (O(changed)), the preview reads it because the framework payload keeps only the latest tick. Never persisted, never shared; one run per app instance, dropped when the job closes.
pub struct Grid2dFillFolds;

impl Grid2dFillFolds {
    /// 📥 Folds one published tick of `id`'s run; a new run of the same instance evicts the previous one.
    pub fn publish(id: ToolRunId, tick: &Grid2dFillPayload) {
        let Ok(mut folds) = FOLDS.lock() else { return };
        folds.retain(|(instance, run), _| *instance != id.app_instance_id || *run == id.run);
        folds.entry((id.app_instance_id, id.run)).or_default().apply(tick);
    }

    /// 🔎 The fold of `id`'s run, when it still lives.
    pub fn get(id: ToolRunId) -> Option<Grid2dFillFold> {
        FOLDS.lock().ok()?.get(&(id.app_instance_id, id.run)).cloned()
    }

    /// 🗑️ Drops `id`'s fold.
    pub fn retire(id: ToolRunId) {
        if let Ok(mut folds) = FOLDS.lock() {
            folds.remove(&(id.app_instance_id, id.run));
        }
    }

    /// 🏁 A delta tick resolved into the keyframe-shaped payload its run's fold stands for; a keyframe is its own resolution.
    pub fn resolve(id: ToolRunId, tick: Grid2dFillPayload) -> Option<Grid2dFillPayload> {
        if !tick.delta {
            return Some(tick);
        }
        Self::get(id).filter(|fold| fold.run == tick.run && fold.revision >= tick.revision).map(|fold| fold.as_payload())
    }
}
//#endregion 🔖️Payload

//#region 🔖️Definition
/// 📋 Stitched into the editor manifest by `crate::editor::grid2d::create_grid2d_editor`.
pub fn definition() -> ToolDefinition {
    ToolDefinition {
        run: Some(run_definition()),
        ..::semio_framework_async::poll::resolve_ready(ToolDefinition::new(TOOL_ID, LocalizedLabel::native("Fill", "Füllen"), "paint-bucket"))
    }
}

/// ▶️ Non-mutating collapse: pause/resume/step/abort are the framework panel's; each tick dirties the preview.
pub fn run_definition() -> ToolRunDefinition {
    ToolRunDefinition { receiving: semio_framework_tool_run::ToolRunReceivingLimits::REPORTS,
        mutating: false,
        rebase: ToolRunRebasePolicy::Restart,
        reconfigure: ToolRunReconfigurePolicy::Restart,
        unit: LocalizedLabel::native("steps", "Schritte"),
        stages: FillStage::ALL
            .iter()
            .map(|stage| ToolRunStageDefinition { id: stage.id().into(), label: stage.label() })
            .collect(),
        counters: FillCounter::ALL
            .iter()
            .map(|counter| ToolRunCounterDefinition { id: counter.id().into(), label: counter.label() })
            .collect(),
        reasons: FillReason::ALL
            .iter()
            .map(|reason| ToolRunReasonDefinition { code: reason.code(), id: reason.id().into(), verdict: reason.verdict(), template: reason.template() })
            .collect(),
        trace: ToolRunTraceKind::None,
        run_job: JobKindId::new(RUN_JOB_KIND),
        revalidate_job: None,
        settings: ToolRunSettingsReads::default(),
        windows: vec![preview::WINDOW_KIND_ID.into()],
        member: None,
    }
}


/// 🎬 `toolRunStart` effect that arms this fill tool.
pub fn start_effect(window_id: &str) -> semio_framework::kernel::Effect {
    let args = semio_framework::dsl_value!({ TOOL_RUN_ARG_TOOL_ID: TOOL_ID,  });
    semio_framework::kernel::Effect::DispatchAction {
        req: semio_plugin::RequestId(semio_framework_job::allocate_operation_id().0),
        action: TOOL_RUN_START_ACTION_ID.into(),
        args: Some(args),
        delay_ms: 0,
    }
}

/// 💾 `commit-fill` effect that lands the finished cache in `solve_json`.
pub fn commit_effect(commit: Grid2dInferenceCommit, source_revision: [u8; 32]) -> semio_framework::kernel::Effect {
    let cache = Grid2dCachedSolve { source_revision: source_revision.to_vec(), commit };
    let args = semio_framework::dsl_value!({ "solveJson": semio_framework_pack_json::to_json_string(&cache) });
    semio_framework::kernel::Effect::DispatchAction {
        req: semio_plugin::RequestId(semio_framework_job::allocate_operation_id().0),
        action: COMMIT_FILL_ACTION_ID.into(),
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
    BacktrackBudgetExhausted,
    AttemptsExhausted,
    Cancelled,
    Fault,
}

impl FillReason {
    pub const ALL: [Self; 6] = [Self::Collapsed, Self::Contradiction, Self::BacktrackBudgetExhausted, Self::AttemptsExhausted, Self::Cancelled, Self::Fault];

    pub fn code(self) -> u16 {
        self as u16
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Collapsed => "collapsed",
            Self::Contradiction => "contradiction",
            Self::BacktrackBudgetExhausted => "backtrack-budget-exhausted",
            Self::AttemptsExhausted => "attempts-exhausted",
            Self::Cancelled => "cancelled",
            Self::Fault => "fault",
        }
    }

    pub fn verdict(self) -> ToolRunVerdict {
        match self {
            Self::Collapsed | Self::Contradiction => ToolRunVerdict::Success,
            Self::BacktrackBudgetExhausted | Self::AttemptsExhausted | Self::Cancelled => ToolRunVerdict::Warning,
            Self::Fault => ToolRunVerdict::Danger,
        }
    }

    pub fn template(self) -> LocalizedLabel {
        match self {
            Self::Collapsed => LocalizedLabel::native("Collapsed with {0} decided cells", "Kollabiert mit {0} festgelegten Zellen"),
            Self::Contradiction => LocalizedLabel::native("Contradiction: the grid is unsatisfiable", "Widerspruch: das Raster ist unerfüllbar"),
            Self::BacktrackBudgetExhausted => LocalizedLabel::native("Gave up: the backtrack budget is spent", "Aufgegeben: das Rückschritt-Budget ist aufgebraucht"),
            Self::AttemptsExhausted => LocalizedLabel::native("Gave up: every attempt failed", "Aufgegeben: alle Versuche sind fehlgeschlagen"),
            Self::Cancelled => LocalizedLabel::native("Cancelled", "Abgebrochen"),
            Self::Fault => LocalizedLabel::native("Fault: {0}", "Fehler: {0}"),
        }
    }
}
//#endregion 🏷️Stages

//#region 🧵️Job
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PrepStage {
    Tiles,
    Rules,
    Model,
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

/// 🀄️ Interactive fill run: one preparation unit or one `WfcJob::step` per framework step.
pub struct Grid2dFillRunJob {
    identity: ToolRunIdentity,
    window_id: String,
    writer: ToolRunTickWriter,
    port: ToolRunJobPort,
    snapshot: Arc<Grid2dSnapshot>,
    masked: HashSet<(u32, u32)>,
    operation: Option<Operation>,
    prep: PrepStage,
    cursor: usize,
    tile_of: BTreeMap<String, usize>,
    tile_ids: Vec<String>,
    builder: Option<wfc::tiled::TiledModelBuilder>,
    tiles: Vec<wfc::ids::TileId>,
    relations: Vec<wfc::ids::RelationId>,
    model: Option<wfc::model::CompiledModel>,
    topology: Option<wfc::grid2d::Grid2dTopology>,
    fixed: Vec<(wfc::ids::NodeId, wfc::ids::PatternId)>,
    child: Option<wfc::job::WfcJob<wfc::grid2d::Grid2dTopology>>,
    stage: FillStage,
    observations: u64,
    backtracks: u64,
    last_payload: Grid2dFillPayload,
    total_cells: u64,
    ledger: Grid2dFillLedger,
    pending_tick: bool,
    pending_finish: Option<(bool, Grid2dFillPayload)>,
    settled: Option<FillSettled>,
    publication: Option<Box<wfc::job::Publication>>,
    closing: bool,
    committed: bool,
    failure: Option<wfc::job::WfcFailureKind>,
}

impl Grid2dFillRunJob {
    pub fn new(identity: ToolRunIdentity, window_id: &str, snapshot: Arc<Grid2dSnapshot>, port: ToolRunJobPort) -> Self {
        let masked: HashSet<(u32, u32)> = snapshot.masked.iter().map(|cell| (cell.x, cell.y)).filter(|&(x, y)| x < snapshot.width && y < snapshot.height).collect();
        let total_cells = (snapshot.width as u64 * snapshot.height as u64).saturating_sub(masked.len() as u64);
        let ledger = Grid2dFillLedger::new(snapshot.width, Vec::new(), identity.id.run.wrapping_shl(32) | u64::from(identity.generation), KEYFRAME_INTERVAL);
        Self {
            identity,
            window_id: window_id.into(),
            writer: ToolRunTickWriter::new(identity),
            port,
            masked: snapshot.masked.iter().map(|cell| (cell.x, cell.y)).collect(),
            snapshot,
            operation: None,
            prep: PrepStage::Tiles,
            cursor: 0,
            tile_of: BTreeMap::new(),
            tile_ids: Vec::new(),
            builder: Some(wfc::tiled::TiledModelBuilder::new()),
            tiles: Vec::new(),
            relations: Vec::new(),
            model: None,
            topology: None,
            fixed: Vec::new(),
            child: None,
            stage: FillStage::InitializeDomains,
            observations: 0,
            backtracks: 0,
            last_payload: Grid2dFillPayload::default(),
            total_cells,
            ledger,
            pending_tick: false,
            pending_finish: None,
            settled: None,
            publication: None,
            closing: false,
            committed: false,
            failure: None,
        }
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

    fn relation_slot(direction: WfcDirection2d) -> usize {
        match direction {
            WfcDirection2d::Right => 0,
            WfcDirection2d::Left => 1,
            WfcDirection2d::Bottom => 2,
            WfcDirection2d::Top => 3,
        }
    }

    fn is_masked(&self, x: u32, y: u32) -> bool {
        self.masked.contains(&(x, y))
    }

    fn empty_payload(&self, contradiction: bool, done: bool) -> Grid2dFillPayload {
        Grid2dFillPayload { contradiction, done, ..Default::default() }
    }

    /// 🏁 Builds the finished payload from the child's dense assignment vector; only decided cells are listed.
    fn payload_from_commit(&self, commit: &wfc::job::WfcCommit, done: bool) -> Grid2dFillPayload {
        let width = self.snapshot.width as usize;
        let mut assignments = Vec::new();
        for (index, pattern) in commit.assignment.iter().enumerate() {
            let x = (index % width) as u32;
            let y = (index / width) as u32;
            if self.is_masked(x, y) {
                continue;
            }
            if let Some(tile_id) = self.tile_ids.get(*pattern as usize).cloned() {
                assignments.push(Grid2dFillCell { x, y, tile_id: Some(tile_id) });
            }
        }
        Grid2dFillPayload { assignments, done, ..Default::default() }
    }

    /// 🧮 Reference scan of the live singletons, the dense truth the ledger's decided map must equal.
    pub fn singleton_map(&self) -> BTreeMap<u32, u32> {
        let Some(child) = self.child.as_ref() else {
            return BTreeMap::new();
        };
        let width = (self.snapshot.width as usize).max(1);
        let mut patterns = Vec::new();
        child.write_singleton_patterns(&mut patterns);
        patterns
            .iter()
            .enumerate()
            .filter(|(index, pattern)| **pattern != u32::MAX && !self.is_masked((index % width) as u32, (index / width) as u32) && self.tile_ids.get(**pattern as usize).is_some())
            .map(|(index, pattern)| (index as u32, *pattern))
            .collect()
    }

    fn resync(&mut self) -> usize {
        let next = self.singleton_map();
        self.ledger.resync(next)
    }

    fn note_visible_flip(&mut self, index: usize, pattern: u32, discarded: bool) -> bool {
        let width = self.snapshot.width as usize;
        if width == 0 {
            return false;
        }
        let x = (index % width) as u32;
        let y = (index / width) as u32;
        if y >= self.snapshot.height || self.is_masked(x, y) {
            return false;
        }
        self.ledger.flip(index as u32, pattern, discarded)
    }

    fn tile_cell(&self, node: u32, pattern: u32) -> Grid2dFillCell {
        let width = self.snapshot.width.max(1);
        Grid2dFillCell { x: node % width, y: node / width, tile_id: self.tile_ids.get(pattern as usize).cloned() }
    }

    fn stage_key(&mut self, payload: Grid2dFillPayload) {
        self.last_payload = self.ledger.stamp_key(payload);
    }

    fn stage_live(&mut self) {
        self.last_payload = self.ledger.next_tick(false, false);
    }

    /// 🧪️ The ledger's decided cells beside a fresh dense scan; a test-law hook, not part of the tool surface.
    #[doc(hidden)]
    pub fn decided_for_laws(&self) -> (BTreeMap<u32, u32>, BTreeMap<u32, u32>) {
        (self.ledger.decided().clone(), self.singleton_map())
    }

    fn drain_child(&mut self, context: &mut StepContext<'_>) -> FillRun {
        if self.child.is_none() {
            return self.fault("wfc-grid2d-fill-missing-child");
        }
        let cells = (self.snapshot.width as usize).saturating_mul(self.snapshot.height as usize);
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
            let pulse = self.child.as_mut().expect("child").advance_one();
            context.consume_fuel(1);
            self.child.as_mut().expect("child").drain_visible(&mut flips);
            for flip in flips.drain(..) {
                if (flip.node as usize) >= cells {
                    continue;
                }
                fresh += usize::from(self.note_visible_flip(flip.node as usize, flip.pattern, flip.discarded));
            }
            let (observations, _, backtracks) = self.child.as_ref().expect("child").metrics();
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
            self.failure = self.child.as_ref().and_then(|child| child.failure()).map(|failure| failure.kind);
            if let Some(child) = self.child.as_mut() {
                child.begin_close();
            }
            return self.finish_success(true, Some(self.empty_payload(true, true)));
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
            total: Some(self.total_cells),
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
                Grid2dFillFolds::publish(self.identity.id, &self.last_payload);
                self.publication = Some(wfc::job::Publication::new(wfc::job::PublicationKind::Preview, bytes, Vec::new()));
                self.settled = settled;
            }
            None => {
                self.settled = None;
                self.publication = Some(wfc::job::Publication::new(wfc::job::PublicationKind::Fault, TOOL_TOO_LARGE_FAULT.as_bytes().to_vec(), Vec::new()));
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

    /// 🧪️ Settles the run with a final payload and reports whether it completed and committed; a test-law hook, not part of the tool surface.
    #[doc(hidden)]
    pub fn settle_for_laws(&mut self, contradiction: bool, payload: Option<Grid2dFillPayload>) -> (bool, bool) {
        let _ = self.finish_success(contradiction, payload);
        (matches!(self.settled, Some(FillSettled::Complete)), self.committed)
    }

    fn finish_success(&mut self, contradiction: bool, payload: Option<Grid2dFillPayload>) -> FillRun {
        let payload = payload.unwrap_or_else(|| {
            if contradiction || self.child.is_none() {
                self.empty_payload(true, true)
            } else {
                let assignments = self.singleton_map().into_iter().map(|(node, pattern)| self.tile_cell(node, pattern)).collect();
                Grid2dFillPayload { assignments, done: true, ..Default::default() }
            }
        });
        self.stage_key(payload);
        let reason = match (contradiction, self.failure) {
            (false, _) => FillReason::Collapsed,
            (true, Some(wfc::job::WfcFailureKind::BacktrackBudgetExhausted)) => FillReason::BacktrackBudgetExhausted,
            (true, Some(wfc::job::WfcFailureKind::AttemptsExhausted)) => FillReason::AttemptsExhausted,
            (true, _) => FillReason::Contradiction,
        };
        let decided = ToolRunStepArg::Unsigned(self.last_payload.decided_count() as u64);
        self.stage = FillStage::Complete;
        let run = self.publish_tick(ToolRunState::Complete, Some((reason, &[decided])), Some(FillSettled::Complete));
        if matches!(self.settled, Some(FillSettled::Complete)) && !self.committed {
            self.port.dispatch(commit_effect(self.last_payload.as_commit(), self.identity.base_revision));
            self.committed = true;
        }
        run
    }

    fn advance_prep(&mut self, operation: Operation) -> Result<(), String> {
        match self.prep {
            PrepStage::Tiles => {
                if let Some(tile) = self.snapshot.tiles.get(self.cursor) {
                    let weight = if tile.weight.is_finite() && tile.weight > 0.0 { tile.weight } else { 1.0 };
                    let builder = self.builder.as_mut().expect("tiled model builder");
                    let id = builder.tile(weight);
                    self.tiles.push(id);
                    self.tile_of.insert(tile.id.clone(), self.cursor);
                    self.tile_ids.push(tile.id.clone());
                    self.ledger.tiles_mut().push(tile.id.clone());
                    self.cursor += 1;
                } else if self.snapshot.tiles.is_empty() {
                    self.prep = PrepStage::Solve;
                } else {
                    let builder = self.builder.as_mut().expect("tiled model builder");
                    self.relations = wfc::grid2d::declare_stencil_relations_tiled(builder, &wfc::grid2d::Stencil2d::VonNeumann).map_err(|error| format!("{error:?}"))?;
                    self.cursor = 0;
                    self.prep = PrepStage::Rules;
                }
            }
            PrepStage::Rules => {
                if let Some(rule) = self.snapshot.rules.get(self.cursor) {
                    if rule.allowed {
                        if let (Some(&a), Some(&b)) = (self.tile_of.get(&rule.tile_a_id), self.tile_of.get(&rule.tile_b_id)) {
                            let relation = self.relations[Self::relation_slot(rule.direction)];
                            let builder = self.builder.as_mut().expect("tiled model builder");
                            builder.allow_mirrored(relation, self.tiles[a], self.tiles[b]);
                        }
                    }
                    self.cursor += 1;
                } else {
                    self.cursor = 0;
                    self.prep = PrepStage::Model;
                }
            }
            PrepStage::Model => {
                let builder = self.builder.take().expect("tiled model builder");
                self.model = Some(builder.compile().map_err(|error| format!("{error:?}"))?);
                self.prep = PrepStage::Topology;
            }
            PrepStage::Topology => {
                let width = self.snapshot.width as usize;
                let height = self.snapshot.height as usize;
                let mask = if self.snapshot.masked.is_empty() {
                    None
                } else {
                    let mut mask = vec![true; width * height];
                    for cell in &self.snapshot.masked {
                        if (cell.x as usize) < width && (cell.y as usize) < height {
                            mask[(cell.y as usize) * width + (cell.x as usize)] = false;
                        }
                    }
                    Some(mask)
                };
                let boundary_x = if self.snapshot.periodic_x { wfc::grid2d::Boundary::Wrap } else { wfc::grid2d::Boundary::Open };
                let boundary_y = if self.snapshot.periodic_y { wfc::grid2d::Boundary::Wrap } else { wfc::grid2d::Boundary::Open };
                self.topology = Some(
                    wfc::grid2d::Grid2dTopology::new(width, height, &wfc::grid2d::Stencil2d::VonNeumann, self.relations.clone(), boundary_x, boundary_y, mask).map_err(|error| format!("{error:?}"))?,
                );
                self.cursor = 0;
                self.prep = PrepStage::Fixed;
            }
            PrepStage::Fixed => {
                let pinned_count = self.snapshot.pinned.len();
                if self.cursor < pinned_count {
                    let cell = &self.snapshot.pinned[self.cursor];
                    let topology = self.topology.as_ref().expect("grid topology");
                    if let (Some(node), Some(&tile)) = (topology.node_at(cell.x as usize, cell.y as usize), self.tile_of.get(&cell.tile_id)) {
                        if topology.is_active(cell.x as usize, cell.y as usize) {
                            self.fixed.push((node, wfc::ids::PatternId::from_index(tile)));
                        }
                    }
                    self.cursor += 1;
                } else if self.cursor < pinned_count + self.snapshot.masked.len() {
                    let cell = self.snapshot.masked[self.cursor - pinned_count];
                    let topology = self.topology.as_ref().expect("grid topology");
                    if let Some(node) = topology.node_at(cell.x as usize, cell.y as usize) {
                        self.fixed.push((node, wfc::ids::PatternId::from_index(0)));
                    }
                    self.cursor += 1;
                } else {
                    let model = self.model.take().expect("compiled model");
                    let topology = self.topology.take().expect("compiled topology");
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

impl Grid2dFillRunJob {
    /// ⏭️ Runs one bounded preparation unit or child span; payloads are staged, never lent from here.
    fn run(&mut self, context: &mut StepContext<'_>) -> FillRun {
        if let Some((contradiction, payload)) = self.pending_finish.take() {
            return self.finish_success(contradiction, Some(payload));
        }
        if self.pending_tick {
            self.pending_tick = false;
            return self.publish_tick(ToolRunState::Running, None, None);
        }
        if self.snapshot.tiles.is_empty() || self.snapshot.width == 0 || self.snapshot.height == 0 {
            return self.finish_success(true, None);
        }
        let operation = self.bind_operation(context);
        if self.prep != PrepStage::Solve {
            if let Err(error) = self.advance_prep(operation) {
                return self.fault(&error);
            }
            context.consume_fuel(1);
            if self.prep == PrepStage::Solve {
                self.stage_live();
                return self.publish_tick(ToolRunState::Running, None, None);
            }
            return FillRun::Yield;
        }
        return self.drain_child(context);
    }

    /// 🤝️ Closes the lent tick turn by turn from the next step's own wallet.
    fn retire_delivered<'a>(&'a mut self, context: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, semio_framework_job::OriginalTurnFailure> {
        wfc::job::close_publication_step(&mut self.publication, context)?;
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
        Ok(semio_framework_value::RetirementDemand { release_bytes: self.window_id.capacity(), depth: 1, ..Default::default() })
    }
}

impl Grid2dFillRunJob {
    /// 🪜️ The step body; its value refusals are lifted into the original failure at the trait boundary.
    fn step_value<'a>(&'a mut self, context: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, semio_framework_job::OriginalTurnFailure> {
        if self.publication.as_ref().is_some_and(|publication| publication.needs_retirement()) {
            return self.retire_delivered(context);
        }
        if self.closing || context.is_cancelled() {
            let _ = self.writer.step(ToolRunStepKind::Warning, self.stage.index(), FillReason::Cancelled.code(), None, &[]);
            return Ok(JobOutcomeBorrow::admit_cancelled(context)?);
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
            return self.publication.as_mut().expect("a staged fill publication").poll(context);
        }
        match self.run(context) {
            FillRun::Yield | FillRun::Staged => Ok(None),
            FillRun::Cancelled => Ok(JobOutcomeBorrow::admit_cancelled(context)?),
        }
    }
}

impl InteractiveJob for Grid2dFillRunJob {
    fn step<'a>(&'a mut self,context:&mut semio_framework_job::StepContext<'_>,_:&mut semio_framework_job::OriginalJobReturnClaim<'_>)->semio_framework_job::InteractiveJobStep<'a>{semio_framework_job::InteractiveJobStep::from_callback(self.step_value(context))}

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
                let step = wfc::job::close_publication_step(&mut self.publication, cx)?;
                return Ok(match step { InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress }, step => step });
            }
            if let Some(settled) = self.settled.take() {
                cx.consume_fuel(1);
                let released_bytes = match settled {
                    FillSettled::Fault(message) => message.capacity(),
                    FillSettled::Complete => 0,
                };
                return Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress { copied_items: 1, released_bytes, ..Default::default() } });
            }
            if let Some(child) = self.child.as_mut() {
                if InteractiveJob::terminal_is_empty(child) {
                    self.child = None;
                    cx.consume_fuel(1);
                    return Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress { copied_items: 1, ..Default::default() } });
                }
                let child_grant = RetainedCloneGrant { maximum_depth: grant.maximum_depth.saturating_sub(1), ..grant };
                let step = cx.with_retained_loan(child_grant, |same| InteractiveJob::close_step(child, same))?;
                return Ok(match step { InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress }, step => step });
            }
            let window_id = std::mem::take(&mut self.window_id);
            Grid2dFillFolds::retire(self.identity.id);
            cx.consume_fuel(1);
            Ok(InteractiveJobCloseStep::Complete { progress: RetainedCloneProgress { copied_items: 1, released_bytes: window_id.capacity(), ..Default::default() } })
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
        self.settled.is_none() && self.publication.is_none() && self.child.is_none() && self.window_id.capacity() == 0
    }
}

//#endregion 🧵️Job

//#region 🧪️Tests

//#endregion 🧪️Tests
