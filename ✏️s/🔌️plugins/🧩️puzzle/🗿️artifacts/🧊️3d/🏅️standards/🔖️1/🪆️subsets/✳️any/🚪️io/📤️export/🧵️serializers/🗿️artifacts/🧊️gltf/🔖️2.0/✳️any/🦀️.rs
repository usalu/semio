//! 📤️ puzzle3d → gltf: every object's mesh at its pose, composed from the stdio codecs. `IoFidelity::Lossy`; losses are returned.
use crate::assembly::export_snapshot_assembly;
use semio_s_artifact_puzzle_3d_model::snapshot::Puzzle3dSnapshot;
use semio_s_plugin_puzzle_assembly::{AssemblyFormat, Exported};

pub fn serialize_bytes(snapshot: &Puzzle3dSnapshot) -> Result<Exported, String> {
    export_snapshot_assembly(snapshot, AssemblyFormat::Glb)
}

/// 📄️ The same assembly as a `.gltf` JSON document with embedded buffers.
pub fn serialize_document(snapshot: &Puzzle3dSnapshot) -> Result<Exported, String> {
    export_snapshot_assembly(snapshot, AssemblyFormat::Gltf)
}
