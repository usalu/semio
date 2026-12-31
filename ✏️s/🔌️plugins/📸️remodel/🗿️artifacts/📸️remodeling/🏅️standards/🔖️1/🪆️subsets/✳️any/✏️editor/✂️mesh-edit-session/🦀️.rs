//! ✂️ The mesh-editing tool run: [`MeshEditPipeline`] reads the stored mesh leaf by leaf, edits it in bounded slices and
//! encodes the result as durable content plus one `replace-mesh-result`; the run and revalidate jobs drive it. Everything
//! stays provisional until the framework finalizes it as one undoable edit.

use semio_framework::MeshData;
use semio_framework_job::{InteractiveJob, InteractiveJobCloseStep, JobOutcomeBorrow, JobOutcomeDescriptor, JobOutcomeKind, JobOutcomeView, StepContext};
use semio_framework_job_publication::{JobPublicationKind, RetainedJobPublication};
use semio_framework_tool_run::{ToolRunCounter, ToolRunIdentity, ToolRunProgress, ToolRunState, ToolRunStepArg, ToolRunStepKind, ToolRunStepRing, ToolRunTickWriter, ToolRunVerdict, TOOL_RUN_REASON_CONFLICT};
use semio_framework_value::{retained_clone::{RetainedCloneProgress, RetainedCloneStep}, ValueError, ValueRefusalKind};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::mesh_edit::{EditReport, EditableMesh, MeshEdit, MeshEditOperation, MeshEditPlan};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::face_selection::mesh_key;
use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::remodeling_result_faces;
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::mesh_edit_run::{MeshEditRunCounter, MeshEditRunReason, MeshEditRunStage};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{apply_mesh_chunk, bounded_remodeling_mesh_chunk, bounded_remodeling_mesh_chunk_count, mesh_is_within_resolution_envelope, remodeling_mesh_content_handle, remodeling_mesh_content_handle_parts, ByteBuffer, Float32Buffer, MeshPacking, RemodelingContentDigest, RemodelingContentKind, RemodelingMesh, RemodelingSnapshot, REMODELING_DURABLE_CHUNK_RAW_BYTES};
use semio_s_artifact_remodel_remodeling_mut_media::standards::v1::subsets::any::schema::mutations::append_content::{self, AppendContent};
use semio_s_artifact_remodel_remodeling_mut_results::standards::v1::subsets::any::schema::mutations::replace_mesh_result::replace_mesh_result;
use semio_s_artifact_remodel_remodeling_mut_results::standards::v1::subsets::any::schema::mutations::commit_reconstruction::{commit_reconstruction, CommitReconstruction};
use semio_s_artifact_remodel_remodeling_mut_results::standards::v1::subsets::any::schema::mutations::replace_dense::replace_dense;
use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::RemodelingMutation;
use std::collections::VecDeque;
use std::sync::Arc;

/// 🧱️ Leaves one `append-content` op carries.
const LEAVES_PER_OP: usize = 16;
/// 🔢️ Scalars of one unpacked leaf behind its field tag.
const LEAF_SCALARS: usize = (REMODELING_DURABLE_CHUNK_RAW_BYTES - 1) / 4;
/// 🧺️ Vertices or triangles one conversion unit copies.
const CONVERT_BATCH: usize = 65_536;
/// 🪛️ Items one unit of the edit processes.
const EDIT_SLICE: usize = 4_096;
/// 📣️ Microseconds between two previews.
const PREVIEW_INTERVAL_US: u64 = 50_000;
/// 🚰️ Pending tick bytes after which a preview leaves at once: provisional ops of a large mesh outgrow one tick.
const TICK_FLUSH_BYTES: usize = 64 * 1024;

#[path = "☁️cloud-crop/🦀️.rs"]
mod cloud_crop;
use cloud_crop::CloudCrop;

/// 🔑️ What a run edits, compared again before it is finalized: the mesh, and for a crop also both clouds.
fn edit_inputs(scene: &RemodelingSnapshot, crop: bool) -> Vec<u8> {
    let mesh = scene.results.mesh.mesh.child_id.as_str();
    if !crop {
        return mesh.as_bytes().to_vec();
    }
    let cloud = |points: Option<&Float32Buffer>| match points {
        Some(Float32Buffer::Content { content_id, .. }) => content_id.clone(),
        Some(Float32Buffer::Inline { values }) => values.len().to_string(),
        None => String::new(),
    };
    format!("crop|{mesh}|{}|{}", cloud(scene.results.sparse.as_ref().map(|cloud| &cloud.points)), cloud(scene.results.dense.as_ref().map(|cloud| &cloud.positions))).into_bytes()
}

//#region 🧱️Encoding
/// 🧱️ Field-tagged mesh leaves under construction, one per step, positions, normals, colours, indices and texture
/// coordinates in that order.
pub struct MeshLeaves {
    mesh: MeshData,
    packing: MeshPacking,
    field: u8,
    at: usize,
    leaves: Vec<Vec<u8>>,
    digest: RemodelingContentDigest,
    bytes: usize,
}

