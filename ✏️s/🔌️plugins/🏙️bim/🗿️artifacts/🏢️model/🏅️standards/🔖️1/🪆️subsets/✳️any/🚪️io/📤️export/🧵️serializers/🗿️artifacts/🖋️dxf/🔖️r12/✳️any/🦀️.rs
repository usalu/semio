//! 🧵️ `s.bim.model@1/*` → `s.stdio.dxf@r12/*`: the plan linework of every storey as an R12 DXF drawing written by the stdio DXF codec.
//! 🔖 `IoFidelity::Lossy`: see [`crate::standards::v1::subsets::any::io::drawing::notes`].

use crate::standards::v1::subsets::any::io::drawing::{notes, plan_drawing, PlanDrawing};
use crate::standards::v1::subsets::any::io::with_inferred;
use semio_framework::io_schema::{IoFidelity, IoOutcome, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_stdio_dxf_snapshot::standards::v_r12::subsets::any::io::text::snapshot::print_dxf_document;
use semio_s_artifact_stdio_dxf_snapshot::standards::v_r12::subsets::any::schema::snapshot::{DxfEntity, DxfHeaderVar, DxfLayer, DxfPolyline, DxfSnapshot, DxfText, DxfValue, DxfVertex};

/// 🪪️ The R12 dialect this leaf writes.
pub const DXF_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.dxf", standard: StandardId("r12"), subset: SubsetId::ANY };

fn header(name: &str, group_code: i32, value: DxfValue) -> DxfHeaderVar {
    DxfHeaderVar { name: name.to_string(), group_code, value, extra_group_codes: Vec::new() }
}

/// 🗂️ The DXF document of a drawing, in metres.
pub fn dxf_snapshot(drawing: &PlanDrawing) -> DxfSnapshot {
    let mut snapshot = DxfSnapshot::default();
    snapshot.header_vars = vec![header("$ACADVER", 1, DxfValue::Str { value: "AC1009".to_string() }), header("$INSUNITS", 70, DxfValue::Int { value: 6 })];
    snapshot.tables.layers = drawing.layers.iter().map(|name| DxfLayer { name: name.clone(), color: 7, linetype: "CONTINUOUS".to_string(), flags: 0, unknown_group_codes: Vec::new() }).collect();
    let strokes = drawing.strokes.iter().map(|stroke| {
        let vertices = stroke.vertices.iter().map(|v| DxfVertex { x: v[0], y: v[1], z: stroke.elevation, bulge: v[2], unknown_group_codes: Vec::new() }).collect();
        DxfEntity::Polyline(DxfPolyline { vertices, closed: stroke.closed, layer: stroke.layer.clone(), unknown_group_codes: Vec::new() })
    });
    let captions = drawing.captions.iter().map(|caption| {
        let angle = (50, DxfValue::Double { value: caption.rotation.to_degrees() });
        DxfEntity::Text(DxfText { position: caption.at, height: caption.height, value: caption.value.clone(), layer: caption.layer.clone(), unknown_group_codes: vec![angle] })
    });
    snapshot.entities = strokes.chain(captions).collect();
    snapshot
}

/// ✍️ The DXF text of the plans of an inference.
pub fn export_dxf(inferred: &ModelInference) -> String {
    print_dxf_document(&dxf_snapshot(&plan_drawing(inferred)))
}

/// 🖋️ The DXF serializer of the BIM model.
pub struct ModelIntoDxf;

impl Serializer<ModelSnapshot> for ModelIntoDxf {
    const INTO: Dialect = DXF_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &ModelSnapshot, _: &ArchiveChildren, _: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let text = with_inferred("ModelIntoDxf", from, export_dxf)?;
        let notes = notes();
        let diagnostics = notes.into_iter().map(|message| semio_framework_diagnostic::Diagnostic { code: semio_framework_diagnostic::FaultCode::new("bim.dxf.export.lossy"), severity: semio_framework_diagnostic::Severity::Warning, span: Default::default(), message, expected: None, scope: Default::default() }).collect();
        Ok(IoOutcome { value: IoPayload::Text(text), diagnostics })
    }
}
