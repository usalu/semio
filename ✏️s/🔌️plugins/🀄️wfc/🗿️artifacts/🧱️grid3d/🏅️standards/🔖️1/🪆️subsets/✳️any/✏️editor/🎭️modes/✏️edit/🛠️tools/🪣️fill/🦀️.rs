//! 🪣 Edit-mode tool — Fill: the interactive collapse of `s.wfc.grid3d`. A non-mutating framework
//! tool run (`mutating: false`, `ToolRunTraceKind::None`) whose every step advances one preparation
//! unit or one `WfcJob::step`, publishes a partial-assignment payload the preview pane paints, and
//! on completion dispatches the finished payload to the app-local transient. Abort never dispatches it.

use crate::schema::inferences::{Grid3dAssignment, Grid3dInferenceCommit};



use crate::schema::scene_internals::volume::{cell_at, cell_index, CellState};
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
    ToolRunStageDefinition, ToolRunState, ToolRunStepArg, ToolRunStepKind, ToolRunTickWriter, ToolRunTraceKind, ToolRunVerdict, TOOL_RUN_ARG_TOOL_ID, TOOL_RUN_ARG_WINDOW_ID, TOOL_RUN_RESUME_ACTION_ID, TOOL_RUN_START_ACTION_ID,
};
use crate::host::inferences::{refusal_index, restrict_domain, REFUSALS};
use semio_s_plugin_wfc_engine as wfc;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

//#region 🔖️Constants
pub const TOOL_ID: &str = "fill";
pub const RUN_JOB_KIND: &str = "s.wfc.grid3d.fill.run";
pub const PAYLOAD_SCHEMA: &str = include_str!("🧬️schema/🔣️.json");
//#endregion 🔖️Constants

//#region 🔖️Payload
/// 📏️ The most base64 characters one payload spends on cell codes; a larger grid publishes the `z` layers around the search.
pub const CELL_TEXT_LIMIT: usize = 32_768;
/// 🌊️ The most propagation and undone cells one payload names.
pub const MARK_LIMIT: usize = 256;
/// 🚚️ The most changed cells one tick names; past it the scene is taken whole.
pub const CHANGED_LIMIT: usize = 4_096;

const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// 🔢️ The bits one cell code takes for a tile set.
pub fn code_width(tiles: usize) -> u32 {
    (u32::BITS - (2 * tiles as u32).leading_zeros()).max(1)
}

/// 🔢️ The code of one cell: `0` masked, `1` contradiction, `2 + tile` decided, `tiles + candidates` open with at least two candidates.
pub fn cell_code(tiles: usize, state: CellState) -> u32 {
    match state {
        CellState::Masked => 0,
        CellState::Contradiction | CellState::Open(0) | CellState::Restricted(0) => 1,
        CellState::Decided(tile) | CellState::Pinned(tile) => 2 + tile as u32,
        CellState::Open(count) | CellState::Restricted(count) => tiles as u32 + count.max(2),
    }
}

/// 🔢️ The state one cell code names.
pub fn code_state(tiles: usize, code: u32) -> CellState {
    match code {
        0 => CellState::Masked,
        1 => CellState::Contradiction,
        code if (code as usize) < 2 + tiles => CellState::Decided(code as usize - 2),
        code => CellState::Open(code - tiles as u32),
    }
}

/// 🗜️ Packs fixed-width codes, least significant bit first, into standard base64 without padding.
pub fn pack_codes(codes: impl IntoIterator<Item = u32>, width: u32) -> String {
    let mut text = String::new();
    let (mut bits, mut filled) = (0u64, 0u32);
    for code in codes {
        bits |= u64::from(code) << filled;
        filled += width;
        while filled >= 6 {
            text.push(BASE64[(bits & 63) as usize] as char);
            bits >>= 6;
            filled -= 6;
        }
    }
    if filled > 0 {
        text.push(BASE64[(bits & 63) as usize] as char);
    }
    text
}

/// 🗜️ Unpacks `count` codes of `width` bits; `None` for text too short or outside the alphabet.
pub fn unpack_codes(text: &str, width: u32, count: usize) -> Option<Vec<u32>> {
    if width == 0 || width > 16 || text.len().checked_mul(6)? < count.checked_mul(width as usize)? {
        return None;
    }
    let mut symbols = text.bytes();
    let (mut bits, mut filled) = (0u64, 0u32);
    let mut codes = Vec::with_capacity(count);
    for _ in 0..count {
        while filled < width {
            let symbol = symbols.next()?;
            bits |= (BASE64.iter().position(|candidate| *candidate == symbol)? as u64) << filled;
            filled += 6;
        }
        codes.push((bits & ((1 << width) - 1)) as u32);
        bits >>= width;
        filled -= width;
    }
    Some(codes)
}

/// 🪟️ The linear range of cells one payload carries: the whole grid, or whole `z` layers around `focus` when the grid is too large.
pub fn cell_window(snapshot: &Grid3dSnapshot, width: u32, focus: usize) -> (usize, usize) {
    let total = snapshot.width as usize * snapshot.height as usize * snapshot.depth as usize;
    let fits = CELL_TEXT_LIMIT * 6 / width.max(1) as usize;
    if total <= fits {
        return (0, total);
    }
    let plane = (snapshot.width as usize * snapshot.height as usize).max(1);
    let chunk = if plane <= fits { fits / plane * plane } else { fits };
    let first = focus.min(total - 1) / chunk * chunk;
    (first, chunk.min(total - first))
}

