//! 🌡 Bitmap fill — non-mutating framework tool run. The solver drains headlessly for the step's
//! own time budget. One tick carries the live grid plus every collapse and discard in that burst,
//! so the output window can show choices the search later undoes. `SetSolve` is published only when
//! the run commits.

use crate::editor::bitmap::transient::SetSolve;
use crate::schema::snapshot::{BitmapSnapshot};
use crate::standards::v1::subsets::any::io::text::snapshot::{decode_base64};
use crate::standards::v1::subsets::any::io::text::snapshot::{encode_base64};
use semio_framework_job::{InteractiveJob, InteractiveJobCloseStep, JobOutcomeBorrow, JobOutcomeDescriptor, JobOutcomeKind, JobOutcomeView, RetainedCloneGrant, RetainedCloneProgress, StepContext};
use semio_plugin::Effect;
use semio_plugin::ArtifactApp;
use semio_plugin::Fault;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::RequestId;
use semio_plugin::ToolDefinition;
use semio_plugin::ToolRunJobRequest;
use semio_framework_tool_run::{
    JobKindId, ToolRunCounter, ToolRunCounterDefinition, ToolRunDefinition, ToolRunIdentity, ToolRunProgress, ToolRunReasonDefinition, ToolRunRebasePolicy, ToolRunReconfigurePolicy, ToolRunStageDefinition, ToolRunState, ToolRunStepArg,
    ToolRunStepKind, ToolRunTickWriter, ToolRunTraceKind, ToolRunVerdict,
};
use semio_s_plugin_wfc_engine as engine;
use std::sync::Arc;

//#region 🔖️Constants
pub const TOOL_ID: &str = "fill";
/// 🧮️ Outputs up to this size publish per-pixel candidates with every tick.
pub const BOARD_MAXIMUM_CELLS: usize = 16_384;
const WAVE_MAXIMUM: usize = 1_024;
pub const RUN_JOB_KIND: &str = "s.wfc.bitmap.fill.run";
pub const PAYLOAD_SCHEMA_ID: &str = "s.wfc.bitmap.fill.tick.payload.v1";
pub const COMMIT_SOLVE_ACTION_ID: &str = "commit-fill-solve";
const COMMIT_SOLVE_REQUEST: u64 = 0xbf11_5001;
const FILL_PAYLOAD_SCHEMA: &str = include_str!("🧬️schema/🔣️.json");
/// 👁️ Visible collapses and discards published together, so one paint shows a burst of thinking
/// instead of a single cell after a round trip.
const FILL_VISIBLE_BURST: usize = 48;
const FILL_TRACE_RETAIN: usize = 512;
//#endregion 🔖️Constants

//#region 🧩️Parts
#[path = "🧩️parts/🦀️.rs"]
mod parts;
pub use parts::*;
//#endregion 🧩️Parts

//#region 🎞Payload
/// 👁️ One cell the search tried during a burst. `discarded` marks a collapse the search undid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BitmapFillTraceEvent {
    pub index: u32,
    pub color: u32,
    pub discarded: bool,
}

/// 🎞 Partial or finished bitmap collapse carried in `ToolRunTick::payload`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BitmapFillPayload {
    pub pixels: String,
    pub decided: String,
    pub width: u32,
    pub height: u32,
    pub contradiction: bool,
    pub done: bool,
    pub trace: Vec<BitmapFillTraceEvent>,
    /// 🔢️ Base64, one byte per pixel: how many palette colours it can still take. Empty when the output is too large.
    pub counts: String,
    /// 🌈️ Base64, three bytes per pixel: the share-weighted blend of those colours.
    pub blend: String,
    pub active: Option<u32>,
    pub wave: Vec<u32>,
    pub conflict: Option<u32>,
    pub backtrack: Vec<u32>,
    /// 🧾️ Base64 packed records of the changed pixels; only on a tick (`revision` above 0).
    pub cells: String,
    pub revision: u64,
    pub base: u64,
    pub part: u32,
    pub parts: u32,
}

impl BitmapFillPayload {
    /// 🧮 Number of cells whose `decided` byte is non-zero.
    pub fn decided_count(&self) -> usize {
        decode_base64(&self.decided).map_or(0, |mask| mask.iter().filter(|byte| **byte != 0).count())
    }

    /// 📤 Encode as the normative JSON object.
    pub fn encode_json(&self) -> String {
        let mut text = format!(
            "{{\"pixels\":{},\"decided\":{},\"width\":{},\"height\":{},\"contradiction\":{},\"done\":{},\"trace\":{},\"counts\":{},\"blend\":{},\"active\":{},\"wave\":{},\"conflict\":{},\"backtrack\":{}}}",
            crate::standards::v1::subsets::any::io::text::snapshot::bitmap_json_encode(&self.pixels),
            crate::standards::v1::subsets::any::io::text::snapshot::bitmap_json_encode(&self.decided),
            self.width,
            self.height,
            if self.contradiction { "true" } else { "false" },
            if self.done { "true" } else { "false" },
            trace_json(&self.trace),
            crate::standards::v1::subsets::any::io::text::snapshot::bitmap_json_encode(&self.counts),
            crate::standards::v1::subsets::any::io::text::snapshot::bitmap_json_encode(&self.blend),
            optional_json(self.active),
            list_json(&self.wave),
            optional_json(self.conflict),
            list_json(&self.backtrack),
        );
        if self.revision != 0 {
            text.pop();
            text.push_str(&format!(",\"cells\":{},\"revision\":{},\"base\":{},\"part\":{},\"parts\":{}}}", crate::standards::v1::subsets::any::io::text::snapshot::bitmap_json_encode(&self.cells), self.revision, self.base, self.part, self.parts));
        }
        text
    }

