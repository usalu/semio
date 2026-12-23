//! 🚪️ fem3d → obj — foreign `Serializer<Fem3dSnapshot>`: the mesh of [`model_mesh`](crate::standards::v1::subsets::any::io::exchange::model_mesh), every solid's
//! boundary and every member as a square prism of its section area, handed to stdio's `SemioMeshToObj` bridge and `encode_obj` grammar.
//!
//! `IoFidelity::Lossy`: a mesh carries no material, section, support, load or analysis setting.

use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;
use semio_os_kernel::io::io_mechanism::ArchiveChildren;
use semio_os_kernel::io::io_mechanism::Serializer;
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoError,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_plugin::ArtifactSerializer,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_obj::standards::v3_0::engine::encode_obj;
use semio_s_artifact_stdio_semio_mesh_export::serializers::artifacts::obj::v3_0::any::SemioMeshToObj;

/// 🎯️ The foreign dialect this leaf writes.
pub const OBJ_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.obj", standard: StandardId("3.0"), subset: SubsetId::ANY };

/// 🧊️ The solid and member mesh as real `.obj` text.
pub fn obj_text(from: &Fem3dSnapshot) -> Result<String, IoError> {
    let (mesh, _) = crate::standards::v1::subsets::any::io::exchange::model_mesh(from);
    let obj = ::semio_framework_async::poll::resolve_ready(SemioMeshToObj::serialize(&mesh)).map_err(|error| IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("fem3d→obj: {error}"))))?;
    Ok(encode_obj(&obj))
}

/// 🧵️ `s.fem.fem3d@1/*` → `s.stdio.obj@3.0/*`.
pub struct Fem3dIntoObj;

impl Serializer<Fem3dSnapshot> for Fem3dIntoObj {
    const INTO: Dialect = OBJ_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &Fem3dSnapshot, _: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        Ok(IoOutcome::clean(IoPayload::Text(obj_text(from)?)))
    }
}
