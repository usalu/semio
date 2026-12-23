//! 🏠️ Inference admission, publication and retained job lifecycle.
use semio_framework_job::InteractiveJob;
use crate::schema::snapshot::{Grid2dSnapshot};
#[cfg(test)] use crate::schema::snapshot::{WfcDirection2d};
use semio_s_plugin_wfc_engine as wfc;
use std::collections::BTreeMap;
use crate::standards::v1::subsets::any::schema::inferences::*;

#[path = "🧩️problem/🦀️.rs"]
pub mod problem;

pub const GRID2D_INFERENCE_JOB_KIND: &str = "semio.infer";

pub const GRID2D_INFERENCE_TOOL_ID: &str = "s.wfc.grid2d.solve";

pub const GRID2D_INFERENCE_PAYLOAD_SCHEMA: &str = "s.wfc.grid2d.inference.request.v1";

/// 📜️ The PUBLISHED request schema of `s.wfc.grid2d.solve` — what a client has to send, readable
/// from `inference_list`/`capabilities_describe` without reading a line of this crate. Authored
/// here rather than as a facet leaf because the facet leaf beside it (`🔣️.json`) is the RESULT
/// schema; a request and its result are two schemas, and publishing only one was the gap
/// (`📓️ce3-four-mcp-gates-green.md` §3.3).
pub const GRID2D_INFERENCE_REQUEST_SCHEMA: &str = r#"{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://json.schemas.assets.semio-tech.com/s/wfc/grid2d/1/any/inference.request.json",
  "title": "Grid2dInferenceRequest",
  "type": "object",
  "additionalProperties": false,
  "properties": {
    "seed": { "type": "integer", "minimum": 0, "description": "Replaces the artifact's own seed; the same seed over the same artifact gives the same result." },
    "checkpoint": { "type": "array", "description": "A previous run's checkpoint bytes, to resume instead of restart. The host does not persist a checkpoint: take it from a partial result and pass it back with the same artifact and seed.", "items": { "type": "integer", "minimum": 0, "maximum": 255 } }
  }
}"#;

/// 📜️ The whole published contract for `s.wfc.grid2d.solve`: request schema, result schema, the
/// unit its bounded job counts, and the artifact binding that makes it callable at all.
pub const GRID2D_INFERENCE_CONTRACT: semio_plugin::ArtifactInferencePayloadContract = semio_plugin::ArtifactInferencePayloadContract {
    payload_schema_id: GRID2D_INFERENCE_PAYLOAD_SCHEMA,
    input_schema: GRID2D_INFERENCE_REQUEST_SCHEMA,
    output_schema: include_str!("../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🔣️.json"),
    progress_unit: "cells",
    artifact_binding: Some(semio_plugin::ArtifactInferenceDocumentBinding { field: "", encoding: semio_framework::INFERENCE_ARTIFACT_PACK_MEMBER, required: true }),
    commit: None,
};

#[derive(Clone, Debug, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned)]
pub struct Grid2dInferenceRequest {
    /// 📸️ The problem, stated in full by the caller.
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub snapshot: Option<Grid2dSnapshot>,
    pub checkpoint: Option<Vec<u8>>,
}

/// 🏎️ Fuel one headless session step may spend: session admission quotes several work units per turn, so a single unit would never admit the worker, and a large budget lets one step do a whole propagation wave.
const HEADLESS_FUEL_PER_STEP: u64 = 4_096;
/// ⏱️ Wall budget of one headless step, strictly below the interactive step ceiling (8 000 µs).
const HEADLESS_STEP_BUDGET_US: u64 = 4_000;

/// 🪙️ Runs one payload close turn inside one actual original effect and charges its performed work to the job turn.
fn close_effect<E: Into<semio_framework_job::OriginalTurnPrimary>>(
    cx: &mut semio_framework_job::StepContext<'_>,
    grant: semio_framework_job::RetainedCloneGrant,
    run: impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome<semio_framework_value::retained_clone::RetainedCloneStep, E>,
) -> Result<semio_framework_value::retained_clone::RetainedCloneStep, semio_framework_job::OriginalTurnFailure> {
    match cx.with_original_effect(grant, |_, effect| run(effect)) {
        Ok(Some((turn, performed))) => {
            cx.consume_work(performed);
            semio_framework_job::receive_original_retained_work(cx, semio_framework_value::RetainedWorkOutcome { result: turn.result, work: 0 })
        }
        Ok(None) => Ok(semio_framework_value::retained_clone::RetainedCloneStep::Progress(Default::default())),
        Err(error) => Err(semio_framework_job::OriginalTurnFailure::debit_original(error, cx)),
    }
}

impl Grid2dInferenceRequest {
    /// 📸️ The stated snapshot, refused by name when the request carries none.
    pub fn resolve_snapshot(&self) -> Result<Grid2dSnapshot, String> {
        self.snapshot.clone().ok_or_else(|| "s.wfc.grid2d-inference-no-snapshot:state `snapshot`".into())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned)]
pub enum Grid2dInferenceStage {
    Tiles,
    Rules,
    Model,
    Topology,
    Fixed,
    Restore,
    Solve,
    MapCommit,
    EncodeCommit,
    Complete,
}

