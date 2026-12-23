//! 🧱️ The plumbing every `mesh.*` compute shares: typed mesh inputs, selection validation against the input mesh, localized mesh faults and the stepped machines that run kernel mesh jobs under the caller's `StepContext`.
//!
//! A mesh compute describes its work as a closure that runs inside the first step, so cloning the input mesh and building the kernel job are charged to the caller like every other unit. A machine advances in batches of [`BATCH`] kernel units per fuel, reports monotone progress, turns a kernel panic into a fault and drops its kernel job on cancel.
#![allow(clippy::result_large_err)]

use semio_framework_3d::mesh::{MeshDecimation, MeshModelingOps, TriangulationRefusal};
use semio_s_artifact_procedural_3d_model::catalogue::{Kind, Quality};
use semio_s_artifact_procedural_3d_geometry_compute::WidgetJob;
use semio_s_artifact_procedural_3d_geometry_compute::WidgetStep;
use semio_s_artifact_procedural_3d_geometry_compute::{fuel_budget, settle, unfunded, OriginalTurnFailure, StepContext};
use semio_s_artifact_procedural_3d_geometry_inputs::WidgetInputs;
use semio_s_artifact_procedural_3d_geometry_value::outputs;
use semio_s_artifact_procedural_3d_geometry_value::GeometryValue;
use semio_s_artifact_procedural_3d_geometry_value::Outputs;
use semio_s_artifact_procedural_3d_geometry_value::SelectionKind;
use semio_s_artifact_procedural_3d_geometry_value::WidgetEvaluation;
use semio_s_artifact_procedural_3d_geometry_value::WidgetFault;
use semio_framework_3d::mesh::{HalfedgeMesh, MeshKernelError, MeshModelingJob, MeshModelingProgress, MeshModelingStep, MeshTessellationJob, MeshTessellationStep, Vec3};
use semio_framework_3d::mesh::MeshSurfaceJob;
use semio_framework_mesh_engine::PolygonMeshSource;
use semio_framework_value::retained_clone::RetainedCloneProgress;
use std::panic::{catch_unwind, AssertUnwindSafe};

#[path = "🔗️combine/🦀️.rs"]
mod combine;
pub use combine::{combine, difference, intersect, polygon_capture_slice, union};

#[cfg(test)]
pub use semio_s_artifact_procedural_3d_geometry_mesh_harness as harness;
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

/// ⚖️ Kernel units of work one unit of widget fuel stands for: one mesh batch.
pub const BATCH: usize = 256;

//#region 🔖️Faults
pub const CANCELLED: &str = "generation3d.geometry.cancelled";
pub const SELECTION_STALE: &str = "generation3d.geometry.selection-stale";
pub const SELECTION_COUNT: &str = "generation3d.geometry.selection-count";
pub const MESH_KERNEL: &str = "generation3d.geometry.mesh-kernel";
pub const MESH_HANDLE: &str = "generation3d.geometry.mesh-handle";
pub const MESH_NON_MANIFOLD: &str = "generation3d.geometry.mesh-non-manifold";
pub const MESH_DEGENERATE: &str = "generation3d.geometry.mesh-degenerate";
pub const MESH_EMPTY_SELECTION: &str = "generation3d.geometry.mesh-empty-selection";
pub const MESH_IMPORT: &str = "generation3d.geometry.mesh-import";
pub const MESH_CAPACITY: &str = "generation3d.geometry.mesh-capacity";
pub const MESH_EXPORT: &str = "generation3d.geometry.mesh-export";
pub const KERNEL_STOPPED: &str = "generation3d.geometry.kernel";

/// 🛑️ The fault of a job that was cancelled before it finished.
pub fn cancelled_fault() -> WidgetFault {
    WidgetFault::new(CANCELLED, "The computation was cancelled.", "Die Berechnung wurde abgebrochen.")
}

fn stopped_fault() -> WidgetFault {
    WidgetFault::new(KERNEL_STOPPED, "The mesh kernel stopped unexpectedly while computing this widget.", "Der Netzkern wurde beim Berechnen dieses Widgets unerwartet beendet.")
}

