//! 🏠️ Inference admission, publication and retained job lifecycle.
use semio_framework_job::InteractiveJob;
use crate::schema::snapshot::{cell_key, Grid3dRestrictedCell, Grid3dSnapshot};
use semio_s_plugin_wfc_engine as engine;
use std::collections::BTreeMap;
use crate::standards::v1::subsets::any::schema::inferences::*;

/// 📏️ The most assignment text one partial result carries, so a large grid stays under the host's partial limit; `solved` and `total` always count the whole grid.
pub const GRID3D_PARTIAL_MAXIMUM_TEXT_BYTES: usize = 1 << 19;
/// ⏱️ Least time between two counts of the decided cells.
const DECIDED_COUNT_INTERVAL_US: u64 = 100_000;

pub const GRID3D_INFERENCE_JOB_KIND: &str = "semio.infer";

pub const GRID3D_INFERENCE_TOOL_ID: &str = "s.wfc.grid3d.solve";

pub const GRID3D_INFERENCE_PAYLOAD_SCHEMA: &str = "s.wfc.grid3d.inference.request.v1";

/// 📜️ The PUBLISHED request schema of `s.wfc.grid3d.solve` — what a client has to send, readable
/// from `inference_list`/`capabilities_describe` without reading a line of this crate. Authored
/// here rather than as a facet leaf because the facet leaf beside it (`🔣️.json`) is the RESULT
/// schema; a request and its result are two schemas, and publishing only one was the gap
/// (`📓️ce3-four-mcp-gates-green.md` §3.3).
pub const GRID3D_INFERENCE_REQUEST_SCHEMA: &str = r#"{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://json.schemas.assets.semio-tech.com/s/wfc/grid3d/1/any/inference.request.json",
  "title": "Grid3dInferenceRequest",
  "type": "object",
  "additionalProperties": false,
  "properties": {
    "seed": { "type": "integer", "minimum": 0, "description": "Replaces the artifact's own seed; the same seed over the same artifact gives the same result." },
    "checkpoint": { "type": "array", "description": "A previous run's checkpoint bytes, to resume instead of restart. The host does not persist a checkpoint: take it from a partial result and pass it back with the same artifact and seed.", "items": { "type": "integer", "minimum": 0, "maximum": 255 } }
  }
}"#;

/// 📜️ The whole published contract for `s.wfc.grid3d.solve`: request schema, result schema, the
/// unit its bounded job counts, and the artifact binding that makes it callable at all.
pub const GRID3D_INFERENCE_CONTRACT: semio_plugin::ArtifactInferencePayloadContract = semio_plugin::ArtifactInferencePayloadContract {
    payload_schema_id: GRID3D_INFERENCE_PAYLOAD_SCHEMA,
    input_schema: GRID3D_INFERENCE_REQUEST_SCHEMA,
    output_schema: include_str!("../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🔣️.json"),
    progress_unit: "cells",
    artifact_binding: Some(semio_plugin::ArtifactInferenceDocumentBinding { field: "", encoding: semio_framework::INFERENCE_ARTIFACT_PACK_MEMBER, required: true }),
    commit: None,
};

/// 🧭️ Stable host roster identity for the ActionBus-owned cold solve route.
pub const fn grid3d_inference_metadata() -> semio_plugin::ArtifactInferenceServiceMetadata {
    semio_plugin::ArtifactInferenceServiceMetadata {
        owner: "wfc",
        artifact_kind: "s.wfc.grid3d",
        artifact_schema: "s.wfc.grid3d",
        artifact_schema_version: 1,
        inference_schema: GRID3D_INFERENCE_TOOL_ID,
        inference_schema_version: 1,
        algorithm_version: 1,
        policy_version: 1,
        payload: Some(GRID3D_INFERENCE_CONTRACT),
    }
}

#[derive(Clone, Debug, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned)]
pub struct Grid3dInferenceRequest {
    /// 📸️ The problem, stated in full by the caller.
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub snapshot: Option<Grid3dSnapshot>,
    pub checkpoint: Option<Vec<u8>>,
}

impl Grid3dInferenceRequest {
    /// 📸️ The stated snapshot, refused by name when the request carries none.
    pub fn resolve_snapshot(&self) -> Result<Grid3dSnapshot, String> {
        self.snapshot.clone().ok_or_else(|| "s.wfc.grid3d-inference-no-snapshot:state `snapshot` / `snapshot` angeben".into())
    }
}

/// 📦️ Result rows merged into one encoded chunk, in bytes; a single larger row gets a chunk of its own.
const ENCODE_CHUNK_BYTES: usize = 8 << 10;

/// 📐️ The most bytes one encoded result row can take.
fn row_capacity(row: &Grid3dAssignment) -> Result<usize, semio_framework_value::ValueError> {
    row.tile_id.len().checked_mul(6).and_then(|bytes| bytes.checked_add(128)).and_then(usize::checked_next_power_of_two).and_then(|bytes| bytes.checked_mul(2)).ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit, "grid3d output row capacity overflow / Kapazität einer grid3d-Ausgabezeile übergelaufen"))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned)]
pub enum Grid3dInferenceStage {
    Tiles,
    Rules,
    Model,
    Mask,
    Topology,
    Fixed,
    Restore,
    Solve,
    MapCommit,
    EncodeCommit,
    Complete,
}

/// 🎚️ Narrows the domain of one restricted cell to the named tiles; unknown tiles and cells outside the grid are ignored.
pub fn restrict_domain(domains: &mut [engine::bitset::PatternSet], snapshot: &Grid3dSnapshot, tile_of: &BTreeMap<String, usize>, cell: &Grid3dRestrictedCell) {
    if cell.x >= snapshot.width || cell.y >= snapshot.height || cell.z >= snapshot.depth {
        return;
    }
    let index = (cell.z as usize * snapshot.height as usize + cell.y as usize) * snapshot.width as usize + cell.x as usize;
    let Some(domain) = domains.get_mut(index) else { return };
    domain.clear_all();
    for tile in cell.tile_ids.iter().filter_map(|id| tile_of.get(id)) {
        domain.set(engine::ids::PatternId::from_index(*tile), true);
    }
}

