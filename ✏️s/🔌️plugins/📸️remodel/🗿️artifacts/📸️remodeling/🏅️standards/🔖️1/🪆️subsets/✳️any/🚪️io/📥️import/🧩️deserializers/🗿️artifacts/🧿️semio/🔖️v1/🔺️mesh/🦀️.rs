use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io as io_root;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_os_kernel::io::io_mechanism::{Deserializer, IoRunControl};
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoError,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot;

/// 🎯️ The hub dialect this leaf reads.
pub const MESH_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("mesh") };

/// 🧩️ `s.stdio.semio@v1/mesh` → `s.remodel.remodeling@1/*`: triangles become the surface with its colour texture, points the sparse cloud with its colours.
pub struct SemioMeshIntoRemodeling;

impl Deserializer<RemodelingSnapshot> for SemioMeshIntoRemodeling {
    const FROM: Dialect = MESH_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<RemodelingSnapshot> {
        let refuse = |reason: String| IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("semio/mesh→remodeling: {reason}")));
        let IoPayload::Binary(bytes) = payload else {
            return Err(refuse("expected a binary snapshot pack".to_string()));
        };
        let semio = <SemioMeshSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| refuse(error.to_string()))?;
        control.checkpoint().map_err(IoError::from_value_error)?;
        let (scene, diagnostics) = io_root::scene_from_hub_mesh(&semio).map_err(refuse)?;
        Ok(IoOutcome { value: scene, diagnostics })
    }
}