/// 🌐️ The German text of a typed kernel refusal stated by its English `detail`.
fn refusal_texts(detail: &str) -> Option<(&'static str, &'static str)> {
    TriangulationRefusal::ALL
        .into_iter()
        .map(TriangulationRefusal::messages)
        .find(|(english, _)| *english == detail)
}

/// 🛠️ The localized fault of a refused mesh kernel call.
pub fn mesh_fault(error: &MeshKernelError) -> WidgetFault {
    let detail = match error {
        MeshKernelError::InvalidInput(detail) => Some(detail.clone()),
        MeshKernelError::Retained(detail) => Some(detail.to_string()),
        _ => None,
    };
    if let Some((english, german)) = detail.as_deref().and_then(refusal_texts) {
        return WidgetFault::new(MESH_KERNEL, english, german);
    }
    match error {
        MeshKernelError::InvalidHandle => WidgetFault::new(MESH_HANDLE, "The operation refers to a mesh element that does not exist.", "Die Operation verweist auf ein Netzelement, das nicht existiert."),
        MeshKernelError::NonManifold => WidgetFault::new(MESH_NON_MANIFOLD, "The mesh is not manifold where the operation works, so it cannot continue.", "Das Netz ist dort, wo die Operation arbeitet, nicht mannigfaltig; sie kann nicht fortgesetzt werden."),
        MeshKernelError::DegenerateOperation => WidgetFault::new(MESH_DEGENERATE, "The operation degenerates: an input is zero, collinear, not finite or leaves nothing to do.", "Die Operation entartet: Eine Eingabe ist null, kollinear, nicht endlich oder lässt nichts zu tun übrig."),
        MeshKernelError::EmptySelection => WidgetFault::new(MESH_EMPTY_SELECTION, "The selection is empty.", "Die Auswahl ist leer."),
        MeshKernelError::InvalidInput(detail) => WidgetFault::new(MESH_KERNEL, format!("The mesh kernel refused the input: {detail}."), format!("Der Netzkern hat die Eingabe abgelehnt: {detail}.")),
        MeshKernelError::Retained(detail) => WidgetFault::new(MESH_KERNEL, format!("The mesh kernel refused the retained work: {detail}."), format!("Der Netzkern hat die gehaltene Arbeit abgelehnt: {detail}.")),
    }
}

/// 🔁️ Turns a mesh kernel result into a widget result.
pub trait KernelResult<T> {
    fn kernel(self) -> Result<T, WidgetFault>;
}

impl<T> KernelResult<T> for Result<T, MeshKernelError> {
    fn kernel(self) -> Result<T, WidgetFault> {
        self.map_err(|error| mesh_fault(&error))
    }
}

/// 📥️ The fault of a mesh file or text that cannot be read.
pub fn import_fault(detail: impl std::fmt::Display) -> WidgetFault {
    WidgetFault::new(MESH_IMPORT, format!("The mesh data cannot be read: {detail}."), format!("Die Netzdaten können nicht gelesen werden: {detail}."))
}

/// 📏️ The fault of a mesh that would exceed what the kernel holds.
pub fn capacity_fault(what: (&str, &str), count: usize, limit: usize, port: &str) -> WidgetFault {
    WidgetFault::new(MESH_CAPACITY, format!("{} would have {count} faces, but a mesh holds at most {limit}.", what.0), format!("{} hätte {count} Flächen, ein Netz fasst aber höchstens {limit}.", what.1)).at(port)
}

/// 📤️ The fault of a mesh that cannot be written.
pub fn export_fault(detail: impl std::fmt::Display) -> WidgetFault {
    WidgetFault::new(MESH_EXPORT, format!("The mesh cannot be written: {detail}."), format!("Das Netz kann nicht geschrieben werden: {detail}."))
}
//#endregion 🔖️Faults

//#region 🔖️Inputs
/// 🧲️ The mesh element a selection refers to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Element {
    Vertex,
    Edge,
    Face,
}

impl Element {
    /// 🔹️ The mesh element of a selection kind.
    pub fn of(kind: SelectionKind) -> Self {
        match kind {
            SelectionKind::Vertex => Self::Vertex,
            SelectionKind::Edge => Self::Edge,
            SelectionKind::Face => Self::Face,
        }
    }