/// 🧵️ Worker-owned parent transaction for grid3d compile, solve, restore and authoritative mapping.
pub struct Grid3dInferenceJob {
    pub(crate) operation: semio_framework_job::Operation,
    pub(crate) snapshot: Grid3dSnapshot,
    pub(crate) stage: Grid3dInferenceStage,
    pub(crate) cursor: usize,
    pub(crate) tile_of: BTreeMap<String, usize>,
    pub(crate) tile_ids: Vec<String>,
    pub(crate) weights: Vec<f64>,
    pub(crate) builder: Option<engine::tiled::TiledModelBuilder>,
    pub(crate) relations: Vec<engine::ids::RelationId>,
    pub(crate) model: Option<engine::model::CompiledModel>,
    pub(crate) mask: Vec<bool>,
    pub(crate) masked_bits: Vec<u64>,
    pub(crate) solved_cells: usize,
    pub(crate) open_cells: usize,
    pub(crate) counted_at_us: Option<u64>,
    pub(crate) topology: Option<engine::grid3d::Grid3dTopology>,
    pub(crate) fixed: Vec<(engine::ids::NodeId, engine::ids::PatternId)>,
    pub(crate) domains: Vec<engine::bitset::PatternSet>,
    pub(crate) checkpoint: Option<Vec<u8>>,
    pub(crate) restore: Option<engine::job::WfcRestore<engine::grid3d::Grid3dTopology>>,
    pub(crate) child: Option<engine::job::WfcJob<engine::grid3d::Grid3dTopology>>,
    pub(crate) child_commit: Option<engine::job::WfcCommit>,
    pub(crate) assignments: Vec<Grid3dAssignment>,
    pub(crate) satisfiable: bool,
    pub(crate) failure: Option<engine::job::WfcFailureKind>,
    pub(crate) output: Option<semio_framework_job_payload::RetainedPayloadBuilder>,
    pub(crate) output_chunk: Option<Vec<u8>>,
    pub(crate) output_cursor: usize,
    pub(crate) output_closing: bool,
    pub(crate) output_finished: bool,
    pub(crate) output_started: bool,
    pub(crate) encoded_entries: usize,
    pub(crate) encode_total: usize,
    pub(crate) preview_units: u64,
    pub(crate) last_preview_ms: Option<u64>,
    pub(crate) publication: Option<Box<engine::job::Publication>>,
    pub(crate) lent: Grid3dInferenceJobLent,
    pub(crate) restore_done: bool,
    pub(crate) closing: bool,
    pub(crate) publish_intermediate: bool,
    pub(crate) child_end: Option<InferenceChildEnd>,
    pub(crate) output_payload: Option<semio_framework_job_payload::RetainedJobPayload>,
}

impl Grid3dInferenceJob {
    pub fn new(mut operation: semio_framework_job::Operation, request: Grid3dInferenceRequest) -> Result<Self, String> {
        let snapshot = request.resolve_snapshot()?;
        let cells = cell_count(&snapshot);
        if snapshot.tiles.len() > MAX_GRID3D_TILES
            || snapshot.rules.len() > MAX_GRID3D_RULES
            || cells > MAX_GRID3D_CELLS
            || snapshot.width == 0
            || snapshot.height == 0
            || snapshot.depth == 0
            || request.checkpoint.as_ref().is_some_and(|checkpoint| checkpoint.len() > engine::job::MAX_CHECKPOINT_BYTES)
        {
            return Err("grid3d-inference-admission-exceeded".into());
        }
        operation.seed = snapshot.seed;
        let mut masked_bits = vec![0u64; cells.div_ceil(64)];
        for cell in &snapshot.masked {
            if cell.x < snapshot.width && cell.y < snapshot.height && cell.z < snapshot.depth {
                let index = ((cell.z as usize) * snapshot.height as usize + cell.y as usize) * snapshot.width as usize + cell.x as usize;
                masked_bits[index / 64] |= 1 << (index % 64);
            }
        }
        let open_cells = cells - masked_bits.iter().map(|word| word.count_ones() as usize).sum::<usize>();
        Ok(Self {
            operation,
            snapshot,
            stage: Grid3dInferenceStage::Tiles,
            cursor: 0,
            tile_of: BTreeMap::new(),
            tile_ids: Vec::new(),
            weights: Vec::new(),
            builder: None,
            relations: Vec::new(),
            model: None,
            mask: Vec::new(),
            masked_bits,
            solved_cells: 0,
            open_cells,
            counted_at_us: None,
            topology: None,
            fixed: Vec::new(),
            domains: Vec::new(),
            checkpoint: request.checkpoint,
            restore: None,
            child: None,
            child_commit: None,
            assignments: Vec::new(),
            satisfiable: true,
            failure: None,
            output: Some(semio_framework_job_payload::RetainedPayloadBuilder::new(semio_framework_job_payload::JobPayloadStream::CommitOutput)),
            output_chunk: None,
            output_cursor: 0,
            output_closing: false,
            output_finished: false,
            output_started: false,
            encoded_entries: 0,
            encode_total: 0,
            preview_units: 0,
            last_preview_ms: None,
            publication: None,
            lent: Grid3dInferenceJobLent::Own,
            restore_done: false,
            closing: false,
            publish_intermediate: true,
            child_end: None,
            output_payload: None,
        })
    }

    pub fn operation(&self) -> semio_framework_job::Operation {
        self.operation
    }

    /// 📍️ The stage the next turn works on.
    pub fn stage(&self) -> Grid3dInferenceStage {
        self.stage
    }

    pub(crate) fn published(&self, child: engine::job::WfcJob<engine::grid3d::Grid3dTopology>) -> engine::job::WfcJob<engine::grid3d::Grid3dTopology> {
        if self.publish_intermediate { child } else { child.with_terminal_publications() }
    }

    /// 🧯️ Why the search gave up, `None` while it runs and after a solved grid.
    pub fn failure(&self) -> Option<engine::job::WfcFailureKind> {
        self.failure
    }

    pub(crate) fn validate_id(value: &str) -> Result<(), String> {
        if value.len() > MAX_GRID3D_ID_BYTES {
            Err("grid3d-inference-id-admission-exceeded".into())
        } else {
            Ok(())
        }
    }

    /// 🎚️ Bounded units the restricted domains take: one full domain per cell, then one per restriction.
    fn domain_steps(&self) -> usize {
        if self.snapshot.restricted.is_empty() { 0 } else { cell_count(&self.snapshot) + self.snapshot.restricted.len() }
    }

    pub(crate) fn progress(&self) -> (usize, usize) {
        match self.stage {
            Grid3dInferenceStage::Tiles => (self.cursor, self.snapshot.tiles.len()),
            Grid3dInferenceStage::Rules | Grid3dInferenceStage::Model => (self.cursor, self.snapshot.rules.len()),
            Grid3dInferenceStage::Mask => (self.cursor, self.snapshot.masked.len()),
            Grid3dInferenceStage::Topology => (0, 1),
            Grid3dInferenceStage::Fixed => (self.cursor, self.snapshot.pinned.len() + self.domain_steps()),
            Grid3dInferenceStage::Restore | Grid3dInferenceStage::Solve => (0, 1),
            Grid3dInferenceStage::MapCommit => (self.cursor, cell_count(&self.snapshot)),
            Grid3dInferenceStage::EncodeCommit => (self.encoded_entries, self.encode_total),
            Grid3dInferenceStage::Complete => (1, 1),
        }
    }