    /// 📥 Decode the normative JSON object.
    pub fn decode_json(text: &str) -> Option<Self> {
        let value = semio_framework_pack_json::parse(text, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()?;
        Self::decode_value(&value)
    }

    /// 📥 Reads the validated JSON value using the same permissive field rules.
    pub fn decode_value(value: &semio_framework_pack_json::Value) -> Option<Self> {
        let object = value.as_object()?;
        Some(Self {
            pixels: object.get("pixels")?.as_str()?.to_owned(),
            decided: object.get("decided")?.as_str()?.to_owned(),
            width: object.get("width")?.as_u64()? as u32,
            height: object.get("height")?.as_u64()? as u32,
            contradiction: object.get("contradiction")?.as_bool()?,
            done: object.get("done")?.as_bool()?,
            trace: decode_trace(object.get("trace")),
            counts: object.get("counts").and_then(|value| value.as_str()).unwrap_or_default().to_owned(),
            blend: object.get("blend").and_then(|value| value.as_str()).unwrap_or_default().to_owned(),
            active: object.get("active").and_then(|value| value.as_u64()).map(|value| value as u32),
            wave: decode_list(object.get("wave")),
            conflict: object.get("conflict").and_then(|value| value.as_u64()).map(|value| value as u32),
            backtrack: decode_list(object.get("backtrack")),
            cells: object.get("cells").and_then(|value| value.as_str()).unwrap_or_default().to_owned(),
            revision: object.get("revision").and_then(|value| value.as_u64()).unwrap_or_default(),
            base: object.get("base").and_then(|value| value.as_u64()).unwrap_or_default(),
            part: object.get("part").and_then(|value| value.as_u64()).unwrap_or_default() as u32,
            parts: object.get("parts").and_then(|value| value.as_u64()).unwrap_or_default() as u32,
        })
    }

    /// 🗜 The SetSolve transient this finished payload writes on commit.
    pub fn to_set_solve(&self) -> SetSolve {
        SetSolve {
            output_pixels: if self.contradiction || self.pixels.is_empty() { None } else { Some(self.pixels.clone()) },
            output_decided: (!self.contradiction && self.decided_count() < (self.width as usize).saturating_mul(self.height as usize)).then(|| self.decided.clone()),
            contradiction: self.contradiction,
            output_width: self.width,
            output_height: self.height, source_revision: String::new(),
        }
    }

    /// 🖼 Palette indices plus a decided mask for rendering.
    pub fn render_indices(&self) -> (Vec<u8>, Vec<bool>) {
        let pixels = decode_base64(&self.pixels).unwrap_or_default();
        let decided = decode_base64(&self.decided).unwrap_or_default();
        let cells = (self.width as usize).saturating_mul(self.height as usize);
        let mut mask = vec![false; cells];
        let mut indices = vec![0u8; cells];
        for index in 0..cells {
            let is_decided = decided.get(index).copied().unwrap_or(0) != 0;
            mask[index] = is_decided;
            if is_decided {
                indices[index] = pixels.get(index).copied().unwrap_or(0);
            }
        }
        (indices, mask)
    }
}

/// 📜 Normative JSON Schema leaf for the tick payload.
pub fn payload_schema_text() -> &'static str {
    FILL_PAYLOAD_SCHEMA
}

/// 🏗 Build a payload from an in-process assignment map.
pub fn payload_from_assignment(width: u32, height: u32, cells: &[(usize, u8)], contradiction: bool, done: bool) -> BitmapFillPayload {
    let total = (width as usize).saturating_mul(height as usize);
    let mut pixels = vec![0u8; total];
    let mut decided = vec![0u8; total];
    for &(index, color) in cells {
        if index < total {
            pixels[index] = color;
            decided[index] = 1;
        }
    }
    BitmapFillPayload { pixels: encode_base64(&pixels), decided: encode_base64(&decided), width, height, contradiction, done, ..Default::default() }
}

fn optional_json(value: Option<u32>) -> String {
    value.map_or_else(|| "null".to_string(), |value| value.to_string())
}

fn list_json(values: &[u32]) -> String {
    format!("[{}]", values.iter().map(u32::to_string).collect::<Vec<_>>().join(","))
}

fn decode_list(value: Option<&semio_framework_pack_json::Value>) -> Vec<u32> {
    value.and_then(|value| value.as_array()).map(|items| items.iter().filter_map(|item| item.as_u64().map(|value| value as u32)).collect()).unwrap_or_default()
}

fn trace_json(trace: &[BitmapFillTraceEvent]) -> String {
    let mut out = String::from("[");
    for (index, event) in trace.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        out.push_str(&format!("{{\"index\":{},\"color\":{},\"discarded\":{}}}", event.index, event.color, if event.discarded { "true" } else { "false" }));
    }
    out.push(']');
    out
}

fn decode_trace(value: Option<&semio_framework_pack_json::Value>) -> Vec<BitmapFillTraceEvent> {
    let Some(items) = value.and_then(|value| value.as_array()) else { return Vec::new() };
    items.iter().filter_map(|item| {
        let item = item.as_object()?;
        Some(BitmapFillTraceEvent { index: item.get("index")?.as_u64()? as u32, color: item.get("color")?.as_u64()? as u32, discarded: item.get("discarded")?.as_bool()? })
    }).collect()
}
//#endregion 🎞Payload