/// 🗃️ The code of every cell of a run, kept packed so a change rewrites only its own bits.
pub struct CellCodes {
    width: u32,
    count: usize,
    sextets: Vec<u8>,
}

impl CellCodes {
    pub fn filled(width: u32, count: usize, code: u32) -> Self {
        let mut codes = Self { width, count, sextets: vec![0; (count * width as usize).div_ceil(6)] };
        (0..count).for_each(|index| codes.set(index, code));
        codes
    }

    pub fn set(&mut self, index: usize, code: u32) {
        for bit in 0..self.width as usize {
            let at = index * self.width as usize + bit;
            self.sextets[at / 6] = self.sextets[at / 6] & !(1 << (at % 6)) | ((((code >> bit) & 1) as u8) << (at % 6));
        }
    }

    pub fn get(&self, index: usize) -> u32 {
        (0..self.width as usize).fold(0, |code, bit| {
            let at = index * self.width as usize + bit;
            code | u32::from((self.sextets[at / 6] >> (at % 6)) & 1) << bit
        })
    }

    /// 🪟️ The text of `count` cells from `first` on, as [`pack_codes`] writes them.
    pub fn window(&self, first: usize, count: usize) -> String {
        let count = count.min(self.count.saturating_sub(first));
        let (start, bits) = (first * self.width as usize, count * self.width as usize);
        if start % 6 != 0 {
            return pack_codes((first..first + count).map(|index| self.get(index)), self.width);
        }
        let mut text: Vec<u8> = self.sextets[start / 6..start / 6 + bits.div_ceil(6)].iter().map(|sextet| BASE64[*sextet as usize]).collect();
        if let (Some(last), true) = (text.last_mut(), bits % 6 != 0) {
            *last = BASE64[(self.sextets[(start + bits) / 6] & ((1 << (bits % 6)) - 1)) as usize];
        }
        String::from_utf8(text).unwrap_or_default()
    }
}

/// 📦 What every fill tick publishes: the state of each carried cell as one code, and where the search is.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub struct Grid3dFillPayload {
    pub source_revision: Vec<u8>,
    pub tiles: Vec<String>,
    pub first: u32,
    pub count: u32,
    pub cells: String,
    pub contradiction: bool,
    pub done: bool,
    pub decided: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub active: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub conflict: Option<u32>,
    #[serde(default)]
    #[value(default)]
    pub wave: Vec<u32>,
    #[serde(default)]
    #[value(default)]
    pub undone: Vec<u32>,
    /// 🔢️ The delta revision of this tick.
    #[serde(default)]
    #[value(default)]
    pub revision: u32,
    /// 🚚️ The cells that look different since the tick before; absent when the scene is taken whole.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub changed: Option<Vec<u32>>,
    /// 🏃️ The run that built this message.
    #[serde(default)]
    #[value(default)]
    pub run: u32,
    /// 🧩️ This part of a result sent in several, from 0; `parts` is 0 for a whole message.
    #[serde(default)]
    #[value(default)]
    pub part: u32,
    #[serde(default)]
    #[value(default)]
    pub parts: u32,
}

impl Grid3dFillPayload {
    /// 🔢️ The state of every carried cell, from `first` on.
    pub fn states(&self) -> Vec<CellState> {
        unpack_codes(&self.cells, code_width(self.tiles.len()), self.count as usize).map_or_else(Vec::new, |codes| codes.into_iter().map(|code| code_state(self.tiles.len(), code)).collect())
    }

    /// 🏁 Finished assignments the residency stores — only decided cells, matching `solve`.
    pub fn decided_assignments(&self, snapshot: &Grid3dSnapshot) -> Vec<Grid3dAssignment> {
        self.states().into_iter().enumerate().filter_map(|(offset, state)| {
            let CellState::Decided(tile) = state else { return None };
            let (x, y, z) = cell_at(snapshot, self.first as usize + offset);
            Some(Grid3dAssignment { x, y, z, tile_id: self.tiles.get(tile)?.clone() })
        }).collect()
    }

