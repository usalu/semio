//! 🫧️ The blob frames of one document socket: a client asks which blobs the hub lacks, sends each in a frame of its own,
//! and fetches the blobs an edit names. A blob is content addressed, so asking again after a lost connection is how a
//! transfer resumes.

use semio_framework_replication_wire_core::malformed;

/// 🧯️ Most addresses one presence query may name.
pub const BLOB_QUERY_MAXIMUM: usize = 1024;
/// 🧯️ Most addresses one fetch may name.
pub const BLOB_GET_MAXIMUM: usize = 64;
/// 🧱️ Largest stored form of one blob: one raw 128×128 RGBA8 tile.
pub const BLOB_BYTES_MAXIMUM: usize = 65_536;
/// 🚫️ The refusal of a `Commands` batch that names a blob the hub does not hold: the sender uploads and sends the batch
/// again, and never withdraws the edit.
pub const BLOB_MISSING_REFUSAL_CODE: &str = "sync.blob-missing";

/// 🏷️ The address of a blob: the BLAKE3 of its raw bytes.
pub type BlobAddress = [u8; 32];

/// 🏷️ How the bytes of a frame encode its blob.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlobEncoding {
    Raw = 0,
    Deflate = 1,
}

/// 📨️ What a client asks of the blobs of its document's space.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BlobRequest {
    Query { request: u64, hashes: Vec<BlobAddress> },
    Put { hash: BlobAddress, encoding: BlobEncoding, bytes: Vec<u8> },
    Get { hashes: Vec<BlobAddress> },
}

/// 🚀️ What the hub answers, one blob per frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BlobReply {
    Missing { request: u64, hashes: Vec<BlobAddress> },
    Ack { hash: BlobAddress },
    Refused { hash: BlobAddress, code: String },
    Data { hash: BlobAddress, encoding: BlobEncoding, bytes: Vec<u8> },
    Absent { hash: BlobAddress },
}

fn write_hashes(out: &mut Vec<u8>, hashes: &[BlobAddress]) {
    semio_framework_replication_wire_core::write_varint_u64(out, hashes.len() as u64);
    for hash in hashes {
        semio_framework_replication_wire_core::write_hash32(out, hash);
    }
}

async fn read_hashes(bytes: &[u8], pos: &mut usize, maximum: usize) -> Result<Vec<BlobAddress>, semio_framework_replication_error::ProtocolError> {
    let count = semio_framework_replication_wire_core::read_varint_u64(bytes, pos)?;
    if count > maximum as u64 {
        return Err(malformed("wire blob hashes", *pos as u64, &format!("{count} addresses exceed {maximum}")).await);
    }
    (0..count).map(|_| semio_framework_replication_wire_core::read_hash32(bytes, pos)).collect()
}

fn write_blob(out: &mut Vec<u8>, hash: &BlobAddress, encoding: BlobEncoding, bytes: &[u8]) {
    semio_framework_replication_wire_core::write_hash32(out, hash);
    out.push(encoding as u8);
    semio_framework_replication_wire_core::write_bytes(out, bytes);
}

async fn read_blob(bytes: &[u8], pos: &mut usize) -> Result<(BlobAddress, BlobEncoding, Vec<u8>), semio_framework_replication_error::ProtocolError> {
    let hash = semio_framework_replication_wire_core::read_hash32(bytes, pos)?;
    let encoding = match semio_framework_replication_wire_core::read_u8(bytes, pos)? {
        0 => BlobEncoding::Raw,
        1 => BlobEncoding::Deflate,
        other => return Err(malformed("wire blob encoding", *pos as u64, &format!("unknown encoding {other}")).await),
    };
    let stored = semio_framework_replication_wire_core::read_bytes(bytes, pos)?;
    if stored.len() > BLOB_BYTES_MAXIMUM {
        return Err(malformed("wire blob bytes", *pos as u64, "blob exceeds one tile").await);
    }
    Ok((hash, encoding, stored))
}

