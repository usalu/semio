//! 🧮️ Tree evaluation — derives the [`ProcessTree`] of a [`ProcessWorkingScene`] through the B-Rep kernel and memoizes it per piece
//! signature. A piece signature is the hash of its parent piece signature, the step that yielded it and its output index (the stock
//! signature at the root), so editing one branch re-evaluates only that branch's descendants: sibling branches, and everything before the
//! edit, are served from the memo. Schema: [`../🔣️.json`](../🔣️.json); design: ticket `26/12/10/PROCESS-ARTIFACT-STEP-TREE`.

use super::*;
use crate::tree::{AttachmentNode, PieceNode, PieceState, ProcessTree, StepNode, StepState, TreeMeasureKind};
use semio_s_artifact_process_process3d_model::snapshot::{attachment_id, piece_id, piece_producer};
use std::sync::Arc;

//#region 🔖️Memo
/// 🧱️ One solid of the evaluation with the quantities every tree node reports.
#[derive(Clone)]
struct PieceRecord {
    handle: GeometryHandle,
    volume: f64,
    bounds: BoundingBox,
}

/// 🪜️ What a step did to its input piece: its output pieces in order, the component an attach fused on, or why the kernel refused it.
pub(crate) struct StepResult {
    outputs: Vec<PieceRecord>,
    component: Option<PieceRecord>,
    failure: Option<BrepError>,
}

/// 🧠️ Recent step results by the signature of the piece they consumed combined with the step, least recently used evicted first once more
/// than `capacity` are kept. `capacity` is [`PROCESS3D_KERNEL_MEMO_CAP`], or one result per step of the scene being replayed when that is larger,
/// so a long timeline never evicts the results of its own tree.
pub(crate) struct StepMemo {
    pub(crate) results: HashMap<u64, Arc<StepResult>>,
    pub(crate) order: VecDeque<u64>,
    capacity: usize,
}

impl Default for StepMemo {
    fn default() -> Self {
        Self { results: HashMap::new(), order: VecDeque::new(), capacity: PROCESS3D_KERNEL_MEMO_CAP }
    }
}

impl StepMemo {
    fn get(&mut self, signature: u64) -> Option<Arc<StepResult>> {
        let result = Arc::clone(self.results.get(&signature)?);
        if let Some(position) = self.order.iter().position(|recent| *recent == signature) {
            self.order.remove(position);
            self.order.push_back(signature);
        }
        Some(result)
    }

    fn insert(&mut self, signature: u64, result: Arc<StepResult>) {
        if self.results.insert(signature, result).is_none() {
            self.order.push_back(signature);
            while self.results.len() > self.capacity {
                let oldest = self.order.pop_front().expect("every entry has a queue position");
                self.results.remove(&oldest);
            }
        }
    }

    pub(crate) fn live(&self) -> HashSet<String> {
        let records = self.results.values().flat_map(|result| result.outputs.iter().chain(result.component.iter()));
        records.map(|record| record.handle.as_str().to_owned()).collect()
    }
}

/// 🧠️ Owns the kernel and memoizes every step result per piece signature.
/// Exact export codecs can borrow the kernel and the live handles of a [`ProcessTreeReplay`] for the span of an export.
pub struct ProcessKernelReplay {
    pub(crate) kernel: Brep,
    pub(crate) tables: StepMemo,
    pub(crate) stock_signature: u64,
}

impl Default for ProcessKernelReplay {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcessKernelReplay {
    pub fn new() -> Self {
        Self { kernel: Brep::new(), tables: StepMemo::default(), stock_signature: 0 }
    }

    /// 🔩 Immutable kernel access — `tessellate`/`volume`/`kind` take `&self`.
    pub fn kernel(&self) -> &Brep {
        &self.kernel
    }

    /// 🔩 Mutable kernel access — every CSG-producing `BrepKernel` method takes `&mut self`.
    pub fn kernel_mut(&mut self) -> &mut Brep {
        &mut self.kernel
    }

