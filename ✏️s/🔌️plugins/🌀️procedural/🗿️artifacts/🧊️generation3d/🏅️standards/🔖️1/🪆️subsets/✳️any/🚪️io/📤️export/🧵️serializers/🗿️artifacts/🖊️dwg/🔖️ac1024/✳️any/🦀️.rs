//! 🖊️ generation3d → `s.stdio.dwg` — the document's EVALUATED preview mesh as a real DWG polyface mesh.
//!
//! 🐛️ Before ticket 26/09/09/PROCEDURAL-3D-END-TO-END this leaf emitted the artifact's own DSL text
//! under a `.dwg` name (see the stl sibling's doc comment for the shared defect).
//!
//! Composition: caller-prepared `SemioMeshSnapshot` → `SemioMeshToDwg`, which builds one real
//! `DwgGeometry::PolyfaceMesh` entity on its own layer — a mesh entity, not an edge-polyline
//! fallback — then dwg's own `encode_dwg` for the native container bytes.
//!
//! 🔖 The artifact's registered dialect and the written container are both `ac1024` (R2010).
use semio_s_artifact_procedural_3d_mesh_bridge::io_error;
use semio_plugin::ArtifactSerializer;
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::schema::snapshot::DwgSnapshot;
use semio_s_artifact_stdio_semio_mesh_export::serializers::artifacts::dwg::v_ac1024::any::SemioMeshToDwg;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot;

pub fn serialize_mesh(mesh: &SemioMeshSnapshot) -> Result<DwgSnapshot, semio_framework_diagnostic::TextError> {
    ::semio_framework_async::poll::resolve_ready(SemioMeshToDwg::serialize(mesh)).map_err(|error| io_error(format!("generation3d→dwg: {error}")))
}

/// 🖊️ Native container bytes through dwg's own `dwg_to_bytes` writer, which stamps the version
/// header itself instead of cross-checking the empty header fields of a freshly bridged snapshot.
pub fn serialize_mesh_bytes(mesh: &SemioMeshSnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    let drawing = serialize_mesh(mesh)?.drawing.to_native().map_err(|error| io_error(format!("generation3d→dwg: {error}")))?;
    semio_s_artifact_stdio_dwg_write::standards::v_ac1024::subsets::any::io::export::dwg_to_bytes(&drawing).map_err(|error| io_error(format!("generation3d→dwg: {error}")))
}