    pub(crate) fn stage_preview(&mut self, context: &mut semio_framework_job::StepContext<'_>) -> Grid3dInferenceJobRun {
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
        self.publication = Some(engine::job::Publication::new(engine::job::PublicationKind::Preview, preview.to_vec(), Vec::new()));
        Grid3dInferenceJobRun::Staged
    }

    /// 🧯️ Stages the fault detail as the next lent outcome.
    pub(crate) fn stage_fault(&mut self, detail: Vec<u8>) -> Grid3dInferenceJobRun {
        self.publication = Some(engine::job::Publication::new(engine::job::PublicationKind::Fault, detail, Vec::new()));
        Grid3dInferenceJobRun::Staged
    }

    /// 👁️ A preview is due once the time interval has passed, or after enough units on a spent turn, so a large turn keeps working.
    pub(crate) fn preview_due(&self, now_ms: u64, spent: bool) -> bool {
        let elapsed = self.last_preview_ms.is_none_or(|last| now_ms.saturating_sub(last) >= PARENT_PREVIEW_TIME_INTERVAL_MS);
        self.publish_intermediate && (elapsed || (spent && self.preview_units >= PARENT_PREVIEW_UNIT_INTERVAL))
    }

    pub(crate) fn advance_compile(&mut self) -> Result<(), String> {
        match self.stage {
            Grid3dInferenceStage::Tiles => {
                if let Some(tile) = self.snapshot.tiles.get(self.cursor) {
                    Self::validate_id(&tile.id)?;
                    self.tile_of.insert(tile.id.clone(), self.cursor);
                    self.tile_ids.push(tile.id.clone());
                    self.weights.push(if tile.weight.is_finite() && tile.weight > 0.0 { tile.weight } else { 1.0 });
                    self.cursor += 1;
                } else if self.snapshot.tiles.is_empty() {
                    self.stage = Grid3dInferenceStage::EncodeCommit;
                } else {
                    let mut builder = engine::tiled::TiledModelBuilder::new();
                    for weight in &self.weights {
                        builder.tile(*weight);
                    }
                    self.relations = engine::grid3d::declare_stencil_relations_3d_tiled(&mut builder, &engine::grid3d::Stencil3d::Face6).map_err(|error| format!("{error:?}"))?;
                    self.builder = Some(builder);
                    self.cursor = 0;
                    self.stage = Grid3dInferenceStage::Rules;
                }
            }
            Grid3dInferenceStage::Rules => {
                if let Some(rule) = self.snapshot.rules.get(self.cursor) {
                    Self::validate_id(&rule.tile_a_id)?;
                    Self::validate_id(&rule.tile_b_id)?;
                    if let (Some(&a), Some(&b)) = (self.tile_of.get(&rule.tile_a_id), self.tile_of.get(&rule.tile_b_id)) {
                        let builder = self.builder.as_mut().ok_or("grid3d-model-builder-missing")?;
                        let forward = self.relations[rule.direction.stencil_index()];
                        let backward = self.relations[rule.direction.opposite().stencil_index()];
                        let (a, b) = (engine::ids::TileId::from_index(a), engine::ids::TileId::from_index(b));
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
                    self.stage = Grid3dInferenceStage::Model;
                }
            }
            Grid3dInferenceStage::Model => {
                let builder = self.builder.take().ok_or("grid3d-model-builder-missing")?;
                self.model = Some(builder.compile().map_err(|error| format!("{error:?}"))?);
                self.mask = vec![true; cell_count(&self.snapshot)];
                self.cursor = 0;
                self.stage = Grid3dInferenceStage::Mask;
            }
            Grid3dInferenceStage::Mask => {
                if let Some(cell) = self.snapshot.masked.get(self.cursor) {
                    if cell.x < self.snapshot.width && cell.y < self.snapshot.height && cell.z < self.snapshot.depth {
                        let index = (cell.z as usize) * (self.snapshot.width as usize) * (self.snapshot.height as usize) + (cell.y as usize) * (self.snapshot.width as usize) + cell.x as usize;
                        self.mask[index] = false;
                    }
                    self.cursor += 1;
                } else {
                    self.cursor = 0;
                    self.stage = Grid3dInferenceStage::Topology;
                }
            }
            Grid3dInferenceStage::Topology => {
                let mask = (!self.snapshot.masked.is_empty()).then(|| std::mem::take(&mut self.mask));
                self.topology = Some(
                    engine::grid3d::Grid3dTopology::new(
                        self.snapshot.width as usize,
                        self.snapshot.height as usize,
                        self.snapshot.depth as usize,
                        &engine::grid3d::Stencil3d::Face6,
                        self.relations.clone(),
                        boundary(self.snapshot.periodic_x),
                        boundary(self.snapshot.periodic_y),
                        boundary(self.snapshot.periodic_z),
                        mask,
                    )
                    .map_err(|error| format!("{error:?}"))?,
                );
                self.cursor = 0;
                self.stage = Grid3dInferenceStage::Fixed;
            }
            Grid3dInferenceStage::Fixed => {
                if let Some(cell) = self.snapshot.pinned.get(self.cursor) {
                    Self::validate_id(&cell.tile_id)?;
                    if let (Some(topology), Some(&tile)) = (self.topology.as_ref(), self.tile_of.get(&cell.tile_id)) {
                        if let Some(node) = topology.node_at(cell.x as usize, cell.y as usize, cell.z as usize) {
                            self.fixed.push((node, engine::ids::PatternId::from_index(tile)));
                        }
                    }
                    self.cursor += 1;
                } else if self.cursor - self.snapshot.pinned.len() < self.domain_steps() {
                    let step = self.cursor - self.snapshot.pinned.len();
                    let cells = cell_count(&self.snapshot);
                    if step < cells {
                        self.domains.push(engine::bitset::PatternSet::new_full(self.tile_ids.len()));
                    } else {
                        restrict_domain(&mut self.domains, &self.snapshot, &self.tile_of, &self.snapshot.restricted[step - cells]);
                    }
                    self.cursor += 1;
                } else {
                    let initial = (!self.domains.is_empty()).then(|| std::mem::take(&mut self.domains));
                    let model = self.model.take().ok_or("grid3d-compiled-model-missing")?;
                    let topology = self.topology.take().ok_or("grid3d-compiled-topology-missing")?;
                    let fixed = std::mem::take(&mut self.fixed);
                    if let Some(checkpoint) = self.checkpoint.take() {
                        self.restore = Some(engine::job::WfcRestore::new(self.operation, model, topology.clone(), self.snapshot.solver.job_config(), initial, fixed, checkpoint)?.with_scope(None));
                        self.topology = Some(topology);
                        self.stage = Grid3dInferenceStage::Restore;
                    } else {
                        self.topology = Some(topology.clone());
                        let child = engine::job::WfcJob::new(self.operation, model, topology, self.snapshot.solver.job_config(), initial, fixed);
                        self.child = Some(self.published(child));
                        self.stage = Grid3dInferenceStage::Solve;
                    }
                    self.cursor = 0;
                }
            }
            _ => unreachable!("non-compile wfc grid3d inference stage"),
        }
        Ok(())
    }

    pub(crate) fn map_one(&mut self) -> Result<(), String> {
        let commit = self.child_commit.as_ref().ok_or("grid3d-commit-missing")?;
        let cells = cell_count(&self.snapshot);
        if self.cursor < cells {
            let width = self.snapshot.width as usize;
            let height = self.snapshot.height as usize;
            let plane = width * height;
            let z = self.cursor / plane;
            let rest = self.cursor % plane;
            let (x, y) = (rest % width, rest / width);
            let masked = self.masked_bits.get(self.cursor / 64).is_some_and(|word| word & (1 << (self.cursor % 64)) != 0);
            if !masked {
                let pattern = usize::try_from(*commit.assignment.get(self.cursor).ok_or("grid3d-commit-missing-cell")?).map_err(|_| "grid3d-commit-pattern-capacity")?;
                let tile = self.tile_ids.get(pattern).ok_or("grid3d-commit-pattern-out-of-range")?;
                self.assignments.push(Grid3dAssignment { x: x as u32, y: y as u32, z: z as u32, tile_id: tile.clone() });
            }
            self.cursor += 1;
        } else {
            self.child_commit = None;
            self.encode_total = self.assignments.len();
            self.stage = Grid3dInferenceStage::EncodeCommit;
        }
        Ok(())
    }

    /// 📤️ Encodes the result for as long as the step's own wallet and time allow.
    pub(crate) fn encode_turn(&mut self, context: &mut semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> {
        loop {
            let before = (context.retained_grant(), self.output_cursor, self.encoded_entries, self.output_chunk.is_some(), self.output_closing);
            self.encode_one(context)?;
            let stalled = before == (context.retained_grant(), self.output_cursor, self.encoded_entries, self.output_chunk.is_some(), self.output_closing);
            if stalled || self.stage != Grid3dInferenceStage::EncodeCommit || context.should_yield() || context.is_cancelled() {
                return Ok(());
            }
        }
    }

    pub(crate) fn encode_one(&mut self, context:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure> {
        use semio_framework_job::receive_original_retained_work;
        if !self.output.as_ref().expect("grid3d output builder").is_initialized() {
            let turn=self.output.as_mut().unwrap().advance_initialization(context);
            receive_original_retained_work(context,turn)?;
            return Ok(false);
        }
        if let Some(chunk)=self.output_chunk.as_ref() {
            if self.output_cursor<chunk.len() {
                let turn=self.output.as_mut().unwrap().append_original(context,chunk,&mut self.output_cursor);
                receive_original_retained_work(context,turn)?;
                return Ok(false);
            }
            let demand=semio_framework_value::RetirementDemand {release_bytes:chunk.capacity(),depth:1,..Default::default()};
            semio_framework_job::close_original_retained_step(context,demand,|_|{
                self.output_chunk=None;
                self.output_finished=self.output_closing;
                semio_framework_value::RetainedWorkOutcome {result:Ok(semio_framework_job::RetainedCloneStep::Complete(semio_framework_job::RetainedCloneProgress {copied_items:1,released_bytes:demand.release_bytes,..Default::default()})),work:1}
            })?;
            return Ok(false);
        }
        if self.output_finished {
            let output=self.output.as_mut().unwrap();
            if output.published().is_none() {
                let turn=output.seal(context);
                receive_original_retained_work(context,turn)?;
                return Ok(false);
            }
            let turn=output.take_finished(&mut self.output_payload,context.retained_grant());
            receive_original_retained_work(context,turn)?;
            if self.output_payload.is_some() {self.stage=Grid3dInferenceStage::Complete;}
            return Ok(self.output_payload.is_some());
        }
        let rows=&self.assignments[self.encoded_entries..];
        let needed=if !self.output_started {128} else if let Some(row)=rows.first() {row_capacity(row)?} else {16};
        let grant=context.retained_grant();
        if context.should_yield()||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_capacity_bytes<needed {return Ok(false);}
        let text=if !self.output_started {
            self.output_started=true;
            format!(r#"{{"satisfiable":{},"assignments":["#,self.satisfiable)
        } else if rows.is_empty() {
            self.output_closing=true;
            "]}".to_string()
        } else {
            let limit=grant.maximum_capacity_bytes.min(needed.max(ENCODE_CHUNK_BYTES));
            let mut text=String::with_capacity(limit);
            for row in rows {
                if row_capacity(row)?>limit.saturating_sub(text.len()) {break;}
                if self.encoded_entries>0 {text.push(',');}
                text.push_str(&crate::standards::v1::subsets::any::io::text::inferences::encode_inference_value(row));
                self.encoded_entries+=1;
            }
            text
        };
        self.output_chunk=Some(text.into_bytes());
        self.output_cursor=0;
        let capacity=self.output_chunk.as_ref().unwrap().capacity();
        context.consume_fuel(1);
        context.consume_retained(semio_framework_job::RetainedCloneProgress {copied_items:1,retained_capacity_bytes:capacity,..Default::default()})?;
        Ok(false)
    }

}

/// 🚦️ What one bounded run decided before any outcome is lent.
pub(crate) enum Grid3dInferenceJobRun {
    Yield,
    Cancelled,
    Staged,
    StepRestore,
    StepChild,
    StepOutput,
}

/// 🤝️ Which retained owner produced the outcome currently on loan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Grid3dInferenceJobLent {
    Own,
    Restore,
    Child,
}

/// 🏁️ How the child solve ended; both ends are consumed here and never lent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum InferenceChildEnd {
    Complete,
    Failed(engine::job::WfcFailureKind),
}

impl Grid3dInferenceJob {
    /// ⏭️ Consumes the child's end: its commit is taken, its sealed state payload stays lent from the child until close.
    fn finish_child(&mut self, context: &mut semio_framework_job::StepContext<'_>, end: InferenceChildEnd) -> Grid3dInferenceJobRun {
        match end {
            InferenceChildEnd::Complete => {
                self.child_commit = self.child.as_mut().expect("WFC child").take_completed_commit();
                self.cursor = 0;
                self.stage = Grid3dInferenceStage::MapCommit;
            }
            InferenceChildEnd::Failed(kind) => {
                self.failure = Some(kind);
                self.satisfiable = false;
                self.encode_total = 0;
                self.stage = Grid3dInferenceStage::EncodeCommit;
            }
        }
        if self.publish_intermediate { self.stage_preview(context) } else { self.run(context) }
    }

    /// ⏭️ Runs the bounded compile, map and encode spans; a child or restore turn is requested, never taken here.
    fn run(&mut self, context: &mut semio_framework_job::StepContext<'_>) -> Grid3dInferenceJobRun {
        loop {
            context.set_stage(match self.stage {
                Grid3dInferenceStage::Tiles => "wfc.grid3d.infer.tiles",
                Grid3dInferenceStage::Rules => "wfc.grid3d.infer.rules",
                Grid3dInferenceStage::Model => "wfc.grid3d.infer.model",
                Grid3dInferenceStage::Mask => "wfc.grid3d.infer.mask",
                Grid3dInferenceStage::Topology => "wfc.grid3d.infer.topology",
                Grid3dInferenceStage::Fixed => "wfc.grid3d.infer.fixed",
                Grid3dInferenceStage::Restore => "wfc.grid3d.infer.restore",
                Grid3dInferenceStage::Solve => "wfc.grid3d.infer.solve",
                Grid3dInferenceStage::MapCommit => "wfc.grid3d.infer.map-commit",
                Grid3dInferenceStage::EncodeCommit => "wfc.grid3d.infer.encode-commit",
                Grid3dInferenceStage::Complete => "wfc.grid3d.infer.complete",
            });
            match self.stage {
                Grid3dInferenceStage::Tiles | Grid3dInferenceStage::Rules | Grid3dInferenceStage::Model | Grid3dInferenceStage::Mask | Grid3dInferenceStage::Topology | Grid3dInferenceStage::Fixed => {
                    if let Err(error) = self.advance_compile() {
                        return self.stage_fault(error.into_bytes());
                    }
                }
                Grid3dInferenceStage::Restore => {
                    if self.restore_done {
                        self.child = self.restore.as_mut().expect("restore job").take_job().map(|child| self.published(child));
                        if let Some(restore)=self.restore.as_mut() {restore.begin_close();}
                        self.restore_done = false;
                        self.stage = Grid3dInferenceStage::Solve;
                        if self.publish_intermediate {
                            return self.stage_preview(context);
                        }
                        continue;
                    }
                    return Grid3dInferenceJobRun::StepRestore;
                }
                Grid3dInferenceStage::Solve => {
                    let Some(end) = self.child_end.take() else {
                        return Grid3dInferenceJobRun::StepChild;
                    };
                    return self.finish_child(context, end);
                }
                Grid3dInferenceStage::MapCommit => {
                    if let Err(error) = self.map_one() {
                        return self.stage_fault(error.into_bytes());
                    }
                }
                Grid3dInferenceStage::EncodeCommit => return Grid3dInferenceJobRun::StepOutput,
                Grid3dInferenceStage::Complete => unreachable!("complete returns immediately"),
            }
            context.consume_fuel(1);
            self.preview_units = self.preview_units.saturating_add(1);
            if context.is_cancelled() {
                return Grid3dInferenceJobRun::Cancelled;
            }
            let now_us = context.now_us();
            let spent = context.fuel_exhausted() || now_us.is_none_or(|now_us| now_us >= context.deadline_us());
            if now_us.is_some_and(|now_us| self.preview_due(now_us / 1_000, spent)) {
                return self.stage_preview(context);
            }
            if context.should_yield() {
                return Grid3dInferenceJobRun::Yield;
            }
        }
    }

    /// 🤝️ Closes the lent preview or fault turn by turn from the next step's own wallet.
    fn retire_delivered<'a>(&'a mut self, context: &mut semio_framework_job::StepContext<'_>) -> Result<Option<semio_framework_job::JobOutcomeBorrow<'a>>, semio_framework_job::OriginalTurnFailure> {
        engine::job::close_publication_step(&mut self.publication,context)?;
        Ok(None)
    }

    /// 📏️ Quotes the next close turn in the order the ladder spends them.
    fn close_demands(&self) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        let nested = |mut demand: semio_framework_value::RetirementDemand| -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
            demand.depth = demand.depth.checked_add(1).ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit, "inference close depth overflow / Tiefe beim Schließen der Inferenz übergelaufen"))?;
            Ok(demand)
        };
        if self.publication.is_some() {return engine::job::publication_retirement_demands(&self.publication);}
        if let Some(output) = self.output.as_ref() {
            return if output.terminal_is_empty() { Ok(semio_framework_value::RetirementDemand { depth: 1, ..Default::default() }) } else { nested(output.retirement_demands()?) };
        }
        if let Some(payload) = self.output_payload.as_ref() {
            return if payload.terminal_is_empty() { Ok(semio_framework_value::RetirementDemand { depth: 1, ..Default::default() }) } else { nested(payload.retirement_demands()?) };
        }
        if let Some(restore) = self.restore.as_ref() {
            if restore.terminal_is_empty() {return Ok(semio_framework_value::RetirementDemand {depth:1,..Default::default()});}
            return Ok(semio_framework_value::RetirementDemand { copy_bytes: restore.next_close_copy_byte_demand()?, capacity_bytes: restore.next_close_capacity_byte_demand(0)?, release_bytes: restore.next_close_release_byte_demand()?, depth: restore.next_close_depth_demand()?.saturating_add(1) });
        }
        if let Some(child) = self.child.as_ref() {
            if child.terminal_is_empty() {return Ok(semio_framework_value::RetirementDemand {depth:1,..Default::default()});}
            return Ok(semio_framework_value::RetirementDemand { copy_bytes: child.next_close_copy_byte_demand()?, capacity_bytes: child.next_close_capacity_byte_demand(0)?, release_bytes: child.next_close_release_byte_demand()?, depth: child.next_close_depth_demand()?.saturating_add(1) });
        }
        if let Some(chunk)=self.output_chunk.as_ref() {return Ok(semio_framework_value::RetirementDemand {release_bytes:chunk.capacity(),depth:1,..Default::default()});}
        Ok(semio_framework_value::RetirementDemand::default())
    }
}

