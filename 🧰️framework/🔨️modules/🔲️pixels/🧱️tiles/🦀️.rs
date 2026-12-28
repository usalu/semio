//! 🧱️ Images as content-addressed trees of 128×128 RGBA8 tiles: encoding, region edits that share unchanged tiles,
//! tile-by-tile writes and region reads, each in bounded resumable steps. A job is cancelled by dropping it; the blobs it already put are
//! unreferenced, never wrong.

#[path = "🧬️schema/🦀️.rs"]
mod schema;
#[path = "🌳️tree/🦀️.rs"]
mod tree;
#[path = "🗜️wrapper/🦀️.rs"]
mod wrapper;
#[path = "📦️encode/🦀️.rs"]
mod encode;
#[path = "✍️edit/🦀️.rs"]
mod edit;
#[path = "📖️read/🦀️.rs"]
mod read;
#[path = "🪡️write/🦀️.rs"]
mod write;
#[path = "🌊️rows/🦀️.rs"]
mod rows;

#[path = "🔗️links/🦀️.rs"]
mod links;

pub use edit::EditJob;
pub use encode::EncodeJob;
pub use links::{blob_links, image_link, TileBlobKind, TileLink};
pub use read::ReadJob;
pub use rows::{RowEncodeJob, RowPreview};
pub use schema::*;
pub use tree::TileBlobs;
pub use wrapper::{unwrap_blob, wrap_blob, TileEncoding};
pub use write::{TileWriter, Turn};

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