    /// 🧹️ Drops every kernel handle no memoized step result references any more.
    fn retire_unreferenced(&mut self) {
        let live = self.tables.live();
        if self.kernel.registry_len() > live.len() {
            self.kernel.retain(&live);
        }
    }
}

pub(crate) fn combine(left: u64, right: u64) -> u64 {
    let mut hasher = DefaultHasher::new();
    left.hash(&mut hasher);
    right.hash(&mut hasher);
    hasher.finish()
}

/// 🔑️ The signature of the `index`-th output of the step with signature `step_signature`.
pub(crate) fn output_signature(step_signature: u64, index: usize) -> u64 {
    combine(step_signature, index as u64)
}

/// 🔑️ The signature of the component an attach step with signature `step_signature` fuses on.
fn component_signature(step_signature: u64) -> u64 {
    combine(step_signature, u64::MAX)
}

fn record_of(kernel: &Brep, handle: GeometryHandle) -> Result<PieceRecord, BrepError> {
    let volume = kernel.volume(&handle)?;
    let bounds = kernel.bounds_sync(&handle)?;
    Ok(PieceRecord { handle, volume, bounds: BoundingBox { min: bounds.min, max: bounds.max } })
}

fn run_step(kernel: &mut Brep, input: &GeometryHandle, measure: &ProcessMeasure) -> Result<StepResult, BrepError> {
    let tool = tool_solid_for_measure(kernel, measure)?;
    if matches!(measure, ProcessMeasure::Attach { .. }) {
        let fused = kernel.fuse(input, &tool)?;
        return Ok(StepResult { outputs: vec![record_of(kernel, fused)?], component: Some(record_of(kernel, tool)?), failure: None });
    }
    let remainder = match kernel.cut(input, &tool) {
        Ok(solid) => kernel.lumps(&solid)?,
        Err(BrepError::EmptyResult) => Vec::new(),
        Err(error) => return Err(error),
    };
    let outputs = remainder.into_iter().map(|lump| record_of(kernel, lump)).collect::<Result<Vec<_>, _>>()?;
    Ok(StepResult { outputs, component: None, failure: None })
}
//#endregion 🔖️Memo

//#region 🔖️Replay
/// 🧱️ One solid of a replayed tree: a leaf piece or the component of an attach step.
#[derive(Clone, Debug)]
pub struct ReplayedPiece {
    pub id: String,
    pub signature: u64,
    pub handle: GeometryHandle,
    pub volume: f64,
    pub attachment: bool,
}

/// 🌳️ A replayed tree with the live kernel handle of every leaf piece and attachment, in tree order.
#[derive(Clone, Debug)]
pub struct ProcessTreeReplay {
    pub tree: ProcessTree,
    pub pieces: Vec<ReplayedPiece>,
    pub failures: Vec<(String, BrepError)>,
}

impl ProcessTreeReplay {
    /// 🚫️ The first kernel refusal of an evaluated step, naming the step: the tree stays valid around a failed step, but a view that merges
    /// all leaves into one workpiece must not pass off the material the step would have left as the result.
    pub fn require_no_failure(&self) -> Result<(), BrepError> {
        match self.failures.first() {
            Some((step, error)) => Err(BrepError::Operation(format!("step {step}: {error}"))),
            None => Ok(()),
        }
    }

    /// 🧱️ The leaf pieces, the solids the viewport shows and the exports write.
    pub fn leaves(&self) -> impl Iterator<Item = &ReplayedPiece> {
        self.pieces.iter().filter(|piece| !piece.attachment)
    }
}

struct Slot {
    signature: u64,
    record: PieceRecord,
    producer: Option<usize>,
    index: usize,
    consumer: Option<usize>,
    placeholder: bool,
}

struct Evaluated {
    state: StepState,
    outputs: Vec<usize>,
    attachment: Option<(AttachmentNode, u64, GeometryHandle)>,
}

struct Assembly<'a> {
    scene: &'a ProcessWorkingScene,
    limit: usize,
    slots: Vec<Slot>,
    evaluated: Vec<Option<Evaluated>>,
    pieces: Vec<ReplayedPiece>,
    stock: String,
}

fn measure_kind(measure: &ProcessMeasure) -> TreeMeasureKind {
    match measure {
        ProcessMeasure::Cut { .. } => TreeMeasureKind::Cut,
        ProcessMeasure::Drill { .. } => TreeMeasureKind::Drill,
        ProcessMeasure::Attach { .. } => TreeMeasureKind::Attach,
    }
}