    /// 🔢️ How many ids of this element the mesh addresses; edge ids are half-edge handles.
    pub fn bound(self, mesh: &HalfedgeMesh) -> usize {
        match self {
            Self::Vertex => mesh.vertex_count(),
            Self::Edge => mesh.halfedge_count(),
            Self::Face => mesh.face_count(),
        }
    }

    fn names(self) -> (&'static str, &'static str) {
        match self {
            Self::Vertex => ("vertex", "Eckpunkt"),
            Self::Edge => ("edge", "Kante"),
            Self::Face => ("face", "Fläche"),
        }
    }
}

/// 🪪️ The ids a selection port names, ascending and without repeats, each validated against `mesh`: an id the mesh no longer has is `selection-stale`.
pub fn picked(inputs: &WidgetInputs, port: &str, mesh: &HalfedgeMesh, element: Element) -> Result<Vec<u32>, WidgetFault> {
    let selection = inputs.selection(port)?;
    let bound = element.bound(mesh);
    let mut ids = Vec::with_capacity(selection.ids.len());
    for id in &selection.ids {
        if *id >= bound as u64 {
            let (en, de) = element.names();
            let last = bound.saturating_sub(1);
            return Err(WidgetFault::new(
                SELECTION_STALE,
                format!("The selected {en} {id} does not exist on the input mesh (valid ids are 0 to {last}); the mesh changed upstream, so select again."),
                format!("{de} {id} der Auswahl gibt es am Eingabenetz nicht (gültig sind 0 bis {last}); das Netz hat sich davor geändert, wähle neu."),
            )
            .at(port));
        }
        ids.push(*id as u32);
    }
    ids.sort_unstable();
    ids.dedup();
    Ok(ids)
}

/// 👆️ The ids of the single element a selection port names; anything else than exactly one is a `selection-count` fault.
pub fn picked_one(inputs: &WidgetInputs, port: &str, mesh: &HalfedgeMesh, element: Element) -> Result<u32, WidgetFault> {
    let ids = picked(inputs, port, mesh, element)?;
    match ids.as_slice() {
        [id] => Ok(*id),
        _ => Err(WidgetFault::new(SELECTION_COUNT, format!("This input takes exactly one element, but {} are selected.", ids.len()), format!("Dieser Eingang nimmt genau ein Element, es sind aber {} gewählt.", ids.len())).at(port)),
    }
}

/// ⌨️ The element a `mode` enum input names.
pub fn mode_element(inputs: &WidgetInputs, port: &str) -> Result<Element, WidgetFault> {
    match inputs.text(port)? {
        "vertex" => Ok(Element::Vertex),
        "edge" => Ok(Element::Edge),
        "face" => Ok(Element::Face),
        other => Err(WidgetFault::new("generation3d.geometry.input-option", format!("The mode \u{201c}{other}\u{201d} is not vertex, edge or face."), format!("Der Modus \u{201c}{other}\u{201d} ist weder vertex, edge noch face.")).at(port)),
    }
}

/// 🕸️ An owned copy of the input mesh, ready for a consuming kernel job.
pub fn owned_mesh(inputs: &WidgetInputs, port: &str) -> Result<HalfedgeMesh, WidgetFault> {
    Ok((**inputs.mesh(port)?).clone())
}

fn narrowed(value: f64, port: &str) -> Result<f32, WidgetFault> {
    let narrowed = value as f32;
    if narrowed.is_finite() {
        Ok(narrowed)
    } else {
        Err(WidgetFault::new("generation3d.geometry.input-range", format!("The value {value} is too large for the mesh kernel."), format!("Der Wert {value} ist für den Netzkern zu gross.")).at(port))
    }
}

/// 🌀️ A number input as the kernel's `f32`.
pub fn scalar(inputs: &WidgetInputs, port: &str) -> Result<f32, WidgetFault> {
    narrowed(inputs.number(port)?, port)
}

