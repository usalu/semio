//! 📥️ block3d ← glTF/GLB: the file becomes one more representation whose mesh url carries the geometry.
use semio_s_plugin_block::BlockRepresentation;
use semio_s_plugin_block_exchange::{part_representation, Refusal};

/// 🧊️ The representation of one file, with an id none of `existing` holds.
pub fn deserialize_bytes(file_name: &str, bytes: &[u8], existing: &[&str]) -> Result<BlockRepresentation, Refusal> {
    part_representation(file_name, bytes, existing)
}