impl Assembly<'_> {
    fn id_of(&self, slot: usize) -> String {
        match self.slots[slot].producer {
            Some(step) => piece_id(&self.scene.steps[step].id, self.slots[slot].index),
            None => self.stock.clone(),
        }
    }

    fn step_node(&mut self, index: usize, fallback: StepState) -> StepNode {
        let (state, outputs, attachment) = match self.evaluated[index].take() {
            Some(evaluated) => (evaluated.state, evaluated.outputs, evaluated.attachment),
            None => (fallback, Vec::new(), None),
        };
        let attachment = attachment.map(|(node, signature, handle)| {
            self.pieces.push(ReplayedPiece { id: node.id.clone(), signature, handle, volume: node.volume, attachment: true });
            node
        });
        let outputs = outputs.into_iter().map(|slot| self.piece_node(slot)).collect();
        let step = &self.scene.steps[index];
        StepNode { id: step.id.clone(), label: step.label.clone(), kind: measure_kind(&step.measure), input: step.input.clone(), enabled: step.enabled, state, attachment, outputs }
    }

    fn piece_node(&mut self, slot: usize) -> PieceNode {
        let id = self.id_of(slot);
        let consumer = self.slots[slot].consumer;
        let evaluated_consumer = consumer.filter(|step| *step < self.limit);
        let state = if self.slots[slot].placeholder { PieceState::Pending } else if evaluated_consumer.is_some() { PieceState::Consumed } else { PieceState::Leaf };
        if state == PieceState::Leaf {
            let record = &self.slots[slot].record;
            self.pieces.push(ReplayedPiece { id: id.clone(), signature: self.slots[slot].signature, handle: record.handle.clone(), volume: record.volume, attachment: false });
        }
        let step = consumer.map(|step| Box::new(self.step_node(step, StepState::Pending)));
        let Slot { record, producer, index, .. } = &self.slots[slot];
        PieceNode { id, producer: producer.map(|step| self.scene.steps[step].id.clone()), index: *index as u64, state, volume: record.volume, bounds: record.bounds, step }
    }
}

/// 🌳️ Derives the tree of `scene` up to the replay cursor through `session`, reusing every memoized step whose consumed piece signature
/// is unchanged. Steps run in document order: a subtractive step splits its boolean result into its connected lumps, an attach fuses its
/// component on and exposes it, a disabled step passes its input through as output `#0`, a step past the cursor stays pending (it nests under its input and yields pending placeholder pieces for the outputs later steps reference), a step whose
/// input piece was never produced (or is already consumed) is detached as missing input (never for a step merely past the cursor), an empty cut yields no outputs and a kernel
/// refusal marks the step failed without failing the tree. Only the stock failing to build fails the whole replay.
pub fn replay_tree(session: &mut ProcessKernelReplay, scene: &ProcessWorkingScene, resolved_up_to: Option<usize>) -> Result<ProcessTreeReplay, BrepError> {
    let stock_signature = hash_value(&scene.stock);
    if stock_signature != session.stock_signature {
        session.tables = StepMemo::default();
        session.stock_signature = stock_signature;
    }
    let limit = resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len());
    session.tables.capacity = PROCESS3D_KERNEL_MEMO_CAP.max(scene.steps.len() + 1);
    let stock = match session.tables.get(stock_signature) {
        Some(result) => result.outputs[0].clone(),
        None => {
            let handle = solid_for_spec(session.kernel_mut(), &scene.stock.solid, &scene.stock.pose)?;
            let record = record_of(session.kernel(), handle)?;
            session.tables.insert(stock_signature, Arc::new(StepResult { outputs: vec![record.clone()], component: None, failure: None }));
            record
        }
    };
    let mut assembly = Assembly { scene, limit, slots: vec![Slot { signature: stock_signature, record: stock, producer: None, index: 0, consumer: None, placeholder: false }], evaluated: (0..scene.steps.len()).map(|_| None).collect(), pieces: Vec::new(), stock: scene.stock.id.clone() };
    let mut by_id = HashMap::from([(scene.stock.id.clone(), 0usize)]);
    let mut detached = Vec::new();
    let mut failures = Vec::new();
    let mut referenced: HashMap<&str, usize> = HashMap::new();
    for step in &scene.steps {
        if let Some((producer, output)) = piece_producer(&step.input) {
            let highest = referenced.entry(producer).or_insert(0);
            *highest = (*highest).max(output);
        }
    }
    for (index, step) in scene.steps.iter().enumerate() {
        let input = by_id.get(&step.input).copied().filter(|slot| assembly.slots[*slot].consumer.is_none());
        let Some(input) = input else {
            detached.push(assembly.step_node(index, StepState::MissingInput));
            continue;
        };
        assembly.slots[input].consumer = Some(index);
        if index >= limit {
            let (input_signature, input_record) = (assembly.slots[input].signature, assembly.slots[input].record.clone());
            let count = referenced.get(step.id.as_str()).map_or(1, |highest| highest + 1);
            let outputs = (0..count).map(|output| {
                let record = PieceRecord { volume: 0.0, ..input_record.clone() };
                assembly.slots.push(Slot { signature: output_signature(input_signature, output), record, producer: Some(index), index: output, consumer: None, placeholder: true });
                by_id.insert(piece_id(&step.id, output), assembly.slots.len() - 1);
                assembly.slots.len() - 1
            }).collect();
            assembly.evaluated[index] = Some(Evaluated { state: StepState::Pending, outputs, attachment: None });
            continue;
        }
        let (input_signature, input_record) = (assembly.slots[input].signature, assembly.slots[input].record.clone());
        let (state, signatures, results, attachment) = if step.enabled {
            let step_signature = combine(input_signature, hash_value(&step.measure));
            let result = match session.tables.get(step_signature) {
                Some(result) => result,
                None => {
                    let result = Arc::new(run_step(session.kernel_mut(), &input_record.handle, &step.measure).unwrap_or_else(|error| StepResult { outputs: Vec::new(), component: None, failure: Some(error) }));
                    session.tables.insert(step_signature, Arc::clone(&result));
                    result
                }
            };
            if let Some(error) = &result.failure {
                failures.push((step.id.clone(), error.clone()));
            }
            let attachment = result.component.as_ref().map(|component| (AttachmentNode { id: attachment_id(&step.id), step: step.id.clone(), volume: component.volume, bounds: component.bounds }, component_signature(step_signature), component.handle.clone()));
            let signatures = (0..result.outputs.len()).map(|output| output_signature(step_signature, output)).collect::<Vec<_>>();
            (if result.failure.is_some() { StepState::Failed } else { StepState::Evaluated }, signatures, result.outputs.clone(), attachment)
        } else {
            (StepState::Disabled, vec![input_signature], vec![input_record], None)
        };
        let outputs = results.into_iter().zip(signatures).enumerate().map(|(output, (record, signature))| {
            assembly.slots.push(Slot { signature, record, producer: Some(index), index: output, consumer: None, placeholder: false });
            let slot = assembly.slots.len() - 1;
            by_id.insert(piece_id(&step.id, output), slot);
            slot
        }).collect();
        assembly.evaluated[index] = Some(Evaluated { state, outputs, attachment });
    }
    let root = assembly.piece_node(0);
    let leaves = assembly.pieces.iter().filter(|piece| !piece.attachment).map(|piece| piece.id.clone()).collect();
    Ok(ProcessTreeReplay { tree: ProcessTree { root, leaves, detached }, pieces: assembly.pieces, failures })
}
//#endregion 🔖️Replay

