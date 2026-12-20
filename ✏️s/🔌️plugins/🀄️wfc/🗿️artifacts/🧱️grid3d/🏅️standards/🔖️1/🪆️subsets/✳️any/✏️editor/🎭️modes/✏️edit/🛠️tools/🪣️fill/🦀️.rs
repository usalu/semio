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
    ToolRunStageDefinition, ToolRunState, ToolRunStepArg, ToolRunStepKind, ToolRunTickWriter, ToolRunTraceKind, ToolRunVerdict, TOOL_RUN_ARG_TOOL_ID, TOOL_RUN_START_ACTION_ID,
};
use semio_s_plugin_wfc_engine as wfc;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;

//#region 🔖️Constants
pub const TOOL_ID: &str = "fill";
pub const RUN_JOB_KIND: &str = "s.wfc.grid3d.fill.run";
pub const PAYLOAD_SCHEMA: &str = include_str!("🧬️schema/🔣️.json");
//#endregion 🔖️Constants

//#region 🔖️Payload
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

/// 📦 The preview payload every fill tick publishes — partial cell assignments plus terminal flags.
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
}

impl Grid3dFillPayload {
    /// 🔢 How many cells already carry a tile.
    pub fn decided_count(&self) -> usize {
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
    Total,
}

impl FillCounter {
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
pub enum FillReason {
    Collapsed,
    Contradiction,
    Cancelled,
    Fault,
}

impl FillReason {
    pub const ALL: [Self; 4] = [Self::Collapsed, Self::Contradiction, Self::Cancelled, Self::Fault];

    pub fn code(self) -> u16 {
        self as u16
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Collapsed => "collapsed",
            Self::Contradiction => "contradiction",
            Self::Cancelled => "cancelled",
            Self::Fault => "fault",
        }
    }

    pub fn verdict(self) -> ToolRunVerdict {
        match self {
            Self::Collapsed | Self::Contradiction => ToolRunVerdict::Success,
            Self::Cancelled => ToolRunVerdict::Warning,
            Self::Fault => ToolRunVerdict::Danger,
        }
    }