/// 🧵 Worker-owned parent transaction for grid-2d compile, solve, restore and authoritative mapping.
pub struct Grid2dInferenceJob {
    pub(crate) operation: semio_framework_job::Operation,
    pub(crate) snapshot: Grid2dSnapshot,
    pub(crate) stage: Grid2dInferenceStage,
    pub(crate) cursor: usize,
    pub(crate) tile_of: BTreeMap<String, usize>,
    pub(crate) rule_scan: usize,
    pub(crate) tile_ids: Vec<String>,
    pub(crate) builder: Option<wfc::tiled::TiledModelBuilder>,
    pub(crate) tiles: Vec<wfc::ids::TileId>,
    pub(crate) relations: Vec<wfc::ids::RelationId>,
    pub(crate) model: Option<wfc::model::CompiledModel>,
    pub(crate) topology: Option<wfc::grid2d::Grid2dTopology>,
    pub(crate) fixed: Vec<(wfc::ids::NodeId, wfc::ids::PatternId)>,
    pub(crate) checkpoint: Option<Vec<u8>>,
    pub(crate) restore: Option<wfc::job::WfcRestore<wfc::grid2d::Grid2dTopology>>,
    pub(crate) child: Option<wfc::job::WfcJob<wfc::grid2d::Grid2dTopology>>,
    pub(crate) child_commit: Option<wfc::job::WfcCommit>,
    pub(crate) assignments: Vec<(u32, u32, String)>,
    pub(crate) contradiction: bool,
    pub(crate) failure: Option<wfc::job::WfcFailureKind>,
    pub(crate) output: Option<semio_framework_job_payload::RetainedPayloadBuilder>,
    pub(crate) output_chunk: Option<Vec<u8>>,
    pub(crate) output_cursor: usize,
    pub(crate) chunk_entries: usize,
    pub(crate) encode_phase: u8,
    pub(crate) encoded_entries: usize,
    pub(crate) encode_total: usize,
    pub(crate) preview_units: u64,
    pub(crate) last_preview_ms: Option<u64>,
    pub(crate) publication: Option<Box<wfc::job::Publication>>,
    pub(crate) lent: Grid2dInferenceJobLent,
    pub(crate) restore_done: bool,
    pub(crate) closing: bool,
    pub(crate) publish_intermediate: bool,
    pub(crate) child_end: Option<InferenceChildEnd>,
    pub(crate) output_payload: Option<semio_framework_job_payload::RetainedJobPayload>,
}

impl Grid2dInferenceJob {
    pub fn new(mut operation: semio_framework_job::Operation, request: Grid2dInferenceRequest) -> Result<Self, String> {
        let snapshot = request.resolve_snapshot()?;
        if snapshot.rules.len() > MAX_GRID2D_RULES {
            return Err("grid2d-inference-admission-exceeded".into());
        }
        let cells = (snapshot.width as usize).saturating_mul(snapshot.height as usize);
        if snapshot.width == 0
            || snapshot.height == 0
            || cells == 0
            || cells > MAX_GRID2D_CELLS
            || snapshot.tiles.len() > MAX_GRID2D_TILES
            || snapshot.rules.len() > MAX_GRID2D_RULES
            || snapshot.pinned.len() > MAX_GRID2D_CELLS
            || snapshot.masked.len() > MAX_GRID2D_CELLS
            || snapshot.restricted.len() > MAX_GRID2D_CELLS
            || request.checkpoint.as_ref().is_some_and(|checkpoint| checkpoint.len() > wfc::job::MAX_CHECKPOINT_BYTES)
        {
            return Err("grid2d-inference-admission-exceeded".into());
        }
        operation.seed = snapshot.seed;
        Ok(Self {
            operation,
            snapshot,
            stage: Grid2dInferenceStage::Tiles,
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
            checkpoint: request.checkpoint,
            restore: None,
            child: None,
            child_commit: None,
            assignments: Vec::new(),
            contradiction: false,
            failure: None,
            output: Some(semio_framework_job_payload::RetainedPayloadBuilder::new(semio_framework_job_payload::JobPayloadStream::CommitOutput)),
            output_chunk: None,
            output_cursor: 0,
            chunk_entries: 0,
            encode_phase: 0,
            encoded_entries: 0,
            encode_total: 0,
            preview_units: 0,
            last_preview_ms: None,
            publication: None,
            lent: Grid2dInferenceJobLent::Own,
            restore_done: false, closing: false,
            publish_intermediate: true,
            child_end: None,
            output_payload: None,
        })
    }

    pub fn operation(&self) -> semio_framework_job::Operation {
        self.operation
    }

    /// 🔇️ For headless solves, whose previews and intermediate checkpoints nobody reads: only the result is published.
    pub fn with_terminal_publications(mut self) -> Self {
        self.publish_intermediate = false;
        self
    }

    pub(crate) fn published(&self, child: wfc::job::WfcJob<wfc::grid2d::Grid2dTopology>) -> wfc::job::WfcJob<wfc::grid2d::Grid2dTopology> {
        if self.publish_intermediate { child } else { child.with_terminal_publications() }
    }

    pub(crate) fn validate_id(value: &str) -> Result<(), String> {
        if value.len() > MAX_GRID2D_ID_BYTES {
            Err("grid2d-inference-id-admission-exceeded".into())
        } else {
            Ok(())
        }
    }

    pub(crate) fn cell_count(&self) -> usize {
        (self.snapshot.width as usize) * (self.snapshot.height as usize)
    }

    pub(crate) fn progress(&self) -> (usize, usize) {
        match self.stage {
            Grid2dInferenceStage::Tiles => (self.cursor, self.snapshot.tiles.len()),
            Grid2dInferenceStage::Rules => (self.cursor / wfc::symmetry::Transform2d::ALL.len(), self.snapshot.rules.len()),
            Grid2dInferenceStage::Model | Grid2dInferenceStage::Topology => (0, 1),
            Grid2dInferenceStage::Fixed => (self.cursor, self.snapshot.pinned.len() + self.snapshot.masked.len()),
            Grid2dInferenceStage::Restore | Grid2dInferenceStage::Solve => (0, 1),
            Grid2dInferenceStage::MapCommit => (self.cursor, self.cell_count()),
            Grid2dInferenceStage::EncodeCommit => (self.encoded_entries, self.encode_total),
            Grid2dInferenceStage::Complete => (1, 1),
        }
    }

    pub(crate) fn stage_preview(&mut self, context: &mut semio_framework_job::StepContext<'_>) -> Grid2dInferenceJobRun {
        let (completed, total) = self.progress();
        let sequence = match context.next_preview_sequence() {
            Ok(sequence) => sequence,
            Err(_) => return self.stage_fault(Vec::new()),
        };
        let mut preview = [0; 25];
        preview[..8].copy_from_slice(&sequence.to_le_bytes());
        preview[8..16].copy_from_slice(&(completed as u64).to_le_bytes());
        preview[16..24].copy_from_slice(&(total as u64).to_le_bytes());
        preview[24] = self.stage as u8;
        self.preview_units = 0;
        self.last_preview_ms = context.now_us().map(|now_us| now_us / 1_000);
        self.publication = Some(wfc::job::Publication::new(wfc::job::PublicationKind::Preview, preview.to_vec(), Vec::new()));
        Grid2dInferenceJobRun::Staged
    }

    /// 🧯️ Stages the fault detail as the next lent outcome.
    pub(crate) fn stage_fault(&mut self, detail: Vec<u8>) -> Grid2dInferenceJobRun {
        self.publication = Some(wfc::job::Publication::new(wfc::job::PublicationKind::Fault, detail, Vec::new()));
        Grid2dInferenceJobRun::Staged
    }