//#region 🔖️Preview
/// 🧊️ Number of tessellated pieces kept per replay, so editing one branch tessellates only that branch.
const PROCESS3D_MESH_MEMO_CAP: usize = 64;

/// 🖼️ One leaf piece or attachment tessellated for display.
#[derive(Clone, Debug)]
pub struct ProcessedPiece {
    pub id: String,
    pub signature: u64,
    pub mesh: semio_plugin::MeshData,
    pub volume: f64,
    pub attachment: bool,
}

/// 📦️ Evaluates editor previews without exposing temporary kernel geometry. Keeps the kernel step memo and the tessellation of recently
/// shown pieces by piece signature, so undo, redo and checkout of an already shown state, and an edit of one branch, cost lookups.
#[derive(Default)]
pub struct ProcessPreviewReplay {
    pub(crate) replay: ProcessKernelReplay,
    pub(crate) meshes: HashMap<u64, semio_plugin::MeshData>,
    order: VecDeque<u64>,
}

impl ProcessPreviewReplay {
    /// 🌐️ Runs `read` on the one replay every consumer of the process shares, so no render path replays from the stock again.
    pub fn shared<T>(read: impl FnOnce(&mut Self) -> T) -> T {
        static SHARED: std::sync::Mutex<Option<ProcessPreviewReplay>> = std::sync::Mutex::new(None);
        let mut replay = SHARED.lock().ok().and_then(|mut slot| slot.take()).unwrap_or_default();
        let result = read(&mut replay);
        let retired = SHARED.lock().ok().and_then(|mut slot| slot.replace(replay));
        drop(retired);
        result
    }

    /// 🌳️ The derivation tree at the cursor.
    pub fn tree(&mut self, scene: &ProcessWorkingScene, resolved_up_to: Option<usize>) -> Result<ProcessTree, BrepError> {
        let result = replay_tree(&mut self.replay, scene, resolved_up_to).map(|replayed| replayed.tree);
        self.replay.retire_unreferenced();
        result
    }

    /// 📐️ The summed volume of every leaf piece at the cursor, without tessellating anything.
    pub fn volume(&mut self, scene: &ProcessWorkingScene, resolved_up_to: Option<usize>) -> Result<f64, BrepError> {
        let result = replay_tree(&mut self.replay, scene, resolved_up_to).and_then(|replayed| replayed.require_no_failure().map(|()| replayed.leaves().map(|piece| piece.volume).sum()));
        self.replay.retire_unreferenced();
        result
    }

