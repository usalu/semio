//! 🪣 Edit-mode tool — Fill: the interactive collapse of `s.wfc.grid2d`. A non-mutating framework
//! tool run (`mutating: false`, `ToolRunTraceKind::None`) whose every step advances one preparation
//! unit or one `WfcJob::step`, publishes a partial-assignment payload the preview pane paints, and
//! on completion dispatches `commit-fill` so `the app transient state` receives the finished
//! cache. Abort never writes that cache.

use crate::editor::grid2d::cells;
use crate::editor::grid2d::modes::edit::windows::preview;
use crate::schema::inferences::Grid2dInferenceCommit;
use crate::schema::snapshot::Grid2dSnapshot;
use crate::standards::v1::subsets::any::io::binary::snapshot::{decode_palette_indices, encode_palette_indices};
use semio_framework_job::{InteractiveJob, InteractiveJobCloseStep, JobOutcomeBorrow, JobOutcomeDescriptor, JobOutcomeKind, JobOutcomeView, Operation, RetainedCloneGrant, RetainedCloneProgress, StepContext};
use semio_ui_locale::LocalizedLabel;
use semio_plugin::ToolDefinition;
use semio_plugin::ToolRunJobPort;
use semio_framework_tool_run::{
    JobKindId, ToolRunCounter, ToolRunCounterDefinition, ToolRunDefinition, ToolRunIdentity, ToolRunProgress, ToolRunRebasePolicy, ToolRunReasonDefinition, ToolRunReconfigurePolicy, ToolRunSettingsReads,
    ToolRunStageDefinition, ToolRunState, ToolRunStepArg, ToolRunStepKind, ToolRunTickWriter, ToolRunTraceKind, ToolRunVerdict, TOOL_RUN_ARG_TOOL_ID, TOOL_RUN_ARG_WINDOW_ID, TOOL_RUN_START_ACTION_ID,
};
use semio_s_artifact_wfc_grid2d_inferences::host::inferences::problem;
use semio_s_plugin_wfc_engine as wfc;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet, VecDeque};
use std::sync::Arc;

//#region 🔖️Constants
pub const TOOL_ID: &str = "fill";
pub const RUN_JOB_KIND: &str = "s.wfc.grid2d.fill.run";
pub const COMMIT_FILL_ACTION_ID: &str = "commit-fill";
pub const PAYLOAD_SCHEMA: &str = include_str!("🧬️schema/🔣️.json");
/// 📏️ The fault code a solve too large for one tick or commit publishes; the editor maps it to a localized notice.
pub const TOOL_TOO_LARGE_FAULT: &str = "wfc.grid2d.solve.too-large";
/// 🌊️ The most propagation-wave cells and undone choices one tick carries.
pub const MAXIMUM_WAVE: usize = 256;
pub const MAXIMUM_UNDONE: usize = 128;
//#endregion 🔖️Constants

//#region 🚫️Refusals
/// 🚫️ One named stop: the engine or job code, the notice code the editor publishes and what to do next.
pub struct Grid2dRefusal {
    pub code: &'static str,
    pub notice: &'static str,
    pub en: &'static str,
    pub de: &'static str,
}

impl Grid2dRefusal {
    /// 🔎️ The refusal `code` names; an unknown code reads as an internal error.
    pub fn of(code: &str) -> &'static Self {
        WFC_GRID2D_REFUSALS.iter().find(|refusal| refusal.code == code).unwrap_or_else(|| Self::of("wfc-internal-error"))
    }

    pub fn label(&self) -> LocalizedLabel {
        LocalizedLabel::native(self.en, self.de)
    }

    pub fn fault(&self) -> semio_plugin::Fault {
        semio_plugin::Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(self.notice), self.notice)
    }
}

