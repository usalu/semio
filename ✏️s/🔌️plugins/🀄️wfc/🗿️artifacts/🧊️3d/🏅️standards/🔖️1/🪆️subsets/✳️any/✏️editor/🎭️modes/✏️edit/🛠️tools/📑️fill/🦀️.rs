//! 🔣️ Edit-mode tool — Fill: interactive WFC collapse as a non-mutating framework tool run.
//! Puzzle 3d supplies the start/pause/resume/step/abort shell; energy supplies the tick-payload
//! channel. The preview paints each tick; completion writes `SetSolve`; abort does not.

#[path = "🧮️problem/🦀️.rs"]
pub mod problem;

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
    TOOL_RUN_ARG_TOOL_ID, TOOL_RUN_ARG_WINDOW_ID, TOOL_RUN_START_ACTION_ID,
};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_plugin_wfc_engine::ids::{NodeId, PatternId};
use semio_s_plugin_wfc_engine::job::{WfcFailureKind, WfcJob, WfcStage};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

//#region 🔖️Constants
pub const TOOL_ID: &str = "fill";
pub const RUN_JOB_KIND: &str = "s.wfc.wfc3d.fill.run";
/// 🕸️ The window kind of the slot graph, which paints the run beside the run's home window.
pub const GRAPH_WINDOW: &str = "wfc-graph";
pub const COMMIT_FILL_ACTION_ID: &str = "commit-fill";
pub const WFC_3D_DEFAULT_RELATION: &str = "adjacent";
pub const FILL_TICK_PAYLOAD_SCHEMA: &str = include_str!("🧬️schema/🔣️.json");
const FILL_HOP_REQUEST: u64 = 0x0077_fc3d_f111;
/// 🔑 A run publishes no periodic keyframe: the full list is built at its start and at its end, every other tick carries only what changed.
pub const KEYFRAME_INTERVAL: u32 = u32::MAX;
/// 🎞️ A run shows its decisions in at least this many ticks and fewer than twice as many, so that a small document is
/// watched decision by decision and a large one is not held back by one repaint per decision.
pub const VISIBLE_TICKS: u64 = 24;
/// 🧵 Trace events the job and the consumer fold keep.
pub const TRACE_RING: usize = 512;
//#endregion 🔖️Constants

//#region 🚫️Refusals
/// 🚫️ One named stop of a solve: the engine or job code, the notice code an editor publishes and what to do next.
pub struct Wfc3dRefusal {
    pub code: &'static str,
    pub notice: &'static str,
    pub en: &'static str,
    pub de: &'static str,
}

impl Wfc3dRefusal {
    pub fn label(&self) -> LocalizedLabel {
        LocalizedLabel::native(self.en, self.de)
    }

    /// 🔎️ The refusal `code` names; an unknown code reads as an internal error.
    pub fn of(code: &str) -> &'static Self {
        WFC_3D_REFUSALS.iter().find(|refusal| refusal.code == code).unwrap_or_else(|| Self::of("wfc-internal-error"))
    }
}