impl MeshLeaves {
    /// 🌱️ Admits a mesh the document can hold; `None` when it cannot be stored.
    pub fn new(mesh: MeshData) -> Option<Self> {
        if !mesh_is_within_resolution_envelope(&mesh) || mesh.indices.is_empty() {
            return None;
        }
        let packing = MeshPacking::of(&mesh);
        Some(Self { mesh, packing, field: 0, at: 0, leaves: Vec::new(), digest: RemodelingContentDigest::default(), bytes: 0 })
    }

    fn push(&mut self, leaf: Vec<u8>) {
        self.digest.record(&leaf);
        self.bytes += leaf.len();
        self.leaves.push(leaf);
    }

    /// ⏭️ Encodes one leaf; `false` once the mesh is encoded.
    pub fn step(&mut self) -> bool {
        fn words<T: Copy>(values: &[T], at: usize, bytes: impl Fn(T) -> [u8; 4]) -> (Vec<u8>, usize) {
            let window = &values[at.min(values.len())..values.len().min(at + LEAF_SCALARS)];
            (window.iter().flat_map(|value| bytes(*value)).collect(), window.len())
        }
        while self.field < 5 {
            if let Some((leaf, used)) = self.packing.leaf(&self.mesh, self.field, self.at) {
                if used == 0 {
                    self.field += 1;
                    self.at = 0;
                    continue;
                }
                self.at += used;
                self.push(leaf);
                return true;
            }
            let (values, used) = match self.field {
                0 => words(&self.mesh.positions, self.at, f32::to_le_bytes),
                1 => words(&self.mesh.normals, self.at, f32::to_le_bytes),
                2 => words(&self.mesh.colors, self.at, f32::to_le_bytes),
                3 => words(&self.mesh.indices, self.at, u32::to_le_bytes),
                _ => words(&self.mesh.uvs, self.at, f32::to_le_bytes),
            };
            if used == 0 {
                self.field += 1;
                self.at = 0;
                continue;
            }
            self.at += used;
            let mut leaf = Vec::with_capacity(values.len() + 1);
            leaf.push(self.field);
            leaf.extend_from_slice(&values);
            self.push(leaf);
            return true;
        }
        false
    }

    /// 🏁️ The content id, leaf count and `append-content` ops of the encoded mesh; `None` beyond the mesh content envelope.
    pub fn finish(self) -> Option<(String, u64, Vec<RemodelingMutation>)> {
        if self.leaves.len() > RemodelingContentKind::Mesh.max_chunks() || self.bytes > RemodelingContentKind::Mesh.max_bytes() {
            return None;
        }
        let content_id = self.digest.content_id(RemodelingContentKind::Mesh);
        let count = self.leaves.len() as u64;
        let mut ops = Vec::with_capacity(self.leaves.len().div_ceil(LEAVES_PER_OP));
        let mut leaves = self.leaves.into_iter();
        for first in (0..count).step_by(LEAVES_PER_OP) {
            let chunks = leaves.by_ref().take(LEAVES_PER_OP).map(ByteBuffer).collect();
            ops.push(append_content::append_content(AppendContent { content_id: content_id.clone(), kind: RemodelingContentKind::Mesh, mime: None, width: 0, height: 0, first, chunks }));
        }
        Some((content_id, count, ops))
    }
}
//#endregion 🧱️Encoding

//#region 🔀️Conversion
/// ↘️ Copies vertices and triangles `at..at + batch` of `mesh` into `out`; colours keep their first three channels.
fn unpack_slice(mesh: &MeshData, out: &mut EditableMesh, at: usize, batch: usize) {
    let vertices = mesh.positions.len() / 3;
    let triangles = mesh.indices.len() / 3;
    let range = |length: usize, stride: usize| (at.min(length) * stride)..(at.saturating_add(batch).min(length) * stride);
    out.positions.extend_from_slice(mesh.positions[range(vertices, 3)].as_chunks::<3>().0);
    if mesh.normals.len() == vertices * 3 {
        out.normals.extend_from_slice(mesh.normals[range(vertices, 3)].as_chunks::<3>().0);
    }
    if mesh.uvs.len() == vertices * 2 {
        out.uvs.extend_from_slice(mesh.uvs[range(vertices, 2)].as_chunks::<2>().0);
    }
    if vertices > 0 && !mesh.colors.is_empty() {
        let stride = mesh.colors.len() / vertices;
        out.colors.extend(mesh.colors[range(vertices, stride)].chunks_exact(stride).map(|color| [color[0], color[1], color[2]]));
    }
    out.indices.extend_from_slice(mesh.indices[range(triangles, 3)].as_chunks::<3>().0);
}

/// ↗️ Copies vertices and triangles `at..at + batch` of `edited` into `out`.
fn pack_slice(edited: &EditableMesh, out: &mut MeshData, at: usize, batch: usize) {
    fn window<T>(values: &[T], at: usize, batch: usize) -> &[T] {
        &values[at.min(values.len())..at.saturating_add(batch).min(values.len())]
    }
    out.positions.extend(window(&edited.positions, at, batch).iter().flatten());
    out.normals.extend(window(&edited.normals, at, batch).iter().flatten());
    out.uvs.extend(window(&edited.uvs, at, batch).iter().flatten());
    out.colors.extend(window(&edited.colors, at, batch).iter().flatten());
    out.indices.extend(window(&edited.indices, at, batch).iter().flatten());
}
//#endregion 🔀️Conversion

