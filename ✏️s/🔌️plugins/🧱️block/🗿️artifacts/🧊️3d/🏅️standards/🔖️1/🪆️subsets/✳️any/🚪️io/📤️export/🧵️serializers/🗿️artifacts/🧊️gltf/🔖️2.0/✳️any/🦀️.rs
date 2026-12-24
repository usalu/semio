//! 📤️ block3d → gltf: the first representation with a mesh, composed from the stdio codecs. `IoFidelity::Lossy`; losses are returned.
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_plugin_block_exchange::{export_representation, Exported};
use semio_s_plugin_block_exchange::AssemblyFormat;

pub fn serialize_bytes(snapshot: &Block3dSnapshot) -> Result<Exported, String> {
    export_representation(&snapshot.representations, AssemblyFormat::Glb)
}

/// 📄️ The same mesh as a `.gltf` JSON document with embedded buffers.
pub fn serialize_document(snapshot: &Block3dSnapshot) -> Result<Exported, String> {
    export_representation(&snapshot.representations, AssemblyFormat::Gltf)
}
