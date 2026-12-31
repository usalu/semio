//! 🔣️ Edit-mode tool — Fill: interactive WFC collapse as a non-mutating framework tool run.
//! Puzzle 3d supplies the start/pause/resume/step/abort shell; energy supplies the tick-payload
//! channel. The preview paints each tick; completion writes `SetSolve`; abort does not.

use crate::editor::wfc2d::modes::edit::windows::preview::WFC_2D_PREVIEW_WINDOW;
use crate::editor::wfc2d::transient::{packed_cells, SetSolve, Wfc2dTransient, Wfc2dTransientMutation};
use crate::Wfc2dSnapshot;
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
    TOOL_RUN_ARG_TOOL_ID, TOOL_RUN_ARG_WINDOW_ID, TOOL_RUN_START_ACTION_ID,
};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_plugin_wfc_engine::ids::{NodeId, PatternId};
use semio_s_plugin_wfc_engine::job::{WfcFailureKind, WfcJob, WfcStage};
use semio_s_plugin_wfc_engine::model::ModelBuilder;
use semio_s_plugin_wfc_engine::topology::GraphTopologyBuild;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::{Arc, Mutex};

//#region 🔖️Constants
pub const TOOL_ID: &str = "fill";
pub const RUN_JOB_KIND: &str = "s.wfc.wfc2d.fill.run";
pub const COMMIT_FILL_ACTION_ID: &str = "commit-fill";
pub const FILL_TICK_PAYLOAD_SCHEMA: &str = include_str!("🧬️schema/🔣️.json");
const FILL_HOP_REQUEST: u64 = 0x0077_fc2d_f111;
const RESUME_HOP_REQUEST: u64 = 0x0077_fc2d_f112;
const MAX_ID_BYTES: usize = 1_024;
/// 🔑 Published ticks between two keyframes; every other tick carries only what changed since the previous one.
pub const KEYFRAME_INTERVAL: u32 = u32::MAX;
/// 🧵 Trace events the job and the consumer fold keep.
pub const TRACE_RING: usize = 512;
/// 🍱️ Candidate tiles one open slot lists in a tick; its `count` is always exact.
pub const CANDIDATE_PREVIEW: usize = 8;
/// 🌊️ Slots a tick names as propagation wave or undone choices.
pub const ACTIVITY_LIMIT: usize = 64;
//#endregion 🔖️Constants

//#region 🚫️Refusals
/// 🚫️ One named stop of a solve: the engine or job code, the notice code the editor publishes and what to do next.
pub struct Wfc2dRefusal {
    pub code: &'static str,
    pub notice: &'static str,
    pub en: &'static str,
    pub de: &'static str,
}

impl Wfc2dRefusal {
    pub fn label(&self) -> LocalizedLabel {
        LocalizedLabel::native(self.en, self.de)
    }

    /// 🔎️ The refusal `code` names; an unknown code reads as an internal error.
    pub fn of(code: &str) -> &'static Self {
        WFC_2D_REFUSALS.iter().find(|refusal| refusal.code == code).unwrap_or_else(|| Self::of("wfc-internal-error"))
    }
}