//#region 🔁️Pipeline
/// 📤️ What one unit of the pipeline produced.
pub enum MeshEditYield {
    Working,
    Loaded { vertices: u64, triangles: u64 },
    Edited(EditReport),
    Op(Box<RemodelingMutation>),
    Unchanged,
    Done,
}

enum PipelinePhase {
    Load { chunk: u64, chunks: u64, last: Option<u8>, mesh: Box<MeshData> },
    Unpack { mesh: Box<MeshData>, at: usize, out: Box<EditableMesh> },
    Edit(Box<MeshEdit>),
    Pack { edited: Box<EditableMesh>, at: usize, mesh: Box<MeshData> },
    Encode(Box<MeshLeaves>),
    Clouds { mesh: Option<Box<RemodelingMesh>>, ops: VecDeque<RemodelingMutation>, crop: Box<CloudCrop> },
    Emit(VecDeque<RemodelingMutation>),
    Done,
}

/// 🔁️ Reads, edits and re-encodes the stored mesh of one snapshot, one bounded unit per [`MeshEditPipeline::advance`].
pub struct MeshEditPipeline {
    scene: Arc<RemodelingSnapshot>,
    plan: MeshEditPlan,
    phase: PipelinePhase,
    total_triangles: usize,
}

impl MeshEditPipeline {
    /// 🚦️ Admits a snapshot whose mesh result names stored content.
    pub fn new(scene: Arc<RemodelingSnapshot>, plan: impl Into<MeshEditPlan>) -> Result<Self, MeshEditRunReason> {
        let handle = &scene.results.mesh.mesh;
        if remodeling_mesh_content_handle_parts(handle).is_none() {
            return Err(MeshEditRunReason::NoMesh);
        }
        let chunks = bounded_remodeling_mesh_chunk_count(&scene.durable_artifacts, handle).ok_or(MeshEditRunReason::MeshUnreadable)?;
        Ok(Self { plan: plan.into(), phase: PipelinePhase::Load { chunk: 0, chunks, last: None, mesh: Box::default() }, total_triangles: 0, scene })
    }

    /// 🎯️ The operation of the plan over the stored mesh: faces picked on its displayed copy become the triangles they
    /// stand for, and are refused when they were picked on another mesh.
    fn operation(&self) -> Result<MeshEditOperation, MeshEditRunReason> {
        match &self.plan {
            MeshEditPlan::Operation(operation) => Ok(operation.clone()),
            MeshEditPlan::DeleteFaces { mesh, faces } => {
                if faces.is_empty() || *mesh != mesh_key(&self.scene.results.mesh.mesh.child_id) {
                    return Err(MeshEditRunReason::InvalidSettings);
                }
                let display = remodeling_result_faces(&self.scene).ok_or(MeshEditRunReason::MeshUnreadable)?;
                let triangles = (0u32..).zip(&display.owners).filter(|(_, owner)| faces.binary_search(owner).is_ok()).map(|(triangle, _)| triangle).collect();
                Ok(MeshEditOperation::DeleteTriangles { triangles })
            }
        }
    }

    /// 📊️ The running stage and its `(done, total)`.
    pub fn progress(&self) -> (MeshEditRunStage, u64, u64) {
        match &self.phase {
            PipelinePhase::Load { chunk, chunks, .. } => (MeshEditRunStage::Load, *chunk, *chunks),
            PipelinePhase::Unpack { .. } => (MeshEditRunStage::Load, 1, 1),
            PipelinePhase::Edit(edit) => {
                let (done, total) = edit.progress();
                (MeshEditRunStage::Edit, done as u64, total as u64)
            }
            PipelinePhase::Pack { at, .. } => (MeshEditRunStage::Store, *at as u64, self.total_triangles.max(1) as u64),
            PipelinePhase::Encode(leaves) => (MeshEditRunStage::Store, leaves.leaves.len() as u64, leaves.leaves.len() as u64 + 1),
            PipelinePhase::Clouds { crop, .. } => {
                let (done, total) = crop.progress();
                (MeshEditRunStage::Store, done, total)
            }
            PipelinePhase::Emit(_) | PipelinePhase::Done => (MeshEditRunStage::Store, 1, 1),
        }
    }