impl Grid3dInferenceJob {
    /// 🪜️ The step body; its value refusals are lifted into the original failure at the trait boundary.
    fn step_value<'a>(&'a mut self, context: &mut semio_framework_job::StepContext<'_>) -> Result<Option<semio_framework_job::JobOutcomeBorrow<'a>>, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_job::JobOutcomeBorrow;
        if self.publication.as_ref().is_some_and(|publication| publication.needs_retirement()) {
            return self.retire_delivered(context);
        }
        if context.is_cancelled() || (self.closing && self.restore.is_none() && self.child.is_none()) {
            return JobOutcomeBorrow::admit_cancelled(context).map_err(Into::into);
        }
        if context.operation() != self.operation.operation || context.generation() != self.operation.generation {
            self.stage_fault(b"stale-wfc-grid3d-inference-operation".to_vec());
        }
        if self.publication.is_some() {
            self.lent = Grid3dInferenceJobLent::Own;
            return self.publication.as_mut().expect("a staged inference publication").poll(context);
        }
        if self.output_payload.is_some() {
            return JobOutcomeBorrow::admit_complete(context, self.child.as_ref().and_then(|child| child.commit_state()), self.output_payload.as_ref()).map_err(Into::into);
        }
        match self.run(context) {
            Grid3dInferenceJobRun::Yield | Grid3dInferenceJobRun::Staged => Ok(None),
            Grid3dInferenceJobRun::Cancelled => JobOutcomeBorrow::admit_cancelled(context).map_err(Into::into),
            Grid3dInferenceJobRun::StepRestore => {
                let result = self.restore.as_mut().expect("restore job").step_value(context)?;
                if matches!(result, Some(JobOutcomeBorrow::Complete { .. })) {
                    self.restore_done = true;
                    return Ok(None);
                }
                self.lent = Grid3dInferenceJobLent::Restore;
                Ok(result)
            }
            Grid3dInferenceJobRun::StepOutput => {self.encode_turn(context)?;Ok(None)}
            Grid3dInferenceJobRun::StepChild => {
                let result = self.child.as_mut().expect("WFC child").step_value(context)?;
                let end = if matches!(result, Some(JobOutcomeBorrow::Complete { .. })) {
                    Some(InferenceChildEnd::Complete)
                } else {
                    if let Some(JobOutcomeBorrow::Fault { detail, .. }) = &result {
                        [engine::job::WfcFailureKind::Unsatisfiable, engine::job::WfcFailureKind::BacktrackBudgetExhausted, engine::job::WfcFailureKind::AttemptsExhausted].into_iter().find(|kind| engine::job::payload_equals(detail, kind.code().as_bytes())).map(InferenceChildEnd::Failed)
                    } else {
                        None
                    }
                };
                if let Some(end) = end {
                    self.child_end = Some(end);
                    return Ok(None);
                }
                self.lent = Grid3dInferenceJobLent::Child;
                Ok(result)
            }
        }
    }
}

