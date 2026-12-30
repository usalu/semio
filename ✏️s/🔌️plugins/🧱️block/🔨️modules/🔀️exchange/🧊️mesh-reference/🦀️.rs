//! 🧊️ Pure preparation of one picked or dropped mesh as a representation.

use super::{opened, part_representation, representation_with_url, AssemblyFormat, Refusal, Upload, MESH_FILE_BYTES};
use protocol::{parse_byte_file_url, BYTE_FILE_URL_SCHEME};
use semio_s_plugin_block::BlockRepresentation;

/// 🧬️ The staged mesh command input contract.
pub const IMPORT_MESH_SCHEMA: &str = include_str!("🧬️schema/🔣️.json");

/// 📏️ Reads the length only from a canonical retained byte-file URL.
pub fn byte_file_length(url: &str) -> Option<u64> { parse_byte_file_url(url).map(|reference| reference.byte_size) }

/// 🫙️ Whether a mesh url names a byte file kept beside the document instead of holding the mesh.
pub fn is_stored_mesh(url: &str) -> bool { url.starts_with(BYTE_FILE_URL_SCHEME) }

fn host_refusal(statement: &str) -> Refusal {
    match statement.split(':').next().unwrap_or_default() {
        "unsupported" => Refusal::MeshUnsupported,
        "malformed" => Refusal::MeshDamaged,
        "external" => Refusal::MeshNeedsFile,
        "empty" => Refusal::MeshEmpty,
        "too-large" => Refusal::MeshTooLarge,
        _ => Refusal::Unreadable,
    }
}

/// 📥️ One picked or dropped mesh as a representation: the `data:` URL of a small file, the byte-file URL of a GLB the host
/// converted and keeps beside the document, or the reason the host kept nothing.
pub fn picked_mesh(name: &str, payload: &str, existing: &[&str]) -> Result<BlockRepresentation, Refusal> {
    let extension = name.rsplit_once('.').map(|(_, extension)| extension).unwrap_or_default();
    if !matches!(AssemblyFormat::from_extension(extension), Some(AssemblyFormat::Glb | AssemblyFormat::Gltf | AssemblyFormat::Obj | AssemblyFormat::Stl | AssemblyFormat::Ply)) {
        return Err(Refusal::MeshUnsupported);
    }
    if let Some(statement) = payload.strip_prefix("semio-refused:") { return Err(host_refusal(statement)); }
    if is_stored_mesh(payload) {
        let length = byte_file_length(payload).ok_or(Refusal::Unreadable)?;
        if length > MESH_FILE_BYTES as u64 { return Err(Refusal::MeshTooLarge); }
        return Ok(representation_with_url(name, payload.to_string(), existing));
    }
    match opened(name, payload)? {
        Upload::Part(bytes) => part_representation(name, &bytes, existing),
        _ => Err(Refusal::MeshUnsupported),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