    /// 🖼️ Every leaf piece and attachment at the cursor, tessellated in tree order; reuses recent tessellations and retires transient operands.
    pub fn pieces(&mut self, scene: &ProcessWorkingScene, resolved_up_to: Option<usize>) -> Result<Vec<ProcessedPiece>, BrepError> {
        let result = replay_tree(&mut self.replay, scene, resolved_up_to).and_then(|replayed| replayed.pieces.iter().map(|piece| self.processed(piece)).collect());
        self.replay.retire_unreferenced();
        result
    }

    /// 🖼️ All leaf pieces at the cursor as one mesh with their summed volume; `None` when no material is left.
    pub fn evaluate(&mut self, scene: &ProcessWorkingScene, resolved_up_to: Option<usize>) -> Result<(Option<semio_plugin::MeshData>, f64), BrepError> {
        let replayed = replay_tree(&mut self.replay, scene, resolved_up_to).and_then(|replayed| replayed.require_no_failure().map(|()| replayed));
        let pieces = replayed.and_then(|replayed| replayed.pieces.iter().map(|piece| self.processed(piece)).collect::<Result<Vec<_>, _>>());
        self.replay.retire_unreferenced();
        let pieces = pieces?;
        let mut leaves = pieces.iter().filter(|piece| !piece.attachment);
        let Some(first) = leaves.next() else { return Ok((None, 0.0)) };
        let mut mesh = first.mesh.clone();
        for piece in leaves {
            let (ids, triangles) = (mesh.face_ids.len(), mesh.indices.len() / 3);
            mesh.merge(&piece.mesh);
            if ids == triangles && piece.mesh.face_ids.len() == piece.mesh.indices.len() / 3 {
                mesh.face_ids.extend_from_slice(&piece.mesh.face_ids);
            } else {
                mesh.face_ids.clear();
            }
        }
        Ok((Some(mesh), pieces.iter().filter(|piece| !piece.attachment).map(|piece| piece.volume).sum()))
    }

    fn processed(&mut self, piece: &ReplayedPiece) -> Result<ProcessedPiece, BrepError> {
        let mesh = match self.meshes.get(&piece.signature) {
            Some(mesh) => mesh.clone(),
            None => {
                let mesh = mesh_from_handle(self.replay.kernel(), &piece.handle)?;
                if self.meshes.insert(piece.signature, mesh.clone()).is_none() {
                    self.order.push_back(piece.signature);
                    if self.meshes.len() > PROCESS3D_MESH_MEMO_CAP {
                        let oldest = self.order.pop_front().expect("new entry has a queue position");
                        self.meshes.remove(&oldest);
                    }
                }
                mesh
            }
        };
        Ok(ProcessedPiece { id: piece.id.clone(), signature: piece.signature, mesh, volume: piece.volume, attachment: piece.attachment })
    }
}

/// 🌳️ The derivation tree of `scene` at the cursor, served from the process-wide replay memo ([`ProcessPreviewReplay::shared`]).
pub fn process_tree(scene: &ProcessWorkingScene, resolved_up_to: Option<usize>) -> Result<ProcessTree, BrepError> {
    ProcessPreviewReplay::shared(|replay| replay.tree(scene, resolved_up_to))
}

/// 🖼️ Every leaf piece and attachment at the cursor with its tessellation and volume, in tree order, from the shared memo.
pub fn processed_pieces(scene: &ProcessWorkingScene, resolved_up_to: Option<usize>) -> Result<Vec<ProcessedPiece>, BrepError> {
    ProcessPreviewReplay::shared(|replay| replay.pieces(scene, resolved_up_to))
}

/// 🖼️ Tessellates all leaf pieces at the cursor as one mesh, from the shared memo.
pub fn processed_mesh(scene: &ProcessWorkingScene, resolved_up_to: Option<usize>) -> Result<Option<semio_plugin::MeshData>, BrepError> {
    ProcessPreviewReplay::shared(|replay| replay.evaluate(scene, resolved_up_to)).map(|(mesh, _)| mesh)
}

/// 📐️ The material volume of all leaf pieces at the cursor, including zero for a valid empty workpiece, from the same memo as [`processed_mesh`].
pub fn processed_volume(scene: &ProcessWorkingScene, resolved_up_to: Option<usize>) -> Result<f64, BrepError> {
    ProcessPreviewReplay::shared(|replay| replay.volume(scene, resolved_up_to))
}
//#endregion 🔖️Preview
