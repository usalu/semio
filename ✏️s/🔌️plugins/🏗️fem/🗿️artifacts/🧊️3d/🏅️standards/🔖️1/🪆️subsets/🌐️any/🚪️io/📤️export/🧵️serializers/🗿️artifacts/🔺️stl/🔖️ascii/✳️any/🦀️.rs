//! 🚪️ fem3d → stl — foreign `Serializer<Fem3dSnapshot>`: the mesh of [`model_mesh`](crate::standards::v1::subsets::any::io::exchange::model_mesh), every solid's
//! boundary and every member as a square prism of its section area, handed to stdio's `SemioMeshToStl` bridge and `encode_stl_ascii` grammar.
//!
//! `IoFidelity::Lossy`: a mesh carries no material, section, support, load or analysis setting.

use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;
use semio_os_kernel::io::io_mechanism::ArchiveChildren;
use semio_os_kernel::io::io_mechanism::Serializer;
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoError,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_plugin::ArtifactSerializer,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_semio_mesh_export::serializers::artifacts::stl::v_ascii::any::SemioMeshToStl;
use semio_s_artifact_stdio_stl::standards::v_ascii::engine::encode_stl_ascii;

/// 🎯️ The foreign dialect this leaf writes.
pub const STL_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.stl", standard: StandardId("ascii"), subset: SubsetId::ANY };

/// 🔺️ The solid and member mesh as real ASCII `.stl` text.
pub fn stl_text(from: &Fem3dSnapshot) -> Result<String, IoError> {
    let (mesh, _) = crate::standards::v1::subsets::any::io::exchange::model_mesh(from);
    let stl = ::semio_framework_async::poll::resolve_ready(SemioMeshToStl::serialize(&mesh)).map_err(|error| IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("fem3d→stl: {error}"))))?;
    Ok(encode_stl_ascii(&stl))
}

/// 🧵️ `s.fem.fem3d@1/*` → `s.stdio.stl@ascii/*`.
pub struct Fem3dIntoStl;

impl Serializer<Fem3dSnapshot> for Fem3dIntoStl {
    const INTO: Dialect = STL_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &Fem3dSnapshot, _: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        Ok(IoOutcome::clean(IoPayload::Text(stl_text(from)?)))
    }
}