impl Grid3dInferenceJob {
    /// 🏁️ Solves for a caller that reads only the result: the solver publishes no intermediate state on the way.
    pub fn with_terminal_publications(mut self) -> Self {
        self.publish_intermediate = false;
        self
    }
}

/// 🛣️ The production service of `s.wfc.grid3d.solve`.
pub fn grid3d_inference_service() -> semio_plugin::ArtifactInferenceService {
    semio_plugin::retained_job_inference_service::<Grid3dInferenceJob>(grid3d_inference_metadata())
}

impl Grid3dInferenceJob {
    /// 🧩️ Every unmasked cell the solver has decided, in cell order, with its tile.
    fn decided(&self) -> impl Iterator<Item = (usize, &String)> + '_ {
        self.child.iter().flat_map(move |child| {
            child.domain_counts().iter().enumerate().filter_map(move |(node, count)| {
                let masked = self.masked_bits.get(node / 64).is_some_and(|word| word & (1 << (node % 64)) != 0);
                if *count != 1 || masked {
                    return None;
                }
                let pattern = child.domain(engine::ids::NodeId::from_index(node))?.first_set()?;
                self.tile_ids.get(pattern.get() as usize).map(|tile| (node, tile))
            })
        })
    }

    /// 🔢️ Recounts the decided cells, at most once per interval.
    pub fn count_decided(&mut self, now_us: Option<u64>) {
        if self.child.is_none() || self.counted_at_us.zip(now_us).is_some_and(|(at, now)| now.saturating_sub(at) < DECIDED_COUNT_INTERVAL_US) {
            return;
        }
        self.solved_cells = self.decided().count();
        self.counted_at_us = now_us;
    }
}

