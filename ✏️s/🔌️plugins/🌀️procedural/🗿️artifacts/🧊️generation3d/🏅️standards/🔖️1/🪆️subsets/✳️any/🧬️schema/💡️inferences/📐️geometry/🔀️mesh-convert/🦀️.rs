//! 🔀️ `mesh.convert` computes: a B-Rep shape to a triangle mesh through the shape value's resumable tessellation job, and a mesh to a faceted B-Rep shape through the kernel's retained mesh import.
//!
//! A mesh is turned into B-Rep as triangles: polygons are triangulated first, every triangle becomes a planar face, a closed oriented mesh becomes a solid and an open one a shell. Curved surfaces are not reconstructed.
#![allow(clippy::result_large_err)]

use semio_framework_3d::mesh::{MeshModelingOps};
use semio_s_artifact_procedural_3d_model::catalogue::Kind;
use semio_s_artifact_procedural_3d_mesh_support::cancelled_fault;
use semio_s_artifact_procedural_3d_mesh_support::capacity_fault;
use semio_s_artifact_procedural_3d_mesh_support::mesh_output;
use semio_s_artifact_procedural_3d_mesh_support::modeling_slice;
use semio_s_artifact_procedural_3d_mesh_support::ratio;
use semio_s_artifact_procedural_3d_mesh_support::run;
use semio_s_artifact_procedural_3d_mesh_support::tessellation_slice;
use semio_s_artifact_procedural_3d_mesh_support::Flow;
use semio_s_artifact_procedural_3d_mesh_support::KernelResult;
use semio_s_artifact_procedural_3d_mesh_support::Machine;
use semio_s_artifact_procedural_3d_mesh_support::BATCH;
use semio_s_artifact_procedural_3d_geometry_compute::ComputeEntry;
use semio_s_artifact_procedural_3d_geometry_compute::KernelSession;
use semio_s_artifact_procedural_3d_geometry_compute::{fuel_budget, StepContext};
use semio_s_artifact_procedural_3d_geometry_compute::WidgetJob;
use semio_s_artifact_procedural_3d_geometry_inputs::WidgetInputs;
use semio_s_artifact_procedural_3d_geometry_value::body_fault;
use semio_s_artifact_procedural_3d_geometry_value::kernel_fault;
use semio_s_artifact_procedural_3d_geometry_value::outputs;
use semio_s_artifact_procedural_3d_geometry_value::GeometryValue;
use semio_s_artifact_procedural_3d_geometry_value::Notice;
use semio_s_artifact_procedural_3d_geometry_value::WidgetFault;
use semio_framework_3d_brep_engine::{MeshImportCursor, ShapeTessellationJob, ShapeValue};
use semio_framework_3d_brep_tessellation::TessellationStep;
use semio_framework_3d::mesh::{HalfedgeMesh, MeshModelingJob, MeshModelingStep, MeshTessellationJob, MeshTessellationStep};

const FACE_LIMIT: usize = 100_000;

struct FromBrep {
    tessellation: Option<ShapeTessellationJob>,
    job: Option<MeshModelingJob>,
    notices: Vec<Notice>,
}

impl Machine for FromBrep {
    fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<Flow, WidgetFault> {
        let fuel = fuel_budget(cx);
        if let Some(tessellation) = self.tessellation.as_mut() {
            return match tessellation.step(fuel).map_err(|error| kernel_fault(&error))? {
                TessellationStep::Working(progress) => Ok(Flow::Working(0.5 * progress.units_done as f32 / progress.units_total.max(1) as f32)),
                TessellationStep::Cancelled(_) => Err(cancelled_fault()),
                TessellationStep::Done(_) => {
                    let Some((transfer, report)) = self.tessellation.take().and_then(ShapeTessellationJob::into_mesh) else { return Err(cancelled_fault()) };
                    self.notices = report.adjustments().into_iter().map(|adjustment| adjustment.notice()).collect();
                    let triangles = transfer.index.len() / 3;
                    if triangles > FACE_LIMIT {
                        return Err(capacity_fault(("The tessellation", "Die Triangulierung"), triangles, FACE_LIMIT, "deflection"));
                    }
                    self.job = Some(HalfedgeMesh::indexed_triangle_job(transfer.position, transfer.index, Vec::new()).kernel()?);
                    Ok(Flow::Working(0.5))
                }
            };
        }
        let Some(job) = self.job.as_mut() else { return Err(cancelled_fault()) };
        match modeling_slice(job, fuel.saturating_mul(BATCH), cx).kernel()? {
            MeshModelingStep::Working(progress) => Ok(Flow::Working(0.5 + 0.5 * ratio(progress))),
            MeshModelingStep::Done(mesh) => Ok(Flow::Done(mesh_output(mesh))),
            MeshModelingStep::Cancelled(_) => Err(cancelled_fault()),
        }
    }