    /// ⏭️ One bounded unit.
    pub fn advance(&mut self) -> Result<MeshEditYield, MeshEditRunReason> {
        match std::mem::replace(&mut self.phase, PipelinePhase::Done) {
            PipelinePhase::Load { chunk, chunks, last, mut mesh } => {
                if chunk < chunks {
                    let leaf = bounded_remodeling_mesh_chunk(&self.scene.durable_artifacts, &self.scene.results.mesh.mesh, chunk).ok_or(MeshEditRunReason::MeshUnreadable)?;
                    if !apply_mesh_chunk(&mut mesh, last, &leaf) {
                        return Err(MeshEditRunReason::MeshUnreadable);
                    }
                    let last = leaf.first().map(|tag| tag & 0x7f);
                    self.phase = PipelinePhase::Load { chunk: chunk + 1, chunks, last, mesh };
                    return Ok(MeshEditYield::Working);
                }
                if !mesh_is_within_resolution_envelope(&mesh) || mesh.indices.is_empty() {
                    return Err(MeshEditRunReason::MeshUnreadable);
                }
                let (vertices, triangles) = (mesh.positions.len() as u64 / 3, mesh.indices.len() as u64 / 3);
                self.phase = PipelinePhase::Unpack { mesh, at: 0, out: Box::default() };
                Ok(MeshEditYield::Loaded { vertices, triangles })
            }
            PipelinePhase::Unpack { mesh, at, mut out } => {
                unpack_slice(&mesh, &mut out, at, CONVERT_BATCH);
                let next = at + CONVERT_BATCH;
                self.phase = if next < (mesh.positions.len() / 3).max(mesh.indices.len() / 3) {
                    PipelinePhase::Unpack { mesh, at: next, out }
                } else {
                    PipelinePhase::Edit(Box::new(MeshEdit::new(*out, self.operation()?).map_err(|_| MeshEditRunReason::InvalidSettings)?))
                };
                Ok(MeshEditYield::Working)
            }
            PipelinePhase::Edit(mut edit) => {
                if !edit.step(EDIT_SLICE) {
                    self.phase = PipelinePhase::Edit(edit);
                    return Ok(MeshEditYield::Working);
                }
                let (edited, report) = edit.finish();
                if edited.indices.is_empty() {
                    return Err(MeshEditRunReason::NothingLeft);
                }
                self.total_triangles = edited.indices.len().max(edited.positions.len());
                self.phase = PipelinePhase::Pack { edited: Box::new(edited), at: 0, mesh: Box::default() };
                Ok(MeshEditYield::Edited(report))
            }
            PipelinePhase::Pack { edited, at, mut mesh } => {
                pack_slice(&edited, &mut mesh, at, CONVERT_BATCH);
                let next = at + CONVERT_BATCH;
                self.phase = if next < self.total_triangles { PipelinePhase::Pack { edited, at: next, mesh } } else { PipelinePhase::Encode(Box::new(MeshLeaves::new(*mesh).ok_or(MeshEditRunReason::MeshNotStored)?)) };
                Ok(MeshEditYield::Working)
            }
            PipelinePhase::Encode(mut leaves) => {
                if leaves.step() {
                    self.phase = PipelinePhase::Encode(leaves);
                    return Ok(MeshEditYield::Working);
                }
                let (content_id, count, ops) = leaves.finish().ok_or(MeshEditRunReason::MeshNotStored)?;
                let base = &self.scene.results.mesh;
                let mesh = (content_id != base.mesh.child_id).then(|| Box::new(RemodelingMesh { mesh: remodeling_mesh_content_handle(&content_id, count), source: base.source.clone(), texture_asset_id: base.texture_asset_id.clone(), watertight: None }));
                let mut ops = if mesh.is_some() { VecDeque::from(ops) } else { VecDeque::new() };
                if let MeshEditPlan::Operation(MeshEditOperation::Crop { center, rotation, half }) = &self.plan {
                    self.phase = PipelinePhase::Clouds { crop: Box::new(CloudCrop::new(self.scene.clone(), *center, *rotation, *half)), mesh, ops };
                    return Ok(MeshEditYield::Working);
                }
                let Some(mesh) = mesh else { return Ok(MeshEditYield::Unchanged) };
                ops.push_back(replace_mesh_result(mesh));
                self.phase = PipelinePhase::Emit(ops);
                Ok(MeshEditYield::Working)
            }
            PipelinePhase::Clouds { mesh, mut ops, mut crop } => {
                if crop.step().ok_or(MeshEditRunReason::MeshUnreadable)? {
                    self.phase = PipelinePhase::Clouds { mesh, ops, crop };
                    return Ok(MeshEditYield::Working);
                }
                let clouds = crop.finish();
                if mesh.is_none() && clouds.is_unchanged() {
                    return Ok(MeshEditYield::Unchanged);
                }
                let results = &self.scene.results;
                ops.extend(clouds.appends);
                match clouds.sparse {
                    Some(sparse) => ops.push_back(commit_reconstruction(CommitReconstruction { sparse, trajectory: results.trajectory.clone(), mesh, geo: results.geo.clone(), qc: results.qc.clone(), assets: clouds.assets })),
                    None => ops.extend(mesh.map(replace_mesh_result)),
                }
                ops.extend(clouds.dense.map(replace_dense));
                self.phase = PipelinePhase::Emit(ops);
                Ok(MeshEditYield::Working)
            }
            PipelinePhase::Emit(mut ops) => Ok(match ops.pop_front() {
                Some(op) => {
                    self.phase = PipelinePhase::Emit(ops);
                    MeshEditYield::Op(Box::new(op))
                }
                None => MeshEditYield::Done,
            }),
            PipelinePhase::Done => Ok(MeshEditYield::Done),
        }
    }
}
//#endregion 🔁️Pipeline