    /// 🧯️ Why the last solve failed, `None` for a solved or unfinished one.
    pub fn failure(&self) -> Option<wfc::job::WfcFailureKind> {
        self.failure
    }

    /// 🧪️ Narrows the freshly compiled child to `scope` and reports whether there was one; a test-law hook, not part of the job surface.
    #[doc(hidden)]
    pub fn narrow_for_laws(&mut self, scope: Vec<wfc::ids::NodeId>) -> bool {
        let narrowed = self.child.take().map(|child| child.with_scope(Some(scope)));
        self.child = narrowed;
        self.child.is_some()
    }

    /// 👁️ A preview is due after enough units or time, and ends the turn only once the turn is spent or the time interval has passed, so a large turn keeps working.
    pub(crate) fn preview_now(&self, now_ms: u64, spent: bool) -> bool {
        let elapsed = self.last_preview_ms.is_none_or(|last| now_ms.saturating_sub(last) >= PARENT_PREVIEW_TIME_INTERVAL_MS);
        self.publish_intermediate && (elapsed || (spent && self.preview_units >= PARENT_PREVIEW_UNIT_INTERVAL))
    }

    pub(crate) fn is_masked(&self, x: u32, y: u32) -> bool {
        self.snapshot.masked.iter().any(|cell| cell.x == x && cell.y == y)
    }

    /// 🕳️ An inactive cell still owns a domain in the job's dense state, so it is
    /// pinned to the placeholder pattern 0 and simply omitted from the commit.
    pub(crate) fn advance_compile(&mut self) -> Result<(), String> {
        match self.stage {
            Grid2dInferenceStage::Tiles => {
                if let Some(tile) = self.snapshot.tiles.get(self.cursor) {
                    Self::validate_id(&tile.id)?;
                    let builder = self.builder.as_mut().expect("tiled model builder");
                    let id = builder.tile(problem::tile_weight(tile.weight));
                    self.tiles.push(id);
                    self.tile_of.insert(tile.id.clone(), self.cursor);
                    self.tile_ids.push(tile.id.clone());
                    self.cursor += 1;
                } else {
                    if self.snapshot.tiles.is_empty() {
                        self.contradiction = true;
                        self.encode_total = 0;
                        self.stage = Grid2dInferenceStage::EncodeCommit;
                        return Ok(());
                    }
                    let builder = self.builder.as_mut().expect("tiled model builder");
                    self.relations = wfc::grid2d::declare_stencil_relations_tiled(builder, &wfc::grid2d::Stencil2d::VonNeumann).map_err(|error| format!("{error:?}"))?;
                    self.cursor = 0;
                    self.stage = Grid2dInferenceStage::Rules;
                }
            }
            Grid2dInferenceStage::Rules => {
                if let Some(rule) = self.snapshot.rules.get(self.cursor / wfc::symmetry::Transform2d::ALL.len()) {
                    Self::validate_id(&rule.tile_a_id)?;
                    Self::validate_id(&rule.tile_b_id)?;
                }
                if !problem::compile_rule_step(&self.snapshot, self.builder.as_mut().expect("tiled model builder"), &self.tiles, &self.relations, &self.tile_of, &mut self.cursor, &mut self.rule_scan) {
                    self.cursor = 0;
                    self.stage = Grid2dInferenceStage::Model;
                }
            }
            Grid2dInferenceStage::Model => {
                let builder = self.builder.take().expect("tiled model builder");
                self.model = Some(builder.compile().map_err(|error| format!("{error:?}"))?);
                self.stage = Grid2dInferenceStage::Topology;
            }
            Grid2dInferenceStage::Topology => {
                self.topology = Some(problem::topology(&self.snapshot, self.relations.clone())?);
                self.cursor = 0;
                self.stage = Grid2dInferenceStage::Fixed;
            }
            Grid2dInferenceStage::Fixed => {
                let pinned_count = self.snapshot.pinned.len();
                if self.cursor < pinned_count {
                    let cell = &self.snapshot.pinned[self.cursor];
                    Self::validate_id(&cell.tile_id)?;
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
                    let initial = problem::initial_domains(&self.snapshot, &self.tile_of);
                    if let Some(checkpoint) = self.checkpoint.take() {
                        self.restore = Some(wfc::job::WfcRestore::new(self.operation, model, topology, self.snapshot.solver.job_config(), initial, fixed, checkpoint)?.with_scope(None));
                        self.stage = Grid2dInferenceStage::Restore;
                    } else {
                        self.child = Some(self.published(wfc::job::WfcJob::new(self.operation, model, topology, self.snapshot.solver.job_config(), initial, fixed)));
                        self.stage = Grid2dInferenceStage::Solve;
                    }
                    self.cursor = 0;
                }
            }
            _ => unreachable!("non-compile grid2d inference stage"),
        }
        Ok(())
    }

    pub(crate) fn map_one(&mut self) -> Result<(), String> {
        let width = self.snapshot.width as usize;
        if self.cursor < self.cell_count() {
            let x = (self.cursor % width) as u32;
            let y = (self.cursor / width) as u32;
            if !self.is_masked(x, y) {
                let commit = self.child_commit.as_ref().ok_or("grid2d-commit-missing")?;
                let pattern = usize::try_from(*commit.assignment.get(self.cursor).ok_or("grid2d-commit-missing-cell")?).map_err(|_| "grid2d-commit-pattern-capacity")?;
                let tile = self.tile_ids.get(pattern).ok_or("grid2d-commit-pattern-out-of-range")?;
                self.assignments.push((x, y, tile.clone()));
            }
            self.cursor += 1;
        } else {
            self.child_commit = None;
            self.encode_total = self.assignments.len() + self.cell_count();
            self.stage = Grid2dInferenceStage::EncodeCommit;
        }
        Ok(())
    }

    /// 🎲 Prior Shannon entropy of the tile-weight distribution for one cell — `0.0` for a pinned or
    /// masked cell (fully determined), else the whole-catalogue prior. SCOPE, honestly stated: this
    /// is the PRE-propagation entropy, not the narrowed per-cell domain entropy a live "which cell
    /// collapses next" overlay would want.
    pub(crate) fn cell_entropy(&self, x: u32, y: u32) -> f64 {
        if self.is_masked(x, y) || self.snapshot.pinned.iter().any(|cell| cell.x == x && cell.y == y) {
            return 0.0;
        }
        shannon_entropy_over_tiles(&self.snapshot)
    }