/// 📤️ The fields of one blob request: `tag u8 | fields`.
pub(super) fn write_blob_request(out: &mut Vec<u8>, request: &BlobRequest) {
    match request {
        BlobRequest::Query { request, hashes } => {
            out.push(0);
            semio_framework_replication_wire_core::write_varint_u64(out, *request);
            write_hashes(out, hashes);
        }
        BlobRequest::Put { hash, encoding, bytes } => {
            out.push(1);
            write_blob(out, hash, *encoding, bytes);
        }
        BlobRequest::Get { hashes } => {
            out.push(2);
            write_hashes(out, hashes);
        }
    }
}

/// 📥️ Inverse of [`write_blob_request`].
pub(super) async fn read_blob_request(bytes: &[u8], pos: &mut usize) -> Result<BlobRequest, semio_framework_replication_error::ProtocolError> {
    Ok(match semio_framework_replication_wire_core::read_u8(bytes, pos)? {
        0 => BlobRequest::Query { request: semio_framework_replication_wire_core::read_varint_u64(bytes, pos)?, hashes: read_hashes(bytes, pos, BLOB_QUERY_MAXIMUM).await? },
        1 => {
            let (hash, encoding, bytes) = read_blob(bytes, pos).await?;
            BlobRequest::Put { hash, encoding, bytes }
        }
        2 => BlobRequest::Get { hashes: read_hashes(bytes, pos, BLOB_GET_MAXIMUM).await? },
        other => return Err(malformed("wire blob request tag", *pos as u64, &format!("unknown tag {other}")).await),
    })
}

/// 📤️ The fields of one blob reply: `tag u8 | fields`.
pub(super) fn write_blob_reply(out: &mut Vec<u8>, reply: &BlobReply) {
    match reply {
        BlobReply::Missing { request, hashes } => {
            out.push(0);
            semio_framework_replication_wire_core::write_varint_u64(out, *request);
            write_hashes(out, hashes);
        }
        BlobReply::Ack { hash } => {
            out.push(1);
            semio_framework_replication_wire_core::write_hash32(out, hash);
        }
        BlobReply::Refused { hash, code } => {
            out.push(2);
            semio_framework_replication_wire_core::write_hash32(out, hash);
            semio_framework_replication_wire_core::write_str(out, code);
        }
        BlobReply::Data { hash, encoding, bytes } => {
            out.push(3);
            write_blob(out, hash, *encoding, bytes);
        }
        BlobReply::Absent { hash } => {
            out.push(4);
            semio_framework_replication_wire_core::write_hash32(out, hash);
        }
    }
}

/// 📥️ Inverse of [`write_blob_reply`].
pub(super) async fn read_blob_reply(bytes: &[u8], pos: &mut usize) -> Result<BlobReply, semio_framework_replication_error::ProtocolError> {
    Ok(match semio_framework_replication_wire_core::read_u8(bytes, pos)? {
        0 => BlobReply::Missing { request: semio_framework_replication_wire_core::read_varint_u64(bytes, pos)?, hashes: read_hashes(bytes, pos, BLOB_QUERY_MAXIMUM).await? },
        1 => BlobReply::Ack { hash: semio_framework_replication_wire_core::read_hash32(bytes, pos)? },
        2 => BlobReply::Refused { hash: semio_framework_replication_wire_core::read_hash32(bytes, pos)?, code: semio_framework_replication_wire_core::read_str(bytes, pos)? },
        3 => {
            let (hash, encoding, bytes) = read_blob(bytes, pos).await?;
            BlobReply::Data { hash, encoding, bytes }
        }
        4 => BlobReply::Absent { hash: semio_framework_replication_wire_core::read_hash32(bytes, pos)? },
        other => return Err(malformed("wire blob reply tag", *pos as u64, &format!("unknown tag {other}")).await),
    })
}