//#region 📤️Outbox
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Owed {
    Checkpoint,
    Complete,
    Fault,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum OutboxPhase {
    Idle,
    Building,
    Delivered,
    Retiring,
}

/// 📤️ One payload and the publication that lends it; the payload never moves while the loan lives.
#[derive(Default)]
struct Outbox {
    publication: RetainedJobPublication,
    source: Vec<u8>,
    kind: Option<JobPublicationKind>,
    retiring: bool,
}

impl Outbox {
    fn begin(&mut self, kind: JobPublicationKind, source: Vec<u8>) {
        self.source = source;
        self.kind = Some(kind);
    }

    fn phase(&self, cx: &StepContext<'_>) -> Result<OutboxPhase, ValueError> {
        let Some(kind) = self.kind else { return Ok(OutboxPhase::Idle) };
        if self.retiring {
            return Ok(OutboxPhase::Retiring);
        }
        let demand = self.publication.advance_demands(kind, &self.source, cx)?;
        let delivered = self.publication.published().is_some() && demand.copy_bytes == 0 && demand.capacity_bytes == 0 && demand.release_bytes == 0 && demand.depth == 0;
        Ok(if delivered { OutboxPhase::Delivered } else { OutboxPhase::Building })
    }

    fn advance<'a>(&'a mut self, cx: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, semio_framework_job::OriginalTurnFailure> {
        let kind = self.kind.expect("a building outbox owns its publication kind");
        self.publication.advance_from_source(kind, &self.source, cx)
    }

    fn retire_step(&mut self, cx: &mut StepContext<'_>) -> Result<(), ValueError> {
        self.retiring = true;
        let grant = cx.retained_grant();
        let publication = &mut self.publication;
        let Some((step, _)) = cx.with_original_effect(grant, |_, effect| publication.close_step(effect).result)? else { return Ok(()) };
        match step? {
            RetainedCloneStep::Progress(progress) => cx.consume_retained(progress),
            RetainedCloneStep::Complete(progress) => {
                cx.consume_retained(progress)?;
                self.kind = None;
                self.retiring = false;
                self.source = Vec::new();
                Ok(())
            }
        }
    }

    fn close_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.terminal_is_empty() {
            return Ok(RetainedCloneStep::Complete(RetainedCloneProgress::default()));
        }
        self.retiring = true;
        let step = self.publication.close_step(effect).result?;
        if self.publication.terminal_is_empty() {
            self.kind = None;
            self.retiring = false;
            self.source = Vec::new();
        }
        Ok(step)
    }

    fn retirement_demands(&self) -> Result<semio_framework_value::RetirementDemand, ValueError> {
        self.publication.retirement_demands()
    }

    fn terminal_is_empty(&self) -> bool {
        self.kind.is_none() && self.publication.terminal_is_empty()
    }

    fn borrow<'a>(&'a self, descriptor: &'a JobOutcomeDescriptor) -> Result<JobOutcomeView<'a>, ValueError> {
        match descriptor.kind() {
            JobOutcomeKind::Yield => descriptor.yielded(),
            JobOutcomeKind::Cancelled => descriptor.cancelled(),
            JobOutcomeKind::Complete => descriptor.complete(None, None),
            JobOutcomeKind::PreviewReady | JobOutcomeKind::CheckpointReady { .. } | JobOutcomeKind::Fault => self.publication.borrow_outcome(descriptor),
        }
    }

    fn close_turn(&mut self, cx: &mut StepContext<'_>, mut release: impl FnMut() -> bool) -> Result<InteractiveJobCloseStep, semio_framework_job::OriginalTurnFailure> {
        let demand = self.retirement_demands()?;
        let demand = semio_framework_value::RetirementDemand { depth: demand.depth.max(1), ..demand };
        Ok(semio_framework_job::close_original_retained_effect_step(cx, demand, |effect| -> Result<RetainedCloneStep, ValueError> {
            if !self.terminal_is_empty() {
                return self.close_step(effect);
            }
            if !effect.performed(1)? {
                return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "mesh edit close exceeded its original action"));
            }
            Ok(if release() { RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, ..Default::default() }) } else { RetainedCloneStep::Complete(RetainedCloneProgress::default()) })
        })?)
    }
}

fn step_kind(reason: MeshEditRunReason) -> ToolRunStepKind {
    match reason.verdict() {
        ToolRunVerdict::Warning => ToolRunStepKind::Warning,
        ToolRunVerdict::Danger => ToolRunStepKind::Danger,
        ToolRunVerdict::Testing => ToolRunStepKind::Info,
        ToolRunVerdict::Success => ToolRunStepKind::Success,
    }
}
//#endregion 📤️Outbox

//#region 🏃️RunJob
/// ⏯️ The mesh edit `runJob`: drives a [`MeshEditPipeline`], publishes progress, the edit's counts and its provisional ops.
pub struct MeshEditRunJob {
    identity: ToolRunIdentity,
    writer: ToolRunTickWriter,
    pipeline: Option<MeshEditPipeline>,
    input: Vec<u8>,
    counters: [u64; 5],
    stage: MeshEditRunStage,
    completed: u64,
    total: u64,
    decisions: u64,
    published_stage: Option<MeshEditRunStage>,
    published_at: Option<u64>,
    owed: VecDeque<Owed>,
    outbox: Outbox,
    closing: bool,
}

