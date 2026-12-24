use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io as io_root;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, IoRunControl, Serializer};
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoError,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

/// 🎯️ The hub dialect this leaf writes.
pub const MESH_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("mesh") };

/// 🧵️ `s.remodel.remodeling@1/*` → `s.stdio.semio@v1/mesh`: the surface with its colour texture and the point cloud with
/// its colours ([`io_root::scene_hub_mesh`]), with one diagnostic per kind of information left behind.
pub struct RemodelingIntoSemioMesh;

impl Serializer<RemodelingSnapshot> for RemodelingIntoSemioMesh {
    const INTO: Dialect = MESH_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &RemodelingSnapshot, _: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        control.checkpoint().map_err(IoError::from_value_error)?;
        let (semio, diagnostics) = io_root::scene_hub_mesh(from).map_err(|reason| IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("remodeling→semio/mesh: {reason}"))))?;
        Ok(IoOutcome { value: IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&semio)), diagnostics })
    }
}