    /// ⏭️ Moves `(phase, cursor)` past the chunk that was just committed.
    pub(crate) fn advance_encode(&mut self) {
        match self.encode_phase {
            0 => {
                self.encode_phase = 1;
                self.cursor = 0;
            }
            1 => {
                if self.cursor < self.assignments.len() {
                    self.cursor += self.chunk_entries;
                    self.encoded_entries += self.chunk_entries;
                } else {
                    self.encode_phase = 2;
                    self.cursor = 0;
                }
            }
            2 => {
                if self.cursor < self.cell_count() {
                    self.cursor += self.chunk_entries;
                    self.encoded_entries += self.chunk_entries;
                } else {
                    self.encode_phase = 3;
                    self.stage = Grid2dInferenceStage::Complete;
                }
            }
            _ => {}
        }
    }

    /// 📤️ Encodes until the result is sealed or the turn is spent.
    pub(crate) fn encode_turn(&mut self, context: &mut semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> {
        loop {
            let before = (context.retained_grant(), self.output_cursor, self.encode_phase, self.encoded_entries, self.output_chunk.is_some());
            let sealed = self.encode_one(context)?;
            let stalled = before == (context.retained_grant(), self.output_cursor, self.encode_phase, self.encoded_entries, self.output_chunk.is_some());
            if sealed || stalled || context.should_yield() || context.is_cancelled() {
                return Ok(());
            }
        }
    }

    pub(crate) fn encode_one(&mut self, context: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let writer = self.output.as_mut().expect("grid2d output builder");
        if !writer.is_initialized() {
            let turn = writer.advance_initialization(context);
            semio_framework_job::receive_original_retained_work(context, turn)?;
            return Ok(false);
        }
        if self.encode_phase == 3 {
            if writer.published().is_none() {
                let turn = writer.seal(context);
                semio_framework_job::receive_original_retained_work(context, turn)?;
                return Ok(false);
            }
            let turn = writer.take_finished(&mut self.output_payload, context.retained_grant());
            semio_framework_job::receive_original_retained_work(context, turn)?;
            return Ok(self.output_payload.is_some());
        }
        if self.output_chunk.is_none() {
            let demand = semio_framework_value::RetirementDemand { capacity_bytes: MAX_GRID2D_ID_BYTES * 16 + 4096, depth: 1, ..Default::default() };
            if !context.retained_work_can_enter(demand) { return Ok(false); }
            let Some((chunk, entries)) = self.encode_chunk() else { return Ok(false); };
            self.chunk_entries = entries;
            let capacity = chunk.capacity();
            self.output_chunk = Some(chunk);
            self.output_cursor = 0;
            let received = context.consume_retained(semio_framework_job::RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: capacity, ..Default::default() });
            context.consume_fuel(1);
            received?;
            return Ok(false);
        }
        let chunk = self.output_chunk.as_ref().expect("retained output chunk");
        if self.output_cursor < chunk.len() {
            let writer = self.output.as_mut().expect("grid2d output builder");
            let turn = writer.append_original(context, chunk, &mut self.output_cursor);
            semio_framework_job::receive_original_retained_work(context, turn)?;
            return Ok(false);
        }
        let demand = semio_framework_value::RetirementDemand { release_bytes: chunk.capacity(), depth: 1, ..Default::default() };
        semio_framework_job::close_original_retained_step(context, demand, |_| {
            drop(self.output_chunk.take());
            semio_framework_value::RetainedWorkOutcome { result: Ok(semio_framework_job::RetainedCloneStep::Complete(semio_framework_job::RetainedCloneProgress { copied_items: 1, released_bytes: demand.release_bytes, ..Default::default() })), work: 1 }
        })?;
        if self.output_chunk.is_none() { self.advance_encode(); }
        Ok(false)
    }
}

/// 🚦️ What one bounded run decided before any outcome is lent.
pub(crate) enum Grid2dInferenceJobRun {
    Yield,
    Cancelled,
    Staged,
    StepRestore,
    StepChild,
    StepOutput,
}

/// 🤝️ Which retained owner produced the outcome currently on loan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Grid2dInferenceJobLent {
    Own,
    Restore,
    Child,
}

/// 🏁️ How the child solve ended; both ends are consumed here and never lent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum InferenceChildEnd {
    Complete,
    Failed(wfc::job::WfcFailureKind),
}

impl Grid2dInferenceJob {
    /// ⏭️ Consumes the child's end: its commit is taken, its sealed state payload stays lent from the child until close.
    fn finish_child(&mut self, context: &mut semio_framework_job::StepContext<'_>, end: InferenceChildEnd) -> Grid2dInferenceJobRun {
        match end {
            InferenceChildEnd::Complete => {
                self.child_commit = self.child.as_mut().expect("WFC child").take_completed_commit();
                self.contradiction = self.child_commit.is_none();
            }
            InferenceChildEnd::Failed(kind) => {
                self.child_commit = None;
                self.failure = Some(kind);
                self.contradiction = true;
            }
        }
        self.cursor = 0;
        self.stage = if self.contradiction { Grid2dInferenceStage::EncodeCommit } else { Grid2dInferenceStage::MapCommit };
        if self.contradiction {
            self.encode_total = self.cell_count();
        }
        if self.publish_intermediate { self.stage_preview(context) } else { self.run(context) }
    }

