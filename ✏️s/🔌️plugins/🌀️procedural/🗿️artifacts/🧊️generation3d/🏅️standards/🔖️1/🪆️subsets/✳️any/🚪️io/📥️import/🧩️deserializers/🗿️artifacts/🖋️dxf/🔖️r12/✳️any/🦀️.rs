//! 🖋️ generation3d ← `s.stdio.dxf@r12`: the surface entities of a drawing become editable polygon inputs, one per layer; every other entity is counted for the caller to report.
use semio_plugin::ArtifactDeserializer;
use semio_s_artifact_procedural_3d_mesh_bridge::{import_semio_mesh, io_error};
use semio_s_artifact_procedural_3d_model::snapshot::Generation3dSnapshot;
use semio_s_artifact_stdio_dxf::standards::v_r12::subsets::any::io::text::snapshot::parse_dxf_document;
use semio_s_artifact_stdio_dxf::DxfSnapshot;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot;
use semio_s_artifact_stdio_semio_mesh_import::deserializers::artifacts::dxf::v_r12::any::{dxf_skipped_entities, SemioMeshFromDxf};

fn decode(bytes: &[u8]) -> Result<DxfSnapshot, semio_framework_diagnostic::TextError> {
    let text = std::str::from_utf8(bytes).map_err(|error| io_error(format!("generation3d←dxf: dxf is not valid utf-8: {error}")))?;
    parse_dxf_document(text).map_err(|error| io_error(format!("generation3d←dxf: {error}")))
}

/// 🕳️ The entity kinds of a drawing that carry no surface, with how often each occurs.
pub fn skipped_entities(bytes: &[u8]) -> Result<Vec<(String, usize)>, semio_framework_diagnostic::TextError> {
    Ok(dxf_skipped_entities(&decode(bytes)?))
}

pub fn mesh_from_bytes(bytes: &[u8]) -> Result<SemioMeshSnapshot, semio_framework_diagnostic::TextError> {
    let drawing = decode(bytes)?;
    let mesh = ::semio_framework_async::poll::resolve_ready(SemioMeshFromDxf::deserialize(&drawing)).map_err(|error| io_error(format!("generation3d←dxf: {error}")))?;
    if mesh.meshes.is_empty() {
        let skipped = dxf_skipped_entities(&drawing).into_iter().map(|(kind, count)| format!("{count} {kind}")).collect::<Vec<_>>().join(", ");
        return Err(io_error(format!("generation3d←dxf: the drawing holds no surface entity (skipped: {skipped})")));
    }
    Ok(mesh)
}

pub fn deserialize_bytes(bytes: &[u8]) -> Result<Generation3dSnapshot, semio_framework_diagnostic::TextError> {
    import_semio_mesh(&mesh_from_bytes(bytes)?)
}