impl semio_plugin::RetainedInferenceJob for Grid3dInferenceJob {
    fn admit(operation: semio_framework_job::Operation, document_pack: &[u8], request: semio_plugin::SeededInferenceRequest) -> Result<Self, String> {
        let mut snapshot = <Grid3dSnapshot as pack::snapshot::ArtifactPack>::decode_pack(document_pack).map_err(|error| format!("grid3d-document:{error:?}"))?;
        if let Some(seed) = request.seed {
            snapshot.seed = seed;
        }
        Self::new(operation, Grid3dInferenceRequest { snapshot: Some(snapshot), checkpoint: request.checkpoint })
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
            _ => {
                let now_us = cx.now_us();
                self.count_decided(now_us);
                return Ok(semio_plugin::InferenceJobTurn::Working);
            }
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
        (self.solved_cells, self.open_cells)
    }

    fn partial(&self) -> Option<Vec<u8>> {
        let width = (self.snapshot.width as usize).max(1);
        let height = (self.snapshot.height as usize).max(1);
        let mut room = GRID3D_PARTIAL_MAXIMUM_TEXT_BYTES;
        let assignments = self
            .decided()
            .map(|(node, tile)| Grid3dAssignment { x: (node % width) as u32, y: (node / width % height) as u32, z: (node / width / height) as u32, tile_id: tile.clone() })
            .map_while(|row| {
                room = room.checked_sub(semio_framework_pack_json::to_json_string(&row).len() + 1)?;
                Some(row)
            })
            .collect();
        Some(semio_framework_pack_json::to_json_string(&Grid3dInferenceCommit { satisfiable: true, assignments }).into_bytes())
    }
}

impl InteractiveJob for Grid3dInferenceJob {
    fn step<'a>(&'a mut self,context:&mut semio_framework_job::StepContext<'_>,_claim:&mut semio_framework_job::OriginalJobReturnClaim)->semio_framework_job::InteractiveJobStep<'a>{semio_framework_job::InteractiveJobStep::from_callback(self.step_value(context))}