    /// ⏭️ Runs the bounded compile, map and encode spans; a child or restore turn is requested, never taken here.
    fn run(&mut self, context: &mut semio_framework_job::StepContext<'_>) -> Grid2dInferenceJobRun {
        loop {
            context.set_stage(match self.stage {
                Grid2dInferenceStage::Tiles => "grid2d.infer.tiles",
                Grid2dInferenceStage::Rules => "grid2d.infer.rules",
                Grid2dInferenceStage::Model => "grid2d.infer.model",
                Grid2dInferenceStage::Topology => "grid2d.infer.topology",
                Grid2dInferenceStage::Fixed => "grid2d.infer.fixed",
                Grid2dInferenceStage::Restore => "grid2d.infer.restore",
                Grid2dInferenceStage::Solve => "grid2d.infer.solve",
                Grid2dInferenceStage::MapCommit => "grid2d.infer.map-commit",
                Grid2dInferenceStage::EncodeCommit => "grid2d.infer.encode-commit",
                Grid2dInferenceStage::Complete => "grid2d.infer.complete",
            });
            match self.stage {
                Grid2dInferenceStage::Tiles | Grid2dInferenceStage::Rules | Grid2dInferenceStage::Model | Grid2dInferenceStage::Topology | Grid2dInferenceStage::Fixed => {
                    if let Err(error) = self.advance_compile() {
                        return self.stage_fault(error.into_bytes());
                    }
                }
                Grid2dInferenceStage::Restore => {
                    if self.restore_done {
                        self.child = self.restore.as_mut().expect("restore job").take_job().map(|child| self.published(child));
                        if let Some(restore) = self.restore.as_mut() {
                            restore.begin_close();
                        }
                        self.restore_done = false;
                        self.stage = Grid2dInferenceStage::Solve;
                        if self.publish_intermediate {
                            return self.stage_preview(context);
                        }
                        continue;
                    }
                    return Grid2dInferenceJobRun::StepRestore;
                }
                Grid2dInferenceStage::Solve => {
                    let Some(end) = self.child_end.take() else {
                        return Grid2dInferenceJobRun::StepChild;
                    };
                    return self.finish_child(context, end);
                }
                Grid2dInferenceStage::MapCommit => {
                    if let Err(error) = self.map_one() {
                        return self.stage_fault(error.into_bytes());
                    }
                }
                Grid2dInferenceStage::EncodeCommit | Grid2dInferenceStage::Complete => return Grid2dInferenceJobRun::StepOutput,
            }
            context.consume_fuel(1);
            self.preview_units = self.preview_units.saturating_add(1);
            if context.is_cancelled() {
                return Grid2dInferenceJobRun::Cancelled;
            }
            let now_us = context.now_us();
            let spent = context.fuel_exhausted() || now_us.is_none_or(|now_us| now_us >= context.deadline_us());
            if now_us.is_some_and(|now_us| self.preview_now(now_us / 1_000, spent)) {
                return self.stage_preview(context);
            }
            if context.should_yield() {
                return Grid2dInferenceJobRun::Yield;
            }
        }
    }

    /// 🤝️ Closes the lent preview or fault turn by turn from the next step's own wallet.
    fn retire_delivered<'a>(&'a mut self, context: &mut semio_framework_job::StepContext<'_>) -> Result<Option<semio_framework_job::JobOutcomeBorrow<'a>>, semio_framework_job::OriginalTurnFailure> {
        wfc::job::close_publication_step(&mut self.publication, context)?;
        Ok(None)
    }

    /// 📏️ Quotes the next close turn in the order the ladder spends them.
    fn close_demands(&self) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        let nested = |mut demand: semio_framework_value::RetirementDemand| -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
            demand.depth = demand.depth.checked_add(1).ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit, "inference close depth overflow"))?;
            Ok(demand)
        };
        if self.publication.is_some() {
            return wfc::job::publication_retirement_demands(&self.publication);
        }
        if let Some(output) = self.output.as_ref() {
            return if output.terminal_is_empty() { Ok(semio_framework_value::RetirementDemand { depth: 1, ..Default::default() }) } else { nested(output.retirement_demands()?) };
        }
        if let Some(payload) = self.output_payload.as_ref() {
            return if payload.terminal_is_empty() { Ok(semio_framework_value::RetirementDemand { depth: 1, ..Default::default() }) } else { nested(payload.retirement_demands()?) };
        }
        if let Some(restore) = self.restore.as_ref() {
            if restore.terminal_is_empty() { return Ok(semio_framework_value::RetirementDemand { depth: 1, ..Default::default() }); }
            return Ok(semio_framework_value::RetirementDemand { copy_bytes: restore.next_close_copy_byte_demand()?, capacity_bytes: restore.next_close_capacity_byte_demand(0)?, release_bytes: restore.next_close_release_byte_demand()?, depth: restore.next_close_depth_demand()?.saturating_add(1) });
        }
        if let Some(child) = self.child.as_ref() {
            if child.terminal_is_empty() { return Ok(semio_framework_value::RetirementDemand { depth: 1, ..Default::default() }); }
            return Ok(semio_framework_value::RetirementDemand { copy_bytes: child.next_close_copy_byte_demand()?, capacity_bytes: child.next_close_capacity_byte_demand(0)?, release_bytes: child.next_close_release_byte_demand()?, depth: child.next_close_depth_demand()?.saturating_add(1) });
        }
        if let Some(chunk) = self.output_chunk.as_ref() {
            return Ok(semio_framework_value::RetirementDemand { release_bytes: chunk.capacity(), depth: 1, ..Default::default() });
        }
        Ok(semio_framework_value::RetirementDemand::default())
    }
}

impl Grid2dInferenceJob {
    /// 🪜️ The step body; its value refusals are lifted into the original failure at the trait boundary.
    fn step_value<'a>(&'a mut self, context: &mut semio_framework_job::StepContext<'_>) -> Result<Option<semio_framework_job::JobOutcomeBorrow<'a>>, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_job::JobOutcomeBorrow;
        if self.publication.as_ref().is_some_and(|publication| publication.needs_retirement()) {
            return self.retire_delivered(context);
        }
        if context.is_cancelled() || (self.closing && self.restore.is_none() && self.child.is_none()) {
            return Ok(JobOutcomeBorrow::admit_cancelled(context)?);
        }
        if context.operation() != self.operation.operation || context.generation() != self.operation.generation {
            self.stage_fault(b"stale-grid2d-inference-operation".to_vec());
        }
        if self.publication.is_some() {
            self.lent = Grid2dInferenceJobLent::Own;
            return self.publication.as_mut().expect("a staged inference publication").poll(context);
        }
        if self.output_payload.is_some() {
            return Ok(JobOutcomeBorrow::admit_complete(context, self.child.as_ref().and_then(|child| child.commit_state()), self.output_payload.as_ref())?);
        }
        match self.run(context) {
            Grid2dInferenceJobRun::StepOutput => {
                self.encode_turn(context)?;
                Ok(None)
            }
            Grid2dInferenceJobRun::Yield | Grid2dInferenceJobRun::Staged => Ok(None),
            Grid2dInferenceJobRun::Cancelled => Ok(JobOutcomeBorrow::admit_cancelled(context)?),
            Grid2dInferenceJobRun::StepRestore => {
                let result = self.restore.as_mut().expect("restore job").step_value(context)?;
                if matches!(result, Some(JobOutcomeBorrow::Complete { .. })) {
                    self.restore_done = true;
                    return Ok(None);
                }
                self.lent = Grid2dInferenceJobLent::Restore;
                Ok(result)
            }
            Grid2dInferenceJobRun::StepChild => {
                let result = self.child.as_mut().expect("WFC child").step_value(context)?;
                let end = if matches!(result, Some(JobOutcomeBorrow::Complete { .. })) {
                    Some(InferenceChildEnd::Complete)
                } else {
                    if let Some(JobOutcomeBorrow::Fault { detail, .. }) = &result {
                        [wfc::job::WfcFailureKind::Unsatisfiable, wfc::job::WfcFailureKind::BacktrackBudgetExhausted, wfc::job::WfcFailureKind::AttemptsExhausted].into_iter().find(|kind| wfc::job::payload_equals(detail, kind.code().as_bytes())).map(InferenceChildEnd::Failed)
                    } else {
                        None
                    }
                };
                if let Some(end) = end {
                    self.child_end = Some(end);
                    return Ok(None);
                }
                self.lent = Grid2dInferenceJobLent::Child;
                Ok(result)
            }
        }
    }
}

