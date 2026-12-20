//! ✉️ Generation2d typed owned envelope catalog: the snapshot and mutation decode authorities and the owned field catalog of the document envelope.
use super::*;
use protocol::OpBinary;
use store::ErasedSnapshotRetirement;

#[path = "📸️snapshot-authority/🦀️.rs"]
mod snapshot_authority;
use snapshot_authority::*;

#[path = "🔑️mutation-decode-authority/🦀️.rs"]
mod mutation_decode_authority;
use mutation_decode_authority::*;

#[path = "📇️owned-field-catalog/🦀️.rs"]
mod owned_field_catalog;
pub use owned_field_catalog::*;