    pub fn template(self) -> LocalizedLabel {
        match self {
            Self::Collapsed => LocalizedLabel::native("Collapsed with {0} decided cells", "Kollabiert mit {0} festgelegten Zellen"),
            Self::Contradiction => LocalizedLabel::native("Contradiction: the grid is unsatisfiable", "Widerspruch: das Raster ist unerfüllbar"),
            Self::Cancelled => LocalizedLabel::native("Cancelled", "Abgebrochen"),
            Self::Fault => LocalizedLabel::native("Fault: {0}", "Fehler: {0}"),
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
    visible_turns: u64,
    last_payload: Grid3dFillPayload,
    settled: Option<FillSettled>,
    publication: Option<Box<wfc::job::Publication>>,
    closing: bool,
    committed: bool,
    trace: VecDeque<Grid3dFillTraceEvent>,
}

impl Grid3dFillRunJob {
    /// 👁️ Borrows the visible solver events in publication order.
    pub fn observed_trace(&self) -> impl Iterator<Item = &Grid3dFillTraceEvent> {
        self.trace.iter()
    }

    pub fn new(identity: ToolRunIdentity, snapshot: Arc<Grid3dSnapshot>, port:semio_plugin::ToolRunJobPort) -> Self {
        let (masked_bits, open_cells) = Self::mask_index(&snapshot);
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
            visible_turns: 0,
            last_payload: Grid3dFillPayload::default(),
            settled: None,
            publication: None,
            closing: false,
            committed: false,
            trace: VecDeque::new(),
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
        let assignments = self.open_cells.iter().map(|index| {
            let (x, y, z) = Self::xyz(&self.snapshot, *index as usize);
            Grid3dFillCell { x, y, z, tile_id: None }
        });
        Grid3dFillPayload { source_revision:self.identity.base_revision.to_vec(),assignments: assignments.collect(), contradiction, done, trace: Vec::new() }
    }

    fn payload_from_commit(&self, commit: &wfc::job::WfcCommit, done: bool) -> Grid3dFillPayload {
        let mut assignments = Vec::new();
        for (index, pattern) in commit.assignment.iter().enumerate() {
            if self.is_masked_index(index) {
                continue;
            }
            let (x, y, z) = Self::xyz(&self.snapshot, index);
            let tile_id = self.tile_ids.get(*pattern as usize).cloned();
            assignments.push(Grid3dFillCell { x, y, z, tile_id });
        }
        Grid3dFillPayload { source_revision:self.identity.base_revision.to_vec(),assignments, contradiction: false, done, trace: Vec::new() }
    }

    /// 👁️ Builds the live payload from `domain_masks` (full, not the truncated `incomplete_grid`) after reading `preview()`.
    /// 👁️ Builds the live payload from `observed()` after reading `preview()` — full in-process state, not the truncated published `incomplete_grid`.
    /// 👁️ Live singletons. Undone collapses stay visible through `trace`.
    fn payload_from_child(&self, contradiction: bool, done: bool) -> Grid3dFillPayload {
        let Some(child) = self.child.as_ref() else {
            return self.empty_payload(contradiction, done);
        };
        let mut patterns = Vec::new();
        child.write_singleton_patterns(&mut patterns);
        let assignments = self.open_cells.iter().map(|index| {
            let cell = *index as usize;
            let (x, y, z) = Self::xyz(&self.snapshot, cell);
            let tile_id = patterns.get(cell).copied().filter(|pattern| *pattern != u32::MAX).and_then(|pattern| self.tile_ids.get(pattern as usize).cloned());
            Grid3dFillCell { x, y, z, tile_id }
        }).collect();
        Grid3dFillPayload { source_revision:self.identity.base_revision.to_vec(),assignments, contradiction, done, trace: Vec::new() }
    }

    fn remember(&mut self, event: Grid3dFillTraceEvent) {
        if self.trace.len() == 512 {
            self.trace.pop_front();
        }
        self.trace.push_back(event);
    }

    fn note_visible_flip(&mut self, index: usize, pattern: u32, discarded: bool) -> bool {
        let (x, y, z) = Self::xyz(&self.snapshot, index);
        if z >= self.snapshot.depth || self.is_masked(x, y, z) {
            return false;
        }
        let Some(tile) = self.tile_ids.get(pattern as usize) else {
            return false;
        };
        self.remember(Grid3dFillTraceEvent { x, y, z, tile_id: tile.clone(), discarded });
        true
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
            let previous_visible = fresh;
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
            self.backtracks = backtracks;
            if fresh > previous_visible {
                self.visible_turns = self.visible_turns.saturating_add(1);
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
            if fresh >= 48 || (fresh > 0 && context.semantic_step_limit().is_some_and(|limit| self.visible_turns >= limit)) {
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
        self.last_payload = self.payload_from_child(false, false);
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
            completed: self.visible_turns,
            total: None,
            counters: vec![
                ToolRunCounter { counter: FillCounter::Observations.index(), value: self.observations },
                ToolRunCounter { counter: FillCounter::Decided.index(), value: decided },
                ToolRunCounter { counter: FillCounter::Backtracks.index(), value: self.backtracks },
                ToolRunCounter { counter: FillCounter::Total.index(), value: self.last_payload.assignments.len() as u64 },
            ],
            units_per_second: 0.0,
            conflicts: 0,
            steps: semio_framework_tool_run::ToolRunStepRing::new(),
        });
        self.last_payload.trace.clear();
        self.last_payload.trace.extend(self.trace.iter().cloned());
        self.writer.payload(self.last_payload.encode());
        match self.writer.finish().and_then(|tick| tick.encode().ok()) {
            Some(bytes) => {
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
        self.last_payload = self.empty_payload(false, true);
        self.publish_tick(ToolRunState::Faulted, Some((FillReason::Fault, &[])), Some(FillSettled::Fault(message.as_bytes().to_vec())))
    }

    fn finish_success(&mut self, contradiction: bool, payload: Option<Grid3dFillPayload>) -> FillRun {
        self.last_payload = payload.unwrap_or_else(|| {
            if contradiction {
                self.empty_payload(true, true)
            } else {
                self.payload_from_child(false, true)
            }
        });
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
        let starting = self.operation.is_none();
        let operation = self.bind_operation(context);
        if starting {
            self.last_payload = self.empty_payload(false, false);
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
                return semio_framework_job::close_original_granted_step(cx,|_|{self.child=None;semio_framework_value::RetainedWorkOutcome::<InteractiveJobCloseStep,semio_framework_value::ValueError> {result:Ok(InteractiveJobCloseStep::Pending {progress:RetainedCloneProgress {copied_items:1,..Default::default()}}),work:1}});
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