impl MeshEditRunJob {
    /// 🌱️ A run of `operation` over `scene`; `provisional` is the ledger's op count a rebuilt run withdraws.
    pub fn new(identity: ToolRunIdentity, scene: Arc<RemodelingSnapshot>, plan: Option<MeshEditPlan>, provisional: u32) -> Self {
        let mut writer = ToolRunTickWriter::with_provisional_base(identity, provisional);
        if provisional > 0 {
            writer.clear_trace();
            writer.retract_to(0);
        }
        let input = edit_inputs(&scene, matches!(plan, Some(MeshEditPlan::Operation(MeshEditOperation::Crop { .. }))));
        let pipeline = plan.ok_or(MeshEditRunReason::InvalidSettings).and_then(|plan| MeshEditPipeline::new(scene, plan));
        let mut job = Self { identity, writer, pipeline: None, input, counters: [0; 5], stage: MeshEditRunStage::Load, completed: 0, total: 1, decisions: 0, published_stage: None, published_at: None, owed: VecDeque::from([Owed::Checkpoint]), outbox: Outbox::default(), closing: false };
        match pipeline {
            Ok(pipeline) => job.pipeline = Some(pipeline),
            Err(reason) => job.fault(reason),
        }
        job
    }

    fn step(&mut self, reason: MeshEditRunReason, args: &[u64]) {
        let args: Vec<ToolRunStepArg> = args.iter().map(|value| ToolRunStepArg::Unsigned(*value)).collect();
        let _ = self.writer.step(step_kind(reason), self.stage.index(), reason.code(), None, &args);
    }

    fn fault(&mut self, reason: MeshEditRunReason) {
        self.step(reason, &[]);
        self.pipeline = None;
        self.owed.push_back(Owed::Fault);
    }

    fn count(&mut self, counter: MeshEditRunCounter, value: usize) {
        self.counters[usize::from(counter.index())] = value as u64;
    }

    fn progress(&self, state: ToolRunState) -> ToolRunProgress {
        ToolRunProgress {
            identity: self.identity,
            sequence: 0,
            state,
            stage: self.stage.index(),
            completed: self.completed.min(self.total),
            total: Some(self.total),
            counters: MeshEditRunCounter::ALL.iter().zip(self.counters).map(|(counter, value)| ToolRunCounter { counter: counter.index(), value }).collect(),
            units_per_second: 0.0,
            conflicts: 0,
            steps: ToolRunStepRing::new(),
        }
    }

    fn append(&mut self, op: &RemodelingMutation) -> Result<(), MeshEditRunReason> {
        let bytes = protocol::OpBinary::encode_op(op).map_err(|_| MeshEditRunReason::MeshNotStored)?;
        self.writer.append_op(bytes).map_err(|_| MeshEditRunReason::MeshNotStored)
    }

    fn unit(&mut self) {
        let Some(pipeline) = self.pipeline.as_mut() else { return };
        let yielded = pipeline.advance();
        let (stage, completed, total) = pipeline.progress();
        (self.stage, self.completed, self.total) = (stage, completed, total);
        self.decisions += 1;
        let result = yielded.and_then(|yielded| {
            match yielded {
                MeshEditYield::Working => {}
                MeshEditYield::Loaded { vertices, triangles } => {
                    self.count(MeshEditRunCounter::TrianglesBefore, triangles as usize);
                    self.step(MeshEditRunReason::MeshLoaded, &[vertices, triangles]);
                }
                MeshEditYield::Edited(report) => {
                    self.count(MeshEditRunCounter::TrianglesAfter, report.triangles_after);
                    self.count(MeshEditRunCounter::HolesFilled, report.holes_filled);
                    self.count(MeshEditRunCounter::HolesSkipped, report.holes_skipped);
                    self.count(MeshEditRunCounter::ComponentsRemoved, report.components_removed);
                    self.step(MeshEditRunReason::Edited, &[report.vertices_after as u64, report.triangles_after as u64]);
                    if report.holes_skipped > 0 {
                        self.step(MeshEditRunReason::HolesSkipped, &[report.holes_skipped as u64]);
                    }
                }
                MeshEditYield::Op(op) => self.append(&op)?,
                MeshEditYield::Unchanged => {
                    self.step(MeshEditRunReason::Unchanged, &[]);
                    self.complete();
                }
                MeshEditYield::Done => {
                    self.step(MeshEditRunReason::ResultReady, &[]);
                    self.complete();
                }
            }
            Ok(())
        });
        if let Err(reason) = result {
            self.fault(reason);
        }
    }

    fn complete(&mut self) {
        self.pipeline = None;
        self.completed = self.total;
        self.owed.push_back(Owed::Checkpoint);
        self.owed.push_back(Owed::Complete);
    }

    fn preview_due(&self, now: Option<u64>) -> bool {
        self.published_stage != Some(self.stage) || now.zip(self.published_at).is_none_or(|(now, at)| now.saturating_sub(at) >= PREVIEW_INTERVAL_US)
    }

    fn begin_preview(&mut self, state: ToolRunState, now: Option<u64>) -> bool {
        self.writer.progress(self.progress(state));
        let Some(tick) = self.writer.finish() else { return false };
        let Ok(bytes) = tick.encode() else {
            self.owed.clear();
            self.fault(MeshEditRunReason::MeshNotStored);
            return true;
        };
        self.outbox.begin(JobPublicationKind::Preview, bytes);
        self.published_at = now;
        self.published_stage = Some(self.stage);
        true
    }

