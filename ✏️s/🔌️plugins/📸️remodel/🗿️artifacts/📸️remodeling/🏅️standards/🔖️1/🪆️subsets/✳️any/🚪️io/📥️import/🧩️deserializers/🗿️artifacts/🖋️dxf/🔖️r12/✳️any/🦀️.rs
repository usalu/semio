use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::exchange::import_file;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_os_kernel::io::io_mechanism::Deserializer;
use {semio_framework::io_schema::Confidence,semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoError,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

/// 🎯️ The foreign dialect this leaf reads.
pub const DXF_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.dxf", standard: StandardId("r12"), subset: SubsetId::ANY };

/// 🧩️ `s.stdio.dxf@r12/*` → `s.remodel.remodeling@1/*` — `3DFACE`, `SOLID` and polyface or polygon meshes become a
/// durable imported mesh; every other entity is dropped: `IoFidelity::Lossy`.
pub struct DxfIntoRemodeling;

impl Deserializer<RemodelingSnapshot> for DxfIntoRemodeling {
    const FROM: Dialect = DXF_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn sniff(payload: &IoPayload) -> Confidence {
        match payload {
            IoPayload::Text(text) if text.contains("SECTION") && text.contains("ENTITIES") => Confidence::Medium,
            _ => Confidence::None,
        }
    }
    async fn deserialize(payload: &IoPayload, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<RemodelingSnapshot> {
        let refusal = |reason: String| IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("dxf→remodeling: {reason}")));
        let IoPayload::Text(text) = payload else { return Err(refusal("expected a text dxf payload".into())) };
        let imported = import_file("import.dxf", text.as_bytes()).map_err(|error| refusal(error.to_string()))?;
        Ok(IoOutcome::clean(*imported.scene))
    }
}