    fn borrow_outcome<'a>(&'a self, descriptor: &'a semio_framework_job::JobOutcomeDescriptor) -> Result<semio_framework_job::JobOutcomeView<'a>, semio_framework_value::ValueError> {
        use semio_framework_job::JobOutcomeKind;
        let absent = || semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "inference outcome has no retained owner / Inferenzergebnis hat keinen haltenden Besitzer");
        match descriptor.kind() {
            JobOutcomeKind::Yield => descriptor.yielded(),
            JobOutcomeKind::Cancelled => descriptor.cancelled(),
            JobOutcomeKind::Complete => descriptor.complete(self.child.as_ref().and_then(|child| child.commit_state()), self.output_payload.as_ref()),
            _ => match self.lent {
                Grid3dInferenceJobLent::Own => self.publication.as_ref().ok_or_else(absent)?.borrow_outcome(descriptor),
                Grid3dInferenceJobLent::Restore => self.restore.as_ref().ok_or_else(absent)?.borrow_outcome(descriptor),
                Grid3dInferenceJobLent::Child => self.child.as_ref().ok_or_else(absent)?.borrow_outcome(descriptor),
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
                let step=engine::job::close_publication_step(&mut self.publication,cx)?;
                return Ok(match step {InteractiveJobCloseStep::Complete {progress}=>InteractiveJobCloseStep::Pending {progress},step=>step});
            }
            if let Some(output) = self.output.as_mut() {
                if output.terminal_is_empty() {
                    cx.consume_fuel(1);
                    self.output = None;
                    return Ok(InteractiveJobCloseStep::Pending { progress: one });
                }
                let demand=output.retirement_demands().map_err(|error|semio_framework_job::OriginalTurnFailure::debit_original(error,cx))?;
                return semio_framework_job::close_original_effect_step(cx,demand,|effect|semio_framework_value::RetainedWorkPoll::Complete(output.close_step(effect)));
            }
            if let Some(payload) = self.output_payload.as_mut() {
                if payload.terminal_is_empty() {
                    cx.consume_fuel(1);
                    self.output_payload = None;
                    return Ok(InteractiveJobCloseStep::Pending { progress: one });
                }
                let demand=payload.retirement_demands().map_err(|error|semio_framework_job::OriginalTurnFailure::debit_original(error,cx))?;
                return semio_framework_job::close_original_effect_step(cx,demand,|effect|semio_framework_value::RetainedWorkPoll::Complete(payload.close_step(effect)));
            }
            if let Some(restore) = self.restore.as_mut() {
                if restore.terminal_is_empty() {cx.consume_fuel(1);self.restore=None;return Ok(InteractiveJobCloseStep::Pending {progress:one});}
                let step = cx.with_retained_loan(child_grant, |same| restore.close_step(same))?;
                return Ok(match step {
                    InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress },
                    step => step,
                });
            }
            if let Some(child) = self.child.as_mut() {
                if child.terminal_is_empty() {cx.consume_fuel(1);self.child=None;return Ok(InteractiveJobCloseStep::Pending {progress:one});}
                let step = cx.with_retained_loan(child_grant, |same| child.close_step(same))?;
                return Ok(match step {
                    InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress },
                    step => step,
                });
            }
            if let Some(chunk)=self.output_chunk.take() {let released_bytes=chunk.capacity();drop(chunk);cx.consume_fuel(1);return Ok(InteractiveJobCloseStep::Pending {progress:RetainedCloneProgress {released_bytes,..one}});}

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

pub struct Grid3dInferenceJobFactory {
    keys: [semio_framework::ToolFactoryKey; 1],
}

impl Default for Grid3dInferenceJobFactory {
    fn default() -> Self {
        Self { keys: [semio_framework::ToolFactoryKey::new(GRID3D_INFERENCE_JOB_KIND, GRID3D_INFERENCE_TOOL_ID)] }
    }
}

impl semio_framework::ToolJobFactory for Grid3dInferenceJobFactory {
    type Payload = Grid3dInferenceRequest;
    type Job = Grid3dInferenceJob;

