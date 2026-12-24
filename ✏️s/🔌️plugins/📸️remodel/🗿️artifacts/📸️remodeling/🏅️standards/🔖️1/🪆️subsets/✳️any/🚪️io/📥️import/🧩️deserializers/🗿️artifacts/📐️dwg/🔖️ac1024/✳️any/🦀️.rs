use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::exchange::import_file;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_os_kernel::io::io_mechanism::Deserializer;
use {semio_framework::io_schema::Confidence,semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoError,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

/// 🎯️ The foreign dialect this leaf reads.
pub const DWG_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.dwg", standard: StandardId("ac1024"), subset: SubsetId::ANY };

/// 🧩️ `s.stdio.dwg@ac1024/*` → `s.remodel.remodeling@1/*` — the drawing's polyface and 3D-face surfaces become a
/// durable imported mesh; every other drawing entity is dropped: `IoFidelity::Lossy`.
pub struct DwgIntoRemodeling;

impl Deserializer<RemodelingSnapshot> for DwgIntoRemodeling {
    const FROM: Dialect = DWG_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn sniff(payload: &IoPayload) -> Confidence {
        match payload {
            IoPayload::Binary(bytes) if bytes.starts_with(b"AC10") => Confidence::High,
            _ => Confidence::None,
        }
    }
    async fn deserialize(payload: &IoPayload, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<RemodelingSnapshot> {
        let refusal = |reason: String| IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("dwg→remodeling: {reason}")));
        let IoPayload::Binary(bytes) = payload else { return Err(refusal("expected a binary dwg payload".into())) };
        let imported = import_file("import.dwg", bytes).map_err(|error| refusal(error.to_string()))?;
        Ok(IoOutcome::clean(*imported.scene))
    }
}