/// 🌁️ A whole-number input as a count.
pub fn count(inputs: &WidgetInputs, port: &str) -> Result<u32, WidgetFault> {
    let value = inputs.integer(port)?;
    u32::try_from(value).map_err(|_| WidgetFault::new("generation3d.geometry.input-range", format!("The value {value} is outside the supported count range."), format!("Der Wert {value} liegt ausserhalb des unterstützten Zählbereichs.")).at(port))
}

/// ➡️ A vector input as the kernel's vector.
pub fn vector3(inputs: &WidgetInputs, port: &str) -> Result<Vec3, WidgetFault> {
    let axes = inputs.vector(port)?;
    Ok(Vec3([narrowed(axes[0], port)?, narrowed(axes[1], port)?, narrowed(axes[2], port)?]))
}

/// 📍️ A point input as the kernel's vector.
pub fn point3(inputs: &WidgetInputs, port: &str) -> Result<Vec3, WidgetFault> {
    let axes = inputs.point(port)?;
    Ok(Vec3([narrowed(axes[0], port)?, narrowed(axes[1], port)?, narrowed(axes[2], port)?]))
}

/// 📦️ The single `mesh` output.
pub fn mesh_output(mesh: HalfedgeMesh) -> Outputs {
    outputs([("mesh", GeometryValue::mesh(mesh))])
}
//#endregion 🔖️Inputs

//#region 🔖️Machines
/// 🪜️ One slice of a machine: it needs more calls (with a 0..=1 progress) or it produced the outputs.
pub enum Flow {
    Working(f32),
    Done(Outputs),
}

/// 🧵️ A started piece of mesh work that advances by the fuel its caller's context funds.
pub trait Machine: Send {
    /// ⏱️ Does at most the units of work `cx` funds.
    fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<Flow, WidgetFault>;
    /// 💧️ Drops whatever the machine holds.
    fn cancel(&mut self);
    /// 📣️ What a finished machine adjusted.
    fn notices(&self) -> Vec<semio_s_artifact_procedural_3d_geometry_value::Notice> {
        Vec::new()
    }
}

type Build = Box<dyn FnOnce() -> Result<Box<dyn Machine>, WidgetFault> + Send>;

struct MachineJob {
    quality: Quality,
    build: Option<Build>,
    machine: Option<Box<dyn Machine>>,
    finished: bool,
}

impl MachineJob {
    fn fault(&mut self, fault: WidgetFault) -> WidgetStep {
        self.finished = true;
        self.build = None;
        self.machine = None;
        WidgetStep::Done(WidgetEvaluation::faulted(fault, self.quality))
    }
}

impl WidgetJob for MachineJob {
    fn step(&mut self, cx: &mut StepContext<'_>) -> Result<Option<WidgetStep>, OriginalTurnFailure> {
        if self.finished {
            return Ok(Some(self.fault(cancelled_fault())));
        }
        if unfunded(cx) {
            return Ok(None);
        }
        let fuel = fuel_budget(cx);
        let outcome = catch_unwind(AssertUnwindSafe(|| {
            if let Some(build) = self.build.take() {
                self.machine = Some(build()?);
            }
            match self.machine.as_mut() {
                Some(machine) => machine.advance(cx),
                None => Err(cancelled_fault()),
            }
        }));
        settle(cx, fuel, matches!(outcome, Ok(Ok(Flow::Working(_)))));
        Ok(Some(match outcome {
            Ok(Ok(Flow::Working(progress))) => WidgetStep::Working { progress: progress.clamp(0.0, 0.999) },
            Ok(Ok(Flow::Done(outputs))) => {
                self.finished = true;
                let notices = self.machine.take().map_or_else(Vec::new, |machine| machine.notices());
                WidgetStep::Done(WidgetEvaluation::ok(outputs, self.quality).with_notices(notices))
            }
            Ok(Err(fault)) => self.fault(fault),
            Err(_) => self.fault(stopped_fault()),
        }))
    }

    fn cancel(&mut self) {
        self.finished = true;
        self.build = None;
        if let Some(machine) = self.machine.as_mut() {
            machine.cancel();
        }
        self.machine = None;
    }
}

