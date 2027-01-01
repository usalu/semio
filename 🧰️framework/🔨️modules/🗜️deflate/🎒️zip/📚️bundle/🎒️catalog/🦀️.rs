//! 🎒️ Portable catalog extents used by the host and the Block-to-Puzzle file exchange.

/// 📦️ A 64 MiB authored GLB and its manifest and ZIP32 records must fit together.
pub const STREAMED_ARCHIVE_BYTES: usize = 65 * 1024 * 1024;
/// 🪶️ Bound for routes that own the complete archive as a guest payload.
pub const BUFFERED_ARCHIVE_BYTES: usize = 3 * 1024 * 1024;
/// 🧊️ The admitted extent of an individual streamed GLB.
pub const MESH_BYTES: usize = 64 * 1024 * 1024;
/// 📜️ Bounded original manifest handed to the mounted catalog importer.
pub const MANIFEST_3D_BYTES: usize = 256 * 1024;
pub const MANIFEST_5D_BYTES: usize = 16 * 1024;
pub const MESH_COUNT: usize = 32;

/// 🧭️ Chooses the same bound as the owning Puzzle command before any attachment can be staged.
pub fn manifest_limit(schema: &str) -> Option<usize> {
    match schema {
        "manifest" => Some(MANIFEST_3D_BYTES),
        "block5d.catalog.geometry.v2" => Some(MANIFEST_5D_BYTES),
        _ => None,
    }
}
