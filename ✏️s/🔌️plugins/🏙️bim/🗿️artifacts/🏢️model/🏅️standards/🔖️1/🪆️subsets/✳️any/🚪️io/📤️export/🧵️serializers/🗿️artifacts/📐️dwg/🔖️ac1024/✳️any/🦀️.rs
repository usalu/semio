//! 🧵️ `s.bim.model@1/*` → `s.stdio.dwg@ac1024/*`: the plan linework of every storey as a DWG drawing written by the stdio DWG codec.
//! 🔖 `IoFidelity::Lossy`: see [`crate::standards::v1::subsets::any::io::drawing::notes`].

use crate::standards::v1::subsets::any::io::drawing::{notes, plan_drawing, PlanDrawing};
use crate::standards::v1::subsets::any::io::with_inferred;
use semio_framework::io_schema::{IoError, IoFidelity, IoOutcome, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::{DwgColor, DwgDrawing, DwgEntity, DwgGeometry};
use semio_s_artifact_stdio_dwg_write::standards::v_ac1024::subsets::any::io::export::dwg_to_bytes;

/// 🪪️ The AC1024 dialect this leaf writes.
pub const DWG_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.dwg", standard: StandardId("ac1024"), subset: SubsetId::ANY };

/// 🗂️ The DWG drawing of a plan drawing, in metres.
pub fn dwg_drawing(plan: &PlanDrawing) -> DwgDrawing {
    let mut drawing = DwgDrawing::default();
    for stroke in &plan.strokes {
        let layer = drawing.ensure_layer(&stroke.layer);
        let vertices = stroke.vertices.iter().map(|v| [v[0], v[1]]).collect();
        let bulges = stroke.vertices.iter().map(|v| v[2]).collect();
        drawing.entities.push(DwgEntity { layer, color: DwgColor::ByLayer, geometry: DwgGeometry::LwPolyline { closed: stroke.closed, elevation: stroke.elevation, vertices, bulges } });
    }
    for caption in &plan.captions {
        let layer = drawing.ensure_layer(&caption.layer);
        drawing.entities.push(DwgEntity { layer, color: DwgColor::ByLayer, geometry: DwgGeometry::Text { at: caption.at, height: caption.height, rotation: caption.rotation, content: caption.value.clone() } });
    }
    drawing.recompute_extents();
    drawing
}

/// ✍️ The DWG bytes of the plans of an inference.
pub fn export_dwg(inferred: &ModelInference) -> Result<Vec<u8>, String> {
    dwg_to_bytes(&dwg_drawing(&plan_drawing(inferred)))
}

/// 📐️ The DWG serializer of the BIM model.
pub struct ModelIntoDwg;

impl Serializer<ModelSnapshot> for ModelIntoDwg {
    const INTO: Dialect = DWG_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &ModelSnapshot, _: &ArchiveChildren, _: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let bytes = with_inferred("ModelIntoDwg", from, export_dwg)?.map_err(|message| IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("ModelIntoDwg: {message}"))))?;
        let notes = notes();
        let diagnostics = notes.into_iter().map(|message| semio_framework_diagnostic::Diagnostic { code: semio_framework_diagnostic::FaultCode::new("bim.dwg.export.lossy"), severity: semio_framework_diagnostic::Severity::Warning, span: Default::default(), message, expected: None, scope: Default::default() }).collect();
        Ok(IoOutcome { value: IoPayload::Binary(bytes), diagnostics })
    }
}