pub static WFC_GRID2D_REFUSALS: &[Grid2dRefusal] = &[
    Grid2dRefusal { code: "wfc-unsatisfiable", notice: "wfc.grid2d.refusal.unsatisfiable", en: "No solution fits these rules. Relax a rule or remove a pin, then solve again.", de: "Keine Lösung erfüllt diese Regeln. Eine Regel lockern oder eine Anheftung entfernen und erneut lösen." },
    Grid2dRefusal { code: "wfc-backtrack-budget-exhausted", notice: "wfc.grid2d.refusal.backtrack-budget-exhausted", en: "The search gave up after too many backtracks. Raise the backtrack limit or relax the rules.", de: "Die Suche wurde nach zu vielen Rücksprüngen abgebrochen. Rücksprunggrenze erhöhen oder Regeln lockern." },
    Grid2dRefusal { code: "wfc-attempts-exhausted", notice: "wfc.grid2d.refusal.attempts-exhausted", en: "Every attempt ran into a contradiction. Allow more attempts or relax the rules.", de: "Jeder Versuch endete in einem Widerspruch. Mehr Versuche erlauben oder Regeln lockern." },
    Grid2dRefusal { code: "wfc-commit-too-large", notice: "wfc.grid2d.refusal.commit-too-large", en: "The grid is too large for one result. Reduce its size to at most 262,144 cells.", de: "Das Raster ist zu groß für ein Ergebnis. Auf höchstens 262.144 Zellen verkleinern." },
    Grid2dRefusal { code: "wfc-memory-exhausted", notice: "wfc.grid2d.refusal.memory-exhausted", en: "There is not enough memory to finish. Close other work or reduce the grid.", de: "Der Speicher reicht zum Abschließen nicht aus. Andere Arbeiten schließen oder das Raster verkleinern." },
    Grid2dRefusal { code: "wfc-job-superseded", notice: "wfc.grid2d.refusal.job-superseded", en: "The document changed while solving. Solve again.", de: "Das Dokument wurde während des Lösens geändert. Erneut lösen." },
    Grid2dRefusal { code: "wfc-internal-error", notice: "wfc.grid2d.refusal.internal-error", en: "The solver stopped because of an internal error. Solve again.", de: "Der Löser wurde durch einen internen Fehler beendet. Erneut lösen." },
    Grid2dRefusal { code: "wfc-checkpoint-state-absent", notice: "wfc.grid2d.refusal.checkpoint-state-absent", en: "No saved state exists for this solve, because it was too large to save. Start the solve again.", de: "Für diesen Lösevorgang gibt es keinen gespeicherten Zustand, weil er zum Speichern zu groß war. Den Lösevorgang neu starten." },
    Grid2dRefusal { code: "wfc-checkpoint-input-mismatch", notice: "wfc.grid2d.refusal.checkpoint-input-mismatch", en: "The saved state belongs to another document or rule set. Start the solve again.", de: "Der gespeicherte Zustand gehört zu einem anderen Dokument oder Regelsatz. Den Lösevorgang neu starten." },
    Grid2dRefusal { code: "wfc-checkpoint-pins-mismatch", notice: "wfc.grid2d.refusal.checkpoint-pins-mismatch", en: "The pinned cells changed since the state was saved. Start the solve again.", de: "Die angehefteten Zellen wurden seit dem Speichern geändert. Den Lösevorgang neu starten." },
    Grid2dRefusal { code: "wfc-checkpoint-restrictions-mismatch", notice: "wfc.grid2d.refusal.checkpoint-restrictions-mismatch", en: "The cell restrictions changed since the state was saved. Start the solve again.", de: "Die Zelleinschränkungen wurden seit dem Speichern geändert. Den Lösevorgang neu starten." },
    Grid2dRefusal { code: "wfc-checkpoint-scope-mismatch", notice: "wfc.grid2d.refusal.checkpoint-scope-mismatch", en: "The selection changed since the state was saved. Start the solve again.", de: "Die Auswahl wurde seit dem Speichern geändert. Den Lösevorgang neu starten." },
    Grid2dRefusal { code: "wfc-checkpoint-version-mismatch", notice: "wfc.grid2d.refusal.checkpoint-version-mismatch", en: "The saved state is from another version of the solver. Start the solve again.", de: "Der gespeicherte Zustand stammt von einer anderen Version des Lösers. Den Lösevorgang neu starten." },
    Grid2dRefusal { code: "wfc-checkpoint-admission-exceeded", notice: "wfc.grid2d.refusal.checkpoint-admission-exceeded", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Grid2dRefusal { code: "wfc-checkpoint-truncated", notice: "wfc.grid2d.refusal.checkpoint-truncated", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Grid2dRefusal { code: "wfc-checkpoint-trailing-bytes", notice: "wfc.grid2d.refusal.checkpoint-trailing-bytes", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Grid2dRefusal { code: "wfc-checkpoint-header-missing", notice: "wfc.grid2d.refusal.checkpoint-header-missing", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Grid2dRefusal { code: "wfc-checkpoint-header-size-mismatch", notice: "wfc.grid2d.refusal.checkpoint-header-size-mismatch", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Grid2dRefusal { code: "wfc-checkpoint-terminal-invalid", notice: "wfc.grid2d.refusal.checkpoint-terminal-invalid", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Grid2dRefusal { code: "wfc-checkpoint-terminal-incomplete", notice: "wfc.grid2d.refusal.checkpoint-terminal-incomplete", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Grid2dRefusal { code: "wfc-checkpoint-attempt-out-of-range", notice: "wfc.grid2d.refusal.checkpoint-attempt-out-of-range", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Grid2dRefusal { code: "wfc-checkpoint-capacity", notice: "wfc.grid2d.refusal.checkpoint-capacity", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Grid2dRefusal { code: "wfc-checkpoint-overflow", notice: "wfc.grid2d.refusal.checkpoint-overflow", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Grid2dRefusal { code: "wfc-checkpoint-domain-invalid", notice: "wfc.grid2d.refusal.checkpoint-domain-invalid", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Grid2dRefusal { code: "wfc-checkpoint-trail-out-of-range", notice: "wfc.grid2d.refusal.checkpoint-trail-out-of-range", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Grid2dRefusal { code: "wfc-checkpoint-decision-out-of-range", notice: "wfc.grid2d.refusal.checkpoint-decision-out-of-range", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Grid2dRefusal { code: "wfc-checkpoint-observation-out-of-range", notice: "wfc.grid2d.refusal.checkpoint-observation-out-of-range", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Grid2dRefusal { code: "wfc-checkpoint-scope-invalid", notice: "wfc.grid2d.refusal.checkpoint-scope-invalid", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Grid2dRefusal { code: "wfc-checkpoint-restore-consumed", notice: "wfc.grid2d.refusal.checkpoint-restore-consumed", en: "The saved state is damaged. Start the solve again.", de: "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten." },
    Grid2dRefusal { code: "wfc-solve-budget-exhausted", notice: "wfc.grid2d.refusal.solve-budget-exhausted", en: "The solve used up its work budget. The decided cells are kept. Solve the open cells again or reduce the grid.", de: "Der Lösevorgang hat sein Arbeitsbudget aufgebraucht. Die entschiedenen Zellen bleiben erhalten. Die offenen Zellen erneut lösen oder das Raster verkleinern." },
    Grid2dRefusal { code: "wfc-solve-deadline-exceeded", notice: "wfc.grid2d.refusal.solve-deadline-exceeded", en: "The solve ran out of time. The decided cells are kept. Solve the open cells again or reduce the grid.", de: "Die Zeit für den Lösevorgang ist abgelaufen. Die entschiedenen Zellen bleiben erhalten. Die offenen Zellen erneut lösen oder das Raster verkleinern." },
    Grid2dRefusal { code: "wfc-solve-host-refused", notice: "wfc.grid2d.refusal.solve-host-refused", en: "The solver could not start. Close other work and solve again.", de: "Der Löser konnte nicht starten. Andere Arbeiten schließen und erneut lösen." },
];
//#endregion 🚫️Refusals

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

/// ↩️ One choice the search has since taken back: a row-major cell and a tile index.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned)]
pub struct Grid2dFillUndone {
    pub cell: u32,
    pub tile: u32,
}

/// 📦 The preview payload every fill tick publishes: the narrowed cell domains in the compact [`cells`] codec and what the search is touching.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub struct Grid2dFillPayload {
    pub width: u32,
    pub height: u32,
    pub tiles: Vec<String>,
    pub encoding: String,
    pub cells: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub active: Option<u32>,
    #[serde(default)]
    #[value(default)]
    pub wave: Vec<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub contradiction_cell: Option<u32>,
    #[serde(default)]
    #[value(default)]
    pub backtracking: bool,
    #[serde(default)]
    #[value(default)]
    pub undone: Vec<Grid2dFillUndone>,
    pub contradiction: bool,
    pub done: bool,
}

/// 🔭️ What one tick says about one cell: its candidates and what the last step of the search did to it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Grid2dSearchCell {
    pub domain: cells::CellDomain,
    pub active: bool,
    pub narrowed: bool,
    pub taken_back: bool,
    pub contradicted: bool,
}

/// 🕳️ The cached tile index of a cell the solve left open or masked.
const OPEN_CELL: u16 = u16::MAX;
const _: () = assert!(crate::schema::inferences::MAX_GRID2D_TILES < OPEN_CELL as usize);

/// 🔗️ A completed solve bound to the canonical document revision it read. `cells` holds one little-endian `u16` tile index per cell of that
/// revision in row-major order as base64, so the whole result of the largest grid is one message whatever the tile ids are.
#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue)]
#[value(rename_all = "camelCase")]
pub struct Grid2dCachedSolve {
    pub source_revision: Vec<u8>,
    pub contradiction: bool,
    pub cells: String,
}

impl Grid2dCachedSolve {
    pub fn pack(document: &Grid2dSnapshot, commit: &Grid2dInferenceCommit, source_revision: [u8; 32]) -> Self {
        let tiles: std::collections::HashMap<&str, u16> = document.tiles.iter().zip(0..OPEN_CELL).map(|(tile, index)| (tile.id.as_str(), index)).collect();
        let mut indices = vec![OPEN_CELL; if commit.assignments.is_empty() { 0 } else { document.width as usize * document.height as usize }];
        for (x, y, tile_id) in &commit.assignments {
            if let (true, Some(slot), Some(&tile)) = (*x < document.width, indices.get_mut((y * document.width + x) as usize), tiles.get(tile_id.as_str())) {
                *slot = tile;
            }
        }
        let bytes: Vec<u8> = indices.iter().flat_map(|index| index.to_le_bytes()).collect();
        Self { source_revision: source_revision.to_vec(), contradiction: commit.contradiction, cells: encode_palette_indices(&bytes) }
    }

    /// 🔓️ The assignments over `document`, or `None` when the cells do not fit its grid and tiles.
    pub fn unpack(&self, document: &Grid2dSnapshot) -> Option<Grid2dInferenceCommit> {
        let bytes = decode_palette_indices(&self.cells);
        if !bytes.is_empty() && bytes.len() != document.width as usize * document.height as usize * 2 {
            return None;
        }
        let width = document.width.max(1);
        let assignments = bytes
            .chunks_exact(2)
            .zip(0u32..)
            .map(|(pair, cell)| (u16::from_le_bytes([pair[0], pair[1]]), cell))
            .filter(|(tile, _)| *tile != OPEN_CELL)
            .map(|(tile, cell)| Some((cell % width, cell / width, document.tiles.get(usize::from(tile))?.id.clone())))
            .collect::<Option<Vec<_>>>()?;
        Some(Grid2dInferenceCommit { assignments, contradiction: self.contradiction, entropy: Vec::new() })
    }
}

impl Grid2dFillPayload {
    /// 🎭️ Every cell's candidates in row-major order; a cell without a record still allows every tile.
    pub fn domains(&self) -> Vec<cells::CellDomain> {
        let narrowed = cells::decode_domains(&self.encoding, self.tiles.len(), &self.cells);
        let full = cells::CellDomain::full(self.tiles.len());
        (0..self.width.saturating_mul(self.height)).map(|index| narrowed.get(&index).unwrap_or(&full).clone()).collect()
    }

    /// 🔭️ The row-major `selected` cells in their order, read like the board reads the same tick.
    pub fn search_cells(&self, selected: &[u32]) -> Vec<Grid2dSearchCell> {
        let wanted: std::collections::HashSet<u32> = selected.iter().copied().collect();
        let narrowed = cells::decode_domains_where(&self.encoding, self.tiles.len(), &self.cells, |index| wanted.contains(&index));
        let full = cells::CellDomain::full(self.tiles.len());
        let wave: std::collections::HashSet<u32> = self.wave.iter().copied().collect();
        let undone: std::collections::HashSet<u32> = self.undone.iter().filter(|_| !self.done).map(|undone| undone.cell).collect();
        selected
            .iter()
            .map(|index| Grid2dSearchCell {
                domain: narrowed.get(index).unwrap_or(&full).clone(),
                active: self.active == Some(*index),
                narrowed: wave.contains(index),
                taken_back: undone.contains(index),
                contradicted: self.contradiction_cell == Some(*index),
            })
            .collect()
    }

    /// 🧩️ The decided cells as `(x, y, tile id)`, in row-major order.
    pub fn assignments(&self) -> Vec<(u32, u32, String)> {
        let width = self.width.max(1);
        self.domains().iter().enumerate().filter_map(|(index, domain)| Some((index as u32 % width, index as u32 / width, self.tiles.get(domain.decided()? as usize)?.clone()))).collect()
    }

    /// 🔢 How many cells already carry a tile.
    pub fn decided_count(&self) -> usize {
        self.domains().iter().filter(|domain| domain.decided().is_some()).count()
    }

    /// 🏁 The finished cache shape the preview pane paints; an unsatisfiable run assigns nothing.
    pub fn as_commit(&self) -> Grid2dInferenceCommit {
        Grid2dInferenceCommit { assignments: if self.contradiction { Vec::new() } else { self.assignments() }, contradiction: self.contradiction, entropy: Vec::new() }
    }

    /// 🧩️ The payload of a board on which exactly these `(x, y, tile id)` cells are decided and every other one is open.
    pub fn decided(document: &Grid2dSnapshot, assignments: &[(u32, u32, String)], done: bool) -> Self {
        let sets: Vec<(u32, wfc::bitset::PatternSet)> = assignments
            .iter()
            .filter_map(|(x, y, id)| {
                let mut set = wfc::bitset::PatternSet::new_empty(document.tiles.len());
                set.set(wfc::ids::PatternId::from_index(document.tiles.iter().position(|tile| tile.id == *id)?), true);
                Some((y * document.width + x, set))
            })
            .collect();
        let (encoding, cells) = cells::encode_domains(document.tiles.len(), sets.iter().map(|(index, set)| (*index, set)));
        Self { width: document.width, height: document.height, tiles: document.tiles.iter().map(|tile| tile.id.clone()).collect(), encoding: encoding.to_string(), cells, done, ..Default::default() }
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
        finalization: Default::default(),
        surface: Default::default(),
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
    let args = semio_framework::dsl_value!({ TOOL_RUN_ARG_TOOL_ID: TOOL_ID, TOOL_RUN_ARG_WINDOW_ID: window_id });
    semio_framework::kernel::Effect::DispatchAction {
        req: semio_plugin::RequestId(semio_framework_job::allocate_operation_id().0),
        action: TOOL_RUN_START_ACTION_ID.into(),
        args: Some(args),
        delay_ms: 0,
    }
}

/// 🔔️ The latest collapse asked of a live run, keyed by app instance and run. Ephemeral local-only.
static REQUESTS: std::sync::Mutex<BTreeMap<(u32, u64), (u64, Option<Vec<u32>>)>> = std::sync::Mutex::new(BTreeMap::new());

/// 🗓️ What the next run of an app instance collapses, until that run's job takes it. Ephemeral local-only.
static PLANNED: std::sync::Mutex<BTreeMap<u32, Option<Vec<u32>>>> = std::sync::Mutex::new(BTreeMap::new());

/// 📅️ Names what the run about to start collapses; `None` is the whole grid.
pub fn plan(instance: u32, scope: Option<Vec<u32>>) {
    if let Ok(mut planned) = PLANNED.lock() {
        planned.insert(instance, scope);
    }
}

/// 🙋️ Asks the live run `run` of an app instance to collapse `scope` instead; `None` is the whole grid.
pub fn request(instance: u32, run: u64, scope: Option<Vec<u32>>) {
    if let Ok(mut requests) = REQUESTS.lock() {
        requests.retain(|key, _| key.0 != instance || key.1 >= run);
        let entry = requests.entry((instance, run)).or_default();
        *entry = (entry.0 + 1, scope);
    }
}

/// 📬️ How often the run was asked, and for what last.
fn requested(instance: u32, run: u64) -> (u64, Option<Vec<u32>>) {
    REQUESTS.lock().ok().and_then(|requests| requests.get(&(instance, run)).cloned()).unwrap_or_default()
}

/// ⏯️ `toolRunResume` effect that lets the paused primary run take its new request.
pub fn resume_effect() -> semio_framework::kernel::Effect {
    semio_framework::kernel::Effect::DispatchAction {
        req: semio_plugin::RequestId(semio_framework_job::allocate_operation_id().0),
        action: semio_framework_tool_run::TOOL_RUN_RESUME_ACTION_ID.into(),
        args: None,
        delay_ms: 0,
    }
}

/// 💾 `commit-fill` effect that lands the finished cache in `solve_json`.
pub fn commit_effect(document: &Grid2dSnapshot, commit: &Grid2dInferenceCommit, source_revision: [u8; 32]) -> semio_framework::kernel::Effect {
    let cache = Grid2dCachedSolve::pack(document, commit, source_revision);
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
            Self::InitializeDomains => LocalizedLabel::native("Prepare options", "Optionen vorbereiten"),
            Self::FindMinimumEntropySlot => LocalizedLabel::native("Find minimum entropy", "Minimale Entropie finden"),
            Self::ChooseCandidate => LocalizedLabel::native("Choose candidate", "Kandidat wählen"),
            Self::PropagateCompatibilityEdge => LocalizedLabel::native("Propagate compatibility", "Kompatibilität weitergeben"),
            Self::DetectContradiction => LocalizedLabel::native("Detect contradiction", "Widerspruch erkennen"),
            Self::BacktrackTrailEntry => LocalizedLabel::native("Backtrack", "Rücksprung"),
            Self::CommitSlot => LocalizedLabel::native("Commit slot", "Zelle festlegen"),
            Self::MaterializeCheckpoint => LocalizedLabel::native("Save checkpoint", "Zwischenstand speichern"),
            Self::MaterializeCommit => LocalizedLabel::native("Materialize commit", "Ergebnis erstellen"),
            Self::Complete => LocalizedLabel::native("Complete", "Abgeschlossen"),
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
            Self::Backtracks => LocalizedLabel::native("Backtracks", "Rücksprünge"),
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
    BacktrackBudget,
    Attempts,
    KeptContradiction,
}

impl FillReason {
    pub const ALL: [Self; 7] = [Self::Collapsed, Self::Contradiction, Self::Cancelled, Self::Fault, Self::BacktrackBudget, Self::Attempts, Self::KeptContradiction];

    pub fn code(self) -> u16 {
        self as u16
    }

    /// 🛑️ The reason of a solve that gave up and keeps its decided cells; `None` for a real contradiction.
    pub fn stopped_early(kind: wfc::job::WfcFailureKind) -> Option<Self> {
        match kind {
            wfc::job::WfcFailureKind::Unsatisfiable => None,
            wfc::job::WfcFailureKind::BacktrackBudgetExhausted => Some(Self::BacktrackBudget),
            wfc::job::WfcFailureKind::AttemptsExhausted => Some(Self::Attempts),
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Collapsed => "collapsed",
            Self::Contradiction => "contradiction",
            Self::Cancelled => "cancelled",
            Self::Fault => "fault",
            Self::BacktrackBudget => "backtrack-budget-exhausted",
            Self::Attempts => "attempts-exhausted",
            Self::KeptContradiction => "kept-contradiction",
        }
    }

    pub fn verdict(self) -> ToolRunVerdict {
        match self {
            Self::Collapsed => ToolRunVerdict::Success,
            Self::Cancelled | Self::BacktrackBudget | Self::Attempts => ToolRunVerdict::Warning,
            Self::Contradiction | Self::KeptContradiction | Self::Fault => ToolRunVerdict::Danger,
        }
    }

    pub fn template(self) -> LocalizedLabel {
        match self {
            Self::Collapsed => LocalizedLabel::native("Collapsed with {0} decided cells", "Kollabiert mit {0} festgelegten Zellen"),
            Self::Contradiction => LocalizedLabel::native("Contradiction: the grid is unsatisfiable", "Widerspruch: das Raster ist unerfüllbar"),
            Self::Cancelled => LocalizedLabel::native("Cancelled", "Abgebrochen"),
            Self::Fault => LocalizedLabel::native("The solver stopped because of an internal error. Solve again.", "Der Löser wurde durch einen internen Fehler beendet. Erneut lösen."),
            Self::BacktrackBudget => LocalizedLabel::native("The search gave up after too many backtracks; {0} decided cells are kept. Raise the backtrack limit or relax the rules.", "Die Suche wurde nach zu vielen Rücksprüngen abgebrochen; {0} festgelegte Zellen bleiben erhalten. Rücksprunggrenze erhöhen oder Regeln lockern."),
            Self::Attempts => LocalizedLabel::native("Every attempt ran into a contradiction; {0} decided cells are kept. Allow more attempts or relax the rules.", "Jeder Versuch endete in einem Widerspruch; {0} festgelegte Zellen bleiben erhalten. Mehr Versuche erlauben oder Regeln lockern."),
            Self::KeptContradiction => LocalizedLabel::native("Contradiction: keeping the shown cells may be the reason. Solve again to start without them.", "Widerspruch: Die beibehaltenen gezeigten Zellen können der Grund sein. Erneut lösen, um ohne sie zu beginnen."),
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
    rule_scan: usize,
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
    visible_turns: u64,
    last_payload: Grid2dFillPayload,
    records: cells::DomainRecords,
    total: u64,
    changed: Vec<wfc::ids::NodeId>,
    pending_tick: bool,
    pending_finish: Option<(bool, Grid2dFillPayload)>,
    settled: Option<FillSettled>,
    publication: Option<Box<wfc::job::Publication>>,
    closing: bool,
    committed: bool,
    trace: VecDeque<Grid2dFillTraceEvent>,
    scope: Option<Vec<u32>>,
    stopped: Option<FillReason>,
    request: u64,
    held: Vec<(u32, u32)>,
    retired: Vec<Box<wfc::job::WfcJob<wfc::grid2d::Grid2dTopology>>>,
}

impl Grid2dFillRunJob {
    /// 👁️ Borrows the visible solver events in publication order.
    pub fn observed_trace(&self) -> impl Iterator<Item = &Grid2dFillTraceEvent> {
        self.trace.iter()
    }

    /// 🎯️ `scope` lists the row-major cells to collapse; `None` collapses the whole grid.
    pub fn new(identity: ToolRunIdentity, window_id: &str, snapshot: Arc<Grid2dSnapshot>, scope: Option<Vec<u32>>, port: ToolRunJobPort) -> Self {
        let inside: Vec<u32> = snapshot.masked.iter().filter(|cell| cell.x < snapshot.width && cell.y < snapshot.height).map(|cell| cell.y * snapshot.width + cell.x).collect();
        let total = (u64::from(snapshot.width) * u64::from(snapshot.height)).saturating_sub(inside.len() as u64);
        let mut records = cells::DomainRecords::new(snapshot.tiles.len());
        let none = wfc::bitset::PatternSet::new_empty(snapshot.tiles.len());
        for index in inside {
            records.set(index, &none);
        }
        if let Some(planned) = PLANNED.lock().ok().and_then(|mut planned| planned.remove(&identity.id.app_instance_id)) {
            self::request(identity.id.app_instance_id, identity.id.run, planned);
        }
        let (request, asked) = requested(identity.id.app_instance_id, identity.id.run);
        let scope = if request > 0 { asked } else { scope };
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
            rule_scan: 0,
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
            visible_turns: 0,
            last_payload: Grid2dFillPayload::default(),
            records,
            total,
            changed: Vec::new(),
            pending_tick: false,
            pending_finish: None,
            settled: None,
            publication: None,
            closing: false,
            committed: false,
            trace: VecDeque::new(),
            scope,
            stopped: None,
            request,
            held: Vec::new(),
            retired: Vec::new(),
        }
    }

    /// 🔁️ Searches anew for `scope`, holding every cell decided so far; the old engine job closes with the run.
    fn restart(&mut self, scope: Option<Vec<u32>>) {
        let width = self.snapshot.width.max(1);
        let pinned: HashSet<u32> = self.snapshot.pinned.iter().map(|cell| cell.y * width + cell.x).collect();
        let decided = self.records.singletons();
        let mut records = cells::DomainRecords::new(self.snapshot.tiles.len());
        let mut one = wfc::bitset::PatternSet::new_empty(self.snapshot.tiles.len());
        for (x, y) in &self.masked {
            records.set(y * width + x, &one);
        }
        for (cell, tile) in &decided {
            let pattern = wfc::ids::PatternId::from_index(*tile as usize);
            one.set(pattern, true);
            records.set(*cell, &one);
            one.set(pattern, false);
        }
        self.held = decided.into_iter().filter(|(cell, _)| !pinned.contains(cell)).collect();
        self.records = records;
        if let Some(mut child) = self.child.take() {
            InteractiveJob::begin_close(&mut child);
            self.retired.push(Box::new(child));
        }
        self.scope = scope;
        self.prep = PrepStage::Tiles;
        self.stage = FillStage::InitializeDomains;
        self.cursor = 0;
        self.rule_scan = 0;
        self.tile_of.clear();
        self.tile_ids.clear();
        self.tiles.clear();
        self.relations.clear();
        self.builder = Some(wfc::tiled::TiledModelBuilder::new());
        self.model = None;
        self.topology = None;
        self.fixed.clear();
        self.pending_tick = false;
        self.pending_finish = None;
        self.stopped = None;
        self.trace.clear();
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

    fn is_masked(&self, x: u32, y: u32) -> bool {
        self.masked.contains(&(x, y))
    }

    /// 📮️ The payload of the recorded candidate sets; a cell without a record still allows every tile.
    fn payload(&self, contradiction: bool, done: bool) -> Grid2dFillPayload {
        let (encoding, encoded) = self.records.encode();
        Grid2dFillPayload { width: self.snapshot.width, height: self.snapshot.height, tiles: self.tile_ids.clone(), encoding: encoding.into(), cells: encoded, contradiction, done, ..Grid2dFillPayload::default() }
    }

    /// 🔄️ Brings the records of the cells the child changed since the last tick up to date.
    fn refresh(&mut self) {
        let Some(child) = self.child.as_mut() else {
            return;
        };
        child.drain_changed(&mut self.changed);
        for node in self.changed.drain(..) {
            let index = node.get();
            let width = self.snapshot.width.max(1);
            if self.masked.contains(&(index % width, index / width)) {
                continue;
            }
            if let Some(domain) = child.domain(node) {
                self.records.set(index, domain);
            }
        }
    }

    /// 👁️ The child's live domains with the cells its search is touching.
    fn payload_from_child(&mut self, contradiction: bool, done: bool) -> Grid2dFillPayload {
        self.refresh();
        let mut payload = self.payload(contradiction, done);
        let Some(child) = self.child.as_ref() else {
            return payload;
        };
        let activity = child.activity();
        payload.active = activity.active.filter(|_| !done).map(wfc::ids::NodeId::get);
        payload.wave = if done { Vec::new() } else { activity.wave.iter().take(MAXIMUM_WAVE).copied().map(wfc::ids::NodeId::get).collect() };
        payload.contradiction_cell = activity.contradiction.map(wfc::ids::NodeId::get);
        payload.backtracking = !done && !activity.backtrack.is_empty();
        let width = self.snapshot.width;
        let mut undone: Vec<Grid2dFillUndone> = self.trace.iter().rev().filter(|event| event.discarded).take(MAXIMUM_UNDONE).filter_map(|event| Some(Grid2dFillUndone { cell: event.y * width + event.x, tile: *self.tile_of.get(&event.tile_id)? as u32 })).collect();
        undone.reverse();
        payload.undone = undone;
        payload
    }

    fn remember(&mut self, event: Grid2dFillTraceEvent) {
        if self.trace.len() == 512 {
            self.trace.pop_front();
        }
        self.trace.push_back(event);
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
        let Some(tile) = self.tile_ids.get(pattern as usize) else {
            return false;
        };
        self.remember(Grid2dFillTraceEvent { x, y, tile_id: tile.clone(), discarded });
        true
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
            let previous_visible = fresh;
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
        if solved || unsatisfiable {
            self.stopped = self.child.as_ref().and_then(|child| child.failure()).and_then(|failure| FillReason::stopped_early(failure.kind));
            let unsatisfiable = unsatisfiable && self.stopped.is_none();
            let payload = self.payload_from_child(unsatisfiable, true);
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
        self.last_payload = self.payload_from_child(false, false);
        self.publish_tick(ToolRunState::Running, None, None)
    }

    fn publish_tick(&mut self, state: ToolRunState, reason: Option<(FillReason, &[ToolRunStepArg])>, settled: Option<FillSettled>) -> FillRun {
        if let Some((reason, args)) = reason {
            let _ = self.writer.step(ToolRunStepKind::Info, self.stage.index(), reason.code(), None, args);
        }
        let decided = self.records.decided() as u64;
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
                ToolRunCounter { counter: FillCounter::Total.index(), value: self.total },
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
                self.publication = Some(wfc::job::Publication::new(wfc::job::PublicationKind::Fault, TOOL_TOO_LARGE_FAULT.as_bytes().to_vec(), Vec::new()));
            }
        }
        FillRun::Staged
    }

    fn fault(&mut self, code: &str) -> FillRun {
        let notice = if code == TOOL_TOO_LARGE_FAULT { TOOL_TOO_LARGE_FAULT } else { Grid2dRefusal::of(code).notice };
        let _ = self.writer.step(ToolRunStepKind::Danger, self.stage.index(), FillReason::Fault.code(), None, &[]);
        self.last_payload = self.payload(false, true);
        self.publish_tick(ToolRunState::Faulted, Some((FillReason::Fault, &[])), Some(FillSettled::Fault(notice.as_bytes().to_vec())))
    }

    /// 🧪️ Settles the run with a final payload and reports whether it completed; a test-law hook, not part of the tool surface.
    #[doc(hidden)]
    pub fn settle_for_laws(&mut self, contradiction: bool, payload: Option<Grid2dFillPayload>) -> bool {
        let _ = self.finish_success(contradiction, payload);
        matches!(self.settled, Some(FillSettled::Complete))
    }

    fn finish_success(&mut self, contradiction: bool, payload: Option<Grid2dFillPayload>) -> FillRun {
        self.last_payload = payload.unwrap_or_else(|| {
            if contradiction {
                self.payload(true, true)
            } else {
                self.payload_from_child(false, true)
            }
        });
        let reason = self.stopped.unwrap_or(match contradiction {
            true if self.held.is_empty() => FillReason::Contradiction,
            true => FillReason::KeptContradiction,
            false => FillReason::Collapsed,
        });
        let decided = ToolRunStepArg::Unsigned(self.last_payload.decided_count() as u64);
        self.stage = FillStage::Complete;
        if let Some(stopped) = self.stopped {
            let _ = self.writer.step(ToolRunStepKind::Danger, self.stage.index(), stopped.code(), None, &[]);
        }
        self.publish_tick(ToolRunState::Complete, Some((reason, &[decided])), Some(FillSettled::Complete))
    }

    /// 📮️ Stores the finished collapse in the editor once per run, after its final tick is delivered.
    fn store_result(&mut self) {
        if self.committed {
            return;
        }
        self.port.dispatch(commit_effect(&self.snapshot, &self.last_payload.as_commit(), self.identity.base_revision));
        self.committed = true;
        if let Ok(mut requests) = REQUESTS.lock() {
            requests.remove(&(self.identity.id.app_instance_id, self.identity.id.run));
        }
    }

    fn advance_prep(&mut self, operation: Operation) -> Result<(), String> {
        match self.prep {
            PrepStage::Tiles => {
                if let Some(tile) = self.snapshot.tiles.get(self.cursor) {
                    let builder = self.builder.as_mut().expect("tiled model builder");
                    let id = builder.tile(problem::tile_weight(tile.weight));
                    self.tiles.push(id);
                    self.tile_of.insert(tile.id.clone(), self.cursor);
                    self.tile_ids.push(tile.id.clone());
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
                if !problem::compile_rule_step(&self.snapshot, self.builder.as_mut().expect("tiled model builder"), &self.tiles, &self.relations, &self.tile_of, &mut self.cursor, &mut self.rule_scan) {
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
                self.topology = Some(problem::topology(&self.snapshot, self.relations.clone())?);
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
                    let width = self.snapshot.width.max(1);
                    let topology = self.topology.take().expect("compiled topology");
                    let mut fixed = std::mem::take(&mut self.fixed);
                    fixed.extend(self.held.iter().filter_map(|(cell, tile)| Some((topology.node_at((cell % width) as usize, (cell / width) as usize)?, wfc::ids::PatternId::from_index(*tile as usize)))));
                    let domains = problem::initial_domains(&self.snapshot, &self.tile_of);
                    let scope = self.scope.as_ref().map(|cells| cells.iter().map(|cell| wfc::ids::NodeId::from_index(*cell as usize)).collect());
                    self.child = Some(wfc::job::WfcJob::new(operation, model, topology, self.snapshot.solver.job_config(), domains, fixed).with_scope(scope));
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
        let (request, scope) = requested(self.identity.id.app_instance_id, self.identity.id.run);
        if request != self.request {
            self.request = request;
            if scope != self.scope {
                self.restart(scope);
            }
        }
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
        if self.snapshot.tiles.len() > crate::schema::inferences::MAX_GRID2D_TILES {
            return self.fault(TOOL_TOO_LARGE_FAULT);
        }
        let operation = self.bind_operation(context);
        if self.prep != PrepStage::Solve {
            if let Err(error) = self.advance_prep(operation) {
                return self.fault(&error);
            }
            context.consume_fuel(1);
            if self.prep == PrepStage::Solve {
                self.last_payload = self.payload(false, false);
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
                    self.store_result();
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
            if self.child.is_none() {
                self.child = self.retired.pop().map(|child| *child);
            }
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
        self.settled.is_none() && self.publication.is_none() && self.child.is_none() && self.retired.is_empty() && self.window_id.capacity() == 0
    }
}

//#endregion 🧵️Job

//#region 🧪️Tests

//#endregion 🧪️Tests
