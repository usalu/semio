use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::exchange::export_file;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoError,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

/// 🎯️ The foreign dialect this leaf writes.
pub const DWG_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.dwg", standard: StandardId("ac1024"), subset: SubsetId::ANY };

/// 🧵️ `s.remodel.remodeling@1/*` → `s.stdio.dwg@ac1024/*` — the surface `results.mesh` as a drawing through stdio's
/// `semio/mesh` DWG bridge. `IoFidelity::Lossy`: only the surface travels.
pub struct RemodelingIntoDwg;

impl Serializer<RemodelingSnapshot> for RemodelingIntoDwg {
    const INTO: Dialect = DWG_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &RemodelingSnapshot, _: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let file = export_file(from, "dwg").map_err(|error| IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("remodeling→dwg: {error}"))))?;
        Ok(IoOutcome::clean(IoPayload::Binary(file.bytes)))
    }
}