    fn keys(&self) -> &[semio_framework::ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        GRID3D_INFERENCE_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> semio_framework::InteractiveJobClassification {
        semio_framework::InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> semio_framework::ToolExecutionContract {
        semio_framework::ToolExecutionContract::resumable(16 << 20, MAX_GRID3D_TILES + MAX_GRID3D_RULES + MAX_GRID3D_CELLS, 4_096, MAX_GRID3D_OUTPUT_BYTES, 7_500, 1, 1)
    }

    semio_plugin::retained_command::typed_tool_job_factory_admission!(|operation, payload| Grid3dInferenceJob::new(operation, payload));
}

/// 💡️ Descriptor for the `s.wfc.grid3d` solve inference — five handcrafted facet leaves.
pub fn grid3d_artifact_inference_descriptor() -> ::semio_framework_schema_registry::ArtifactInferenceDescriptor {
    ::semio_framework_schema_registry::ArtifactInferenceDescriptor {
        id: "s.wfc.grid3d.solve",
        inference: ::semio_framework_schema_registry::FacetLeaves {
            rust: include_str!("../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🦀️.rs"),
            typescript: include_str!("../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🟦️.ts"),
            graphql: include_str!("../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🔗️.graphql"),
            json_schema: include_str!("../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🔣️.json"),
            proto: include_str!("../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🛰️.proto"),
        },
    }
}

pub fn register_grid3d_inference_factory(bus: &semio_framework::ActionBus) -> Result<(), semio_framework::ToolRegistrationError> {
    bus.register_once(Grid3dInferenceJobFactory::default())
}

/// 🗣️ Every refusal of a solve: its code, what happened and what to do next, in English and German.
pub const REFUSALS: [(&str, &str, &str); 17] = [
    ("wfc-unsatisfiable", "No solution fits these rules. Relax a rule or remove a pin, then solve again.", "Keine Lösung erfüllt diese Regeln. Eine Regel lockern oder eine angeheftete Zelle lösen und erneut starten."),
    ("wfc-backtrack-budget-exhausted", "The search gave up after too many backtracks. Raise the backtrack limit or relax the rules.", "Die Suche wurde nach zu vielen Rücksprüngen abgebrochen. Rücksprunggrenze erhöhen oder Regeln lockern."),
    ("wfc-attempts-exhausted", "Every attempt ran into a contradiction. Allow more attempts or relax the rules.", "Jeder Versuch endete in einem Widerspruch. Mehr Versuche erlauben oder Regeln lockern."),
    ("wfc-commit-too-large", "The grid is too large for one result. Reduce its size to at most 262,144 cells.", "Das Raster ist zu groß für ein Ergebnis. Auf höchstens 262.144 Zellen verkleinern."),
    ("wfc-memory-exhausted", "There is not enough memory to finish. Close other work or reduce the grid.", "Der Speicher reicht zum Abschließen nicht aus. Andere Arbeiten schließen oder das Raster verkleinern."),
    ("wfc-job-superseded", "The document changed while solving. Solve again.", "Das Dokument wurde während des Lösens geändert. Erneut lösen."),
    ("wfc-internal-error", "The solver stopped because of an internal error. Solve again.", "Der Löser wurde durch einen internen Fehler beendet. Erneut lösen."),
    ("wfc-checkpoint-state-absent", "No saved state exists for this solve, because it was too large to save. Start the solve again.", "Für diesen Lösevorgang gibt es keinen gespeicherten Zustand, weil er zum Speichern zu groß war. Den Lösevorgang neu starten."),
    ("wfc-checkpoint-input-mismatch", "The saved state belongs to another document or rule set. Start the solve again.", "Der gespeicherte Zustand gehört zu einem anderen Dokument oder Regelsatz. Den Lösevorgang neu starten."),
    ("wfc-checkpoint-pins-mismatch", "The pinned cells changed since the state was saved. Start the solve again.", "Die angehefteten Zellen wurden seit dem Speichern geändert. Den Lösevorgang neu starten."),
    ("wfc-checkpoint-restrictions-mismatch", "The cell restrictions changed since the state was saved. Start the solve again.", "Die Zelleinschränkungen wurden seit dem Speichern geändert. Den Lösevorgang neu starten."),
    ("wfc-checkpoint-scope-mismatch", "The selection changed since the state was saved. Start the solve again.", "Die Auswahl wurde seit dem Speichern geändert. Den Lösevorgang neu starten."),
    ("wfc-checkpoint-version-mismatch", "The saved state is from another version of the solver. Start the solve again.", "Der gespeicherte Zustand stammt von einer anderen Version des Lösers. Den Lösevorgang neu starten."),
    ("wfc-checkpoint-truncated", "The saved state is damaged. Start the solve again.", "Der gespeicherte Zustand ist beschädigt. Den Lösevorgang neu starten."),
    ("wfc-solve-budget-exhausted", "The solve used up its work budget. The decided cells are kept. Solve the open cells again or reduce the grid.", "Der Lösevorgang hat sein Arbeitsbudget aufgebraucht. Die entschiedenen Zellen bleiben erhalten. Die offenen Zellen erneut lösen oder das Raster verkleinern."),
    ("wfc-solve-deadline-exceeded", "The solve ran out of time. The decided cells are kept. Solve the open cells again or reduce the grid.", "Die Zeit für den Lösevorgang ist abgelaufen. Die entschiedenen Zellen bleiben erhalten. Die offenen Zellen erneut lösen oder das Raster verkleinern."),
    ("wfc-solve-host-refused", "The solver could not start. Close other work and solve again.", "Der Löser konnte nicht starten. Andere Arbeiten schließen und erneut lösen."),
];

/// 🗣️ The row of a refusal code; another checkpoint code is a damaged state, any other one an internal error.
pub fn refusal_index(code: &str) -> usize {
    let fallback = if code.starts_with("wfc-checkpoint-") { "wfc-checkpoint-truncated" } else { "wfc-internal-error" };
    REFUSALS.iter().position(|row| row.0 == code).or_else(|| REFUSALS.iter().position(|row| row.0 == fallback)).unwrap_or(0)
}

/// ⛽️ The retained items, fuel and microseconds a headless solve of `cells` cells over `patterns` tiles may spend.
pub fn headless_budget(cells: u64, patterns: u64) -> (u64, u64, u64) {
    let work = cells.saturating_mul(patterns);
    (work.saturating_mul(16).max(16_000_000), work.saturating_mul(64).max(100_000_000), work.max(60_000_000))
}

/// 🏁️ Explicit headless adapter over the same complete parent job the public factory hands out.
#[cfg(any(test, feature = "testkit"))]
pub fn solve(snapshot: &Grid3dSnapshot) -> Result<Grid3dInferenceCommit, semio_s_plugin_wfc_engine::job::HeadlessFailure<Grid3dInferenceJob, Grid3dInferenceCommit>> {
    solve_with_clock(snapshot, semio_framework_job::default_now_us)
}

/// 🧮️ The same headless adapter driven by an injected clock, so correctness laws run on
/// [`semio_framework_job::logical_now_us`] and never on a descheduled thread's wall clock.
#[cfg(any(test, feature = "testkit"))]
pub fn solve_with_clock(snapshot: &Grid3dSnapshot, now_us: fn() -> Option<u64>) -> Result<Grid3dInferenceCommit, semio_s_plugin_wfc_engine::job::HeadlessFailure<Grid3dInferenceJob, Grid3dInferenceCommit>> {
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(1), snapshot.seed);
    let job = Grid3dInferenceJob::new(operation, Grid3dInferenceRequest { snapshot: Some(snapshot.clone()), checkpoint: None }).map_err(semio_s_plugin_wfc_engine::job::HeadlessFailure::rejected)?.with_terminal_publications();
    let cells = u64::from(snapshot.width) * u64::from(snapshot.height) * u64::from(snapshot.depth);
    let (items, lifetime_fuel, lifetime_budget_us) = headless_budget(cells, snapshot.tiles.len() as u64);
    engine::job::run_headless_supervised(
        job,
        operation,
        now_us,
        engine::job::HeadlessSite { site: "wfc.grid3d.inference.headless", label: "grid3d-inference-headless", stage: semio_framework_job::InteractiveStage::UserVisibleSimStep, fuel_per_step: HEADLESS_FUEL_PER_STEP, step_budget_us: HEADLESS_STEP_BUDGET_US,
            retained_stock: semio_framework_job::RetainedCloneGrant { maximum_items: usize::try_from(items).unwrap_or(usize::MAX), maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, maximum_depth: 256 },
            lifetime_fuel, lifetime_budget_us,
        },
        |_job| None,
        |_job, outcome| {
            let output = match outcome {
                semio_s_plugin_wfc_engine::job::HeadlessOutcome::Complete(bytes) => bytes,
                semio_s_plugin_wfc_engine::job::HeadlessOutcome::Fault(bytes) => return Err(String::from_utf8_lossy(bytes).into_owned()),
                semio_s_plugin_wfc_engine::job::HeadlessOutcome::Cancelled => return Err("grid3d-inference-cancelled".into()),
            };
            std::str::from_utf8(output)
                .map_err(|error| format!("grid3d-invalid-commit:{error}"))
                .and_then(|text| crate::standards::v1::subsets::any::io::text::inferences::decode_inference_value::<Grid3dInferenceCommit>(text).map_err(|error| format!("grid3d-invalid-commit:{error}")))
        },
    )
}