pub static WFC_2D_REFUSALS: &[Wfc2dRefusal] = &[
    Wfc2dRefusal { code: "wfc-unsatisfiable", notice: "wfc2d.solve.unsatisfiable", en: "No solution fits these rules. Relax a rule or remove a pin, then solve again.", de: "Keine Lösung erfüllt diese Regeln. Eine Regel lockern oder eine Anheftung entfernen und erneut lösen." },
    Wfc2dRefusal { code: "wfc-backtrack-budget-exhausted", notice: "wfc2d.solve.backtrack-budget-exhausted", en: "The search gave up after too many backtracks. Raise the backtrack limit or relax the rules.", de: "Die Suche wurde nach zu vielen Rücksprüngen abgebrochen. Rücksprunggrenze erhöhen oder Regeln lockern." },
    Wfc2dRefusal { code: "wfc-attempts-exhausted", notice: "wfc2d.solve.attempts-exhausted", en: "Every attempt ran into a contradiction. Allow more attempts or relax the rules.", de: "Jeder Versuch endete in einem Widerspruch. Mehr Versuche erlauben oder Regeln lockern." },
    Wfc2dRefusal { code: "wfc-commit-too-large", notice: "wfc2d.solve.commit-too-large", en: "The graph is too large for one result. Reduce the number of slots.", de: "Der Graph ist zu groß für ein Ergebnis. Die Zahl der Slots verringern." },
    Wfc2dRefusal { code: "wfc-commit-byte-limit-exceeded", notice: "wfc2d.solve.commit-byte-limit-exceeded", en: "The graph is too large for one result. Reduce the number of slots.", de: "Der Graph ist zu groß für ein Ergebnis. Die Zahl der Slots verringern." },
    Wfc2dRefusal { code: "wfc-memory-exhausted", notice: "wfc2d.solve.memory-exhausted", en: "There is not enough memory to finish. Close other work or reduce the graph.", de: "Der Speicher reicht zum Abschließen nicht aus. Andere Arbeiten schließen oder den Graphen verkleinern." },
    Wfc2dRefusal { code: "wfc-job-superseded", notice: "wfc2d.solve.job-superseded", en: "The document changed while solving. Solve again.", de: "Das Dokument wurde während des Lösens geändert. Erneut lösen." },
    Wfc2dRefusal { code: "wfc-internal-error", notice: "wfc2d.solve.internal-error", en: "The solver stopped because of an internal error. Solve again.", de: "Der Löser wurde durch einen internen Fehler beendet. Erneut lösen." },
    Wfc2dRefusal { code: "wfc-restore-completed-without-job", notice: "wfc2d.solve.restore-completed-without-job", en: "The solver stopped because of an internal error. Solve again.", de: "Der Löser wurde durch einen internen Fehler beendet. Erneut lösen." },
    Wfc2dRefusal { code: "wfc-checkpoint-state-absent", notice: "wfc2d.solve.checkpoint-state-absent", en: "No saved state exists for this solve, because it was too large to save. Start the solve again.", de: "Für diesen Lösevorgang gibt es keinen gespeicherten Zustand, weil er zum Speichern zu groß war. Den Lösevorgang neu starten." },
    Wfc2dRefusal { code: "wfc-checkpoint-byte-limit-exceeded", notice: "wfc2d.solve.checkpoint-byte-limit-exceeded", en: "No saved state exists for this solve, because it was too large to save. Start the solve again.", de: "Für diesen Lösevorgang gibt es keinen gespeicherten Zustand, weil er zum Speichern zu groß war. Den Lösevorgang neu starten." },
    Wfc2dRefusal { code: "wfc-checkpoint-input-mismatch", notice: "wfc2d.solve.checkpoint-input-mismatch", en: "The saved state belongs to another document or rule set. Start the solve again.", de: "Der gespeicherte Zustand gehört zu einem anderen Dokument oder Regelsatz. Den Lösevorgang neu starten." },
    Wfc2dRefusal { code: "wfc-checkpoint-pins-mismatch", notice: "wfc2d.solve.checkpoint-pins-mismatch", en: "The pinned slots changed since the state was saved. Start the solve again.", de: "Die angehefteten Slots wurden seit dem Speichern geändert. Den Lösevorgang neu starten." },
    Wfc2dRefusal { code: "wfc-checkpoint-restrictions-mismatch", notice: "wfc2d.solve.checkpoint-restrictions-mismatch", en: "The slot restrictions changed since the state was saved. Start the solve again.", de: "Die Slot-Einschränkungen wurden seit dem Speichern geändert. Den Lösevorgang neu starten." },
    Wfc2dRefusal { code: "wfc-checkpoint-scope-mismatch", notice: "wfc2d.solve.checkpoint-scope-mismatch", en: "The selection changed since the state was saved. Start the solve again.", de: "Die Auswahl wurde seit dem Speichern geändert. Den Lösevorgang neu starten." },
    Wfc2dRefusal { code: "wfc-checkpoint-version-mismatch", notice: "wfc2d.solve.checkpoint-version-mismatch", en: "The saved state is from another version of the solver. Start the solve again.", de: "Der gespeicherte Zustand stammt von einer anderen Version des Lösers. Den Lösevorgang neu starten." },
    Wfc2dRefusal { code: "wfc-checkpoint-admission-exceeded", notice: "wfc2d.solve.checkpoint-admission-exceeded", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Wfc2dRefusal { code: "wfc-checkpoint-truncated", notice: "wfc2d.solve.checkpoint-truncated", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Wfc2dRefusal { code: "wfc-checkpoint-trailing-bytes", notice: "wfc2d.solve.checkpoint-trailing-bytes", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Wfc2dRefusal { code: "wfc-checkpoint-header-missing", notice: "wfc2d.solve.checkpoint-header-missing", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Wfc2dRefusal { code: "wfc-checkpoint-header-size-mismatch", notice: "wfc2d.solve.checkpoint-header-size-mismatch", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Wfc2dRefusal { code: "wfc-checkpoint-terminal-invalid", notice: "wfc2d.solve.checkpoint-terminal-invalid", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Wfc2dRefusal { code: "wfc-checkpoint-terminal-incomplete", notice: "wfc2d.solve.checkpoint-terminal-incomplete", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Wfc2dRefusal { code: "wfc-checkpoint-attempt-out-of-range", notice: "wfc2d.solve.checkpoint-attempt-out-of-range", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Wfc2dRefusal { code: "wfc-checkpoint-capacity", notice: "wfc2d.solve.checkpoint-capacity", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Wfc2dRefusal { code: "wfc-checkpoint-overflow", notice: "wfc2d.solve.checkpoint-overflow", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Wfc2dRefusal { code: "wfc-checkpoint-domain-invalid", notice: "wfc2d.solve.checkpoint-domain-invalid", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Wfc2dRefusal { code: "wfc-checkpoint-trail-out-of-range", notice: "wfc2d.solve.checkpoint-trail-out-of-range", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Wfc2dRefusal { code: "wfc-checkpoint-decision-out-of-range", notice: "wfc2d.solve.checkpoint-decision-out-of-range", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Wfc2dRefusal { code: "wfc-checkpoint-observation-out-of-range", notice: "wfc2d.solve.checkpoint-observation-out-of-range", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Wfc2dRefusal { code: "wfc-checkpoint-scope-invalid", notice: "wfc2d.solve.checkpoint-scope-invalid", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Wfc2dRefusal { code: "wfc-checkpoint-restore-consumed", notice: "wfc2d.solve.checkpoint-restore-consumed", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Wfc2dRefusal { code: "wfc-solve-budget-exhausted", notice: "wfc2d.solve.solve-budget-exhausted", en: "The solve used up its work budget. The decided slots are kept. Solve the open slots again or reduce the graph.", de: "Der Lösevorgang hat sein Arbeitsbudget aufgebraucht. Die entschiedenen Slots bleiben erhalten. Die offenen Slots erneut lösen oder den Graphen verkleinern." },
    Wfc2dRefusal { code: "wfc-solve-deadline-exceeded", notice: "wfc2d.solve.solve-deadline-exceeded", en: "The solve ran out of time. The decided slots are kept. Solve the open slots again or reduce the graph.", de: "Die Zeit für den Lösevorgang ist abgelaufen. Die entschiedenen Slots bleiben erhalten. Die offenen Slots erneut lösen oder den Graphen verkleinern." },
    Wfc2dRefusal { code: "wfc-solve-host-refused", notice: "wfc2d.solve.solve-host-refused", en: "The solver could not start. Close other work and solve again.", de: "Der Löser konnte nicht starten. Andere Arbeiten schließen und erneut lösen." },
    Wfc2dRefusal { code: "wfc2d-inference-admission-exceeded", notice: "wfc2d.solve.inference-admission-exceeded", en: "The document is too large to solve. Reduce its slots, tiles, rules or edges.", de: "Das Dokument ist zum Lösen zu groß. Slots, Kacheln, Regeln oder Kanten verringern." },
    Wfc2dRefusal { code: "wfc2d-inference-id-admission-exceeded", notice: "wfc2d.solve.inference-id-admission-exceeded", en: "The document is too large to solve. Reduce its slots, tiles, rules or edges.", de: "Das Dokument ist zum Lösen zu groß. Slots, Kacheln, Regeln oder Kanten verringern." },
    Wfc2dRefusal { code: "wfc2d-inference-output-admission-exceeded", notice: "wfc2d.solve.inference-output-admission-exceeded", en: "The graph is too large for one result. Reduce the number of slots.", de: "Der Graph ist zu groß für ein Ergebnis. Die Zahl der Slots verringern." },
];
//#endregion 🚫️Refusals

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
            Self::InitializeDomains => LocalizedLabel::native("Preparing options", "Optionen werden vorbereitet"),
            Self::FindMinimumEntropySlot => LocalizedLabel::native("Finding minimum entropy slot", "Slot mit minimaler Entropie wird gesucht"),
            Self::ChooseCandidate => LocalizedLabel::native("Choosing a candidate", "Kandidat wird gewählt"),
            Self::PropagateCompatibilityEdge => LocalizedLabel::native("Propagating compatibility", "Kompatibilität wird weitergegeben"),
            Self::DetectContradiction => LocalizedLabel::native("Detecting contradiction", "Widerspruch wird erkannt"),
            Self::BacktrackTrailEntry => LocalizedLabel::native("Backtracking", "Rücksprung"),
            Self::CommitSlot => LocalizedLabel::native("Committing a slot", "Slot wird festgelegt"),
            Self::MaterializeCheckpoint => LocalizedLabel::native("Saving checkpoint", "Zwischenstand wird gespeichert"),
            Self::MaterializeCommit => LocalizedLabel::native("Materializing commit", "Ergebnis wird erstellt"),
            Self::Complete => LocalizedLabel::native("Complete", "Abgeschlossen"),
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
    Part,
    Parts,
}

impl FillRunCounter {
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
pub enum FillRunReason {
    Collapsed,
    Contradiction,
    Cancelled,
    Fault,
    BacktrackBudgetExhausted,
    AttemptsExhausted,
    KeptContradiction,
}

impl FillRunReason {
    pub const ALL: [Self; 7] = [Self::Collapsed, Self::Contradiction, Self::Cancelled, Self::Fault, Self::BacktrackBudgetExhausted, Self::AttemptsExhausted, Self::KeptContradiction];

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
            Self::KeptContradiction => "kept-contradiction",
        }
    }

    pub fn verdict(self) -> ToolRunVerdict {
        match self {
            Self::Collapsed => ToolRunVerdict::Success,
            Self::Cancelled => ToolRunVerdict::Warning,
            Self::Contradiction | Self::KeptContradiction | Self::Fault | Self::BacktrackBudgetExhausted | Self::AttemptsExhausted => ToolRunVerdict::Danger,
        }
    }

    pub fn template(self) -> LocalizedLabel {
        match self {
            Self::Collapsed => LocalizedLabel::native("Collapsed", "Kollabiert"),
            Self::Contradiction => Wfc2dRefusal::of(WfcFailureKind::Unsatisfiable.code()).label(),
            Self::Cancelled => LocalizedLabel::native("Cancelled", "Abgebrochen"),
            Self::Fault => Wfc2dRefusal::of("wfc-internal-error").label(),
            Self::BacktrackBudgetExhausted => Wfc2dRefusal::of(WfcFailureKind::BacktrackBudgetExhausted.code()).label(),
            Self::AttemptsExhausted => Wfc2dRefusal::of(WfcFailureKind::AttemptsExhausted.code()).label(),
            Self::KeptContradiction => LocalizedLabel::native("No solution exists, possibly because the shown slots were kept. Solve again to start over.", "Es gibt keine Lösung, möglicherweise weil die angezeigten Slots behalten wurden. Erneut lösen, um neu zu beginnen."),
        }
    }
}
//#endregion 🔖️Vocabulary

//#region 🧱️Payload
/// 🧩 One collapse or discard the preview keeps on screen after the search moves on.
#[derive(Clone, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct Wfc2dFillTraceEvent {
    pub slot_id: String,
    pub tile_id: String,
    pub discarded: bool,
}

/// 🍱️ What one undecided slot may still become.
#[derive(Clone, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct Wfc2dOpenSlot {
    pub count: u32,
    pub tiles: Vec<String>,
}

/// 🌊️ What the search touches right now: the slot being decided, the slots the propagation wave started from, the slot without candidates and the slots whose choices were just undone.
#[derive(Clone, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct Wfc2dFillActivity {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub active: Option<String>,
    #[value(default)]
    pub wave: Vec<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub conflict: Option<String>,
    #[value(default)]
    pub undone: Vec<String>,
}

/// 🧱️ The preview payload every fill tick publishes. A keyframe (`delta: false`) lists every decided slot in `assignments` and the whole trace ring; a delta lists only the slots decided (`assignments`) or reopened (`removed`) since the previous tick (`base`) and the trace events since then. `run` names the run generation, `revision` numbers its ticks from 1.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct Wfc2dFillTickPayload {
    pub source_revision: Vec<u8>,
    pub assignments: BTreeMap<String, Option<String>>,
    pub contradiction: bool,
    pub done: bool,
    #[value(default)]
    pub trace: Vec<Wfc2dFillTraceEvent>,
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
    #[value(default)]
    pub open: BTreeMap<String, Wfc2dOpenSlot>,
    #[value(default)]
    pub activity: Wfc2dFillActivity,
    #[value(default)]
    pub scope: Vec<String>,
    #[value(default)]
    pub part: u32,
    #[value(default)]
    pub parts: u32,
}

impl Wfc2dFillTickPayload {
    /// 🪪️ Only a finished payload of the current command source may replace the solve cache.
    pub fn completed_for(&self, revision: Option<&[u8;32]>) -> bool { self.done && crate::editor::wfc2d::transient::source_matches(&self.source_revision, revision) }

    /// 🧮 How many slots already carry a tile; a delta states the running total in `decided`.
    pub fn decided_count(&self) -> usize {
        if self.delta {
            return self.decided as usize;
        }
        self.assignments.values().filter(|tile| tile.is_some()).count()
    }

    /// 🏁️ The solve cache this payload's assignment is over the document it was solved on.
    pub fn into_transient(&self, document: &Wfc2dSnapshot) -> Wfc2dTransient {
        self.packed_over(document.slots.iter().map(|slot| slot.id.as_str()), document.tiles.iter().map(|tile| tile.id.as_str()))
    }

    fn packed_over<'a>(&self, slots: impl Iterator<Item = &'a str>, tiles: impl Iterator<Item = &'a str>) -> Wfc2dTransient {
        Wfc2dTransient { cells: packed_cells(slots, tiles, |slot| self.assignments.get(slot).and_then(Option::as_deref)), contradiction: self.contradiction, source_revision: self.source_revision.clone() }
    }
}

//#region 🧩️Parts
/// 📏️ The most JSON bytes of list entries one part of a tick carries.
pub const FILL_PART_BYTES: usize = semio_framework_tool_run::TOOL_RUN_TICK_BYTES_MAX / 4;

fn quoted(text: &str) -> usize {
    semio_framework_pack_json::to_json_string(&text.to_string()).len()
}

fn assignment_cost(slot: &str, tile: Option<&str>) -> usize {
    quoted(slot) + tile.map_or(4, quoted) + 2
}

fn open_cost(slot: &str, open: &Wfc2dOpenSlot) -> usize {
    quoted(slot) + open.tiles.iter().map(|tile| quoted(tile) + 1).sum::<usize>() + 24
}

fn trace_cost(event: &Wfc2dFillTraceEvent) -> usize {
    quoted(&event.slot_id) + quoted(&event.tile_id) + 48
}

fn room<'a>(parts: &'a mut Vec<Wfc2dFillTickPayload>, head: &Wfc2dFillTickPayload, used: &mut usize, cost: usize, limit: usize) -> &'a mut Wfc2dFillTickPayload {
    if *used > 0 && *used + cost > limit {
        parts.push(head.clone());
        *used = 0;
    }
    *used += cost;
    parts.last_mut().expect("a part")
}

impl Wfc2dFillTickPayload {
    fn entry_costs(&self) -> usize {
        self.assignments.iter().map(|(slot, tile)| assignment_cost(slot, tile.as_deref())).sum::<usize>()
            + self.removed.iter().chain(&self.scope).map(|slot| quoted(slot) + 1).sum::<usize>()
            + self.open.iter().map(|(slot, open)| open_cost(slot, open)).sum::<usize>()
            + self.trace.iter().map(trace_cost).sum::<usize>()
    }

    /// ✂️ The payload as parts of at most `limit` bytes of list entries (one oversized entry is a part of its own). A payload that fits stays whole, with `part` and `parts` at zero; otherwise every part repeats the other members, numbers itself in `part` of `parts` and carries the next run of `assignments`, `removed`, `open`, `trace` and `scope`, in that order.
    pub fn into_parts(mut self, limit: usize) -> Vec<Self> {
        if self.entry_costs() <= limit {
            return vec![self];
        }
        let assignments = std::mem::take(&mut self.assignments);
        let removed = std::mem::take(&mut self.removed);
        let open = std::mem::take(&mut self.open);
        let trace = std::mem::take(&mut self.trace);
        let scope = std::mem::take(&mut self.scope);
        let head = self;
        let mut parts = vec![head.clone()];
        let mut used = 0;
        for (slot, tile) in assignments {
            let cost = assignment_cost(&slot, tile.as_deref());
            room(&mut parts, &head, &mut used, cost, limit).assignments.insert(slot, tile);
        }
        for slot in removed {
            let cost = quoted(&slot) + 1;
            room(&mut parts, &head, &mut used, cost, limit).removed.push(slot);
        }
        for (slot, candidates) in open {
            let cost = open_cost(&slot, &candidates);
            room(&mut parts, &head, &mut used, cost, limit).open.insert(slot, candidates);
        }
        for event in trace {
            let cost = trace_cost(&event);
            room(&mut parts, &head, &mut used, cost, limit).trace.push(event);
        }
        for slot in scope {
            let cost = quoted(&slot) + 1;
            room(&mut parts, &head, &mut used, cost, limit).scope.push(slot);
        }
        let total = parts.len() as u32;
        for (index, part) in parts.iter_mut().enumerate() {
            part.part = index as u32;
            part.parts = total;
        }
        parts
    }
}

/// 🧩️ The receiving side of the parts: it answers the whole payload once the last part arrives. A part 0 starts over; any other part that does not follow the held one drops everything held.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wfc2dFillJoin {
    held: Option<Wfc2dFillTickPayload>,
}

impl Wfc2dFillJoin {
    pub fn take(&mut self, part: Wfc2dFillTickPayload) -> Option<Wfc2dFillTickPayload> {
        if part.parts <= 1 {
            self.held = None;
            return Some(part);
        }
        if part.part == 0 {
            self.held = Some(part);
            return None;
        }
        let mut held = self.held.take().filter(|held| (held.run, held.revision, held.parts, held.part + 1) == (part.run, part.revision, part.parts, part.part) && held.source_revision == part.source_revision)?;
        held.part = part.part;
        held.assignments.extend(part.assignments);
        held.removed.extend(part.removed);
        held.open.extend(part.open);
        held.trace.extend(part.trace);
        held.scope.extend(part.scope);
        if held.part + 1 < held.parts {
            self.held = Some(held);
            return None;
        }
        held.part = 0;
        held.parts = 0;
        Some(held)
    }
}
//#endregion 🧩️Parts

/// 📦️ Encodes one fill tick payload as UTF-8 JSON.
pub fn encode_fill_payload(payload: &Wfc2dFillTickPayload) -> Vec<u8> {
    semio_framework_pack_json::to_json_string(payload).into_bytes()
}

/// 🔓️ Decodes a fill tick payload. `None` when the bytes are not a well-formed record.
pub fn decode_fill_payload(bytes: &[u8]) -> Option<Wfc2dFillTickPayload> {
    let text = std::str::from_utf8(bytes).ok()?;
    semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()
}

/// 🧮 The consumer-side fold of a run's ticks: a keyframe replaces it, a delta whose `base` is the held `revision` extends it, anything else is ignored until the next keyframe.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wfc2dFillFold {
    pub run: u64,
    pub revision: u64,
    pub source_revision: Vec<u8>,
    pub cells: BTreeMap<String, String>,
    pub trace: VecDeque<Wfc2dFillTraceEvent>,
    pub contradiction: bool,
    pub done: bool,
    pub open: BTreeMap<String, Wfc2dOpenSlot>,
    pub activity: Wfc2dFillActivity,
    pub scope: Vec<String>,
    pub join: Wfc2dFillJoin,
}

impl Wfc2dFillFold {
    /// 🧩 Folds one published payload; a part is held until its tick is complete. Reports whether a tick was admitted.
    pub fn apply(&mut self, part: &Wfc2dFillTickPayload) -> bool {
        self.join.take(part.clone()).is_some_and(|tick| self.admit(&tick))
    }

    fn admit(&mut self, tick: &Wfc2dFillTickPayload) -> bool {
        if !tick.delta {
            self.cells = tick.assignments.iter().filter_map(|(slot, tile)| tile.clone().map(|tile| (slot.clone(), tile))).collect();
            self.trace = tick.trace.iter().cloned().collect();
            self.open = tick.open.clone();
        } else {
            if self.revision == 0 || tick.run != self.run || tick.base != self.revision {
                return false;
            }
            for slot in &tick.removed {
                self.cells.remove(slot);
            }
            for (slot, tile) in &tick.assignments {
                match tile {
                    Some(tile) => {
                        self.open.remove(slot);
                        self.cells.insert(slot.clone(), tile.clone())
                    }
                    None => self.cells.remove(slot),
                };
            }
            for (slot, open) in &tick.open {
                self.cells.remove(slot);
                self.open.insert(slot.clone(), open.clone());
            }
            self.trace.extend(tick.trace.iter().cloned());
            while self.trace.len() > TRACE_RING {
                self.trace.pop_front();
            }
        }
        self.run = tick.run;
        self.revision = tick.revision;
        self.source_revision.clone_from(&tick.source_revision);
        self.contradiction = tick.contradiction;
        self.done = tick.done;
        self.activity.clone_from(&tick.activity);
        self.scope.clone_from(&tick.scope);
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
    pub fn as_payload(&self) -> Wfc2dFillTickPayload {
        Wfc2dFillTickPayload {
            source_revision: self.source_revision.clone(),
            assignments: self.cells.iter().map(|(slot, tile)| (slot.clone(), Some(tile.clone()))).collect(),
            contradiction: self.contradiction,
            done: self.done,
            trace: self.trace.iter().cloned().collect(),
            run: self.run,
            revision: self.revision,
            decided: self.cells.len() as u32,
            open: self.open.clone(),
            activity: self.activity.clone(),
            scope: self.scope.clone(),
            ..Default::default()
        }
    }
}

/// 📒 The job-side ledger behind the tick stream: the live decided slots, the slots touched since the last published tick (with the value that tick left them at) and the trace events not yet sent. Every operation is O(changed); `resync` is the one O(slots) re-read after a backtrack.
#[derive(Clone, Debug)]
pub struct Wfc2dFillLedger {
    slots: Vec<String>,
    tiles: Vec<String>,
    run: u64,
    interval: u32,
    revision: u64,
    since_key: u32,
    decided: BTreeMap<u32, u32>,
    touched: BTreeMap<u32, Option<u32>>,
    unsent: Vec<Wfc2dFillTraceEvent>,
    ring: VecDeque<Wfc2dFillTraceEvent>,
    open: BTreeMap<String, Wfc2dOpenSlot>,
    reopened: BTreeSet<String>,
}

impl Wfc2dFillLedger {
    pub fn new(slots: Vec<String>, tiles: Vec<String>, run: u64, interval: u32) -> Self {
        Self { slots, tiles, run, interval, revision: 0, since_key: 0, decided: BTreeMap::new(), touched: BTreeMap::new(), unsent: Vec::new(), ring: VecDeque::new(), open: BTreeMap::new(), reopened: BTreeSet::new() }
    }

    /// 🍱️ Attaches the open slots and the activity to a stamped tick: a keyframe lists every open slot, a delta only those whose candidates changed since the previous tick.
    pub fn view(&mut self, payload: &mut Wfc2dFillTickPayload, activity: Wfc2dFillActivity) {
        let reopened = std::mem::take(&mut self.reopened);
        payload.open = if payload.delta { reopened.into_iter().filter_map(|slot| self.open.get(&slot).map(|open| (slot, open.clone()))).collect() } else { self.open.clone() };
        payload.activity = activity;
    }

    /// 🧮️ Records one slot the engine reports as changed: its candidates and, when exactly one is left, its pattern; reports whether its decided value changed.
    /// 🗜️ The `SetSolve` of `payload`'s assignment, packed over this run's slot and tile order.
    pub fn solve(&self, payload: &Wfc2dFillTickPayload) -> SetSolve {
        let packed = payload.packed_over(self.slots.iter().map(String::as_str), self.tiles.iter().map(String::as_str));
        SetSolve { cells: packed.cells, contradiction: packed.contradiction, source_revision: packed.source_revision }
    }

    pub fn change(&mut self, node: u32, count: u32, tiles: Vec<String>, pattern: Option<u32>) -> bool {
        let Some(slot) = self.slots.get(node as usize) else {
            return false;
        };
        if count == 1 {
            self.open.remove(slot);
        } else {
            let candidates = Wfc2dOpenSlot { count, tiles };
            if self.open.get(slot) != Some(&candidates) {
                self.reopened.insert(slot.clone());
                self.open.insert(slot.clone(), candidates);
            }
        }
        let old = self.decided.get(&node).copied();
        let next = pattern.filter(|pattern| (*pattern as usize) < self.tiles.len());
        if old == next {
            return false;
        }
        self.touched.entry(node).or_insert(old);
        match next {
            Some(pattern) => self.decided.insert(node, pattern),
            None => self.decided.remove(&node),
        };
        true
    }

    /// 📋️ The tile of every listed slot and pattern.
    pub fn named(&self, decided: impl IntoIterator<Item = (u32, u32)>) -> BTreeMap<String, Option<String>> {
        decided.into_iter().filter_map(|(node, pattern)| Some((self.slots.get(node as usize)?.clone(), Some(self.tile_of(pattern)?)))).collect()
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
        let event = Wfc2dFillTraceEvent { slot_id, tile_id, discarded };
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

    /// 🔁️ Forgets the search while the run and its revisions go on, so the next live tick is a keyframe of the new one.
    pub fn restart(&mut self) {
        let (revision, run, interval) = (self.revision, self.run, self.interval);
        let (slots, tiles) = (std::mem::take(&mut self.slots), std::mem::take(&mut self.tiles));
        *self = Self { revision, since_key: interval, ..Self::new(slots, tiles, run, interval) };
    }

    fn tile_of(&self, pattern: u32) -> Option<String> {
        self.tiles.get(pattern as usize).cloned()
    }

    /// 🧱️ Stamps `payload` as the next keyframe: it is the new baseline, so nothing stays pending.
    pub fn stamp_key(&mut self, mut payload: Wfc2dFillTickPayload) -> Wfc2dFillTickPayload {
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
    pub fn next_tick(&mut self, contradiction: bool, done: bool) -> Wfc2dFillTickPayload {
        if done || self.revision == 0 || self.since_key >= self.interval {
            let assignments = self.named(self.decided.iter().map(|(node, pattern)| (*node, *pattern)));
            return self.stamp_key(Wfc2dFillTickPayload { assignments, contradiction, done, ..Default::default() });
        }
        let mut payload = Wfc2dFillTickPayload { contradiction, delta: true, run: self.run, base: self.revision, revision: self.revision + 1, decided: self.decided.len() as u32, ..Default::default() };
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

static FOLDS: Mutex<BTreeMap<(u32, u64), Wfc2dRunFold>> = Mutex::new(BTreeMap::new());

/// 🧾️ A run's fold up to what its readers hold, and the newest tick the job published past them.
#[derive(Default)]
struct Wfc2dRunFold {
    fold: Wfc2dFillFold,
    next: Option<Wfc2dFillTickPayload>,
}

impl Wfc2dRunFold {
    /// ⏩️ Folds the waiting tick if it is one of those `reader` holds (run and revision); every tick without a reader.
    fn advance(&mut self, reader: Option<(u64, u64)>) {
        if let Some(tick) = self.next.take_if(|tick| reader.is_none_or(|(run, revision)| tick.run == run && tick.revision <= revision)) {
            self.fold.admit(&tick);
        }
    }
}

/// 🧮 Ephemeral local-only store of each live run's fold. The framework receives a tick a turn after the job published it, and
/// not at all while the run is paused, so the newest tick waits until a reader holds it or the job publishes past it: what is
/// read is what was delivered. Never persisted, never shared; one run per app instance, dropped when the job closes.
pub struct Wfc2dFillFolds;

impl Wfc2dFillFolds {
    /// 📥 Takes one published tick of `id`'s run; a new run of the same instance evicts the previous one.
    pub fn publish(id: ToolRunId, part: &Wfc2dFillTickPayload) {
        let Ok(mut folds) = FOLDS.lock() else { return };
        folds.retain(|(instance, run), _| *instance != id.app_instance_id || *run == id.run);
        let held = folds.entry((id.app_instance_id, id.run)).or_default();
        if let Some(tick) = held.fold.join.take(part.clone()) {
            held.advance(None);
            held.next = Some(tick);
        }
    }

    fn read(id: ToolRunId, reader: Option<(u64, u64)>) -> Option<Wfc2dFillFold> {
        let mut folds = FOLDS.lock().ok()?;
        let held = folds.get_mut(&(id.app_instance_id, id.run))?;
        held.advance(reader);
        Some(held.fold.clone())
    }

    /// 🔎 The fold of every tick `id`'s run published, when it still lives.
    pub fn get(id: ToolRunId) -> Option<Wfc2dFillFold> {
        Self::read(id, None)
    }

    /// 🗑️ Drops `id`'s fold.
    pub fn retire(id: ToolRunId) {
        if let Ok(mut folds) = FOLDS.lock() {
            folds.remove(&(id.app_instance_id, id.run));
        }
    }

    /// 🏁️ The state at the tick a reader holds: a delta resolves into the fold its run holds up to that tick, a keyframe is its
    /// own resolution, and a part before the last resolves to the fold before its tick.
    pub fn resolve(id: ToolRunId, tick: Wfc2dFillTickPayload) -> Option<Wfc2dFillTickPayload> {
        let whole = tick.parts <= 1 || tick.part + 1 == tick.parts;
        let reached = if whole { tick.revision } else { tick.revision.saturating_sub(1) };
        let fold = Self::read(id, Some((tick.run, reached))).filter(|fold| fold.run == tick.run && fold.revision >= reached.max(1));
        if tick.parts <= 1 && !tick.delta {
            return Some(tick);
        }
        fold.map(|fold| fold.as_payload())
    }
}

static SCOPES: Mutex<BTreeMap<u32, Vec<String>>> = Mutex::new(BTreeMap::new());
static REQUESTS: Mutex<BTreeMap<u32, u64>> = Mutex::new(BTreeMap::new());
static HELD: Mutex<BTreeMap<u32, ([u8; 32], BTreeMap<String, String>)>> = Mutex::new(BTreeMap::new());

/// 🪟️ Ephemeral local-only memory of one app instance's solve session: which slots the next runs are limited to.
pub struct Wfc2dSolveSession;

impl Wfc2dSolveSession {
    /// 🗄️ Whether anything is still remembered for `instance`.
    pub fn holds(instance: u32) -> bool {
        SCOPES.lock().is_ok_and(|scopes| scopes.contains_key(&instance))
    }

    /// 🚪️ Forgets the scope of `instance`, which is closing or replacing its document.
    pub fn release(instance: u32) {
        if let Ok(mut scopes) = SCOPES.lock() {
            scopes.remove(&instance);
        }
        if let Ok(mut held) = HELD.lock() {
            held.remove(&instance);
        }
    }

    /// 🎯️ Asks `instance` for a run over `scope`; `None` solves every slot. A live run takes it over.
    pub fn set_scope(instance: u32, scope: Option<Vec<String>>) {
        Self::ask(instance, scope, None);
    }

    /// 📌️ [`Self::set_scope`] keeping `held`: the slot tiles shown on the named document revision, which the next search fixes.
    pub fn ask(instance: u32, scope: Option<Vec<String>>, held: Option<([u8; 32], BTreeMap<String, String>)>) {
        if let Ok(mut kept) = HELD.lock() {
            match held {
                Some(held) => kept.insert(instance, held),
                None => kept.remove(&instance),
            };
        }
        if let Ok(mut requests) = REQUESTS.lock() {
            *requests.entry(instance).or_default() += 1;
        }
        let Ok(mut scopes) = SCOPES.lock() else { return };
        match scope {
            Some(scope) => scopes.insert(instance, scope),
            None => scopes.remove(&instance),
        };
    }

    pub fn scope(instance: u32) -> Option<Vec<String>> {
        SCOPES.lock().ok()?.get(&instance).cloned()
    }

    /// 🤲️ Hands the kept slots of `instance` to the one search of `revision` that fixes them.
    pub fn take_held(instance: u32, revision: &[u8; 32]) -> BTreeMap<String, String> {
        HELD.lock().ok().and_then(|mut held| held.remove(&instance)).filter(|(base, _)| base == revision).map(|(_, held)| held).unwrap_or_default()
    }

    /// 🔔️ How often a run was asked of `instance`; a live run that sees it grow searches anew.
    pub fn request(instance: u32) -> u64 {
        REQUESTS.lock().ok().and_then(|requests| requests.get(&instance).copied()).unwrap_or_default()
    }
}

/// 🌊️ What the live child touches right now, in document ids.
pub fn activity_of(job: &WfcJob<semio_s_plugin_wfc_engine::topology::GraphTopology>, snapshot: &Wfc2dSnapshot) -> Wfc2dFillActivity {
    let id = |node: NodeId| snapshot.slots.get(node.index()).map(|slot| slot.id.clone());
    let activity = job.activity();
    let ids = |nodes: &[NodeId]| nodes.iter().take(ACTIVITY_LIMIT).filter_map(|node| id(*node)).collect();
    Wfc2dFillActivity { active: activity.active.and_then(id), wave: ids(activity.wave), conflict: activity.contradiction.and_then(id), undone: ids(activity.backtrack) }
}

/// 🧮 Slot index → pattern index of every singleton domain of the live child; the dense truth the ledger's decided map must equal.
pub fn singleton_map(job: &WfcJob<semio_s_plugin_wfc_engine::topology::GraphTopology>, slots: usize, tiles: usize) -> BTreeMap<u32, u32> {
    let mut patterns = Vec::new();
    job.write_singleton_patterns(&mut patterns);
    patterns.iter().enumerate().filter(|(index, pattern)| **pattern != u32::MAX && *index < slots && (**pattern as usize) < tiles).map(|(index, pattern)| (index as u32, *pattern)).collect()
}

/// 🧮 Slot id → tile id (or absent) from the live child job. Reads `observed()` and singleton domains
/// through `domain_masks()` — never the truncated published `incomplete_grid`.
pub fn assignments_from_job(job: &WfcJob<semio_s_plugin_wfc_engine::topology::GraphTopology>, tile_ids: &[String], snapshot: &Wfc2dSnapshot) -> BTreeMap<String, Option<String>> {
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
pub fn payload_from_commit(snapshot: &Wfc2dSnapshot, commit: &crate::inferences::Wfc2dInferenceCommit) -> Wfc2dFillTickPayload {
    let assignments = snapshot
        .slots
        .iter()
        .filter_map(|slot| commit.assignments.get(&slot.id).map(|tile| (slot.id.clone(), Some(tile.clone()))))
        .collect();
    Wfc2dFillTickPayload { assignments, contradiction: commit.contradiction, done: true, ..Default::default() }
}
//#endregion 🧱️Payload

//#region 🔖️Definition
/// 🧱️ Stitched into the editor manifest by `crate::editor::wfc2d::create_wfc2d_editor`.
pub fn definition() -> ToolDefinition {
    ToolDefinition { run: Some(run_definition()), ..::semio_framework_async::poll::resolve_ready(ToolDefinition::new(TOOL_ID, LocalizedLabel::native("Fill", "Füllen"), "paint-bucket")) }
}

/// ⏯️ Read-only collapse: restart on any base or settings change, no revalidate job, no trace subjects.
pub fn run_definition() -> ToolRunDefinition {
    ToolRunDefinition { receiving: semio_framework_tool_run::ToolRunReceivingLimits::REPORTS,
        mutating: false,
        finalization: Default::default(),
        surface: Default::default(),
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
        windows: vec![WFC_2D_PREVIEW_WINDOW.into()],
        member: None,
    }
}

/// ▶️ Effects of `solve` and of collapsing selected slots: a start, then a resume. The start is refused while a run is live and
/// that run then takes the newer request, so the resume wakes a paused one; after a fresh start the resume is refused.
pub fn start_fill_effects(window_id: Option<&str>) -> Vec<Effect> {
    let mut args = vec![(TOOL_RUN_ARG_TOOL_ID.to_string(), semio_framework_value::DslValue::String(TOOL_ID.into()))];
    args.extend(window_id.map(|window| (TOOL_RUN_ARG_WINDOW_ID.to_string(), semio_framework_value::DslValue::String(window.into()))));
    vec![
        Effect::SetActiveTool { tool_id: TOOL_ID.into() },
        Effect::DispatchAction {
            req: RequestId(FILL_HOP_REQUEST),
            action: TOOL_RUN_START_ACTION_ID.into(),
            args: Some(semio_framework_value::DslValue::object(args)),
            delay_ms: 0,
        },
        Effect::DispatchAction { req: RequestId(RESUME_HOP_REQUEST), action: semio_framework_tool_run::TOOL_RUN_RESUME_ACTION_ID.into(), args: None, delay_ms: 0 },
    ]
}

fn commit_fill_effect(solve: &SetSolve) -> Effect {
    let args = semio_framework::dsl_value!({ "payloadJson": semio_framework_pack_json::to_json_string(solve) });
    Effect::DispatchAction {
        req: RequestId(semio_framework_job::allocate_operation_id().0),
        action: COMMIT_FILL_ACTION_ID.into(),
        args: Some(args),
        delay_ms: 0,
    }
}
//#endregion 🔖️Definition

//#region 🎲️Prepare
fn validate_id(id: &str) -> Result<(), String> {
    if id.is_empty() || id.len() > MAX_ID_BYTES {
        return Err("wfc2d-fill-id-invalid".into());
    }
    Ok(())
}

struct FillPreparation {
    snapshot: Arc<Wfc2dSnapshot>,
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
    kept: BTreeMap<String, String>,
}

impl FillPreparation {
    fn new(snapshot: Arc<Wfc2dSnapshot>) -> Self {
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
            kept: BTreeMap::new(),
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
            self.relation_names.push(crate::schema::snapshot::WFC_2D_DEFAULT_RELATION.to_string());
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
            if let Some(pinned) = slot.pinned_tile_id.as_ref().or_else(|| self.kept.get(&slot.id)) {
                if let (Some(&node), Some(&pattern)) = (self.node_of.get(&slot.id), self.pattern_of.get(pinned)) {
                    self.fixed.push((node, pattern));
                }
            }
        }
        let model = self.model.take().ok_or("wfc2d-fill-model-missing")?;
        let topology = self.topology.take().ok_or("wfc2d-fill-topology-missing")?;
        let fixed = std::mem::take(&mut self.fixed);
        let domains = crate::inferences::slot_initial_domains(&self.snapshot);
        Ok(WfcJob::new(operation, model, topology, crate::inferences::solver_job_config(&self.snapshot.solver)?, domains, fixed))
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

/// 🧾️ What the last part of a staged tick publishes with it.
struct FillVerdict {
    stage: FillRunStage,
    state: ToolRunState,
    reason: Option<FillRunReason>,
    settle: bool,
    decided: u64,
}

enum FillPhase {
    Prepare(Box<FillPreparation>),
    Run {
        snapshot: Arc<Wfc2dSnapshot>,
        tile_ids: Arc<Vec<String>>,
        child: Option<Box<WfcJob<semio_s_plugin_wfc_engine::topology::GraphTopology>>>,
    },
    /// 🏁️ The terminal verdict is staged; no further engine step runs.
    Settled,
    Closed,
}

/// ⏯️ The fill tool's run job: three preparation units, then one engine `WfcJob::step` per framework step.
pub struct Wfc2dFillRunJob {
    identity: ToolRunIdentity,
    writer: ToolRunTickWriter,
    port: semio_plugin::ToolRunJobPort,
    operation: Option<Operation>,
    phase: FillPhase,
    set_solve: Option<Vec<Wfc2dTransientMutation>>,
    pending_tick: Option<(Wfc2dFillTickPayload, FillRunStage)>,
    pending_finish: Option<Wfc2dFillTickPayload>,
    pending_failure: Option<(FillRunReason, Vec<(u32, u32)>)>,
    queued: VecDeque<Wfc2dFillTickPayload>,
    verdict: Option<FillVerdict>,
    commit: Option<(Vec<Wfc2dTransientMutation>, Vec<Effect>)>,
    settled: bool,
    publication: Option<Box<semio_s_plugin_wfc_engine::job::Publication>>,
    closing: bool,
    steps: u64,
    ledger: Wfc2dFillLedger,
    total_slots: u64,
    backtracks_seen: u64,
    visible_turns: u64,
    scope: Option<Vec<String>>,
    request: u64,
    kept: BTreeMap<String, String>,
    retired: Vec<Box<WfcJob<semio_s_plugin_wfc_engine::topology::GraphTopology>>>,
}

impl Wfc2dFillRunJob {
    pub fn new(identity: ToolRunIdentity, snapshot: Arc<Wfc2dSnapshot>, port: semio_plugin::ToolRunJobPort) -> Self {
        let run = ((identity.id.run & 0xFFFF_FFFF) << 20) | (u64::from(identity.generation) & 0xF_FFFF);
        let ledger = Wfc2dFillLedger::new(snapshot.slots.iter().map(|slot| slot.id.clone()).collect(), snapshot.tiles.iter().map(|tile| tile.id.clone()).collect(), run, KEYFRAME_INTERVAL);
        let total_slots = snapshot.slots.len() as u64;
        let kept = Wfc2dSolveSession::take_held(identity.id.app_instance_id, &identity.base_revision);
        let mut preparation = Box::new(FillPreparation::new(snapshot));
        preparation.kept.clone_from(&kept);
        Self {
            identity,
            writer: ToolRunTickWriter::new(identity),
            port,
            operation: None,
            phase: FillPhase::Prepare(preparation),
            set_solve: None,
            pending_tick: None,
            pending_finish: None,
            pending_failure: None,
            queued: VecDeque::new(),
            verdict: None,
            commit: None,
            settled: false,
            publication: None,
            closing: false,
            steps: 0,
            ledger,
            total_slots,
            backtracks_seen: 0,
            visible_turns: 0,
            scope: Wfc2dSolveSession::scope(identity.id.app_instance_id),
            request: Wfc2dSolveSession::request(identity.id.app_instance_id),
            kept,
            retired: Vec::new(),
        }
    }

    /// 🔁️ Searches anew for the newer request of this instance under the same run; a settled run stays settled.
    fn restart(&mut self, request: u64) {
        let snapshot = match std::mem::replace(&mut self.phase, FillPhase::Closed) {
            FillPhase::Prepare(preparation) => preparation.snapshot.clone(),
            FillPhase::Run { snapshot, child, .. } => {
                if let Some(mut child) = child {
                    InteractiveJob::begin_close(child.as_mut());
                    self.retired.push(child);
                }
                snapshot
            }
            other => {
                self.phase = other;
                return;
            }
        };
        self.kept = Wfc2dSolveSession::take_held(self.identity.id.app_instance_id, &self.identity.base_revision);
        let mut preparation = Box::new(FillPreparation::new(snapshot));
        preparation.kept.clone_from(&self.kept);
        self.phase = FillPhase::Prepare(preparation);
        self.ledger.restart();
        (self.pending_tick, self.pending_finish, self.pending_failure) = (None, None, None);
        self.backtracks_seen = 0;
        self.scope = Wfc2dSolveSession::scope(self.identity.id.app_instance_id);
        self.request = request;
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
    pub fn take_set_solve(&mut self) -> Option<Vec<Wfc2dTransientMutation>> {
        self.set_solve.take()
    }

    fn publish(&mut self, mut payload: Wfc2dFillTickPayload, stage: FillRunStage, state: ToolRunState, reason: Option<FillRunReason>, settle: bool) -> FillRun {
        payload.source_revision = self.identity.base_revision.to_vec();
        payload.scope = self.scope.clone().unwrap_or_default();
        if let FillPhase::Run { snapshot, child: Some(child), .. } = &self.phase {
            if !self.closing {
                let activity = activity_of(child, snapshot);
                self.ledger.view(&mut payload, activity);
            }
        }
        let decided = payload.decided_count() as u64;
        self.queued = payload.into_parts(FILL_PART_BYTES).into();
        self.verdict = Some(FillVerdict { stage, state, reason, settle, decided });
        self.publish_part()
    }

    /// 📤️ Publishes the next staged part; the run keeps reading as running until the last one, which alone carries the verdict.
    fn publish_part(&mut self) -> FillRun {
        let (Some(payload), Some(verdict)) = (self.queued.pop_front(), self.verdict.take()) else { return FillRun::Yield };
        let FillVerdict { stage, state, reason, settle, decided } = if self.queued.is_empty() {
            verdict
        } else {
            let running = FillVerdict { stage: verdict.stage, state: ToolRunState::Running, reason: None, settle: false, decided: verdict.decided };
            self.verdict = Some(verdict);
            running
        };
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
            sequence: 0,
            state,
            stage: stage.index(),
            completed: self.visible_turns,
            total: None,
            counters: vec![
                ToolRunCounter { counter: FillRunCounter::Observations.index(), value: observations },
                ToolRunCounter { counter: FillRunCounter::Decided.index(), value: decided },
                ToolRunCounter { counter: FillRunCounter::Backtracks.index(), value: backtracks },
                ToolRunCounter { counter: FillRunCounter::Total.index(), value: self.total_slots },
            ]
            .into_iter()
            .chain((payload.parts > 1).then_some([(FillRunCounter::Part, u64::from(payload.part) + 1), (FillRunCounter::Parts, u64::from(payload.parts))]).into_iter().flatten().map(|(counter, value)| ToolRunCounter { counter: counter.index(), value }))
            .collect(),
            units_per_second: 0.0,
            conflicts: 0,
            steps: ToolRunStepRing::new(),
        });
        self.writer.payload(encode_fill_payload(&payload));
        match self.writer.finish().and_then(|tick| tick.encode().ok()) {
            Some(bytes) => {
                Wfc2dFillFolds::publish(self.identity.id, &payload);
                self.publication = Some(semio_s_plugin_wfc_engine::job::Publication::new(semio_s_plugin_wfc_engine::job::PublicationKind::Preview, bytes, Vec::new()));
                if settle {
                    self.phase = FillPhase::Settled;
                    if let Some((mutations, _)) = self.commit.as_mut() {
                        self.set_solve = Some(std::mem::take(mutations));
                    }
                }
                self.settled = settle;
            }
            None => {
                self.queued.clear();
                self.verdict = None;
                self.commit = None;
                self.settled = false;
                self.publication = Some(semio_s_plugin_wfc_engine::job::Publication::new(semio_s_plugin_wfc_engine::job::PublicationKind::Fault, b"wfc-commit-too-large".to_vec(), Vec::new()));
            }
        }
        FillRun::Staged
    }

    pub fn finish_success(&mut self, payload: Wfc2dFillTickPayload) -> FillRun {
        let reason = match (payload.contradiction, self.kept.is_empty()) {
            (false, _) => FillRunReason::Collapsed,
            (true, true) => FillRunReason::Contradiction,
            (true, false) => FillRunReason::KeptContradiction,
        };
        self.complete(payload, reason, true)
    }

    /// 🏁️ Settles the run as complete under `reason`; a stored result travels packed, so it is one message at any size.
    fn complete(&mut self, payload: Wfc2dFillTickPayload, reason: FillRunReason, store: bool) -> FillRun {
        let mut payload = self.ledger.stamp_key(payload);
        payload.source_revision = self.identity.base_revision.to_vec();
        self.commit = store.then(|| {
            let solve = self.ledger.solve(&payload);
            let effects = vec![commit_fill_effect(&solve)];
            (vec![solve.into()], effects)
        });
        self.publish(payload, FillRunStage::Complete, ToolRunState::Complete, Some(reason), true)
    }

    /// 🧯️ Settles a search that stopped early: the slots decided so far are the result and the danger step names why.
    fn finish_stopped(&mut self, reason: FillRunReason, decided: Vec<(u32, u32)>) -> FillRun {
        let assignments = self.ledger.named(decided);
        let store = !assignments.is_empty();
        let _ = self.writer.step(ToolRunStepKind::Danger, FillRunStage::Complete.index(), reason.code(), None, &[]);
        self.complete(Wfc2dFillTickPayload { assignments, done: true, ..Default::default() }, reason, store)
    }

    fn drain_child(&mut self, cx: &mut StepContext<'_>, snapshot: Arc<Wfc2dSnapshot>, tile_ids: Arc<Vec<String>>, mut child: Box<WfcJob<semio_s_plugin_wfc_engine::topology::GraphTopology>>) -> FillRun {
        let mut flips = Vec::new();
        let mut changed = Vec::new();
        let mut fresh = 0usize;
        let mut solved = false;
        let mut unsatisfiable = false;
        let mut iterated = false;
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
            child.drain_changed(&mut changed);
            for node in changed.drain(..) {
                let (Some(&count), Some(domain)) = (child.domain_counts().get(node.index()), child.domain(node)) else { continue };
                let tiles = domain.iter_ones().take(CANDIDATE_PREVIEW).filter_map(|pattern| tile_ids.get(pattern.index()).cloned()).collect();
                let pattern = (count == 1).then(|| domain.iter_ones().next().map(|pattern| pattern.index() as u32)).flatten();
                fresh += usize::from(self.ledger.change(node.index() as u32, count, tiles, pattern));
            }
            let (_, _, backtracks) = child.metrics();
            if backtracks != self.backtracks_seen {
                self.backtracks_seen = backtracks;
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
                semio_s_plugin_wfc_engine::job::SearchPulse::Collapsed { .. } | semio_s_plugin_wfc_engine::job::SearchPulse::Discarded { .. } => iterated = true,
                semio_s_plugin_wfc_engine::job::SearchPulse::Worked => {}
            }
            if (iterated && child.preview(0).stage == WfcStage::FindMinimumEntropySlot) || fresh >= 48 || (fresh > 0 && cx.semantic_step_limit().is_some_and(|limit| self.visible_turns >= limit)) {
                break;
            }
        }
        if solved || unsatisfiable {
            let assigned = child.partial_assignment();
            let failure = if unsatisfiable { child.failure().map_or(FillRunReason::Contradiction, |failure| FillRunReason::from_failure(failure.kind)) } else { FillRunReason::Collapsed };
            child.begin_close();
            if let FillPhase::Run { child: slot, .. } = &mut self.phase { *slot = Some(child); }
            if matches!(failure, FillRunReason::BacktrackBudgetExhausted | FillRunReason::AttemptsExhausted) {
                let decided = self.ledger.decided().iter().map(|(node, pattern)| (*node, *pattern)).collect();
                self.pending_failure = Some((failure, decided));
                return FillRun::Yield;
            }
            let payload = if solved {
                let assignments = snapshot.slots.iter().enumerate().filter_map(|(index, slot)| {
                    let tile = assigned.get(index).copied().flatten().and_then(|pattern| tile_ids.get(pattern as usize).cloned()).or_else(|| self.kept.get(&slot.id).cloned())?;
                    Some((slot.id.clone(), Some(tile)))
                }).collect();
                Wfc2dFillTickPayload { assignments, done: true, ..Default::default() }
            } else {
                Wfc2dFillTickPayload { contradiction: true, done: true, ..Default::default() }
            };
            self.pending_finish = Some(payload);
            return FillRun::Yield;
        }
        let stage = FillRunStage::from_engine(child.preview(0).stage);
        if let FillPhase::Run { child: slot, .. } = &mut self.phase {
            *slot = Some(child);
        }
        if fresh == 0 && !iterated {
            return FillRun::Yield;
        }
        let payload = self.ledger.next_tick(false, false);
        self.publish(payload, stage, ToolRunState::Running, None, false)
    }

}

impl Wfc2dFillRunJob {
    /// ⏭️ Runs one bounded preparation unit or child span; payloads are staged, never lent from here.
    fn run(&mut self, cx: &mut StepContext<'_>) -> FillRun {
        if !self.queued.is_empty() {
            self.steps = self.steps.saturating_add(1);
            return self.publish_part();
        }
        let request = Wfc2dSolveSession::request(self.identity.id.app_instance_id);
        if request != self.request {
            self.restart(request);
        }
        if let Some(payload) = self.pending_finish.take() {
            return self.finish_success(payload);
        }
        if let Some((reason, decided)) = self.pending_failure.take() {
            if !matches!(self.phase, FillPhase::Run { .. }) {
                return FillRun::Cancelled;
            }
            return self.finish_stopped(reason, decided);
        }
        if let Some((payload, stage)) = self.pending_tick.take() {
            return self.publish(payload, stage, ToolRunState::Running, None, false);
        }
        self.steps = self.steps.saturating_add(1);
        let operation = self.bind_operation(cx);
        match &mut self.phase {
            FillPhase::Prepare(preparation) => {
                let snapshot = preparation.snapshot.clone();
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
                    FillPrepStage::ApplyPins => preparation.apply_pins(operation).map(|child| {
                        let nodes = self.scope.as_ref().map(|scope| scope.iter().filter_map(|id| preparation.node_of.get(id).copied()).collect());
                        Some(child.with_scope(nodes))
                    }),
                };
                match result {
                    Ok(None) => {
                        cx.consume_fuel(1);
                        let payload = self.ledger.next_tick(false, false);
                        self.publish(payload, FillRunStage::InitializeDomains, ToolRunState::Running, None, false)
                    }
                    Ok(Some(child)) => {
                        self.ledger.resync(singleton_map(&child, snapshot.slots.len(), preparation.tile_ids.len()));
                        let tile_ids = Arc::new(std::mem::take(&mut preparation.tile_ids));
                        self.phase = FillPhase::Run { snapshot: snapshot.clone(), tile_ids, child: Some(Box::new(child)) };
                        cx.consume_fuel(1);
                        let payload = self.ledger.next_tick(false, false);
                        self.publish(payload, FillRunStage::InitializeDomains, ToolRunState::Running, None, false)
                    }
                    Err(_) => {
                        cx.consume_fuel(1);
                        self.finish_stopped(FillRunReason::Fault, Vec::new())
                    }
                }
            }
            FillPhase::Run { .. } => {
                let (snapshot, tile_ids, child) = match &mut self.phase {
                    FillPhase::Run { snapshot, tile_ids, child } => (snapshot.clone(), tile_ids.clone(), child.take().expect("fill child")),
                    _ => unreachable!(),
                };
                self.drain_child(cx, snapshot, tile_ids, child)
            }
            FillPhase::Settled | FillPhase::Closed => FillRun::Cancelled,
        }
    }

    /// 📮️ Hands the finished result to the editor once its final tick is delivered, so the stored result never overtakes the picture.
    fn store_result(&mut self) {
        for effect in self.commit.take().into_iter().flat_map(|(_, effects)| effects) {
            self.port.dispatch(effect);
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
        let running = match &self.phase {
            FillPhase::Run { child, .. } => child.as_ref(),
            _ => None,
        };
        if let Some(child) = self.retired.last().or(running) {
            if child.terminal_is_empty() { return Ok(semio_framework_value::RetirementDemand { release_bytes: std::mem::size_of::<WfcJob<semio_s_plugin_wfc_engine::topology::GraphTopology>>(), depth: 1, ..Default::default() }); }
            return Ok(semio_framework_value::RetirementDemand { copy_bytes: child.next_close_copy_byte_demand()?, capacity_bytes: child.next_close_capacity_byte_demand(0)?, release_bytes: child.next_close_release_byte_demand()?, depth: child.next_close_depth_demand()?.saturating_add(1) });
        }
        Ok(semio_framework_value::RetirementDemand { depth: usize::from(self.settled || !matches!(self.phase, FillPhase::Closed)), ..Default::default() })
    }
}

impl Wfc2dFillRunJob {
    /// 🪜️ The step body; its value refusals are lifted into the original failure at the trait boundary.
    fn step_value<'a>(&'a mut self, cx: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, semio_framework_job::OriginalTurnFailure> {
        if self.publication.as_ref().is_some_and(|publication| publication.needs_retirement()) {
            return self.retire_delivered(cx);
        }
        if self.closing || cx.is_cancelled() {
            return Ok(JobOutcomeBorrow::admit_cancelled(cx)?);
        }
        if self.publication.is_none() && std::mem::take(&mut self.settled) {
            self.store_result();
            let result = JobOutcomeBorrow::admit_complete(cx, None, None)?;
            self.settled = result.is_none();
            return Ok(result);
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

impl InteractiveJob for Wfc2dFillRunJob {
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
        self.queued.clear();
        self.verdict = None;
        self.commit = None;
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
            if std::mem::take(&mut self.settled) {
                cx.consume_fuel(1);
                return Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress { copied_items: 1, ..Default::default() } });
            }
            if let Some(old) = self.retired.last_mut() {
                if old.terminal_is_empty() {
                    cx.consume_fuel(1);
                    self.retired.pop();
                    return Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress { copied_items: 1, released_bytes: std::mem::size_of::<WfcJob<semio_s_plugin_wfc_engine::topology::GraphTopology>>(), ..Default::default() } });
                }
                let child_grant = RetainedCloneGrant { maximum_depth: grant.maximum_depth.saturating_sub(1), ..grant };
                let step = cx.with_retained_loan(child_grant, |same| InteractiveJob::close_step(old.as_mut(), same))?;
                return Ok(match step {
                    InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress },
                    step => step,
                });
            }
            if let FillPhase::Run { child, .. } = &mut self.phase {
                if let Some(child_job) = child.as_mut() {
                    let child_grant = RetainedCloneGrant { maximum_depth: grant.maximum_depth.saturating_sub(1), ..grant };
                    if child_job.terminal_is_empty() {
                        cx.consume_fuel(1);
                        *child = None;
                        Wfc2dFillFolds::retire(self.identity.id);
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
            Wfc2dFillFolds::retire(self.identity.id);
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
        !self.settled && self.publication.is_none() && self.retired.is_empty() && matches!(self.phase, FillPhase::Closed)
    }
}
//#endregion 🎲️Job

//#region 🏗️Factory
/// 🏗️ Builds the fill run job for the framework ledger.
pub fn build_tool_run_job(request: ToolRunJobRequest<'_, semio_plugin::EditorApp<crate::editor::wfc2d::Wfc2dEditor>>) -> Result<Option<semio_plugin::ToolRunJob>, Fault> {
    if request.tool_id != TOOL_ID || request.purpose != ToolRunJobPurpose::Run {
        return Ok(None);
    }
    Ok(Some(Box::new(Wfc2dFillRunJob::new(request.identity, request.snapshot.clone(), request.port.clone()))))
}
//#endregion 🏗️Factory