/// 🚀️ Starts a widget job whose machine is built inside the first step.
pub fn run(kind: &Kind, build: impl FnOnce() -> Result<Box<dyn Machine>, WidgetFault> + Send + 'static) -> Box<dyn WidgetJob> {
    Box::new(MachineJob { quality: kind.quality, build: Some(Box::new(build)), machine: None, finished: false })
}

/// 💼️ A kernel job that turns a mesh into a mesh in budgeted units.
pub trait Stepper: Send {
    fn step(&mut self, budget: usize, cx: &mut StepContext<'_>) -> Result<MeshModelingStep, MeshKernelError>;
    fn cancel(&mut self);
}

/// 🎟️ Advances a kernel modeling job by up to `budget` units inside the caller's own turn: the turn's grant and fuel fund one original effect.
pub fn modeling_slice(job: &mut MeshModelingJob, budget: usize, cx: &mut StepContext<'_>) -> Result<MeshModelingStep, MeshKernelError> {
    let grant = cx.retained_grant();
    let demand=job.orientation_normal_demand(grant.maximum_copy_bytes).map_err(MeshKernelError::Retained)?
        .or(job.refined_surface_demand(grant.maximum_copy_bytes).map_err(MeshKernelError::Retained)?);
    if let Some(demand)=demand {
        if !cx.admit_work_step(demand).map_err(MeshKernelError::Retained)? {
            return Ok(MeshModelingStep::Working(job.progress()));
        }
    }
    let mut receipt=RetainedCloneProgress::default();
    let Some((step,work))=cx.with_original_effect(grant,|_,effect|job.step(budget,effect,&mut receipt)).map_err(MeshKernelError::Retained)? else {
        return Ok(MeshModelingStep::Working(job.progress()));
    };
    cx.consume_work(work);
    if receipt!=RetainedCloneProgress::default() {cx.consume_retained(receipt).map_err(MeshKernelError::Retained)?;}
    step
}

/// 📣️ Advances a kernel tessellation by up to `events` producer events, each inside the caller's own turn.
pub fn tessellation_slice(job: &mut MeshTessellationJob, events: usize, cx: &mut StepContext<'_>) -> Result<MeshTessellationStep, MeshKernelError> {
    let mut last = MeshTessellationStep::Working(job.progress());
    for _ in 0..events.max(1) {
        let grant = cx.retained_grant();
        let Some((step, _)) = cx.with_original_effect(grant, |_, effect| job.step(effect)).map_err(MeshKernelError::Retained)? else { break };
        last = step.map_err(MeshKernelError::Retained)?.0;
        if !matches!(last, MeshTessellationStep::Working(_)) {
            break;
        }
    }
    Ok(last)
}

impl Stepper for MeshModelingJob {
    fn step(&mut self, budget: usize, cx: &mut StepContext<'_>) -> Result<MeshModelingStep, MeshKernelError> {
        modeling_slice(self, budget, cx)
    }

    fn cancel(&mut self) {
        MeshModelingJob::cancel(self);
    }
}

impl Stepper for MeshSurfaceJob {
    fn step(&mut self, budget: usize, _cx: &mut StepContext<'_>) -> Result<MeshModelingStep, MeshKernelError> {
        MeshSurfaceJob::step(self, budget)
    }

    fn cancel(&mut self) {
        MeshSurfaceJob::cancel(self);
    }
}

/// 📊 The progress ratio of a kernel job.
pub fn ratio(progress: MeshModelingProgress) -> f32 {
    progress.units_done as f32 / progress.units_total.max(1) as f32
}

struct Modeling<J: Stepper>(J);

impl<J: Stepper> Machine for Modeling<J> {
    fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<Flow, WidgetFault> {
        match self.0.step(fuel_budget(cx).saturating_mul(BATCH), cx).kernel()? {
            MeshModelingStep::Working(progress) => Ok(Flow::Working(ratio(progress))),
            MeshModelingStep::Done(mesh) => Ok(Flow::Done(mesh_output(mesh))),
            MeshModelingStep::Cancelled(_) => Err(cancelled_fault()),
        }
    }