    fn cancel(&mut self) {
        if let Some(tessellation) = self.tessellation.as_mut() {
            tessellation.cancel();
        }
        if let Some(job) = self.job.as_mut() {
            job.cancel();
        }
        self.tessellation = None;
        self.job = None;
    }

    fn notices(&self) -> Vec<Notice> {
        self.notices.clone()
    }
}

fn from_brep(kind: &Kind, inputs: WidgetInputs) -> Box<dyn WidgetJob> {
    run(kind, move || {
        let shape: &ShapeValue = inputs.shape("shape")?;
        let tessellation = shape.tessellate_job(inputs.number("deflection")?).map_err(|error| kernel_fault(&error))?;
        Ok(Box::new(FromBrep { tessellation: Some(tessellation), job: None, notices: Vec::new() }) as Box<dyn Machine>)
    })
}

struct ToBrep {
    tessellation: Option<MeshTessellationJob>,
    session: KernelSession,
    cursor: Option<MeshImportCursor>,
    tolerance: f64,
}

impl Machine for ToBrep {
    fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<Flow, WidgetFault> {
        let fuel = fuel_budget(cx);
        if let Some(job) = self.tessellation.as_mut() {
            return match tessellation_slice(job, fuel.saturating_mul(BATCH), cx).kernel()? {
                MeshTessellationStep::Working(progress) => Ok(Flow::Working(0.3 * ratio(progress))),
                MeshTessellationStep::Cancelled(_) => Err(cancelled_fault()),
                MeshTessellationStep::Done(transfer) => {
                    self.tessellation = None;
                    MeshImportCursor::validate_admission_counts(transfer.positions.len(), transfer.indices.len(), self.tolerance).map_err(|error| body_fault(&error))?;
                    self.cursor = Some(MeshImportCursor::new(transfer.positions, transfer.normals, transfer.indices, self.tolerance).map_err(|error| body_fault(&error))?);
                    Ok(Flow::Working(0.3))
                }
            };
        }
        let Some(cursor) = self.cursor.as_mut() else { return Err(cancelled_fault()) };
        match self.session.brep().step_mesh_import_sync(cursor, fuel.saturating_mul(BATCH)).map_err(|error| kernel_fault(&error))? {
            Some(handle) => Ok(Flow::Done(outputs([("shape", GeometryValue::shape(self.session.export(&handle)?))]))),
            None => {
                let (done, total, _) = cursor.progress();
                Ok(Flow::Working(0.3 + 0.7 * done as f32 / total.max(1) as f32))
            }
        }
    }

    fn cancel(&mut self) {
        if let Some(cursor) = self.cursor.as_mut() {
            cursor.cancel();
        }
        self.tessellation = None;
        self.cursor = None;
    }
}

fn to_brep(kind: &Kind, inputs: WidgetInputs) -> Box<dyn WidgetJob> {
    run(kind, move || {
        let mesh = (**inputs.mesh("mesh")?).clone();
        Ok(Box::new(ToBrep { tessellation: Some(MeshTessellationJob::new(mesh)), session: KernelSession::new(), cursor: None, tolerance: inputs.number("tolerance")? }) as Box<dyn Machine>)
    })
}

/// 📚️ This facet's catalogue category: its slug and its schema-first definition.
pub const CATEGORY: (&str, &str) = ("mesh-convert", include_str!("../../../🗂️catalogue/🔣️mesh-convert.json"));
/// 🗃️ The `mesh.convert` registrations.
pub const COMPUTES: &[ComputeEntry] = &[ComputeEntry { id: "mesh.convert.fromBrep", start: from_brep }, ComputeEntry { id: "mesh.convert.toBrep", start: to_brep }];

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