impl InteractiveJob for Grid2dInferenceJob {
    fn step<'a>(&'a mut self,context:&mut semio_framework_job::StepContext<'_>,_:&mut semio_framework_job::OriginalJobReturnClaim<'_>)->semio_framework_job::InteractiveJobStep<'a>{semio_framework_job::InteractiveJobStep::from_callback(self.step_value(context))}

    fn borrow_outcome<'a>(&'a self, descriptor: &'a semio_framework_job::JobOutcomeDescriptor) -> Result<semio_framework_job::JobOutcomeView<'a>, semio_framework_value::ValueError> {
        use semio_framework_job::JobOutcomeKind;
        let absent = || semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "inference outcome has no retained owner");
        match descriptor.kind() {
            JobOutcomeKind::Yield => descriptor.yielded(),
            JobOutcomeKind::Cancelled => descriptor.cancelled(),
            JobOutcomeKind::Complete => descriptor.complete(self.child.as_ref().and_then(|child| child.commit_state()), self.output_payload.as_ref()),
            _ => match self.lent {
                Grid2dInferenceJobLent::Own => self.publication.as_ref().ok_or_else(absent)?.borrow_outcome(descriptor),
                Grid2dInferenceJobLent::Restore => self.restore.as_ref().ok_or_else(absent)?.borrow_outcome(descriptor),
                Grid2dInferenceJobLent::Child => self.child.as_ref().ok_or_else(absent)?.borrow_outcome(descriptor),
            },
        }
    }

    fn begin_close(&mut self) {
        self.closing = true;
        if let Some(restore) = self.restore.as_mut() {
            restore.begin_close();
        }
        if let Some(child) = self.child.as_mut() {
            child.begin_close();
        }
    }

    fn close_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
        semio_framework_job::close_original_nested_step(cx,|cx,grant|{
            use semio_framework_job::{InteractiveJobCloseStep, RetainedCloneProgress};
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
            let one = RetainedCloneProgress { copied_items: 1, ..Default::default() };
            let child_grant = semio_framework_job::RetainedCloneGrant { maximum_depth: grant.maximum_depth.saturating_sub(1), ..grant };
            if self.publication.is_some() {
                let step = wfc::job::close_publication_step(&mut self.publication, cx)?;
                return Ok(match step { InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress }, step => step });
            }
            if let Some(output) = self.output.as_mut() {
                if output.terminal_is_empty() {
                    self.output = None;
                    cx.consume_fuel(1);
                    return Ok(InteractiveJobCloseStep::Pending { progress: one });
                }
                let step = close_effect(cx, child_grant, |effect| output.close_step(effect))?;
                return Ok(InteractiveJobCloseStep::Pending { progress: step.progress() });
            }
            if let Some(payload) = self.output_payload.as_mut() {
                if payload.terminal_is_empty() {
                    self.output_payload = None;
                    cx.consume_fuel(1);
                    return Ok(InteractiveJobCloseStep::Pending { progress: one });
                }
                let step = close_effect(cx, child_grant, |effect| payload.close_step(effect))?;
                return Ok(InteractiveJobCloseStep::Pending { progress: step.progress() });
            }
            if let Some(restore) = self.restore.as_mut() {
                if restore.terminal_is_empty() {
                    self.restore = None;
                    cx.consume_fuel(1);
                    return Ok(InteractiveJobCloseStep::Pending { progress: one });
                }
                let step = cx.with_retained_loan(child_grant, |same| restore.close_step(same))?;
                return Ok(match step { InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress }, step => step });
            }
            if let Some(child) = self.child.as_mut() {
                if child.terminal_is_empty() {
                    self.child = None;
                    cx.consume_fuel(1);
                    return Ok(InteractiveJobCloseStep::Pending { progress: one });
                }
                let step = cx.with_retained_loan(child_grant, |same| child.close_step(same))?;
                return Ok(match step { InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress }, step => step });
            }
            if let Some(chunk) = self.output_chunk.as_ref() {
                let released_bytes = chunk.capacity();
                drop(self.output_chunk.take());
                cx.consume_fuel(1);
                return Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress { released_bytes, ..one } });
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

    /// 🚪️ Ownership ONLY — deliberately NOT gated on a closing flag: the retained session calls `begin_close`
    /// itself, and a flag-gated predicate would spin its own close ladder forever.
    fn terminal_is_empty(&self) -> bool {
        self.publication.is_none() && self.output.is_none() && self.output_payload.is_none() && self.restore.is_none() && self.child.is_none() && self.output_chunk.is_none()
    }
}

pub struct Grid2dInferenceJobFactory {
    keys: [semio_framework::ToolFactoryKey; 1],
}

impl Default for Grid2dInferenceJobFactory {
    fn default() -> Self {
        Self { keys: [semio_framework::ToolFactoryKey::new(GRID2D_INFERENCE_JOB_KIND, GRID2D_INFERENCE_TOOL_ID)] }
    }
}

impl semio_framework::ToolJobFactory for Grid2dInferenceJobFactory {
    type Payload = Grid2dInferenceRequest;
    type Job = Grid2dInferenceJob;

