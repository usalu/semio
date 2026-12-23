//! 🗜️ The stored form of a blob. The encoding travels beside the bytes, never inside them, so a raw 65,536-byte tile
//! stays within the blob bound; the address is always that of the raw bytes.
use crate::schema::{TileError, TileHash, MAXIMUM_BLOB_BYTES};

/// 🏷️ How stored bytes encode a blob.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileEncoding {
    Raw,
    Deflate,
}

/// 📦️ `bytes` deflated when that is strictly smaller, otherwise raw.
pub fn wrap_blob(bytes: &[u8]) -> (TileEncoding, Vec<u8>) {
    let deflated = semio_framework_deflate::deflate(bytes);
    if deflated.len() < bytes.len() {
        (TileEncoding::Deflate, deflated)
    } else {
        (TileEncoding::Raw, bytes.to_vec())
    }
}

/// 📤️ The blob behind stored bytes, verified against `hash`.
pub fn unwrap_blob(encoding: TileEncoding, stored: &[u8], hash: &TileHash) -> Result<Vec<u8>, TileError> {
    if stored.len() > MAXIMUM_BLOB_BYTES {
        return Err(TileError::CorruptBlob(*hash));
    }
    let bytes = match encoding {
        TileEncoding::Raw => stored.to_vec(),
        TileEncoding::Deflate => semio_framework_deflate::inflate(stored, MAXIMUM_BLOB_BYTES).map_err(|_| TileError::CorruptBlob(*hash))?,
    };
    if semio_framework_hash::hash(&bytes).as_bytes() != hash {
        return Err(TileError::CorruptBlob(*hash));
    }
    Ok(bytes)
}