    pub fn encode(&self) -> Vec<u8> {
        serde_json::to_vec(self).unwrap_or_default()
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {
        serde_json::from_slice(bytes).ok()
    }
}
/// 📏️ The most bytes of cell codes one part of a finished result carries.
pub const PART_TEXT_LIMIT: usize = 65_536;

/// 🧩️ The `(first, count)` runs a list of `total` cells is sent in: equal runs of at most `limit` bytes of codes.
pub fn part_runs(total: usize, width: u32, limit: usize) -> Vec<(usize, usize)> {
    let most = (limit * 6 / width.max(1) as usize).max(1);
    let run = total.div_ceil(total.div_ceil(most).max(1)).max(1);
    (0..total).step_by(run).map(|first| (first, run.min(total - first))).collect()
}

/// 🧩️ What is held after the part `next` arrives: part 0 starts over, the following part of the same message is appended, anything else drops everything. A held message with `parts` left is incomplete and never shown.
pub fn joined_payload(stored: &str, next: &str) -> String {
    let Some(part) = Grid3dFillPayload::decode(next.as_bytes()) else { return String::new() };
    if part.part == 0 {
        return next.to_string();
    }
    let follows = |held: &Grid3dFillPayload| held.parts == part.parts && held.part + 1 == part.part && held.run == part.run && held.revision == part.revision && held.source_revision == part.source_revision && held.tiles == part.tiles && held.first + held.count == part.first;
    let Some(mut held) = Grid3dFillPayload::decode(stored.as_bytes()).filter(follows) else { return String::new() };
    let width = code_width(part.tiles.len());
    let (Some(head), Some(tail)) = (unpack_codes(&held.cells, width, held.count as usize), unpack_codes(&part.cells, width, part.count as usize)) else { return String::new() };
    held.count += part.count;
    held.cells = pack_codes(head.into_iter().chain(tail), width);
    let complete = part.part + 1 == part.parts;
    (held.part, held.parts) = if complete { (0, 0) } else { (part.part, part.parts) };
    String::from_utf8(held.encode()).unwrap_or_default()
}
//#endregion 🔖️Payload

//#region 🔖️Definition
/// 📋 Stitched into the editor manifest by `crate::editor::grid3d::create_grid3d_editor`; `windows` are the panes the run shows in.
pub fn definition(windows: &[&str]) -> ToolDefinition {
    ToolDefinition { run: Some(run_definition(windows)), ..::semio_framework_async::poll::resolve_ready(ToolDefinition::new(TOOL_ID, LocalizedLabel::native("Fill", "Füllen"), "paint-bucket")) }
}

/// ▶️ Non-mutating collapse: pause/resume/step/abort are the framework panel's; each tick dirties the preview.
pub fn run_definition(windows: &[&str]) -> ToolRunDefinition {
    ToolRunDefinition { receiving: semio_framework_tool_run::ToolRunReceivingLimits::REPORTS,
        mutating: false,
        finalization: Default::default(),
        surface: Default::default(),
        rebase: ToolRunRebasePolicy::Restart,
        reconfigure: ToolRunReconfigurePolicy::Restart,
        unit: LocalizedLabel::native("steps", "Schritte"),
        stages: FillStage::ALL.iter().map(|stage| ToolRunStageDefinition { id: stage.id().into(), label: stage.label() }).collect(),
        counters: FillCounter::ALL.iter().map(|counter| ToolRunCounterDefinition { id: counter.id().into(), label: counter.label() }).collect(),
        reasons: FillReason::ALL.iter().map(|reason| ToolRunReasonDefinition { code: reason.code(), id: reason.id().into(), verdict: reason.verdict(), template: reason.template() })
            .chain(REFUSALS.iter().enumerate().map(|(at, &(code, en, de))| ToolRunReasonDefinition { code: refusal_reason(at), id: code.into(), verdict: ToolRunVerdict::Danger, template: LocalizedLabel::native(en, de) }))
            .collect(),
        trace: ToolRunTraceKind::None,
        run_job: JobKindId::new(RUN_JOB_KIND),
        revalidate_job: None,
        settings: ToolRunSettingsReads::default(),
        windows: windows.iter().map(|window| (*window).into()).collect(),
        member: None,
    }
}


/// 🎬 `toolRunStart` effect that arms the fill tool in the given window.
pub fn start_effect(window_id: Option<&str>) -> semio_framework::kernel::Effect {
    let mut args = semio_framework::dsl_value!({ TOOL_RUN_ARG_TOOL_ID: TOOL_ID });
    if let (Some(window), semio_framework_value::DslValue::Object(fields)) = (window_id, &mut args) {
        fields.push((TOOL_RUN_ARG_WINDOW_ID.to_string(), semio_framework_value::DslValue::String(window.to_string())));
    }
    semio_framework::kernel::Effect::DispatchAction {
        req: semio_plugin::RequestId(semio_framework_job::allocate_operation_id().0),
        action: TOOL_RUN_START_ACTION_ID.into(),
        args: Some(args),
        delay_ms: 0,
    }
}

/// ▶️ Lets the run a new request found live or paused go on; the start beside it is refused as busy.
pub fn resume_effect() -> semio_framework::kernel::Effect {
    semio_framework::kernel::Effect::DispatchAction { req: semio_plugin::RequestId(semio_framework_job::allocate_operation_id().0), action: TOOL_RUN_RESUME_ACTION_ID.into(), args: None, delay_ms: 0 }
}
//#endregion 🔖️Definition

//#region 🔔️Requests
type Scope = Option<Vec<u32>>;
static REQUESTS: Mutex<BTreeMap<(u32, u64), Scope>> = Mutex::new(BTreeMap::new());
static PLANNED: Mutex<BTreeMap<u32, Scope>> = Mutex::new(BTreeMap::new());

/// 🗓️ Names what the next run of an app instance searches, `None` for every cell; a start without a plan searches every cell.
pub fn plan_scope(instance: u32, scope: Scope) {
    if let Ok(mut planned) = PLANNED.lock() {
        planned.insert(instance, scope);
    }
}

/// 🤝️ The scope of a run: what it was asked for, else what was planned for it, which a rebuilt job keeps.
fn run_scope(instance: u32, run: u64) -> Scope {
    let planned = || PLANNED.lock().ok().and_then(|mut planned| planned.remove(&instance)).flatten();
    REQUESTS.lock().ok().and_then(|mut requests| requests.entry((instance, run)).or_insert_with(planned).clone())
}

/// 🔔️ Asks the live or paused run of an app instance to decide `scope` from now on, `None` for every cell. Ephemeral local-only.
pub fn request_scope(instance: u32, run: u64, scope: Scope) {
    if let Ok(mut requests) = REQUESTS.lock() {
        requests.insert((instance, run), scope);
    }
}

/// 📨️ The scope asked of a run since `current`, if it differs.
fn requested(instance: u32, run: u64, current: &Scope) -> Option<Scope> {
    REQUESTS.lock().ok()?.get(&(instance, run)).filter(|scope| *scope != current).cloned()
}
//#endregion 🔔️Requests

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
            Self::InitializeDomains => LocalizedLabel::native("Prepare options", "Optionen vorbereiten"),
            Self::FindMinimumEntropySlot => LocalizedLabel::native("Find minimum entropy", "Minimale Entropie finden"),
            Self::ChooseCandidate => LocalizedLabel::native("Choose candidate", "Kandidat wählen"),
            Self::PropagateCompatibilityEdge => LocalizedLabel::native("Propagate compatibility", "Kompatibilität weitergeben"),
            Self::DetectContradiction => LocalizedLabel::native("Detect contradiction", "Widerspruch erkennen"),
            Self::BacktrackTrailEntry => LocalizedLabel::native("Backtrack", "Rücksprung"),
            Self::CommitSlot => LocalizedLabel::native("Commit slot", "Zelle festlegen"),
            Self::MaterializeCheckpoint => LocalizedLabel::native("Save checkpoint", "Zwischenstand speichern"),
            Self::MaterializeCommit => LocalizedLabel::native("Materialize commit", "Ergebnis erstellen"),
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
    Part,
    Parts,
}