    fn keys(&self) -> &[semio_framework::ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        GRID2D_INFERENCE_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> semio_framework::InteractiveJobClassification {
        semio_framework::InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> semio_framework::ToolExecutionContract {
        semio_framework::ToolExecutionContract::resumable(16 << 20, MAX_GRID2D_TILES + MAX_GRID2D_RULES + MAX_GRID2D_CELLS, 4_096, MAX_GRID2D_OUTPUT_BYTES, 7_500, 1, 1)
    }

    semio_plugin::retained_command::typed_tool_job_factory_admission!(|operation, payload| Grid2dInferenceJob::new(operation, payload));
}

/// 💡️ Descriptor for the `s.wfc.grid2d.solve` inference — five handcrafted facet leaves.
pub fn grid2d_artifact_inference_descriptor() -> ::semio_framework_schema_registry::ArtifactInferenceDescriptor {
    ::semio_framework_schema_registry::register_schema_leaf_documents(&[
        ::semio_framework_schema_registry::SchemaLeafDocument { scope: "s.wfc.grid2d.solve", export: "inference", format: ::semio_framework_schema_registry::SchemaFormat::Rust, path: "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🦀️.rs" },
        ::semio_framework_schema_registry::SchemaLeafDocument { scope: "s.wfc.grid2d.solve", export: "inference", format: ::semio_framework_schema_registry::SchemaFormat::Typescript, path: "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🟦️.ts" },
        ::semio_framework_schema_registry::SchemaLeafDocument { scope: "s.wfc.grid2d.solve", export: "inference", format: ::semio_framework_schema_registry::SchemaFormat::Graphql, path: "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🔗️.graphql" },
        ::semio_framework_schema_registry::SchemaLeafDocument { scope: "s.wfc.grid2d.solve", export: "inference", format: ::semio_framework_schema_registry::SchemaFormat::Protobuf, path: "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🛰️.proto" },
    ]);
    semio_framework_schema_registry::install_default_schema_leaf_reader(semio_plugin::reactor::package_asset);
    ::semio_framework_schema_registry::ArtifactInferenceDescriptor {
        id: "s.wfc.grid2d.solve",
        inference: ::semio_framework_schema_registry::FacetLeaves { rust: "", typescript: "", graphql: "", json_schema: include_str!("../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🔣️.json"), proto: "" },
    }
}

pub fn register_grid2d_inference_factory(bus: &semio_framework::ActionBus) -> Result<(), semio_framework::ToolRegistrationError> {
    bus.register_once(Grid2dInferenceJobFactory::default())
}

/// 🏁 Explicit headless adapter over the same complete parent job the public factory builds.
#[cfg(any(test, feature = "testkit"))]
pub fn solve_with_job(snapshot: &Grid2dSnapshot) -> Result<Grid2dInferenceCommit, semio_s_plugin_wfc_engine::job::HeadlessFailure<Grid2dInferenceJob, Grid2dInferenceCommit>> {
    solve_with_clock(snapshot, semio_framework_job::default_now_us)
}

/// 🏋️ Lifetime fuel, retained items and wall time of one headless solve: cells times patterns with a margin, never below the small-document floor.
pub fn headless_budget(cells: u64, patterns: u64) -> (u64, usize, u64) {
    let work = cells.saturating_mul(patterns.max(1));
    let fuel = work.saturating_mul(16).max(100_000_000);
    (fuel, usize::try_from(work.saturating_mul(8)).unwrap_or(usize::MAX).max(16_000_000), fuel / 100_000_000 * 60_000_000)
}

/// 🧮️ The same headless adapter driven by an injected clock, so correctness laws run on
/// [`semio_framework_job::logical_now_us`] and never on a descheduled thread's wall clock.
#[cfg(any(test, feature = "testkit"))]
pub fn solve_with_clock(snapshot: &Grid2dSnapshot, now_us: fn() -> Option<u64>) -> Result<Grid2dInferenceCommit, semio_s_plugin_wfc_engine::job::HeadlessFailure<Grid2dInferenceJob, Grid2dInferenceCommit>> {
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(1), snapshot.seed);
    let job = Grid2dInferenceJob::new(operation, Grid2dInferenceRequest { snapshot: Some(snapshot.clone()), checkpoint: None }).map_err(semio_s_plugin_wfc_engine::job::HeadlessFailure::rejected)?.with_terminal_publications();
    let (lifetime_fuel, maximum_items, lifetime_budget_us) = headless_budget(u64::from(snapshot.width) * u64::from(snapshot.height), snapshot.tiles.len() as u64);
    wfc::job::run_headless_supervised(
        job,
        operation,
        now_us,
        wfc::job::HeadlessSite { site: "wfc.grid2d.inference.headless", label: "grid2d-inference-headless", stage: semio_framework_job::InteractiveStage::UserVisibleSimStep, fuel_per_step: HEADLESS_FUEL_PER_STEP, step_budget_us: HEADLESS_STEP_BUDGET_US,
            retained_stock: semio_framework_job::RetainedCloneGrant { maximum_items, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, maximum_depth: 256 },
            lifetime_fuel, lifetime_budget_us,
        },
        |_job| None,
        |_job, outcome| {
            let output = match outcome {
                semio_s_plugin_wfc_engine::job::HeadlessOutcome::Complete(bytes) => bytes,
                semio_s_plugin_wfc_engine::job::HeadlessOutcome::Fault(bytes) => return Err(String::from_utf8_lossy(bytes).into_owned()),
                semio_s_plugin_wfc_engine::job::HeadlessOutcome::Cancelled => return Err("grid2d-inference-cancelled".into()),
            };
            std::str::from_utf8(output)
                .map_err(|error| format!("grid2d-invalid-commit:{error}"))
                .and_then(|text| crate::standards::v1::subsets::any::io::text::inferences::decode_inference_value::<Grid2dInferenceCommit>(text).map_err(|error| format!("grid2d-invalid-commit:{error}")))
        },
    )
}





impl store::InferredField<Grid2dSnapshot> for Grid2dEntropy {
    type Dependency = Vec<u8>;
    type Key = String;
    type Value = f64;

    const FIELD_ID: &'static str = "s.wfc.grid2d.inference.entropy";
    const SCHEMA_VERSION: u32 = 1;