pub static WFC_3D_REFUSALS: &[Wfc3dRefusal] = &[
    Wfc3dRefusal { code: "wfc-unsatisfiable", notice: "wfc3d.solve.unsatisfiable", en: "No solution fits these rules. Relax a rule or remove a pin, then solve again.", de: "Keine Lösung erfüllt diese Regeln. Eine Regel lockern oder eine angeheftete Zelle lösen und erneut starten." },
    Wfc3dRefusal { code: "wfc-backtrack-budget-exhausted", notice: "wfc3d.solve.backtrack-budget-exhausted", en: "The search gave up after too many backtracks. Raise the backtrack limit or relax the rules.", de: "Die Suche wurde nach zu vielen Rücksprüngen abgebrochen. Rücksprunggrenze erhöhen oder Regeln lockern." },
    Wfc3dRefusal { code: "wfc-attempts-exhausted", notice: "wfc3d.solve.attempts-exhausted", en: "Every attempt ran into a contradiction. Allow more attempts or relax the rules.", de: "Jeder Versuch endete in einem Widerspruch. Mehr Versuche erlauben oder Regeln lockern." },
    Wfc3dRefusal { code: "wfc-commit-too-large", notice: "wfc3d.solve.commit-too-large", en: "The grid is too large for one result. Reduce its size to at most 262,144 cells.", de: "Das Raster ist zu groß für ein Ergebnis. Auf höchstens 262.144 Zellen verkleinern." },
    Wfc3dRefusal { code: "wfc-commit-byte-limit-exceeded", notice: "wfc3d.solve.commit-byte-limit-exceeded", en: "The grid is too large for one result. Reduce its size to at most 262,144 cells.", de: "Das Raster ist zu groß für ein Ergebnis. Auf höchstens 262.144 Zellen verkleinern." },
    Wfc3dRefusal { code: "wfc-memory-exhausted", notice: "wfc3d.solve.memory-exhausted", en: "There is not enough memory to finish. Close other work or reduce the grid.", de: "Der Speicher reicht zum Abschließen nicht aus. Andere Arbeiten schließen oder das Raster verkleinern." },
    Wfc3dRefusal { code: "wfc-job-superseded", notice: "wfc3d.solve.job-superseded", en: "The document changed while solving. Solve again.", de: "Das Dokument wurde während des Lösens geändert. Erneut lösen." },
    Wfc3dRefusal { code: "wfc-internal-error", notice: "wfc3d.solve.internal-error", en: "The solver stopped because of an internal error. Solve again.", de: "Der Löser wurde durch einen internen Fehler beendet. Erneut lösen." },
    Wfc3dRefusal { code: "wfc-restore-completed-without-job", notice: "wfc3d.solve.restore-completed-without-job", en: "The solver stopped because of an internal error. Solve again.", de: "Der Löser wurde durch einen internen Fehler beendet. Erneut lösen." },
    Wfc3dRefusal { code: "wfc-checkpoint-state-absent", notice: "wfc3d.solve.checkpoint-state-absent", en: "No saved state exists for this solve, because it was too large to save. Start the solve again.", de: "Für diesen Lösevorgang gibt es keinen gespeicherten Zustand, weil er zum Speichern zu groß war. Den Lösevorgang neu starten." },
    Wfc3dRefusal { code: "wfc-checkpoint-byte-limit-exceeded", notice: "wfc3d.solve.checkpoint-byte-limit-exceeded", en: "No saved state exists for this solve, because it was too large to save. Start the solve again.", de: "Für diesen Lösevorgang gibt es keinen gespeicherten Zustand, weil er zum Speichern zu groß war. Den Lösevorgang neu starten." },
    Wfc3dRefusal { code: "wfc-checkpoint-input-mismatch", notice: "wfc3d.solve.checkpoint-input-mismatch", en: "The saved state belongs to another document or rule set. Start the solve again.", de: "Der gespeicherte Zustand gehört zu einem anderen Dokument oder Regelsatz. Den Lösevorgang neu starten." },
    Wfc3dRefusal { code: "wfc-checkpoint-pins-mismatch", notice: "wfc3d.solve.checkpoint-pins-mismatch", en: "The pinned cells changed since the state was saved. Start the solve again.", de: "Die angehefteten Zellen wurden seit dem Speichern geändert. Den Lösevorgang neu starten." },
    Wfc3dRefusal { code: "wfc-checkpoint-restrictions-mismatch", notice: "wfc3d.solve.checkpoint-restrictions-mismatch", en: "The cell restrictions changed since the state was saved. Start the solve again.", de: "Die Zelleinschränkungen wurden seit dem Speichern geändert. Den Lösevorgang neu starten." },
    Wfc3dRefusal { code: "wfc-checkpoint-scope-mismatch", notice: "wfc3d.solve.checkpoint-scope-mismatch", en: "The selection changed since the state was saved. Start the solve again.", de: "Die Auswahl wurde seit dem Speichern geändert. Den Lösevorgang neu starten." },
    Wfc3dRefusal { code: "wfc-checkpoint-version-mismatch", notice: "wfc3d.solve.checkpoint-version-mismatch", en: "The saved state is from another version of the solver. Start the solve again.", de: "Der gespeicherte Zustand stammt von einer anderen Version des Lösers. Den Lösevorgang neu starten." },
    Wfc3dRefusal { code: "wfc-checkpoint-admission-exceeded", notice: "wfc3d.solve.checkpoint-admission-exceeded", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Wfc3dRefusal { code: "wfc-checkpoint-truncated", notice: "wfc3d.solve.checkpoint-truncated", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Wfc3dRefusal { code: "wfc-checkpoint-trailing-bytes", notice: "wfc3d.solve.checkpoint-trailing-bytes", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Wfc3dRefusal { code: "wfc-checkpoint-header-missing", notice: "wfc3d.solve.checkpoint-header-missing", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Wfc3dRefusal { code: "wfc-checkpoint-header-size-mismatch", notice: "wfc3d.solve.checkpoint-header-size-mismatch", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Wfc3dRefusal { code: "wfc-checkpoint-terminal-invalid", notice: "wfc3d.solve.checkpoint-terminal-invalid", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Wfc3dRefusal { code: "wfc-checkpoint-terminal-incomplete", notice: "wfc3d.solve.checkpoint-terminal-incomplete", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Wfc3dRefusal { code: "wfc-checkpoint-attempt-out-of-range", notice: "wfc3d.solve.checkpoint-attempt-out-of-range", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Wfc3dRefusal { code: "wfc-checkpoint-capacity", notice: "wfc3d.solve.checkpoint-capacity", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Wfc3dRefusal { code: "wfc-checkpoint-overflow", notice: "wfc3d.solve.checkpoint-overflow", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Wfc3dRefusal { code: "wfc-checkpoint-domain-invalid", notice: "wfc3d.solve.checkpoint-domain-invalid", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Wfc3dRefusal { code: "wfc-checkpoint-trail-out-of-range", notice: "wfc3d.solve.checkpoint-trail-out-of-range", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Wfc3dRefusal { code: "wfc-checkpoint-decision-out-of-range", notice: "wfc3d.solve.checkpoint-decision-out-of-range", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Wfc3dRefusal { code: "wfc-checkpoint-observation-out-of-range", notice: "wfc3d.solve.checkpoint-observation-out-of-range", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Wfc3dRefusal { code: "wfc-checkpoint-scope-invalid", notice: "wfc3d.solve.checkpoint-scope-invalid", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Wfc3dRefusal { code: "wfc-checkpoint-restore-consumed", notice: "wfc3d.solve.checkpoint-restore-consumed", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Wfc3dRefusal { code: "wfc-solve-budget-exhausted", notice: "wfc3d.solve.solve-budget-exhausted", en: "The solve used up its work budget. The decided cells are kept. Solve the open cells again or reduce the grid.", de: "Der Lösevorgang hat sein Arbeitsbudget aufgebraucht. Die entschiedenen Zellen bleiben erhalten. Die offenen Zellen erneut lösen oder das Raster verkleinern." },
    Wfc3dRefusal { code: "wfc-solve-deadline-exceeded", notice: "wfc3d.solve.solve-deadline-exceeded", en: "The solve ran out of time. The decided cells are kept. Solve the open cells again or reduce the grid.", de: "Die Zeit für den Lösevorgang ist abgelaufen. Die entschiedenen Zellen bleiben erhalten. Die offenen Zellen erneut lösen oder das Raster verkleinern." },
    Wfc3dRefusal { code: "wfc-solve-host-refused", notice: "wfc3d.solve.solve-host-refused", en: "The solver could not start. Close other work and solve again.", de: "Der Löser konnte nicht starten. Andere Arbeiten schließen und erneut lösen." },
    Wfc3dRefusal { code: "wfc3d-inference-admission-exceeded", notice: "wfc3d.solve.document-too-large", en: "The document is too large to solve. Reduce its slots, tiles, rules or adjacencies.", de: "Das Dokument ist zum Lösen zu groß. Slots, Kacheln, Regeln oder Nachbarschaften verringern." },
    Wfc3dRefusal { code: "wfc3d-inference-relation-admission-exceeded", notice: "wfc3d.solve.too-many-relations", en: "The document names too many relations. Use at most 32.", de: "Das Dokument nennt zu viele Relationen. Höchstens 32 verwenden." },
];
//#endregion 🚫️Refusals

//#region 🔖️Vocabulary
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
            Self::Backtracks => LocalizedLabel::native("Backtracks", "Rückschritte"),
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
            Self::Contradiction => Wfc3dRefusal::of(WfcFailureKind::Unsatisfiable.code()).label(),
            Self::Cancelled => LocalizedLabel::native("Cancelled", "Abgebrochen"),
            Self::Fault => Wfc3dRefusal::of("wfc-internal-error").label(),
            Self::BacktrackBudgetExhausted => Wfc3dRefusal::of(WfcFailureKind::BacktrackBudgetExhausted.code()).label(),
            Self::AttemptsExhausted => Wfc3dRefusal::of(WfcFailureKind::AttemptsExhausted.code()).label(),
            Self::KeptContradiction => LocalizedLabel::native("No solution keeps the shown slots; keeping them may be the reason. Solve again to start over.", "Mit den gezeigten Slots gibt es keine Lösung; das Beibehalten kann der Grund sein. Erneut lösen beginnt von vorn."),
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

/// 🧱️ The preview payload every fill tick publishes. A keyframe (`delta: false`) lists every decided slot in `assignments` and the whole trace ring; a delta lists only the slots decided (`assignments`) or reopened (`removed`) since the previous tick (`base`) and the trace events since then. `counts` holds the remaining candidates of the slots that are not at exactly one (a keyframe lists all of them, a delta the changed ones, where 1 says the slot closed); `active`, `wave`, `conflict` and `undone` are the whole marks of this tick. `run` names the run generation, `revision` numbers its ticks from 1.
#[derive(Clone, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetireOwned)]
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
    #[value(default)]
    pub counts: BTreeMap<String, u32>,
    #[value(default)]
    pub active: Option<String>,
    #[value(default)]
    pub wave: Vec<String>,
    #[value(default)]
    pub conflict: Option<String>,
    #[value(default)]
    pub undone: Vec<String>,
    #[value(default)]
    pub part: u32,
    #[value(default)]
    pub parts: u32,
}

impl Wfc3dFillTickPayload {
    /// 🧮 How many slots already carry a tile; a delta states the running total in `decided`.
    pub fn decided_count(&self) -> usize {
        if self.delta {
            return self.decided as usize;
        }
        self.assignments.values().filter(|tile| tile.is_some()).count()
    }

    /// 🏁️ The solve cache this payload's assignment is over the document it was solved on.
    pub fn into_transient(&self, document: &Wfc3dSnapshot) -> crate::editor::wfc3d::transient::Wfc3dTransient {
        self.packed_over(document.slots.iter().map(|slot| slot.id.as_str()), document.tiles.iter().map(|tile| tile.id.as_str()))
    }

    fn packed_over<'a>(&self, slots: impl Iterator<Item = &'a str>, tiles: impl Iterator<Item = &'a str>) -> crate::editor::wfc3d::transient::Wfc3dTransient {
        crate::editor::wfc3d::transient::Wfc3dTransient {
            cells: crate::editor::wfc3d::transient::packed_cells(slots, tiles, |slot| self.assignments.get(slot).and_then(Option::as_deref)),
            contradiction: self.contradiction,
            source_revision: self.source_revision.clone(),
        }
    }
}

//#region 🧩️Parts
/// 📏️ The most JSON bytes of list entries one part of a tick carries.
pub const FILL_PART_BYTES: usize = semio_framework_tool_run::TOOL_RUN_TICK_BYTES_MAX / 4;

fn quoted(text: &str) -> usize {
    semio_framework_pack_json::to_json_string(&text.to_string()).len()
}

fn room(parts: &mut Vec<Wfc3dFillTickPayload>, head: &Wfc3dFillTickPayload, used: &mut usize, cost: usize, limit: usize) {
    if *used > 0 && *used + cost > limit {
        parts.push(head.clone());
        *used = 0;
    }
    *used += cost;
}

impl Wfc3dFillTickPayload {
    fn entry_costs(&self) -> usize {
        self.assignments.iter().map(|(slot, tile)| quoted(slot) + tile.as_deref().map_or(4, quoted) + 2).sum::<usize>()
            + self.counts.keys().map(|slot| quoted(slot) + 12).sum::<usize>()
            + self.removed.iter().chain(&self.wave).chain(&self.undone).map(|slot| quoted(slot) + 1).sum::<usize>()
            + self.trace.iter().map(|event| quoted(&event.slot_id) + quoted(&event.tile_id) + 48).sum::<usize>()
    }

    /// ✂️ The payload as parts of at most `limit` bytes of list entries (one oversized entry is a part of its own). A payload that fits stays whole, with `part` and `parts` at zero; otherwise every part repeats the scalar members, numbers itself in `part` of `parts` and carries the next run of `assignments`, `counts`, `removed`, `wave`, `undone` and `trace`, in that order.
    pub fn into_parts(mut self, limit: usize) -> Vec<Self> {
        if self.entry_costs() <= limit {
            return vec![self];
        }
        let assignments = std::mem::take(&mut self.assignments);
        let counts = std::mem::take(&mut self.counts);
        let removed = std::mem::take(&mut self.removed);
        let wave = std::mem::take(&mut self.wave);
        let undone = std::mem::take(&mut self.undone);
        let trace = std::mem::take(&mut self.trace);
        let head = self;
        let mut parts = vec![head.clone()];
        let mut used = 0;
        for (slot, tile) in assignments {
            room(&mut parts, &head, &mut used, quoted(&slot) + tile.as_deref().map_or(4, quoted) + 2, limit);
            parts.last_mut().expect("a part").assignments.insert(slot, tile);
        }
        for (slot, count) in counts {
            room(&mut parts, &head, &mut used, quoted(&slot) + 12, limit);
            parts.last_mut().expect("a part").counts.insert(slot, count);
        }
        for slot in removed {
            room(&mut parts, &head, &mut used, quoted(&slot) + 1, limit);
            parts.last_mut().expect("a part").removed.push(slot);
        }
        for slot in wave {
            room(&mut parts, &head, &mut used, quoted(&slot) + 1, limit);
            parts.last_mut().expect("a part").wave.push(slot);
        }
        for slot in undone {
            room(&mut parts, &head, &mut used, quoted(&slot) + 1, limit);
            parts.last_mut().expect("a part").undone.push(slot);
        }
        for event in trace {
            room(&mut parts, &head, &mut used, quoted(&event.slot_id) + quoted(&event.tile_id) + 48, limit);
            parts.last_mut().expect("a part").trace.push(event);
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
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Wfc3dFillJoin {
    held: Option<Wfc3dFillTickPayload>,
}

impl Wfc3dFillJoin {
    pub fn take(&mut self, part: Wfc3dFillTickPayload) -> Option<Wfc3dFillTickPayload> {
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
        held.counts.extend(part.counts);
        held.removed.extend(part.removed);
        held.wave.extend(part.wave);
        held.undone.extend(part.undone);
        held.trace.extend(part.trace);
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

/// 🚚️ Which slots one folded tick changed, as the renderer's instance lane wants it. `base` 0 marks a full generation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Wfc3dFillLane {
    pub base: u64,
    pub revision: u64,
    pub slots: Vec<String>,
}

/// 🧮 The consumer-side fold of a run's ticks: a keyframe replaces it, a delta whose `base` is the held `revision` extends it, anything else is ignored until the next keyframe.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Wfc3dFillFold {
    pub run: u64,
    pub revision: u64,
    pub epoch: u64,
    pub source_revision: Vec<u8>,
    pub cells: BTreeMap<String, String>,
    pub counts: BTreeMap<String, u32>,
    pub active: Option<String>,
    pub wave: Vec<String>,
    pub conflict: Option<String>,
    pub undone: Vec<String>,
    pub trace: VecDeque<Wfc3dFillTraceEvent>,
    pub contradiction: bool,
    pub done: bool,
    pub lane: Wfc3dFillLane,
    pub join: Wfc3dFillJoin,
}

type SlotLook = (Option<String>, Option<u32>, bool, bool, bool, bool);

impl Wfc3dFillFold {
    fn look(&self, slot: &String) -> SlotLook {
        (self.cells.get(slot).cloned(), self.counts.get(slot).copied(), self.active.as_ref() == Some(slot), self.wave.contains(slot), self.conflict.as_ref() == Some(slot), self.undone.contains(slot))
    }

    fn marked<'a>(active: &'a Option<String>, wave: &'a [String], conflict: &'a Option<String>, undone: &'a [String]) -> impl Iterator<Item = &'a String> {
        active.iter().chain(wave).chain(conflict).chain(undone)
    }

    fn adopt(&mut self, tick: &Wfc3dFillTickPayload) {
        self.active.clone_from(&tick.active);
        self.wave.clone_from(&tick.wave);
        self.conflict.clone_from(&tick.conflict);
        self.undone.clone_from(&tick.undone);
        self.run = tick.run;
        self.revision = tick.revision;
        self.source_revision.clone_from(&tick.source_revision);
        self.contradiction = tick.contradiction;
        self.done = tick.done;
        self.trace.extend(tick.trace.iter().cloned());
        while self.trace.len() > TRACE_RING {
            self.trace.pop_front();
        }
    }

    /// 🧩 Folds one published payload; a part is held until its tick is complete. Reports whether a tick was admitted.
    pub fn apply(&mut self, part: &Wfc3dFillTickPayload) -> bool {
        self.join.take(part.clone()).is_some_and(|tick| self.admit(&tick))
    }

    fn admit(&mut self, tick: &Wfc3dFillTickPayload) -> bool {
        if !tick.delta {
            self.cells = tick.assignments.iter().filter_map(|(slot, tile)| tile.clone().map(|tile| (slot.clone(), tile))).collect();
            self.counts = tick.counts.iter().filter(|(_, count)| **count != 1).map(|(slot, count)| (slot.clone(), *count)).collect();
            self.trace.clear();
            self.adopt(tick);
            let slots: BTreeSet<&String> = self.cells.keys().chain(self.counts.keys()).chain(Self::marked(&self.active, &self.wave, &self.conflict, &self.undone)).collect();
            self.lane = Wfc3dFillLane { base: 0, revision: self.epoch + tick.revision, slots: slots.into_iter().cloned().collect() };
            return true;
        }
        if self.revision == 0 || tick.run != self.run || tick.base != self.revision {
            return false;
        }
        let touched: BTreeSet<String> = tick
            .removed
            .iter()
            .chain(tick.assignments.keys())
            .chain(tick.counts.keys())
            .chain(Self::marked(&self.active, &self.wave, &self.conflict, &self.undone))
            .chain(Self::marked(&tick.active, &tick.wave, &tick.conflict, &tick.undone))
            .cloned()
            .collect();
        let before: Vec<SlotLook> = touched.iter().map(|slot| self.look(slot)).collect();
        for slot in &tick.removed {
            self.cells.remove(slot);
        }
        for (slot, tile) in &tick.assignments {
            match tile {
                Some(tile) => self.cells.insert(slot.clone(), tile.clone()),
                None => self.cells.remove(slot),
            };
        }
        for (slot, count) in &tick.counts {
            match count {
                1 => self.counts.remove(slot),
                _ => self.counts.insert(slot.clone(), *count),
            };
        }
        let base = self.epoch + tick.base;
        self.adopt(tick);
        let slots = touched.into_iter().zip(before).filter(|(slot, before)| self.look(slot) != *before).map(|(slot, _)| slot).collect();
        self.lane = Wfc3dFillLane { base, revision: self.epoch + tick.revision, slots };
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
            counts: self.counts.clone(),
            active: self.active.clone(),
            wave: self.wave.clone(),
            conflict: self.conflict.clone(),
            undone: self.undone.clone(),
            ..Default::default()
        }
    }
}

/// 🖍️ What the search is looking at between two published ticks, in engine slot indices.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Wfc3dFillMarks {
    pub active: Option<u32>,
    pub wave: BTreeSet<u32>,
    pub conflict: Option<u32>,
    pub undone: BTreeSet<u32>,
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
    counts: Vec<u32>,
    sent_counts: Vec<u32>,
    recounted: BTreeSet<u32>,
    marks: Wfc3dFillMarks,
}

impl Wfc3dFillLedger {
    pub fn new(slots: Vec<String>, tiles: Vec<String>, run: u64, interval: u32) -> Self {
        Self { slots, tiles, run, interval, revision: 0, since_key: 0, decided: BTreeMap::new(), touched: BTreeMap::new(), unsent: Vec::new(), ring: VecDeque::new(), counts: Vec::new(), sent_counts: Vec::new(), recounted: BTreeSet::new(), marks: Wfc3dFillMarks::default() }
    }

    pub fn decided(&self) -> &BTreeMap<u32, u32> {
        &self.decided
    }

    /// 🔁️ Forgets everything but the numbering of the ticks; the next one is a keyframe.
    pub fn restart(&mut self) {
        let (revision, run, interval) = (self.revision, self.run, self.interval);
        let (slots, tiles) = (std::mem::take(&mut self.slots), std::mem::take(&mut self.tiles));
        *self = Self { revision, since_key: interval, ..Self::new(slots, tiles, run, interval) };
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

    /// 🧮️ Records one node the engine reports as changed: its candidate count and, when exactly one is left, its pattern; reports whether its decided value changed.
    pub fn change(&mut self, node: u32, count: u32, pattern: Option<u32>) -> bool {
        if node as usize >= self.slots.len() {
            return false;
        }
        self.recount(node, count);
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

    fn recount(&mut self, node: u32, count: u32) {
        let index = node as usize;
        if index >= self.counts.len() {
            self.counts.resize(index + 1, 1);
        }
        self.counts[index] = count;
        self.recounted.insert(node);
    }

    /// 🖍️ Takes the marks the next tick shows.
    pub fn mark(&mut self, marks: Wfc3dFillMarks) {
        self.marks = marks;
    }

    /// 🔢️ Takes the remaining-candidate count of every listed slot and the marks the next tick shows.
    pub fn observe(&mut self, counts: &[u32], marks: Wfc3dFillMarks) {
        for (node, count) in counts.iter().enumerate() {
            self.recount(node as u32, *count);
        }
        self.mark(marks);
    }

    /// 📋️ The tile of every decided slot: the full list a run builds at its start and at its end.
    pub fn assignments(&self) -> BTreeMap<String, Option<String>> {
        self.decided.iter().filter_map(|(node, pattern)| Some((self.slots.get(*node as usize)?.clone(), Some(self.tile_of(*pattern)?)))).collect()
    }

    /// 🗜️ The `SetSolve` of `payload`'s assignment, packed over this run's slot and tile order.
    pub fn solve(&self, payload: &Wfc3dFillTickPayload) -> SetSolve {
        let packed = payload.packed_over(self.slots.iter().map(String::as_str), self.tiles.iter().map(String::as_str));
        SetSolve { cells: packed.cells, contradiction: packed.contradiction, source_revision: packed.source_revision }
    }

    fn slot_of(&self, node: u32) -> Option<String> {
        self.slots.get(node as usize).cloned()
    }

    fn annotate(&mut self, payload: &mut Wfc3dFillTickPayload) {
        let recounted = std::mem::take(&mut self.recounted);
        if payload.delta {
            self.sent_counts.resize(self.counts.len(), 1);
            for node in recounted {
                let index = node as usize;
                if self.counts[index] == self.sent_counts[index] {
                    continue;
                }
                self.sent_counts[index] = self.counts[index];
                if let Some(slot) = self.slot_of(node) {
                    payload.counts.insert(slot, self.counts[index]);
                }
            }
        } else {
            payload.counts = self.counts.iter().enumerate().filter(|(_, count)| **count != 1).filter_map(|(node, count)| Some((self.slot_of(node as u32)?, *count))).collect();
            self.sent_counts.clone_from(&self.counts);
        }
        payload.active = self.marks.active.and_then(|node| self.slot_of(node));
        payload.wave = self.marks.wave.iter().filter_map(|node| self.slot_of(*node)).collect();
        payload.conflict = self.marks.conflict.and_then(|node| self.slot_of(node));
        payload.undone = self.marks.undone.iter().filter_map(|node| self.slot_of(*node)).collect();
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
        self.annotate(&mut payload);
        self.touched.clear();
        self.unsent.clear();
        self.since_key = 0;
        payload
    }

    /// 🎞️ The next live tick: a keyframe first, after `interval` deltas and when `done`; otherwise a delta of the touched slots that did not return to their published state.
    pub fn next_tick(&mut self, contradiction: bool, done: bool) -> Wfc3dFillTickPayload {
        if done || self.revision == 0 || self.since_key >= self.interval {
            let assignments = self.assignments();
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
        self.annotate(&mut payload);
        self.revision = payload.revision;
        self.since_key += 1;
        payload
    }
}

static FOLDS: Mutex<BTreeMap<(u32, u64), Wfc3dRunFold>> = Mutex::new(BTreeMap::new());
static EPOCHS: AtomicU64 = AtomicU64::new(LANE_EPOCH_STEP);

/// 📬️ One run's fold beside the latest whole tick the job published: the framework receives that tick in a later turn, or only with the next step while paused, so it is folded once a reader holds it, the job publishes past it or the run completed. Folding is also what writes [`problem::Wfc3dShownAssignments`], so the picture and the commands read the same ticks.
#[derive(Default)]
struct Wfc3dRunFold {
    fold: Wfc3dFillFold,
    join: Wfc3dFillJoin,
    next: Option<Wfc3dFillTickPayload>,
}

impl Wfc3dRunFold {
    /// ⏩️ Folds the waiting tick if it is one of those `reader` holds (run and revision); every tick without a reader.
    fn advance(&mut self, instance: u32, reader: Option<(u64, u64)>) {
        if let Some(tick) = self.next.take_if(|tick| reader.is_none_or(|(run, revision)| tick.run == run && tick.revision <= revision)) {
            if self.fold.admit(&tick) {
                problem::Wfc3dShownAssignments::apply(instance, &tick.source_revision, &tick);
            }
        }
    }
}

/// 🧮 Ephemeral local-only store of each live run's fold: the job hands it every tick it publishes (O(changed)), the preview reads it because the framework payload keeps only the latest tick. Never persisted, never shared; one run per app instance, dropped when the job closes.
pub struct Wfc3dFillFolds;

impl Wfc3dFillFolds {
    /// 📥 Takes one published tick of `id`'s run; a new run of the same instance evicts the previous one.
    pub fn publish(id: ToolRunId, part: &Wfc3dFillTickPayload) {
        let Ok(mut folds) = FOLDS.lock() else { return };
        folds.retain(|(instance, run), _| *instance != id.app_instance_id || *run == id.run);
        let held = folds.entry((id.app_instance_id, id.run)).or_insert_with(|| Wfc3dRunFold { fold: Wfc3dFillFold { epoch: EPOCHS.fetch_add(LANE_EPOCH_STEP, Ordering::Relaxed), ..Default::default() }, ..Default::default() });
        if let Some(tick) = held.join.take(part.clone()) {
            held.advance(id.app_instance_id, None);
            held.next = Some(tick);
        }
    }

    fn read(id: ToolRunId, reader: Option<(u64, u64)>) -> Option<Wfc3dFillFold> {
        let mut folds = FOLDS.lock().ok()?;
        let held = folds.get_mut(&(id.app_instance_id, id.run))?;
        held.advance(id.app_instance_id, reader);
        Some(held.fold.clone())
    }

    /// 🔎 The fold of every tick `id`'s run published, when it still lives.
    pub fn get(id: ToolRunId) -> Option<Wfc3dFillFold> {
        Self::read(id, None)
    }

    /// 🏁️ Folds what is left of a completed run: its final tick was delivered.
    pub fn settle(id: ToolRunId) {
        if let Ok(mut folds) = FOLDS.lock() {
            if let Some(held) = folds.get_mut(&(id.app_instance_id, id.run)) {
                held.advance(id.app_instance_id, None);
            }
        }
    }

    /// 🗑️ Drops `id`'s fold.
    pub fn retire(id: ToolRunId) {
        if let Ok(mut folds) = FOLDS.lock() {
            folds.remove(&(id.app_instance_id, id.run));
        }
    }

    /// 🏁️ The state at the tick a reader holds: a delta resolves into the fold its run holds up to that tick; a keyframe resolves to itself and carries the lane only when the fold sits at that very tick. A part before the last resolves to the fold before its tick.
    pub fn resolve(id: ToolRunId, tick: Wfc3dFillTickPayload) -> Option<(Wfc3dFillTickPayload, Option<Wfc3dFillLane>)> {
        let whole = tick.parts <= 1 || tick.part + 1 == tick.parts;
        let reached = if whole { tick.revision } else { tick.revision.saturating_sub(1) };
        let fold = Self::read(id, Some((tick.run, reached))).filter(|fold| fold.run == tick.run && fold.revision >= reached.max(1));
        if tick.parts <= 1 && !tick.delta {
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
        windows: vec![preview_window.into(), GRAPH_WINDOW.into()],
        member: None,
    }
}

/// ▶️ Effects that start a fill run on the dispatching window.
pub fn start_fill_effects(window_id: &str) -> Vec<Effect> {
    vec![
        Effect::SetActiveTool { tool_id: TOOL_ID.into() },
        Effect::DispatchAction {
            req: RequestId(FILL_HOP_REQUEST),
            action: TOOL_RUN_START_ACTION_ID.into(),
            args: Some(semio_framework_value::dsl_value!({ TOOL_RUN_ARG_TOOL_ID: TOOL_ID, TOOL_RUN_ARG_WINDOW_ID: window_id })),
            delay_ms: 0,
        },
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
    settled: Option<FillSettled>,
    decided: u64,
}

/// 🏁️ The terminal verdict held back until its final tick has been delivered and closed.
enum FillSettled {
    Complete,
    Fault,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FillPrepStage {
    BuildModel,
    BuildTopology,
    BuildJob,
}

enum FillPhase {
    Prepare { stage: FillPrepStage, preparation: Box<problem::Wfc3dPreparation> },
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
    queued: VecDeque<Wfc3dFillTickPayload>,
    verdict: Option<FillVerdict>,
    commit: Option<(Vec<Wfc3dTransientMutation>, Vec<Effect>)>,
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
    request: u64,
    restarted: bool,
    limited: bool,
    holds: bool,
    retired: Vec<Box<WfcJob<semio_s_plugin_wfc_engine::topology::GraphTopology>>>,
    completed: bool,
    shown_before: Option<Option<(Vec<u8>, BTreeMap<String, String>)>>,
    backtracks_seen: u64,
    visible_turns: u64,
    unturned: bool,
    marks: Wfc3dFillMarks,
    wave_seen: usize,
}

impl Wfc3dFillRunJob {
    pub fn new(identity: ToolRunIdentity, snapshot: Arc<Wfc3dSnapshot>, port: semio_plugin::ToolRunJobPort) -> Self {
        let run = ((identity.id.run & 0xFFFF_FFFF) << 20) | (u64::from(identity.generation) & 0xF_FFFF);
        let ledger = Wfc3dFillLedger::new(snapshot.slots.iter().map(|slot| slot.id.clone()).collect(), snapshot.tiles.iter().map(|tile| tile.id.clone()).collect(), run, KEYFRAME_INTERVAL);
        let total_slots = snapshot.slots.len() as u64;
        let instance = identity.id.app_instance_id;
        let request = problem::Wfc3dRunScopes::request(instance);
        let (preparation, limited, holds) = Self::preparation(snapshot, &identity, false);
        Self {
            request,
            restarted: false,
            limited,
            holds,
            retired: Vec::new(),
            completed: false,
            shown_before: Some(problem::Wfc3dShownAssignments::record(instance)),
            identity,
            writer: ToolRunTickWriter::new(identity),
            port,
            operation: None,
            phase: FillPhase::Prepare { stage: FillPrepStage::BuildModel, preparation },
            set_solve: None,
            queued: VecDeque::new(),
            verdict: None,
            commit: None,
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
            unturned: false,
            marks: Wfc3dFillMarks::default(),
            wave_seen: 0,
        }
    }

    /// 🧰️ The preparation of the instance's latest request, beside whether it observes a selection and keeps shown
    /// tiles. A live run keeps every shown tile; a new run keeps those outside its selection.
    fn preparation(snapshot: Arc<Wfc3dSnapshot>, identity: &ToolRunIdentity, live: bool) -> (Box<problem::Wfc3dPreparation>, bool, bool) {
        let scope = problem::Wfc3dRunScopes::get(identity.id.app_instance_id).unwrap_or_default();
        let mut held = if scope.revision == identity.base_revision && (live || scope.slots.is_some()) { scope.held } else { BTreeMap::new() };
        if let Some(slots) = scope.slots.as_ref().filter(|_| !live) {
            held.retain(|slot, _| !slots.contains(slot));
        }
        let (limited, holds) = (scope.slots.is_some(), !held.is_empty());
        (Box::new(problem::Wfc3dPreparation::new(snapshot, held, scope.slots)), limited, holds)
    }

    /// 🔁️ Takes a request made while the run is live: a run over every slot asked for every slot goes on where it
    /// stands; otherwise it drops its search and prepares the one asked for. The old engine job is closed with the run,
    /// and nothing is published before the new one holds its tiles, so the picture does not go blank in between.
    fn restart(&mut self, request: u64) {
        self.request = request;
        if !self.limited && problem::Wfc3dRunScopes::get(self.identity.id.app_instance_id).is_none_or(|scope| scope.slots.is_none()) {
            return;
        }
        let snapshot = match std::mem::replace(&mut self.phase, FillPhase::Closed) {
            FillPhase::Prepare { preparation, .. } => Arc::clone(preparation.snapshot()),
            FillPhase::Run { snapshot, child, .. } => {
                if let Some(mut child) = child {
                    child.begin_close();
                    self.retired.push(child);
                }
                snapshot
            }
            other => {
                self.phase = other;
                return;
            }
        };
        let (preparation, limited, holds) = Self::preparation(snapshot, &self.identity, true);
        self.phase = FillPhase::Prepare { stage: FillPrepStage::BuildModel, preparation };
        (self.limited, self.holds) = (limited, holds);
        self.ledger.restart();
        (self.pending_tick, self.pending_finish, self.pending_failure) = (None, None, None);
        (self.backtracks_seen, self.unturned, self.wave_seen) = (0, false, 0);
        self.marks = Wfc3dFillMarks::default();
        self.restarted = true;
    }

    /// 🔗 Binds the child `WfcJob` to the same operation and generation the framework drives this run with.
    fn bind_operation(&mut self, context: &StepContext<'_>) -> Operation {
        if let Some(operation) = self.operation {
            return operation;
        }
        let seed = match &self.phase {
            FillPhase::Prepare { preparation, .. } => preparation.snapshot().seed,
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

    fn publish(&mut self, mut payload: Wfc3dFillTickPayload, stage: FillRunStage, state: ToolRunState, reason: Option<FillRunReason>, settled: Option<FillSettled>) -> FillRun {
        payload.source_revision = self.identity.base_revision.to_vec();
        let decided = payload.decided_count() as u64;
        self.queued = payload.into_parts(FILL_PART_BYTES).into();
        self.verdict = Some(FillVerdict { stage, state, reason, settled, decided });
        self.publish_part()
    }

    /// 📤️ Publishes the next staged part; the run keeps reading as running until the last one, which alone carries the verdict.
    fn publish_part(&mut self) -> FillRun {
        let (Some(payload), Some(verdict)) = (self.queued.pop_front(), self.verdict.take()) else { return FillRun::Yield };
        let FillVerdict { stage, state, reason, settled, decided } = if self.queued.is_empty() {
            verdict
        } else {
            let running = FillVerdict { stage: verdict.stage, state: ToolRunState::Running, reason: None, settled: None, decided: verdict.decided };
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
                ToolRunCounter { counter: FillRunCounter::Part.index(), value: u64::from(payload.part) + 1 },
                ToolRunCounter { counter: FillRunCounter::Parts.index(), value: u64::from(payload.parts.max(1)) },
            ],
            units_per_second: 0.0,
            conflicts: 0,
            steps: ToolRunStepRing::new(),
        });
        self.writer.payload(encode_fill_payload(&payload));
        match self.writer.finish().and_then(|tick| tick.encode().ok()) {
            Some(bytes) => {
                Wfc3dFillFolds::publish(self.identity.id, &payload);
                self.publication = Some(semio_s_plugin_wfc_engine::job::Publication::new(semio_s_plugin_wfc_engine::job::PublicationKind::Preview, bytes, Vec::new()));
                if settled.is_some() {
                    self.phase = FillPhase::Settled;
                }
                if matches!(settled, Some(FillSettled::Complete)) {
                    problem::Wfc3dRunScopes::clear(self.identity.id.app_instance_id);
                    if let Some((mutations, _)) = self.commit.as_mut() {
                        self.set_solve = Some(std::mem::take(mutations));
                    }
                }
                self.settled = settled;
            }
            None => {
                self.queued.clear();
                self.verdict = None;
                self.commit = None;
                self.settled = None;
                self.publication = Some(semio_s_plugin_wfc_engine::job::Publication::new(semio_s_plugin_wfc_engine::job::PublicationKind::Fault, b"wfc-commit-too-large".to_vec(), Vec::new()));
            }
        }
        FillRun::Staged
    }

    /// 🖍️ Collects the marks of the unit that just ran; the engine drops its wave at every new choice, the tick keeps it.
    fn record_activity(&mut self, child: &WfcJob<semio_s_plugin_wfc_engine::topology::GraphTopology>) {
        let activity = child.activity();
        self.marks.active = activity.active.map(|node| node.index() as u32);
        if activity.wave.len() < self.wave_seen {
            self.wave_seen = 0;
        }
        self.marks.wave.extend(activity.wave[self.wave_seen..].iter().map(|node| node.index() as u32));
        self.wave_seen = activity.wave.len();
        if let Some(node) = activity.contradiction {
            self.marks.conflict = Some(node.index() as u32);
        }
        if let Some(node) = activity.backtrack.last() {
            self.marks.undone.insert(node.index() as u32);
        }
    }

    pub fn finish_success(&mut self, payload: Wfc3dFillTickPayload) -> FillRun {
        let contradiction = if self.holds { FillRunReason::KeptContradiction } else { FillRunReason::Contradiction };
        let reason = if payload.contradiction { contradiction } else { FillRunReason::Collapsed };
        self.complete(payload, reason, true)
    }

    /// 🏁️ Settles the run as complete under `reason`; a stored result travels packed, so it is one message at any size.
    fn complete(&mut self, payload: Wfc3dFillTickPayload, reason: FillRunReason, store: bool) -> FillRun {
        let mut payload = self.ledger.stamp_key(payload);
        payload.source_revision = self.identity.base_revision.to_vec();
        self.commit = store.then(|| {
            let solve = self.ledger.solve(&payload);
            let effects = vec![commit_fill_effect(&solve)];
            (vec![solve.into()], effects)
        });
        self.publish(payload, FillRunStage::Complete, ToolRunState::Complete, Some(reason), Some(FillSettled::Complete))
    }

    /// 🧯️ Settles a search that ran out of its budget: the slots decided so far are the result and the danger step names why.
    fn finish_exhausted(&mut self, reason: FillRunReason) -> FillRun {
        let assignments = self.ledger.assignments();
        let store = !assignments.is_empty();
        let _ = self.writer.step(ToolRunStepKind::Danger, FillRunStage::Complete.index(), reason.code(), None, &[]);
        self.complete(Wfc3dFillTickPayload { assignments, done: true, ..Default::default() }, reason, store)
    }

    fn drain_child(&mut self, cx: &mut StepContext<'_>, snapshot: Arc<Wfc3dSnapshot>, tile_ids: Arc<[String]>, mut child: Box<WfcJob<semio_s_plugin_wfc_engine::topology::GraphTopology>>) -> FillRun {
        let mut flips = Vec::new();
        let mut changed = Vec::new();
        let mut fresh = 0usize;
        let mut solved = false;
        let mut unsatisfiable = false;
        let mut turned = false;
        let (burst, started) = ((self.total_slots / VISIBLE_TICKS).max(1), self.visible_turns);
        let mut observations = child.metrics().0;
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
            let pulse = child.advance_one();
            cx.consume_fuel(1);
            child.drain_visible(&mut flips);
            for flip in flips.drain(..) {
                fresh += usize::from(self.ledger.flip(flip.node, flip.pattern, flip.discarded));
            }
            child.drain_changed(&mut changed);
            for node in changed.drain(..) {
                let Some(&count) = child.domain_counts().get(node.index()) else { continue };
                let pattern = (count == 1).then(|| child.domain(node).and_then(|domain| domain.first_set()).map(|pattern| pattern.get())).flatten();
                fresh += usize::from(self.ledger.change(node.get(), count, pattern));
            }
            let (observed, _, backtracks) = child.metrics();
            let mut boundary = observed != observations;
            observations = observed;
            if backtracks != self.backtracks_seen {
                self.backtracks_seen = backtracks;
                boundary = true;
            }
            self.record_activity(&child);
            self.unturned |= fresh > 0;
            let ended = matches!(pulse, semio_s_plugin_wfc_engine::job::SearchPulse::Solved | semio_s_plugin_wfc_engine::job::SearchPulse::Unsatisfiable);
            if self.unturned && (boundary || ended) {
                self.unturned = false;
                self.visible_turns = self.visible_turns.saturating_add(1);
                turned = true;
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
            if turned && (self.visible_turns - started >= burst || cx.semantic_step_limit().is_some_and(|limit| self.visible_turns >= limit)) {
                break;
            }
        }
        if solved || unsatisfiable {
            let assignment = solved.then(|| child.partial_assignment());
            let failure = if unsatisfiable { child.failure().map_or(FillRunReason::Contradiction, |failure| FillRunReason::from_failure(failure.kind)) } else { FillRunReason::Collapsed };
            self.marks.active = None;
            self.ledger.mark(self.marks.clone());
            child.begin_close();
            if let FillPhase::Run { child: slot, .. } = &mut self.phase { *slot = Some(child); }
            if matches!(failure, FillRunReason::BacktrackBudgetExhausted | FillRunReason::AttemptsExhausted) {
                self.pending_failure = Some(failure);
                return FillRun::Yield;
            }
            let payload = match assignment {
                Some(assignment) => {
                    let assignments = snapshot.slots.iter().zip(assignment).filter_map(|(slot, pattern)| Some((slot.id.clone(), Some(tile_ids.get(pattern? as usize)?.clone())))).collect();
                    Wfc3dFillTickPayload { assignments, done: true, ..Default::default() }
                }
                None => Wfc3dFillTickPayload { contradiction: true, done: true, ..Default::default() },
            };
            self.pending_finish = Some(payload);
            return FillRun::Yield;
        }
        let stage = FillRunStage::from_engine(child.preview(0).stage);
        if let FillPhase::Run { child: slot, .. } = &mut self.phase {
            *slot = Some(child);
        }
        if fresh == 0 && !turned {
            return FillRun::Yield;
        }
        self.ledger.mark(self.marks.clone());
        if turned {
            self.marks.wave.clear();
            self.marks.undone.clear();
            self.marks.conflict = None;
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
        if !self.queued.is_empty() {
            self.steps = self.steps.saturating_add(1);
            return self.publish_part();
        }
        let request = problem::Wfc3dRunScopes::request(self.identity.id.app_instance_id);
        if request != self.request {
            self.restart(request);
        }
        if let Some(payload) = self.pending_finish.take() {
            return self.finish_success(payload);
        }
        if let Some(reason) = self.pending_failure.take() {
            if !matches!(self.phase, FillPhase::Run { .. }) {
                return FillRun::Cancelled;
            }
            return self.finish_exhausted(reason);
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
            FillPhase::Prepare { stage, preparation } => {
                let snapshot = Arc::clone(preparation.snapshot());
                let result = match *stage {
                    FillPrepStage::BuildModel => {
                        *stage = FillPrepStage::BuildTopology;
                        preparation.build_model().map(|()| None)
                    }
                    FillPrepStage::BuildTopology => {
                        *stage = FillPrepStage::BuildJob;
                        preparation.build_topology().map(|()| None)
                    }
                    FillPrepStage::BuildJob => preparation.build_job(operation).map(|child| Some((child, Arc::<[String]>::from(preparation.tile_ids())))),
                };
                cx.consume_fuel(1);
                match result {
                    Ok(prepared) => {
                        if let Some((child, tile_ids)) = prepared {
                            self.ledger.resync(singleton_map(&child, snapshot.slots.len(), tile_ids.len()));
                            self.phase = FillPhase::Run { snapshot, tile_ids, child: Some(Box::new(child)) };
                        }
                        if self.restarted && matches!(self.phase, FillPhase::Prepare { .. }) {
                            return FillRun::Yield;
                        }
                        let payload = self.ledger.next_tick(false, false);
                        self.publish(payload, FillRunStage::InitializeDomains, ToolRunState::Running, None, None)
                    }
                    Err(error) => self.finish_fault(&error),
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

    /// 📮️ Hands the finished result to the editor once its final tick is delivered, so the stored result never overtakes the picture.
    fn store_result(&mut self) {
        self.completed = true;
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
                    self.store_result();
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
        self.queued.clear();
        self.verdict = None;
        self.commit = None;
        if self.completed {
            Wfc3dFillFolds::settle(self.identity.id);
        } else if let Some(previous) = self.shown_before.take() {
            problem::Wfc3dShownAssignments::restore(self.identity.id.app_instance_id, previous);
            problem::Wfc3dClosingRuns::set(self.identity.id.app_instance_id, true);
        }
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
                problem::Wfc3dClosingRuns::set(self.identity.id.app_instance_id, false);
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
            problem::Wfc3dClosingRuns::set(self.identity.id.app_instance_id, false);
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
        self.settled.is_none() && self.publication.is_none() && self.retired.is_empty() && matches!(self.phase, FillPhase::Closed)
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