    fn cancel(&mut self) {
        self.0.cancel();
    }
}

/// ▶️ Starts a widget job over a kernel mesh job that `make` builds inside the first step; the finished mesh is the `mesh` output.
pub fn modeling<J: Stepper + 'static>(kind: &Kind, make: impl FnOnce() -> Result<J, WidgetFault> + Send + 'static) -> Box<dyn WidgetJob> {
    run(kind, move || Ok(Box::new(Modeling(make()?)) as Box<dyn Machine>))
}
struct Decimating {
    job: MeshModelingJob,
    asked: (f32, usize, usize),
    notices: Vec<semio_s_artifact_procedural_3d_geometry_value::Notice>,
}

impl Machine for Decimating {
    fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<Flow, WidgetFault> {
        match modeling_slice(&mut self.job, fuel_budget(cx).saturating_mul(BATCH), cx).kernel()? {
            MeshModelingStep::Working(progress) => Ok(Flow::Working(ratio(progress))),
            MeshModelingStep::Done(mesh) => {
                let (requested_ratio, initial_vertices, initial_faces) = self.asked;
                let report = MeshDecimation { requested_ratio, initial_vertices, initial_faces, vertices: mesh.vertex_count(), faces: mesh.face_count() };
                self.notices = report.notice().into_iter().collect();
                Ok(Flow::Done(mesh_output(mesh)))
            }
            MeshModelingStep::Cancelled(_) => Err(cancelled_fault()),
        }
    }

    fn cancel(&mut self) {
        self.job.cancel();
    }

    fn notices(&self) -> Vec<semio_s_artifact_procedural_3d_geometry_value::Notice> {
        self.notices.clone()
    }
}

/// 🪶️ Starts a decimation of the mesh `make` reads inside the first step; a missed target is reported.
pub fn decimating(kind: &Kind, make: impl FnOnce() -> Result<(HalfedgeMesh, f32), WidgetFault> + Send + 'static) -> Box<dyn WidgetJob> {
    run(kind, move || {
        let (mesh, ratio) = make()?;
        let asked = (ratio, mesh.vertex_count(), mesh.face_count());
        Ok(Box::new(Decimating { job: mesh.decimate_job_owned(ratio).kernel()?, asked, notices: Vec::new() }) as Box<dyn Machine>)
    })
}

/// 🔎️ Reads a polygon source in bounded slices: it answers `None` until the whole text is read.
pub type Parse = Box<dyn FnMut(usize, &mut StepContext<'_>) -> Result<Option<PolygonMeshSource>, WidgetFault> + Send>;

struct FromSource {
    parse: Parse,
    job: Option<MeshModelingJob>,
}

impl Machine for FromSource {
    fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<Flow, WidgetFault> {
        let fuel = fuel_budget(cx);
        if self.job.is_none() {
            match (self.parse)(fuel, cx)? {
                Some(source) => self.job = Some(HalfedgeMesh::polygon_source_job(source).kernel()?),
                None => return Ok(Flow::Working(0.05)),
            }
        }
        let Some(job) = self.job.as_mut() else { return Ok(Flow::Working(0.05)) };
        match modeling_slice(job, fuel.saturating_mul(BATCH), cx).kernel()? {
            MeshModelingStep::Working(progress) => Ok(Flow::Working(0.05 + 0.9 * ratio(progress))),
            MeshModelingStep::Done(mesh) => Ok(Flow::Done(mesh_output(mesh))),
            MeshModelingStep::Cancelled(_) => Err(cancelled_fault()),
        }
    }

    fn cancel(&mut self) {
        if let Some(job) = self.job.as_mut() {
            job.cancel();
        }
    }
}

/// 🔍️ Starts a widget job that reads a polygon source with the parser `make` builds inside the first step and reconstructs it with the kernel's polygon source job.
pub fn from_source(kind: &Kind, make: impl FnOnce() -> Result<Parse, WidgetFault> + Send + 'static) -> Box<dyn WidgetJob> {
    run(kind, move || Ok(Box::new(FromSource { parse: make()?, job: None }) as Box<dyn Machine>))
}
//#endregion 🔖️Machines