    fn settle<'a>(&'a mut self, cx: &mut StepContext<'_>, owed: Owed) -> Result<Option<JobOutcomeBorrow<'a>>, ValueError> {
        match owed {
            Owed::Checkpoint => {
                self.owed.pop_front();
                self.outbox.begin(JobPublicationKind::Checkpoint { applied_progress: self.decisions }, self.input.clone());
                cx.consume_fuel(1);
                Ok(None)
            }
            Owed::Complete => {
                let outcome = JobOutcomeBorrow::admit_complete(cx, None, None)?;
                if outcome.is_some() {
                    self.owed.pop_front();
                }
                Ok(outcome)
            }
            Owed::Fault => {
                self.owed.pop_front();
                self.outbox.begin(JobPublicationKind::Fault, Vec::new());
                cx.consume_fuel(1);
                Ok(None)
            }
        }
    }

    /// 🪜️ The step body; its value refusals are lifted into the original failure at the trait boundary.
    fn step_value<'a>(&'a mut self, cx: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, semio_framework_job::OriginalTurnFailure> {
        if self.closing || cx.is_cancelled() {
            return JobOutcomeBorrow::admit_cancelled(cx).map_err(semio_framework_job::OriginalTurnFailure::from);
        }
        match self.outbox.phase(cx)? {
            OutboxPhase::Building => return self.outbox.advance(cx),
            OutboxPhase::Delivered | OutboxPhase::Retiring => {
                self.outbox.retire_step(cx)?;
                return Ok(None);
            }
            OutboxPhase::Idle => {}
        }
        let mut advanced = false;
        loop {
            if cx.is_cancelled() {
                return JobOutcomeBorrow::admit_cancelled(cx).map_err(semio_framework_job::OriginalTurnFailure::from);
            }
            if cx.fuel_exhausted() {
                return Ok(None);
            }
            let now = cx.now_us();
            if let Some(&owed) = self.owed.front() {
                if cx.deadline_exceeded() {
                    return Ok(None);
                }
                let state = if self.owed.contains(&Owed::Complete) { ToolRunState::Complete } else { ToolRunState::Running };
                if !self.writer.is_empty() && self.begin_preview(state, now) {
                    cx.consume_fuel(1);
                    return Ok(None);
                }
                return self.settle(cx, owed).map_err(semio_framework_job::OriginalTurnFailure::from);
            }
            let full = self.writer.pending_bytes() >= TICK_FLUSH_BYTES;
            if advanced && (full || cx.deadline_exceeded() || self.preview_due(now)) {
                if (full || self.preview_due(now)) && self.begin_preview(ToolRunState::Running, now) {
                    cx.consume_fuel(1);
                    return Ok(None);
                }
                return JobOutcomeBorrow::admit_yield(cx).map_err(semio_framework_job::OriginalTurnFailure::from);
            }
            advanced = true;
            cx.consume_fuel(1);
            self.unit();
            cx.observe_step_clock(None);
        }
    }
}

impl InteractiveJob for MeshEditRunJob {
    fn step<'a>(&'a mut self, cx: &mut StepContext<'_>, _return_claim: &mut semio_framework_job::OriginalJobReturnClaim<'_>) -> semio_framework_job::InteractiveJobStep<'a> {
        match self.step_value(cx) {
            Ok(outcome) => semio_framework_job::InteractiveJobStep::Outcome(outcome),
            Err(failure) => semio_framework_job::InteractiveJobStep::Continuation(failure),
        }
    }

    fn borrow_outcome<'a>(&'a self, descriptor: &'a JobOutcomeDescriptor) -> Result<JobOutcomeView<'a>, ValueError> {
        self.outbox.borrow(descriptor)
    }

    fn begin_close(&mut self) {
        self.closing = true;
    }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, semio_framework_job::OriginalTurnFailure> {
        self.closing = true;
        let (pipeline, owed) = (&mut self.pipeline, &mut self.owed);
        let step = self.outbox.close_turn(cx, || pipeline.take().is_some() || owed.pop_front().is_some())?;
        Ok(if self.terminal_is_empty() { InteractiveJobCloseStep::Complete { progress: step.progress() } } else { step })
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> {
        Ok(self.outbox.retirement_demands()?.copy_bytes)
    }

    fn next_close_capacity_byte_demand(&self, _maximum_copy_bytes: usize) -> Result<usize, ValueError> {
        Ok(self.outbox.retirement_demands()?.capacity_bytes)
    }

    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> {
        Ok(self.outbox.retirement_demands()?.release_bytes)
    }

    fn next_close_depth_demand(&self) -> Result<usize, ValueError> {
        let publication = self.outbox.retirement_demands()?.depth;
        Ok(if publication == 0 { usize::from(!self.terminal_is_empty()) } else { publication })
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing && self.pipeline.is_none() && self.owed.is_empty() && self.outbox.terminal_is_empty()
    }
}
//#endregion 🏃️RunJob