    fn reads() -> &'static [&'static str] {
        &["width", "height", "tiles", "pinned", "masked", "restricted"]
    }
    fn plan(snapshot: &Grid2dSnapshot) -> Vec<store::InferenceStep<Self::Key>> {
        (0..snapshot.height).flat_map(|y| (0..snapshot.width).map(move |x| store::InferenceStep { key: format!("{x},{y}"), parents: Vec::new() })).collect()
    }
    fn dep_input(snapshot: &Grid2dSnapshot, key: &Self::Key, _parents: &[Self::Key]) -> Vec<u8> {
        let mut bytes = key.as_bytes().to_vec();
        bytes.push(0);
        for tile in &snapshot.tiles {
            bytes.extend_from_slice(tile.id.as_bytes());
            bytes.push(0);
            bytes.extend_from_slice(&tile.weight.to_le_bytes());
        }
        for cell in &snapshot.pinned {
            bytes.extend_from_slice(format!("p{},{}", cell.x, cell.y).as_bytes());
            bytes.push(0);
        }
        for cell in &snapshot.masked {
            bytes.extend_from_slice(format!("m{},{}", cell.x, cell.y).as_bytes());
            bytes.push(0);
        }
        bytes
    }
    fn compute(snapshot: &Grid2dSnapshot, key: &Self::Key, _parents: &[Self::Value]) -> Self::Value {
        let Some((x, y)) = key.split_once(',').and_then(|(x, y)| Some((x.parse::<u32>().ok()?, y.parse::<u32>().ok()?))) else {
            return 0.0;
        };
        if snapshot.masked.iter().any(|cell| cell.x == x && cell.y == y) || snapshot.pinned.iter().any(|cell| cell.x == x && cell.y == y) {
            return 0.0;
        }
        shannon_entropy_over_tiles(snapshot)
    }
}


/// 🧭️ Stable host roster identity for the ActionBus-owned cold solve route.
pub const fn grid2d_inference_metadata() -> semio_plugin::ArtifactInferenceServiceMetadata {
    semio_plugin::ArtifactInferenceServiceMetadata {
        owner: "wfc",
        artifact_kind: "s.wfc.grid2d",
        artifact_schema: "s.wfc.grid2d",
        artifact_schema_version: 1,
        inference_schema: GRID2D_INFERENCE_TOOL_ID,
        inference_schema_version: 1,
        algorithm_version: 1,
        policy_version: 1,
        payload: Some(GRID2D_INFERENCE_CONTRACT),
    }
}

/// 📏️ The most coordinate and tile text, as JSON writes it, one partial result names, so a large grid stays under the host's partial limit.
pub const WFC_GRID2D_PARTIAL_MAXIMUM_TEXT_BYTES: usize = 1 << 19;

/// 🛣️ The production service of `s.wfc.grid2d.solve`.
pub fn grid2d_inference_service() -> semio_plugin::ArtifactInferenceService {
    semio_plugin::retained_job_inference_service::<Grid2dInferenceJob>(grid2d_inference_metadata())
}

impl Grid2dInferenceJob {
    /// 🧩️ Every node the solver has decided, with its tile.
    fn decided(&self) -> Vec<(usize, &String)> {
        let mut patterns = Vec::new();
        if let Some(child) = self.child.as_ref() {
            child.write_singleton_patterns(&mut patterns);
        }
        patterns.iter().enumerate().filter_map(|(node, pattern)| self.tile_ids.get(*pattern as usize).map(|tile| (node, tile))).collect()
    }
}

impl semio_plugin::RetainedInferenceJob for Grid2dInferenceJob {
    fn admit(operation: semio_framework_job::Operation, document_pack: &[u8], request: semio_plugin::SeededInferenceRequest) -> Result<Self, String> {
        let mut snapshot = <Grid2dSnapshot as pack::snapshot::ArtifactPack>::decode_pack(document_pack).map_err(|error| format!("grid2d-document:{error:?}"))?;
        if let Some(seed) = request.seed {
            snapshot.seed = seed;
        }
        Self::new(operation, Grid2dInferenceRequest { snapshot: Some(snapshot), checkpoint: request.checkpoint })
    }

    fn turn(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_plugin::InferenceJobTurn, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_job::JobOutcomeBorrow;
        let refused = match self.step_value(cx)? {
            Some(JobOutcomeBorrow::CheckpointReady { state, .. }) => {
                let mut bytes = Vec::new();
                let mut index = 0;
                while let Some(page) = state.page(index) {
                    bytes.extend_from_slice(page);
                    index += 1;
                }
                return Ok(semio_plugin::InferenceJobTurn::Checkpoint(bytes));
            }
            Some(JobOutcomeBorrow::Complete { .. }) => false,
            Some(JobOutcomeBorrow::Cancelled { .. } | JobOutcomeBorrow::Fault { .. }) => true,
            _ => return Ok(semio_plugin::InferenceJobTurn::Working),
        };
        if refused {
            return Ok(semio_plugin::InferenceJobTurn::Refused);
        }
        let mut bytes = Vec::new();
        if let Some(payload) = self.output_payload.as_ref() {
            let mut index = 0;
            while let Some(page) = payload.page(index) {
                bytes.extend_from_slice(page);
                index += 1;
            }
        }
        Ok(semio_plugin::InferenceJobTurn::Complete(bytes))
    }

    fn cells(&self) -> (usize, usize) {
        let width = (self.snapshot.width as usize).max(1);
        let open = |node: usize| !self.is_masked((node % width) as u32, (node / width) as u32);
        let solved = self.decided().into_iter().filter(|(node, _)| open(*node)).count();
        (solved, (0..width * self.snapshot.height as usize).filter(|node| open(*node)).count())
    }

    fn partial(&self) -> Option<Vec<u8>> {
        let mut commit = Grid2dInferenceCommit::default();
        let width = (self.snapshot.width as usize).max(1);
        let mut room = WFC_GRID2D_PARTIAL_MAXIMUM_TEXT_BYTES;
        for (node, tile) in self.decided() {
            let (x, y) = ((node % width) as u32, (node / width) as u32);
            if !self.is_masked(x, y) {
                let text = x.to_string().len() + y.to_string().len() + semio_framework_pack_json::to_json_string(tile).len() + 5;
                let Some(left) = room.checked_sub(text) else { break };
                room = left;
                commit.assignments.push((x, y, tile.clone()));
            }
        }
        Some(semio_framework_pack_json::to_json_string(&commit).into_bytes())
    }
}