//#region 🔖️Definition
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FillStage {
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
    const ALL: [Self; 10] = [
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

    fn index(self) -> u16 {
        self as u16
    }

    fn id(self) -> &'static str {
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

    fn label(self) -> LocalizedLabel {
        match self {
            Self::InitializeDomains => LocalizedLabel::native("Preparing options", "Optionen werden vorbereitet"),
            Self::FindMinimumEntropySlot => LocalizedLabel::native("Finding minimum entropy", "Minimale Entropie wird gesucht"),
            Self::ChooseCandidate => LocalizedLabel::native("Choosing a candidate", "Kandidat wird gewählt"),
            Self::PropagateCompatibilityEdge => LocalizedLabel::native("Propagating compatibility", "Kompatibilität wird weitergegeben"),
            Self::DetectContradiction => LocalizedLabel::native("Detecting contradiction", "Widerspruch wird erkannt"),
            Self::BacktrackTrailEntry => LocalizedLabel::native("Backtracking", "Rücksprung"),
            Self::CommitSlot => LocalizedLabel::native("Committing a pixel", "Pixel wird festgelegt"),
            Self::MaterializeCheckpoint => LocalizedLabel::native("Saving checkpoint", "Zwischenstand wird gespeichert"),
            Self::MaterializeCommit => LocalizedLabel::native("Materializing commit", "Ergebnis wird erstellt"),
            Self::Complete => LocalizedLabel::native("Complete", "Abgeschlossen"),
        }
    }

    fn of(stage: engine::job::WfcStage) -> Self {
        match stage {
            engine::job::WfcStage::InitializeDomains => Self::InitializeDomains,
            engine::job::WfcStage::FindMinimumEntropySlot => Self::FindMinimumEntropySlot,
            engine::job::WfcStage::ChooseCandidate => Self::ChooseCandidate,
            engine::job::WfcStage::PropagateCompatibilityEdge => Self::PropagateCompatibilityEdge,
            engine::job::WfcStage::DetectContradiction => Self::DetectContradiction,
            engine::job::WfcStage::BacktrackTrailEntry => Self::BacktrackTrailEntry,
            engine::job::WfcStage::CommitSlot => Self::CommitSlot,
            engine::job::WfcStage::MaterializeCheckpoint => Self::MaterializeCheckpoint,
            engine::job::WfcStage::MaterializeCommit => Self::MaterializeCommit,
            engine::job::WfcStage::Complete => Self::Complete,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FillCounter {
    Observations,
    Decided,
    Backtracks,
    Total,
    Part,
    Parts,
}

impl FillCounter {
    const ALL: [Self; 6] = [Self::Observations, Self::Decided, Self::Backtracks, Self::Total, Self::Part, Self::Parts];

    fn index(self) -> u16 {
        self as u16
    }

    fn id(self) -> &'static str {
        match self {
            Self::Observations => "observations",
            Self::Decided => "decided",
            Self::Backtracks => "backtracks",
            Self::Total => "total",
            Self::Part => "part",
            Self::Parts => "parts",
        }
    }

    fn label(self) -> LocalizedLabel {
        match self {
            Self::Observations => LocalizedLabel::native("Observations", "Beobachtungen"),
            Self::Decided => LocalizedLabel::native("Decided cells", "Festgelegte Zellen"),
            Self::Backtracks => LocalizedLabel::native("Backtracks", "Rücksprünge"),
            Self::Total => LocalizedLabel::native("Total", "Gesamt"),
            Self::Part => LocalizedLabel::native("List part", "Listenteil"),
            Self::Parts => LocalizedLabel::native("List parts", "Listenteile"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FillReason {
    Collapsed,
    Contradiction,
    Cancelled,
    Fault,
    BacktrackBudgetExhausted,
    AttemptsExhausted,
    KeptContradiction,
}

impl FillReason {
    const ALL: [Self; 7] = [Self::Collapsed, Self::Contradiction, Self::Cancelled, Self::Fault, Self::BacktrackBudgetExhausted, Self::AttemptsExhausted, Self::KeptContradiction];

    /// 🧯️ The reason one engine failure kind is reported under.
    fn of_failure(kind: engine::job::WfcFailureKind) -> Self {
        match kind {
            engine::job::WfcFailureKind::Unsatisfiable => Self::Contradiction,
            engine::job::WfcFailureKind::BacktrackBudgetExhausted => Self::BacktrackBudgetExhausted,
            engine::job::WfcFailureKind::AttemptsExhausted => Self::AttemptsExhausted,
        }
    }

    fn code(self) -> u16 {
        self as u16
    }

    fn id(self) -> &'static str {
        match self {
            Self::Collapsed => "collapsed",
            Self::Contradiction => "contradiction",
            Self::Cancelled => "cancelled",
            Self::Fault => "fault",
            Self::BacktrackBudgetExhausted => "backtrack-budget-exhausted",
            Self::AttemptsExhausted => "attempts-exhausted",
            Self::KeptContradiction => "kept-contradiction",
        }
    }

    fn verdict(self) -> ToolRunVerdict {
        match self {
            Self::Collapsed => ToolRunVerdict::Success,
            Self::Cancelled => ToolRunVerdict::Warning,
            Self::Contradiction | Self::KeptContradiction | Self::Fault | Self::BacktrackBudgetExhausted | Self::AttemptsExhausted => ToolRunVerdict::Danger,
        }
    }

    fn template(self) -> LocalizedLabel {
        match self {
            Self::Collapsed => LocalizedLabel::native("Collapsed: {0} pixels decided", "Kollabiert: {0} Pixel entschieden"),
            Self::Contradiction => LocalizedLabel::native("No solution fits these rules. Relax a rule or remove a pin, then solve again.", "Keine Lösung erfüllt diese Regeln. Eine Regel lockern oder eine angeheftete Zelle lösen und erneut starten."),
            Self::Cancelled => LocalizedLabel::native("Cancelled", "Abgebrochen"),
            Self::KeptContradiction => LocalizedLabel::native("No solution: keeping the shown pixels may be the reason. Solve again to start without them.", "Keine Lösung: Die beibehaltenen Pixel können der Grund sein. Erneut lösen, um ohne sie zu beginnen."),
            Self::Fault => LocalizedLabel::native("The solver stopped because of an internal error. Solve again.", "Der Löser wurde durch einen internen Fehler beendet. Erneut lösen."),
            Self::BacktrackBudgetExhausted => LocalizedLabel::native("The search gave up after too many backtracks. Raise the backtrack limit or relax the rules.", "Die Suche wurde nach zu vielen Rücksprüngen abgebrochen. Rücksprunggrenze erhöhen oder Regeln lockern."),
            Self::AttemptsExhausted => LocalizedLabel::native("Every attempt ran into a contradiction. Allow more attempts or relax the rules.", "Jeder Versuch endete in einem Widerspruch. Mehr Versuche erlauben oder Regeln lockern."),
        }
    }
}

/// 🛠️ Stitched into the editor manifest by `crate::editor::bitmap::create_bitmap_editor`.
pub fn definition(output_window: &str) -> ToolDefinition {
    ToolDefinition { run: Some(run_definition(output_window)), ..::semio_framework_async::poll::resolve_ready(ToolDefinition::new(TOOL_ID, LocalizedLabel::native("Fill", "Füllen"), "paint-bucket")) }
}

/// ⏯️ Read-only collapse: restart on base or settings change, no provisional document ops.
pub fn run_definition(output_window: &str) -> ToolRunDefinition {
    ToolRunDefinition { receiving: semio_framework_tool_run::ToolRunReceivingLimits::REPORTS,
        mutating: false,
        finalization: Default::default(),
        surface: Default::default(),
        rebase: ToolRunRebasePolicy::Restart,
        reconfigure: ToolRunReconfigurePolicy::Restart,
        unit: LocalizedLabel::native("steps", "Schritte"),
        stages: FillStage::ALL.iter().map(|stage| ToolRunStageDefinition { id: stage.id().into(), label: stage.label() }).collect(),
        counters: FillCounter::ALL.iter().map(|counter| ToolRunCounterDefinition { id: counter.id().into(), label: counter.label() }).collect(),
        reasons: FillReason::ALL.iter().map(|reason| ToolRunReasonDefinition { code: reason.code(), id: reason.id().into(), verdict: reason.verdict(), template: reason.template() }).collect(),
        trace: ToolRunTraceKind::None,
        run_job: JobKindId::new(RUN_JOB_KIND),
        revalidate_job: None,
        settings: Default::default(),
        windows: vec![output_window.into()],
        member: None,
    }
}

/// 🚀 Host effect that starts the run `tool_id`, addressed at one window when given.
pub fn start_effect(tool_id: &str, window_id: Option<&str>) -> Effect {
    let args = std::iter::once((semio_framework_tool_run::TOOL_RUN_ARG_TOOL_ID.to_string(), semio_framework_pack_json::Value::from(tool_id))).chain(window_id.map(|id| (semio_framework_tool_run::TOOL_RUN_ARG_WINDOW_ID.to_string(), semio_framework_pack_json::Value::from(id))));
    Effect::DispatchAction {
        req: RequestId(COMMIT_SOLVE_REQUEST ^ 1),
        action: semio_framework_tool_run::TOOL_RUN_START_ACTION_ID.into(),
        args: Some(semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::object(args.collect::<Vec<_>>()))),
        delay_ms: 0,
    }
}
/// ⏯️ Host effect that resumes the primary run, which then takes what was left for it.
pub fn resume_effect() -> Effect {
    Effect::DispatchAction { req: RequestId(COMMIT_SOLVE_REQUEST ^ 2), action: semio_framework_tool_run::TOOL_RUN_RESUME_ACTION_ID.into(), args: None, delay_ms: 0 }
}
//#endregion 🔖️Definition

//#region 🧵️Job
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PrepStage {
    Compile,
    Child,
    Done,
}

/// 🚦️ What one bounded fill run decided before any outcome is lent.
enum FillRun {
    Yield,
    Cancelled,
    Staged,
    Complete,
}

/// ⏯️ Interactive fill run: one prep unit, then one `WfcJob::step` per framework step.
pub struct BitmapFillRunJob {
    operation: semio_framework_job::Operation,
    snapshot: Arc<BitmapSnapshot>,
    identity: ToolRunIdentity,
    port: semio_plugin::ToolRunJobPort,
    writer: ToolRunTickWriter,
    prep: PrepStage,
    parts: Option<crate::inferences::BitmapCollapseParts>,
    child: Option<engine::job::WfcJob<engine::grid2d::Grid2dTopology>>,
    last_payload: Option<BitmapFillPayload>,
    committed_solve: Option<SetSolve>,
    pending_tick: bool,
    pending_finish: Option<bool>,
    publication: Option<Box<engine::job::Publication>>,
    closing: bool,
    trace: Vec<BitmapFillTraceEvent>,
    visible_turns: u64,
    scope: Option<Vec<u32>>,
    board: BitmapFillBoard,
    changed: Vec<engine::ids::NodeId>,
    fresh: std::collections::BTreeMap<u32, BitmapFillCell>,
    fresh_colors: std::collections::BTreeMap<u32, BitmapColorSet>,
    scoped: Option<std::collections::BTreeSet<u32>>,
    revision: u64,
    outbox: std::collections::VecDeque<BitmapFillPayload>,
    outbox_tick: Option<(FillStage, FillReason, ToolRunState)>,
    commit_due: bool,
    undelivered: bool,
    asked: u64,
    held: Vec<(u32, u8)>,
    retired: Vec<engine::job::WfcJob<engine::grid2d::Grid2dTopology>>,
}

impl BitmapFillRunJob {
    /// 🏗 Build from a tool-run request.
    pub fn from_request<A: ArtifactApp<Snapshot = BitmapSnapshot>>(request: ToolRunJobRequest<'_, A>) -> Result<Self, Fault> {
        Ok(Self::new(request.identity, request.port.clone(), request.snapshot.as_ref().clone(), semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(u64::from(request.identity.generation)), request.snapshot.seed)))
    }

    /// 🎯️ Restricts the run to these row-major pixels.
    pub fn with_scope(mut self, scope: Vec<u32>) -> Self {
        self.scope = Some(scope);
        self
    }

    /// 🏗 Build a fresh run over `snapshot`.
    pub fn new(identity: ToolRunIdentity, port: semio_plugin::ToolRunJobPort, snapshot: BitmapSnapshot, operation: semio_framework_job::Operation) -> Self {
        let ask = BitmapFillAsks::open(identity.id, identity.generation);
        Self {
            operation,
            snapshot: Arc::new(snapshot),
            identity,
            port,
            writer: ToolRunTickWriter::new(identity),
            prep: PrepStage::Compile,
            parts: None,
            child: None,
            last_payload: None,
            committed_solve: None,
            pending_tick: false,
            pending_finish: None,
            publication: None,
            closing: false,
            trace: Vec::new(),
            visible_turns: 0,
            scope: ask.scope,
            board: BitmapFillBoard::default(),
            changed: Vec::new(),
            fresh: Default::default(),
            fresh_colors: Default::default(),
            scoped: None,
            revision: 0,
            outbox: Default::default(),
            outbox_tick: None,
            commit_due: false,
            undelivered: false,
            asked: ask.serial,
            held: Vec::new(),
            retired: Vec::new(),
        }
    }

    /// 🙋️ Takes a request left during the run: every pixel of a full run just goes on; another selection searches anew with
    /// every pixel decided so far held.
    fn take_ask(&mut self, ask: BitmapFillAsk) {
        self.asked = ask.serial;
        if ask.scope.is_none() && self.scope.is_none() {
            return;
        }
        self.held = self.board.cells.iter().zip(0..).filter(|(cell, _)| cell.decided).map(|(cell, index): (&BitmapFillCell, u32)| (index, cell.color)).collect();
        self.scope = ask.scope;
        if let Some(mut child) = self.child.take() {
            InteractiveJob::begin_close(&mut child);
            self.retired.push(child);
        }
        self.parts = None;
        self.prep = PrepStage::Compile;
        self.pending_finish = None;
        self.pending_tick = false;
        self.trace.clear();
    }

    /// 📌️ The document the search compiles: held pixels count as pinned.
    fn searched(&self) -> std::borrow::Cow<'_, BitmapSnapshot> {
        if self.held.is_empty() {
            return std::borrow::Cow::Borrowed(self.snapshot.as_ref());
        }
        let mut document = self.snapshot.as_ref().clone();
        let width = document.output.width.max(1);
        let pinned: std::collections::BTreeSet<u32> = document.pinned.iter().map(|pin| pin.y * width + pin.x).collect();
        document.pinned.extend(self.held.iter().filter(|(index, _)| !pinned.contains(index)).map(|&(index, color)| crate::schema::snapshot::BitmapPinnedPixel { x: index % width, y: index / width, color: u32::from(color) }));
        std::borrow::Cow::Owned(document)
    }

    fn remember(&mut self, event: BitmapFillTraceEvent) {
        self.trace.push(event);
        if self.trace.len() > FILL_TRACE_RETAIN {
            let overflow = self.trace.len() - FILL_TRACE_RETAIN;
            self.trace.drain(0..overflow);
        }
    }

    /// 👀 Last tick payload published by this job.
    pub fn last_payload(&self) -> Option<&BitmapFillPayload> {
        self.last_payload.as_ref()
    }

    /// 🗜 SetSolve produced on a successful commit — `None` after abort or before commit.
    pub fn committed_solve(&self) -> Option<&SetSolve> {
        self.committed_solve.as_ref()
    }

    /// 🧮️ Adds what every pixel can still become and what the search is touching.
    fn annotate(&mut self, payload: &mut BitmapFillPayload) {
        let cells = (self.snapshot.output.width as usize).saturating_mul(self.snapshot.output.height as usize);
        let Some(child) = self.child.as_ref() else { return };
        if cells > BOARD_MAXIMUM_CELLS || payload.done {
            return;
        }
        let activity = child.activity();
        payload.active = activity.active.map(|node| node.index() as u32);
        payload.wave = activity.wave.iter().take(WAVE_MAXIMUM).map(|node| node.index() as u32).collect();
        payload.conflict = activity.contradiction.map(|node| node.index() as u32);
        payload.backtrack = activity.backtrack.iter().take(WAVE_MAXIMUM).map(|node| node.index() as u32).collect();
    }

    /// 🔄️ Folds the pixels the engine reports as changed into the board and remembers them for the next tick; only pixels in the run's scope are decided.
    fn sync_board(&mut self) {
        let cells = (self.snapshot.output.width as usize).saturating_mul(self.snapshot.output.height as usize);
        let (Some(child), Some(parts)) = (self.child.as_mut(), self.parts.as_ref()) else { return };
        if self.board.cells.len() != cells {
            self.board = BitmapFillBoard::new(cells);
        }
        self.changed.clear();
        child.drain_changed(&mut self.changed);
        for node in &self.changed {
            let index = node.index();
            let Some(domain) = child.domain(*node) else { continue };
            if index >= cells {
                continue;
            }
            let chosen = domain.first_set().filter(|_| domain.count_ones() == 1).map(|pattern| parts.decoder.anchor_tile(pattern).get() as u8);
            let held = self.held.binary_search_by_key(&(index as u32), |held| held.0).ok().map(|at| self.held[at].1);
            let decided = held.or_else(|| chosen.filter(|_| self.scoped.as_ref().is_none_or(|scope| scope.contains(&(index as u32)))));
            let mut cell = BitmapFillCell { decided: decided.is_some(), color: decided.unwrap_or_default(), ..Default::default() };
            if cells <= BOARD_MAXIMUM_CELLS {
                let shares = crate::inferences::bitmap_color_shares(&parts.model, &parts.decoder, domain);
                cell.count = shares.len().min(usize::from(u8::MAX)) as u8;
                cell.blend.copy_from_slice(&crate::inferences::bitmap_blend(&self.snapshot.input.palette, &shares)[..3]);
                let mut colors = BitmapColorSet::default();
                for share in &shares {
                    colors[(share.color / 64) as usize % 4] |= 1 << (share.color % 64);
                }
                self.fresh_colors.insert(index as u32, colors);
            }
            if self.board.set(index as u32, cell) {
                self.fresh.insert(index as u32, cell);
            }
        }
    }

    /// 🪫️ Whether the search gave up on a budget: its domains are reset then, so the board keeps what was decided.
    fn stopped_early(&self) -> bool {
        self.child.as_ref().and_then(|job| job.failure()).is_some_and(|failure| failure.kind != engine::job::WfcFailureKind::Unsatisfiable)
    }

    fn publish_tick(&mut self, _context: &mut StepContext<'_>, mut head: BitmapFillPayload, stage: FillStage, reason: FillReason, state: ToolRunState) -> FillRun {
        self.annotate(&mut head);
        head.revision = self.revision + 1;
        head.base = self.revision;
        let records = pack_records(std::mem::take(&mut self.fresh));
        self.outbox = split_records(&records).into_iter().map(|(part, parts, cells)| {
            let first = part == 0;
            BitmapFillPayload { cells, part, parts, trace: if first { head.trace.clone() } else { Vec::new() }, wave: if first { head.wave.clone() } else { Vec::new() }, backtrack: if first { head.backtrack.clone() } else { Vec::new() }, ..head.clone() }
        }).collect();
        self.outbox_tick = Some((stage, reason, state));
        self.publish_next()
    }

    /// 📨️ Publishes the next part of the pending tick; the run settles and the result is handed over only with the last one.
    fn publish_next(&mut self) -> FillRun {
        let (Some((stage, reason, state)), Some(payload)) = (self.outbox_tick, self.outbox.pop_front()) else { return FillRun::Yield };
        let last = self.outbox.is_empty();
        let decided = self.board.decided() as u64;
        let observations = self.child.as_ref().map(|job| job.preview(0).observations).unwrap_or(0);
        let backtracks = self.child.as_ref().map(|job| job.preview(0).backtracks).unwrap_or(0);
        let total = (self.snapshot.output.width as u64).saturating_mul(self.snapshot.output.height as u64);
        let mut counters = vec![
            ToolRunCounter { counter: FillCounter::Observations.index(), value: observations },
            ToolRunCounter { counter: FillCounter::Decided.index(), value: decided },
            ToolRunCounter { counter: FillCounter::Backtracks.index(), value: backtracks },
            ToolRunCounter { counter: FillCounter::Total.index(), value: total },
        ];
        if payload.parts > 1 {
            counters.push(ToolRunCounter { counter: FillCounter::Part.index(), value: u64::from(payload.part) + 1 });
            counters.push(ToolRunCounter { counter: FillCounter::Parts.index(), value: u64::from(payload.parts) });
        }
        let progress = ToolRunProgress {
            identity: self.identity,
            sequence: 0,
            state: if last { state } else { ToolRunState::Running },
            stage: stage.index(),
            completed: self.visible_turns,
            total: None,
            counters,
            units_per_second: 0.0,
            conflicts: 0,
            steps: semio_framework_tool_run::ToolRunStepRing::new(),
        };
        if last {
            let kind = if matches!(reason, FillReason::BacktrackBudgetExhausted | FillReason::AttemptsExhausted) { ToolRunStepKind::Danger } else { ToolRunStepKind::Info };
            let _ = self.writer.step(kind, stage.index(), reason.code(), None, &[ToolRunStepArg::Unsigned(decided)]);
        }
        self.writer.progress(progress);
        self.writer.payload(payload.encode_json().into_bytes());
        let Some(tick) = self.writer.finish() else {
            return self.fault("wfc.bitmap.solve.internal-error");
        };
        let Ok(bytes) = tick.encode() else {
            return self.fault("wfc.bitmap.solve.internal-error");
        };
        BitmapFillFolds::bind(self.identity.id, self.identity.base_revision);
        BitmapFillFolds::take(self.identity.id, &payload);
        if last {
            BitmapFillFolds::paint(self.identity.id, std::mem::take(&mut self.fresh_colors));
            self.revision = payload.revision;
        }
        if payload.part == 0 {
            self.last_payload = Some(payload);
        }
        self.publication = Some(engine::job::Publication::new(engine::job::PublicationKind::Preview, bytes, Vec::new()));
        if last {
            self.undelivered = std::mem::take(&mut self.commit_due);
        }
        FillRun::Staged
    }

    fn finish_child(&mut self, context: &mut StepContext<'_>, contradiction: bool) -> FillRun {
        if self.closing || context.is_cancelled() { return FillRun::Cancelled; }
        let width = self.snapshot.output.width;
        let height = self.snapshot.output.height;
        let cells = (width as usize).saturating_mul(height as usize);
        if self.board.cells.len() != cells {
            self.board = BitmapFillBoard::new(cells);
        }
        let stopped = self.stopped_early();
        let contradiction = contradiction && !stopped;
        let head = BitmapFillPayload { width, height, contradiction, done: true, trace: self.trace.clone(), ..Default::default() };
        self.prep = PrepStage::Done;
        BitmapFillAsks::close(self.identity.id, self.identity.generation);
        self.commit_due = true;
        let reason = if contradiction || stopped { self.child.as_ref().and_then(|job| job.failure()).map_or(FillReason::Contradiction, |failure| FillReason::of_failure(failure.kind)) } else { FillReason::Collapsed };
        let reason = if reason == FillReason::Contradiction && !self.held.is_empty() { FillReason::KeptContradiction } else { reason };
        self.publish_tick(context, head, FillStage::Complete, reason, ToolRunState::Complete)
    }

    fn color_of(&self, pattern: u32) -> Option<u32> {
        let parts = self.parts.as_ref()?;
        Some(parts.decoder.anchor_tile(engine::ids::PatternId(pattern)).get())
    }

    /// 📤️ Hands the finished result to the editor once its final tick is delivered, in parts when one message would be too large.
    fn commit_solve(&mut self) {
        let Some(head) = self.last_payload.as_ref() else { return };
        let mut solve = self.board.view(head).to_set_solve();
        solve.source_revision = crate::standards::v1::subsets::any::io::text::snapshot::encode_base64(&self.identity.base_revision);
        let pixels = solve.output_pixels.clone().unwrap_or_default();
        let decided = solve.output_decided.clone().unwrap_or_default();
        let size = if pixels.len() + decided.len() <= PART_BYTES { usize::MAX } else { PART_BYTES / 2 };
        let parts = pixels.len().max(decided.len()).div_ceil(size).max(1);
        let slice = |text: &str, part: usize| text.get(part.saturating_mul(size).min(text.len())..(part + 1).saturating_mul(size).min(text.len())).unwrap_or_default().to_string();
        for part in 0..parts {
            let args = semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::object([
                ("pixels".to_string(), slice(&pixels, part).into()),
                ("decided".to_string(), slice(&decided, part).into()),
                ("contradiction".to_string(), solve.contradiction.into()),
                ("width".to_string(), f64::from(solve.output_width).into()),
                ("height".to_string(), f64::from(solve.output_height).into()),
                ("sourceRevision".to_string(), solve.source_revision.clone().into()),
                ("part".to_string(), (part as f64).into()),
                ("parts".to_string(), (if parts > 1 { parts as f64 } else { 0.0 }).into()),
            ]));
            self.port.dispatch(Effect::DispatchAction { req: RequestId(COMMIT_SOLVE_REQUEST + part as u64), action: COMMIT_SOLVE_ACTION_ID.into(), args: Some(args), delay_ms: 0 });
        }
        self.committed_solve = Some(solve);
    }

    fn drain_child(&mut self, context: &mut StepContext<'_>) -> FillRun {
        if self.child.is_none() {
            return self.fault("wfc.bitmap.solve.internal-error");
        }
        let cells = (self.snapshot.output.width as usize).saturating_mul(self.snapshot.output.height as usize);
        let mut flips = Vec::new();
        let mut trace = 0usize;
        let mut discarded = false;
        let mut solved = false;
        let mut unsatisfiable = false;
        loop {
            if context.is_cancelled() {
                self.committed_solve = None;
                return FillRun::Cancelled;
            }
            if context.fuel_exhausted() || context.deadline_exceeded() {
                break;
            }
            let previous_visible = trace;
            let pulse = self.child.as_mut().expect("child").advance_one();
            context.consume_fuel(1);
            self.child.as_mut().expect("child").drain_visible(&mut flips);
            for flip in flips.drain(..) {
                let index = flip.node as usize;
                if index >= cells {
                    continue;
                }
                if let Some(color) = self.color_of(flip.pattern) {
                    self.remember(BitmapFillTraceEvent { index: flip.node, color, discarded: flip.discarded });
                    discarded |= flip.discarded;
                    trace += 1;
                }
            }
            if trace > previous_visible {
                self.visible_turns = self.visible_turns.saturating_add(1);
                if !self.stopped_early() {
                    self.sync_board();
                }
            }
            match pulse {
                engine::job::SearchPulse::Solved => {
                    solved = true;
                    break;
                }
                engine::job::SearchPulse::Unsatisfiable => {
                    unsatisfiable = true;
                    break;
                }
                engine::job::SearchPulse::Collapsed { .. } | engine::job::SearchPulse::Discarded { .. } | engine::job::SearchPulse::Worked => {}
            }
            if trace >= FILL_VISIBLE_BURST || (trace > 0 && context.semantic_step_limit().is_some_and(|limit| self.visible_turns >= limit)) {
                break;
            }
        }
        if !self.stopped_early() && (solved || unsatisfiable || trace > 0) {
            self.sync_board();
        }
        if solved || unsatisfiable {
            self.child.as_mut().expect("terminal child").begin_close();
            if !discarded {
                return self.finish_child(context, unsatisfiable);
            }
            self.pending_finish = Some(unsatisfiable);
        }
        if trace == 0 {
            return FillRun::Yield;
        }
        let head = BitmapFillPayload { width: self.snapshot.output.width, height: self.snapshot.output.height, trace: self.trace.clone(), ..Default::default() };
        let stage = if self.pending_finish.is_some() {
            FillStage::BacktrackTrailEntry
        } else {
            self.child.as_ref().map(|job| FillStage::of(job.preview(0).stage)).unwrap_or(FillStage::ChooseCandidate)
        };
        self.publish_tick(context, head, stage, FillReason::Collapsed, ToolRunState::Running)
    }

    fn fault(&mut self, message: &str) -> FillRun {
        self.publication = Some(engine::job::Publication::new(engine::job::PublicationKind::Fault, message.as_bytes().to_vec(), Vec::new()));
        FillRun::Staged
    }

    /// ⏭️ Runs one bounded preparation unit or child span; payloads are staged, never lent from here.
    fn run(&mut self, context: &mut StepContext<'_>) -> FillRun {
        if !self.outbox.is_empty() {
            return self.publish_next();
        }
        if !matches!(self.prep, PrepStage::Done) {
            if let Some(ask) = BitmapFillAsks::since(self.identity.id, self.asked) {
                self.take_ask(ask);
            }
        }
        if let Some(contradiction) = self.pending_finish.take() {
            return self.finish_child(context, contradiction);
        }
        if self.pending_tick {
            self.pending_tick = false;
            let payload = self.last_payload.clone().unwrap_or_else(|| BitmapFillPayload { width: self.snapshot.output.width, height: self.snapshot.output.height, ..Default::default() });
            let stage = self.child.as_ref().map(|job| FillStage::of(job.preview(0).stage)).unwrap_or(FillStage::CommitSlot);
            return self.publish_tick(context, payload, stage, FillReason::Collapsed, ToolRunState::Running);
        }
        match self.prep {
            PrepStage::Compile => {
                let compiled = crate::inferences::compile_bitmap_collapse(self.searched().as_ref());
                match compiled {
                    Ok(mut parts) => {
                        let model = parts.model.clone();
                        let topology = parts.topology.clone();
                        let domains = parts.domains.take();
                        let scope = self.scope.as_ref().map(|cells| cells.iter().map(|cell| engine::ids::NodeId::from_index(*cell as usize)).collect());
                        self.parts = Some(parts);
                        self.scoped = self.scope.as_ref().map(|cells| cells.iter().copied().chain(self.held.iter().map(|(index, _)| *index)).collect());
                        let operation = semio_framework_job::Operation::new(context.operation(), semio_framework_job::RevisionId(0), context.generation(), self.snapshot.seed);
                        self.operation = operation;
                        self.child = Some(engine::job::WfcJob::new(operation, model, topology, self.snapshot.solver.job_config(), domains, Vec::new()).with_scope(scope));
                        self.prep = PrepStage::Child;
                        FillRun::Yield
                    }
                    Err(error) => self.fault(&error),
                }
            }
            PrepStage::Child => self.drain_child(context),
            PrepStage::Done => {
                if std::mem::take(&mut self.undelivered) {
                    self.commit_solve();
                }
                FillRun::Complete
            }
        }
    }

    /// 🤝️ Closes the lent tick turn by turn from the next step's own wallet.
    fn retire_delivered<'a>(&'a mut self, context: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, semio_framework_job::OriginalTurnFailure> {
        semio_s_plugin_wfc_engine::job::close_publication_step(&mut self.publication, context)?;
        Ok(None)
    }

    /// 📏️ Quotes the next close turn: the staged publication, then the child's own frontier.
    fn close_demands(&self) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        if self.publication.is_some() { return semio_s_plugin_wfc_engine::job::publication_retirement_demands(&self.publication); }
        if let Some(child) = self.child.as_ref() {
            return Ok(semio_framework_value::RetirementDemand { copy_bytes: child.next_close_copy_byte_demand()?, capacity_bytes: child.next_close_capacity_byte_demand(0)?, release_bytes: child.next_close_release_byte_demand()?, depth: child.next_close_depth_demand()?.saturating_add(1) });
        }
        Ok(semio_framework_value::RetirementDemand::default())
    }
}

impl BitmapFillRunJob {
    /// 🪜️ The step body; its value refusals are lifted into the original failure at the trait boundary.
    fn step_value<'a>(&'a mut self, context: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, semio_framework_job::OriginalTurnFailure> {
        if self.publication.as_ref().is_some_and(|publication| publication.needs_retirement()) {
            return self.retire_delivered(context);
        }
        if self.closing || context.is_cancelled() {
            self.committed_solve = None;
            self.pending_tick = false;
            self.pending_finish = None;
            self.outbox.clear();
            let _ = self.writer.step(ToolRunStepKind::Warning, FillStage::Complete.index(), FillReason::Cancelled.code(), None, &[]);
            return Ok(JobOutcomeBorrow::admit_cancelled(context)?);
        }
        if self.publication.is_some() {
            return self.publication.as_mut().expect("a staged fill publication").poll(context);
        }
        match self.run(context) {
            FillRun::Yield | FillRun::Staged => Ok(None),
            FillRun::Cancelled => Ok(JobOutcomeBorrow::admit_cancelled(context)?),
            FillRun::Complete => Ok(JobOutcomeBorrow::admit_complete(context, None, None)?),
        }
    }
}

impl InteractiveJob for BitmapFillRunJob {
    fn step<'a>(&'a mut self,context:&mut semio_framework_job::StepContext<'_>,_:&mut semio_framework_job::OriginalJobReturnClaim<'_>)->semio_framework_job::InteractiveJobStep<'a>{semio_framework_job::InteractiveJobStep::from_callback(self.step_value(context))}

    fn borrow_outcome<'a>(&'a self, descriptor: &'a JobOutcomeDescriptor) -> Result<JobOutcomeView<'a>, semio_framework_value::ValueError> {
        match descriptor.kind() {
            JobOutcomeKind::Yield => descriptor.yielded(),
            JobOutcomeKind::Cancelled => descriptor.cancelled(),
            JobOutcomeKind::Complete => descriptor.complete(None, None),
            _ => self.publication.as_ref().ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "fill outcome has no staged publication / Das Füllergebnis hat keine vorbereitete Veröffentlichung"))?.borrow_outcome(descriptor),
        }
    }

    fn begin_close(&mut self) {
        BitmapFillAsks::close(self.identity.id, self.identity.generation);
        self.closing = true;
        self.outbox.clear();
        self.commit_due = false;
        self.undelivered = false;
        self.pending_tick = false;
        self.pending_finish = None;
        if let Some(child) = &mut self.child {
            InteractiveJob::begin_close(child);
        }
    }

    fn close_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
        semio_framework_job::close_original_nested_step(cx,|cx,grant|{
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
            if let Some(child) = &mut self.child {
                let child_grant = RetainedCloneGrant { maximum_depth: grant.maximum_depth.saturating_sub(1), ..grant };
                if child.terminal_is_empty() {
                    cx.consume_fuel(1);
                    self.child = None;
                    return Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress { copied_items: 1, ..Default::default() } });
                }
                let step = cx.with_retained_loan(child_grant, |same| InteractiveJob::close_step(child, same))?;
                return Ok(match step {
                    InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress },
                    step => step,
                });
            }
            if let Some(retired) = self.retired.pop() {
                cx.consume_fuel(1);
                self.child = Some(retired);
                return Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress { copied_items: 1, ..Default::default() } });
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
        self.publication.is_none() && self.retired.is_empty() && self.child.as_ref().map_or(true, InteractiveJob::terminal_is_empty)
    }
}
//#endregion 🧵️Job



#[cfg(test)]
#[path = "🧪️tests/📤️publication/🦀️.rs"]
mod publication_tests;