impl FillCounter {
    pub const ALL: [Self; 6] = [Self::Observations, Self::Decided, Self::Backtracks, Self::Total, Self::Part, Self::Parts];

    pub fn index(self) -> u16 {
        self as u16
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Observations => "observations",
            Self::Decided => "decided",
            Self::Backtracks => "backtracks",
            Self::Total => "total",
            Self::Part => "part",
            Self::Parts => "parts",
        }
    }

    pub fn label(self) -> LocalizedLabel {
        match self {
            Self::Observations => LocalizedLabel::native("Observations", "Beobachtungen"),
            Self::Decided => LocalizedLabel::native("Decided", "Festgelegt"),
            Self::Backtracks => LocalizedLabel::native("Backtracks", "Rücksprünge"),
            Self::Total => LocalizedLabel::native("Total", "Gesamt"),
            Self::Part => LocalizedLabel::native("List part", "Listenteil"),
            Self::Parts => LocalizedLabel::native("List parts", "Listenteile"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FillReason {
    Collapsed,
    Contradiction,
    Cancelled,
    Fault,
    HeldContradiction,
}

impl FillReason {
    pub const ALL: [Self; 5] = [Self::Collapsed, Self::Contradiction, Self::Cancelled, Self::Fault, Self::HeldContradiction];

    pub fn code(self) -> u16 {
        self as u16
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Collapsed => "collapsed",
            Self::Contradiction => "contradiction",
            Self::Cancelled => "cancelled",
            Self::Fault => "fault",
            Self::HeldContradiction => "held-contradiction",
        }
    }

    pub fn verdict(self) -> ToolRunVerdict {
        match self {
            Self::Collapsed => ToolRunVerdict::Success,
            Self::Cancelled => ToolRunVerdict::Warning,
            Self::Contradiction | Self::HeldContradiction | Self::Fault => ToolRunVerdict::Danger,
        }
    }

    pub fn template(self) -> LocalizedLabel {
        match self {
            Self::Collapsed => LocalizedLabel::native("Collapsed with {0} decided cells", "Kollabiert mit {0} festgelegten Zellen"),
            Self::Contradiction => LocalizedLabel::native("Contradiction: the grid is unsatisfiable", "Widerspruch: das Raster ist unerfüllbar"),
            Self::Cancelled => LocalizedLabel::native("Cancelled", "Abgebrochen"),
            Self::Fault => LocalizedLabel::native("Fault: {0}", "Fehler: {0}"),
            Self::HeldContradiction => LocalizedLabel::native("No solution keeps the shown cells. Keeping them may be the reason; solve again to search from the start.", "Mit den angezeigten Zellen gibt es keine Lösung. Das kann an den beibehaltenen Zellen liegen; erneut lösen, um von vorn zu suchen."),
        }
    }
}
//#endregion 🏷️Stages

//#region 🧵️Job
/// 🔢️ The reason code of a refusal row, after the run's own reasons.
fn refusal_reason(at: usize) -> u16 {
    (FillReason::ALL.len() + at) as u16
}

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

/// 🎞️ A run shows its decisions in about this many ticks, so a small grid is watched and a large one is not held back by one repaint per few decisions.
const VISIBLE_TICKS: u64 = 24;

/// 🎞️ The most visible turns one tick of a grid with this many open cells gathers.
pub fn tick_burst(open_cells: u64) -> u64 {
    (open_cells / VISIBLE_TICKS).max(1)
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
    open_cells: u64,
    scope: Option<Vec<u32>>,
    domains: Vec<wfc::bitset::PatternSet>,
    topology: Option<wfc::grid3d::Grid3dTopology>,
    fixed: Vec<(wfc::ids::NodeId, wfc::ids::PatternId)>,
    child: Option<wfc::job::WfcJob<wfc::grid3d::Grid3dTopology>>,
    stage: FillStage,
    observations: u64,
    backtracks: u64,
    visible_turns: u64,
    last_payload: Grid3dFillPayload,
    codes: Option<CellCodes>,
    decided: u32,
    drained: Vec<wfc::ids::NodeId>,
    marked: Vec<u32>,
    ticks: u32,
    settled: Option<FillSettled>,
    publication: Option<Box<wfc::job::Publication>>,
    closing: bool,
    committed: bool,
    held: Vec<(u32, u32)>,
    retired: Vec<wfc::job::WfcJob<wfc::grid3d::Grid3dTopology>>,
}

impl Grid3dFillRunJob {
    /// 🎯️ Restricts the run to these linear cell indices; the other cells only stay consistent.
    pub fn with_scope(mut self, scope: Vec<u32>) -> Self {
        self.scope = Some(scope);
        self
    }

    pub fn new(identity: ToolRunIdentity, snapshot: Arc<Grid3dSnapshot>, port:semio_plugin::ToolRunJobPort) -> Self {
        let masked_bits = Self::mask_index(&snapshot);
        let open_cells = (Self::cell_count(&snapshot) - masked_bits.iter().map(|word| word.count_ones() as usize).sum::<usize>()) as u64;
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
            scope: None,
            domains: Vec::new(),
            topology: None,
            fixed: Vec::new(),
            child: None,
            stage: FillStage::InitializeDomains,
            observations: 0,
            backtracks: 0,
            visible_turns: 0,
            last_payload: Grid3dFillPayload::default(),
            codes: None,
            decided: 0,
            drained: Vec::new(),
            marked: Vec::new(),
            ticks: 0,
            settled: None,
            publication: None,
            closing: false,
            committed: false,
            held: Vec::new(),
            retired: Vec::new(),
        }
    }

    /// 🔁️ Drops the search of the live run and prepares the cells asked for since, keeping every cell shown as decided.
    /// The old engine job is closed with the run, and the last picture stays until the new search publishes.
    fn restart(&mut self, scope: Option<Vec<u32>>) {
        if let Some(codes) = self.codes.as_ref() {
            let tiles = self.tile_ids.len();
            self.held = (0..Self::cell_count(&self.snapshot))
                .filter_map(|index| match code_state(tiles, codes.get(index)) {
                    CellState::Decided(tile) => Some((index as u32, tile as u32)),
                    _ => None,
                })
                .collect();
        }
        if let Some(mut child) = self.child.take() {
            InteractiveJob::begin_close(&mut child);
            self.retired.push(child);
        }
        (self.prep, self.cursor, self.stage) = (PrepStage::Tiles, 0, FillStage::InitializeDomains);
        (self.builder, self.model, self.topology, self.codes) = (Some(wfc::tiled::TiledModelBuilder::new()), None, None, None);
        self.tile_of.clear();
        self.tile_ids.clear();
        self.relations.clear();
        self.mask.clear();
        self.domains.clear();
        self.fixed.clear();
        self.drained.clear();
        self.marked.clear();
        (self.observations, self.backtracks, self.decided, self.committed) = (0, 0, 0, false);
        self.scope = scope;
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

    /// 🧮️ The masked bitset, built once per run so no per-cell lookup scans the mask list.
    fn mask_index(snapshot: &Grid3dSnapshot) -> Vec<u64> {
        let cells = Self::cell_count(snapshot);
        let mut bits = vec![0u64; cells.div_ceil(64)];
        for cell in &snapshot.masked {
            if cell.x < snapshot.width && cell.y < snapshot.height && cell.z < snapshot.depth {
                let index = cell_index(snapshot, cell.x, cell.y, cell.z);
                bits[index / 64] |= 1 << (index % 64);
            }
        }
        bits
    }

    fn is_masked_index(&self, index: usize) -> bool {
        self.masked_bits.get(index / 64).is_some_and(|word| word & (1 << (index % 64)) != 0)
    }

    /// 🔁️ Writes the cells the engine reports as changed and names them; `None` while there is no search or its codes were just built.
    fn refresh_codes(&mut self) -> Option<Vec<u32>> {
        let child = self.child.as_mut()?;
        let tiles = self.tile_ids.len();
        let decided = |code: u32| (2..2 + tiles as u32).contains(&code);
        let built = self.codes.is_none();
        if built {
            let count = Self::cell_count(&self.snapshot);
            let mut codes = CellCodes::filled(code_width(tiles), count, cell_code(tiles, CellState::Open(tiles as u32)));
            (0..count).filter(|index| self.masked_bits[index / 64] & (1 << (index % 64)) != 0).for_each(|index| codes.set(index, cell_code(tiles, CellState::Masked)));
            self.held.iter().for_each(|&(index, tile)| codes.set(index as usize, cell_code(tiles, CellState::Decided(tile as usize))));
            self.decided = self.held.len() as u32;
            self.codes = Some(codes);
        }
        self.drained.clear();
        child.drain_changed(&mut self.drained);
        let codes = self.codes.as_mut()?;
        let mut changed = Vec::new();
        for &node in &self.drained {
            let index = node.index();
            if self.masked_bits.get(index / 64).is_some_and(|word| word & (1 << (index % 64)) != 0) {
                continue;
            }
            let state = match child.domain_counts().get(index) {
                Some(0) => CellState::Contradiction,
                Some(1) => child.domain(node).and_then(|domain| domain.first_set()).map_or(CellState::Open(tiles as u32), |pattern| CellState::Decided(pattern.index())),
                Some(candidates) => CellState::Open(*candidates),
                None => CellState::Open(tiles as u32),
            };
            let (old, new) = (codes.get(index), cell_code(tiles, state));
            if old != new {
                self.decided = self.decided + u32::from(decided(new)) - u32::from(decided(old));
                codes.set(index, new);
                changed.push(index as u32);
            }
        }
        (!built).then_some(changed)
    }

    /// 📦️ The payload of the current solver state: codes over the carried window, the search marks and what changed.
    fn payload(&mut self, contradiction: bool, done: bool) -> Grid3dFillPayload {
        let changed = self.refresh_codes();
        let activity = self.child.as_ref().map(|child| child.activity());
        let node = |id: wfc::ids::NodeId| id.index() as u32;
        let searching = activity.filter(|_| !done);
        let shown = |index: &u32| self.masked_bits.get(*index as usize / 64).is_none_or(|word| word & (1 << (index % 64)) == 0);
        let active = searching.and_then(|activity| activity.active).map(node).filter(shown);
        let conflict = activity.and_then(|activity| activity.contradiction).map(node);
        let wave: Vec<u32> = searching.map_or_else(Vec::new, |activity| activity.wave.iter().copied().map(node).filter(shown).take(MARK_LIMIT).collect());
        let undone: Vec<u32> = searching.map_or_else(Vec::new, |activity| activity.backtrack.iter().copied().map(node).filter(shown).take(MARK_LIMIT).collect());
        let marked: Vec<u32> = active.iter().chain(&conflict).chain(&wave).chain(&undone).copied().collect();
        let changed = changed.map(|mut cells| {
            cells.extend(self.marked.iter().chain(&marked));
            cells.sort_unstable();
            cells.dedup();
            cells
        });
        self.marked = marked;
        self.ticks = self.ticks.wrapping_add(1);
        let width = code_width(self.tile_ids.len());
        let (first, count) = self.codes.as_ref().map_or((0, 0), |_| cell_window(&self.snapshot, width, conflict.or(active).unwrap_or(0) as usize));
        Grid3dFillPayload {
            source_revision: self.identity.base_revision.to_vec(),
            tiles: self.tile_ids.clone(),
            first: first as u32,
            count: count as u32,
            cells: self.codes.as_ref().map_or_else(String::new, |codes| codes.window(first, count)),
            contradiction,
            done,
            decided: self.decided,
            active,
            conflict,
            wave,
            undone,
            revision: (self.identity.id.run as u32).wrapping_shl(20).wrapping_add(self.ticks),
            changed: changed.filter(|cells| cells.len() <= CHANGED_LIMIT),
            run: self.identity.id.run as u32,
            part: 0,
            parts: 0,
        }
    }

    fn drain_child(&mut self, context: &mut StepContext<'_>) -> FillRun {
        if self.child.is_none() {
            return self.fault("wfc-grid3d-fill-missing-child");
        }
        let mut flips = Vec::new();
        let mut fresh = 0usize;
        let mut solved = false;
        let mut unsatisfiable = false;
        let (burst, started) = (tick_burst(self.open_cells), self.visible_turns);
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
            let previous = fresh;
            let pulse = child.advance_one();
            context.consume_fuel(1);
            child.drain_visible(&mut flips);
            fresh += flips.len();
            flips.clear();
            let (observations, _, backtracks) = child.metrics();
            self.observations = observations;
            self.backtracks = backtracks;
            if fresh > previous {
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
            if fresh > 0 && (self.visible_turns - started >= burst || context.semantic_step_limit().is_some_and(|limit| self.visible_turns >= limit)) {
                break;
            }
        }
        let refused = self.child.as_ref().and_then(|child| child.failure()).filter(|failure| unsatisfiable && failure.kind != wfc::job::WfcFailureKind::Unsatisfiable);
        if let Some(failure) = refused {
            return self.stop(failure.kind.code());
        }
        if solved || unsatisfiable {
            let payload = self.payload(unsatisfiable, true);
            if let Some(child) = self.child.as_mut() {
                child.begin_close();
            }
            return self.finish_success(unsatisfiable, Some(payload));
        }
        if fresh == 0 {
            return FillRun::Yield;
        }
        if let Some(child) = self.child.as_ref() {
            self.stage = FillStage::of(child.preview(0).stage);
        }
        self.last_payload = self.payload(false, false);
        self.publish_tick(ToolRunState::Running, None, None)
    }

    fn publish_tick(&mut self, state: ToolRunState, reason: Option<(FillReason, &[ToolRunStepArg])>, settled: Option<FillSettled>) -> FillRun {
        if let Some((reason, args)) = reason {
            let _ = self.writer.step(ToolRunStepKind::Info, self.stage.index(), reason.code(), None, args);
        }
        let decided = u64::from(self.last_payload.decided);
        let parts = if matches!(state, ToolRunState::Complete) { part_runs(Self::cell_count(&self.snapshot), code_width(self.tile_ids.len()), PART_TEXT_LIMIT).len() as u64 } else { 0 };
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
                ToolRunCounter { counter: FillCounter::Total.index(), value: self.open_cells },
                ToolRunCounter { counter: FillCounter::Part.index(), value: parts },
                ToolRunCounter { counter: FillCounter::Parts.index(), value: parts },
            ],
            units_per_second: 0.0,
            conflicts: 0,
            steps: semio_framework_tool_run::ToolRunStepRing::new(),
        });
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

    /// 🧯️ Stops the run with a named refusal; the cells decided so far stay as a preview to keep.
    fn fault(&mut self, message: &str) -> FillRun {
        let at = refusal_index(message);
        let _ = self.writer.step(ToolRunStepKind::Danger, self.stage.index(), refusal_reason(at), None, &[]);
        self.last_payload = self.payload(false, true);
        if self.last_payload.decided > 0 {
            self.dispatch_commit();
        }
        self.publish_tick(ToolRunState::Faulted, None, Some(FillSettled::Fault(REFUSALS[at].0.as_bytes().to_vec())))
    }

    /// 🛑️ A search that ran out of backtracks or attempts: the run completes with a named danger step and keeps the decided cells.
    fn stop(&mut self, code: &str) -> FillRun {
        let _ = self.writer.step(ToolRunStepKind::Danger, self.stage.index(), refusal_reason(refusal_index(code)), None, &[]);
        self.last_payload = self.payload(false, true);
        self.stage = FillStage::Complete;
        self.publish_tick(ToolRunState::Complete, None, Some(FillSettled::Complete))
    }

    /// 📮️ Stores the finished collapse in the editor once per run, after its final tick is delivered: a grid too large for one message goes in equal runs of cells.
    fn dispatch_commit(&mut self) {
        if self.committed {
            return;
        }
        let width = code_width(self.tile_ids.len());
        let parts: Vec<Grid3dFillPayload> = match self.codes.as_ref() {
            Some(codes) => {
                let runs = part_runs(Self::cell_count(&self.snapshot), width, PART_TEXT_LIMIT);
                let total = if runs.len() > 1 { runs.len() as u32 } else { 0 };
                runs.iter().zip(0..).map(|(&(first, count), part)| Grid3dFillPayload { first: first as u32, count: count as u32, cells: codes.window(first, count), active: None, wave: Vec::new(), undone: Vec::new(), changed: None, part: if total == 0 { 0 } else { part }, parts: total, ..self.last_payload.clone() }).collect()
            }
            None => vec![self.last_payload.clone()],
        };
        for part in parts {
            let args=semio_framework::dsl_value!({"payloadJson":String::from_utf8(part.encode()).unwrap_or_default()});
            self.port.dispatch(semio_framework::kernel::Effect::DispatchAction{req:semio_plugin::RequestId(semio_framework_job::allocate_operation_id().0),action:"commit-fill".into(),args:Some(args),delay_ms:0});
        }
        self.committed=true;
    }

    fn finish_success(&mut self, contradiction: bool, payload: Option<Grid3dFillPayload>) -> FillRun {
        self.last_payload = payload.unwrap_or_else(|| self.payload(contradiction, true));
        let reason = match (contradiction || self.last_payload.contradiction, self.held.is_empty()) {
            (false, _) => FillReason::Collapsed,
            (true, true) => FillReason::Contradiction,
            (true, false) => FillReason::HeldContradiction,
        };
        let decided = ToolRunStepArg::Unsigned(u64::from(self.last_payload.decided));
                self.stage = FillStage::Complete;
        self.publish_tick(ToolRunState::Complete, Some((reason, &[decided])), Some(FillSettled::Complete))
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
                } else if !self.snapshot.restricted.is_empty() && self.cursor - self.snapshot.pinned.len() < Self::cell_count(&self.snapshot) + self.snapshot.restricted.len() {
                    let step = self.cursor - self.snapshot.pinned.len();
                    match step.checked_sub(Self::cell_count(&self.snapshot)) {
                        None => self.domains.push(wfc::bitset::PatternSet::new_full(self.tile_ids.len())),
                        Some(at) => restrict_domain(&mut self.domains, &self.snapshot, &self.tile_of, &self.snapshot.restricted[at]),
                    }
                    self.cursor += 1;
                } else {
                    let initial = (!self.domains.is_empty()).then(|| std::mem::take(&mut self.domains));
                    let model = self.model.take().ok_or("wfc-grid3d-fill-missing-model")?;
                    let topology = self.topology.take().ok_or("wfc-grid3d-fill-missing-topology")?;
                    let mut fixed = std::mem::take(&mut self.fixed);
                    let pinned: std::collections::BTreeSet<usize> = fixed.iter().map(|(node, _)| node.index()).collect();
                    fixed.extend(self.held.iter().filter(|(index, _)| !pinned.contains(&(*index as usize))).map(|&(index, tile)| (wfc::ids::NodeId::from_index(index as usize), wfc::ids::PatternId::from_index(tile as usize))));
                    self.child = Some(wfc::job::WfcJob::new(operation, model, topology, self.snapshot.solver.job_config(), initial, fixed).with_scope(self.scope.as_ref().map(|cells| cells.iter().map(|index| wfc::ids::NodeId::from_index(*index as usize)).collect())));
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
            self.last_payload = self.payload(false, false);
            context.consume_fuel(1);
            return self.publish_tick(ToolRunState::Running, None, None);
        }
        if let Some(scope) = requested(self.identity.id.app_instance_id, self.identity.id.run, &self.scope) {
            self.restart(scope);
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
                    self.dispatch_commit();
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
            _ => self.publication.as_ref().ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "fill outcome has no staged publication / Füllergebnis hat keine vorbereitete Veröffentlichung"))?.borrow_outcome(descriptor),
        }
    }

    fn begin_close(&mut self) {
        self.closing = true;
        if self.child.is_none() {
            self.child = self.retired.pop();
        }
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
        self.settled.is_none() && self.publication.is_none() && self.child.is_none() && self.retired.is_empty()
    }
}