//#region 🔍️RevalidateJob
/// ✅️ The finalize `revalidateJob`: when the head's mesh is no longer the one the run edited, every provisional op is
/// withdrawn with a danger step; otherwise the provisional result stands.
pub struct MeshEditRevalidateJob {
    identity: ToolRunIdentity,
    head: Option<Arc<RemodelingSnapshot>>,
    input: Option<Vec<u8>>,
    provisional: u32,
    owed: Option<Owed>,
    outbox: Outbox,
    closing: bool,
}

impl MeshEditRevalidateJob {
    pub fn new(identity: ToolRunIdentity, head: Arc<RemodelingSnapshot>, checkpoint: Option<&[u8]>, provisional: u32) -> Self {
        Self { identity, head: Some(head), input: checkpoint.map(<[u8]>::to_vec), provisional, owed: None, outbox: Outbox::default(), closing: false }
    }

    fn step_value<'a>(&'a mut self, cx: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, semio_framework_job::OriginalTurnFailure> {
        if self.closing || cx.is_cancelled() {
            return JobOutcomeBorrow::admit_cancelled(cx).map_err(semio_framework_job::OriginalTurnFailure::from);
        }
        match self.outbox.phase(cx)? {
            OutboxPhase::Building => return self.outbox.advance(cx),
            OutboxPhase::Delivered | OutboxPhase::Retiring => {
                self.outbox.retire_step(cx)?;
                return Ok(None);
            }
            OutboxPhase::Idle => {}
        }
        if let Some(owed) = self.owed.take() {
            return match owed {
                Owed::Complete => JobOutcomeBorrow::admit_complete(cx, None, None).map_err(semio_framework_job::OriginalTurnFailure::from),
                Owed::Checkpoint | Owed::Fault => {
                    self.outbox.begin(JobPublicationKind::Fault, Vec::new());
                    cx.consume_fuel(1);
                    Ok(None)
                }
            };
        }
        let Some(head) = self.head.take() else {
            self.outbox.begin(JobPublicationKind::Fault, Vec::new());
            cx.consume_fuel(1);
            return Ok(None);
        };
        let unchanged = self.input.as_deref().is_some_and(|input| *input == edit_inputs(&head, input.starts_with(b"crop|")));
        let mut writer = ToolRunTickWriter::with_provisional_base(self.identity, self.provisional);
        let stage = MeshEditRunStage::Store.index();
        if !unchanged {
            writer.retract_to(0);
            let _ = writer.step(ToolRunStepKind::Danger, stage, MeshEditRunReason::InputsChanged.code(), None, &[]);
            let _ = writer.step(ToolRunStepKind::Danger, stage, TOOL_RUN_REASON_CONFLICT, None, &[ToolRunStepArg::Unsigned(u64::from(self.provisional))]);
        }
        cx.consume_fuel(1);
        writer.progress(ToolRunProgress { identity: self.identity, sequence: 0, state: ToolRunState::Finalizing, stage, completed: 1, total: Some(1), counters: Vec::new(), units_per_second: 0.0, conflicts: if unchanged { 0 } else { self.provisional }, steps: ToolRunStepRing::new() });
        match writer.finish().and_then(|tick| tick.encode().ok()) {
            Some(bytes) => {
                self.owed = Some(Owed::Complete);
                self.outbox.begin(JobPublicationKind::Preview, bytes);
            }
            None => self.outbox.begin(JobPublicationKind::Fault, Vec::new()),
        }
        Ok(None)
    }
}

impl InteractiveJob for MeshEditRevalidateJob {
    fn step<'a>(&'a mut self, cx: &mut StepContext<'_>, _return_claim: &mut semio_framework_job::OriginalJobReturnClaim<'_>) -> semio_framework_job::InteractiveJobStep<'a> {
        match self.step_value(cx) {
            Ok(outcome) => semio_framework_job::InteractiveJobStep::Outcome(outcome),
            Err(failure) => semio_framework_job::InteractiveJobStep::Continuation(failure),
        }
    }

    fn borrow_outcome<'a>(&'a self, descriptor: &'a JobOutcomeDescriptor) -> Result<JobOutcomeView<'a>, ValueError> {
        self.outbox.borrow(descriptor)
    }

    fn begin_close(&mut self) {
        self.closing = true;
    }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, semio_framework_job::OriginalTurnFailure> {
        self.closing = true;
        let (head, owed) = (&mut self.head, &mut self.owed);
        let step = self.outbox.close_turn(cx, || head.take().is_some() || owed.take().is_some())?;
        Ok(if self.terminal_is_empty() { InteractiveJobCloseStep::Complete { progress: step.progress() } } else { step })
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> {
        Ok(self.outbox.retirement_demands()?.copy_bytes)
    }

    fn next_close_capacity_byte_demand(&self, _maximum_copy_bytes: usize) -> Result<usize, ValueError> {
        Ok(self.outbox.retirement_demands()?.capacity_bytes)
    }

    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> {
        Ok(self.outbox.retirement_demands()?.release_bytes)
    }

    fn next_close_depth_demand(&self) -> Result<usize, ValueError> {
        let publication = self.outbox.retirement_demands()?.depth;
        Ok(if publication == 0 { usize::from(!self.terminal_is_empty()) } else { publication })
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing && self.head.is_none() && self.owed.is_none() && self.outbox.terminal_is_empty()
    }
}
//#endregion 🔍️RevalidateJob

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
