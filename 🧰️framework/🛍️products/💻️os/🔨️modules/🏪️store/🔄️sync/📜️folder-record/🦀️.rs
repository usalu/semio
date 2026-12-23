//! 📜️ The record format of a folder's append-only event log: its marker, its event kinds and its checksum.

#[path = "📖️readback/🦀️.rs"]
pub mod readback;

pub const FOLDER_EVENT_MAGIC: &[u8; 8] = b"SEMIOEL1";
pub const MAX_FOLDER_EVENT_BYTES: u64 = 16 * 1024 * 1024 * 1024;
pub const DOCUMENT_PUT_EVENT: u8 = 1;
pub const BLOB_PUT_EVENT: u8 = 2;
pub const BLOB_DELETE_EVENT: u8 = 3;
pub const DOCUMENT_ARCHIVE_PUT_EVENT: u8 = 4;
/// ➕️ Bytes appended to the history log of the newest full record of the same key: a pair's spr, or an archive's parent spr.
pub const DOCUMENT_APPEND_EVENT: u8 = 5;

/// 🧮️ Continues the running checksum of a record over `bytes`.
pub fn extend_folder_checksum(checksum: u64, bytes: &[u8]) -> u64 {
    bytes.iter().fold(checksum, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3))
}