/// 🏭 Builds the fill run job for the framework ledger; it searches the cells planned or asked for its run.
pub fn build_run_job<A: semio_plugin::ArtifactApp<Snapshot = Grid3dSnapshot>>(request: ToolRunJobRequest<'_, A>) -> Result<Option<ToolRunJob>, Fault> {
    if request.tool_id != TOOL_ID || request.purpose != ToolRunJobPurpose::Run {
        return Ok(None);
    }
    let mut job = Grid3dFillRunJob::new(request.identity, request.snapshot.clone(), request.port.clone());
    if let Some(scope) = run_scope(request.identity.id.app_instance_id, request.identity.id.run) {
        job = job.with_scope(scope);
    }
    Ok(Some(Box::new(job)))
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
        let payload=Grid3dFillPayload{source_revision:vec![7;32],tiles:vec!["x".repeat(semio_framework_tool_run::TOOL_RUN_TICK_BYTES_MAX)],done:true,..Default::default()};
        job.finish_success(false,Some(payload));
        assert!(!port.has_effects());
        assert!(!job.committed);
        let mut driver=semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(semio_framework_job::allocate_operation_id(),semio_framework_job::Generation(1));
        driver.close(&mut job);
    }
    #[test]
    fn the_stored_result_names_the_cell_the_search_failed_at() {
        let identity = ToolRunIdentity::new(semio_framework_tool_run::ToolRunId { app_instance_id: 1, run: 1 }, [7; 32]);
        let port = semio_plugin::ToolRunJobPort::default();
        let mut document = crate::examples::blocks::snapshot();
        (document.width, document.height, document.depth) = (2, 1, 1);
        (document.cell_sizes_x, document.cell_sizes_y, document.cell_sizes_z) = (vec![1.0; 2], vec![1.0], vec![1.0]);
        (document.periodic_x, document.periodic_y, document.periodic_z) = (false, false, false);
        document.rules.clear();
        document.pinned.clear();
        document.masked.clear();
        document.restricted.clear();
        let mut job = Grid3dFillRunJob::new(identity, Arc::new(document), port.clone());
        let mut driver = semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(semio_framework_job::allocate_operation_id(), semio_framework_job::Generation(1));
        for _ in 0..500_000 {
            if job.committed {
                break;
            }
            driver.step(&mut job, 64, |_| ());
        }
        let stored = std::iter::from_fn(|| port.pop_effect())
            .find_map(|effect| match effect {
                semio_framework::kernel::Effect::DispatchAction { args: Some(args), .. } => args.get("payloadJson").and_then(semio_framework_value::DslValue::as_str).and_then(|json| Grid3dFillPayload::decode(json.as_bytes())),
                _ => None,
            })
            .expect("the result is stored");
        assert!(stored.contradiction);
        assert!(stored.conflict.is_some());
        driver.close(&mut job);
    }
    #[test]
    fn a_run_stopped_early_keeps_its_decided_cells() {
        let identity = ToolRunIdentity::new(semio_framework_tool_run::ToolRunId { app_instance_id: 1, run: 1 }, [7; 32]);
        let port = semio_plugin::ToolRunJobPort::default();
        let mut job = Grid3dFillRunJob::new(identity, Arc::new(crate::examples::blocks::snapshot()), port.clone());
        let mut driver = semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(semio_framework_job::allocate_operation_id(), semio_framework_job::Generation(1));
        for _ in 0..500_000 {
            if job.last_payload.decided > 0 {
                break;
            }
            driver.step(&mut job, 1, |_| ());
        }
        assert!(!job.last_payload.done, "the run must still be searching");
        job.stop("wfc-backtrack-budget-exhausted");
        assert!(matches!(job.settled, Some(FillSettled::Complete)), "a stopped search settles the run");
        assert!(job.last_payload.done && !job.last_payload.contradiction && job.last_payload.decided > 0);
        assert!((0..4096).any(|_| { driver.step(&mut job, 64, |_| ()); port.has_effects() }), "the partial collapse is stored");
        driver.close(&mut job);
    }
}
