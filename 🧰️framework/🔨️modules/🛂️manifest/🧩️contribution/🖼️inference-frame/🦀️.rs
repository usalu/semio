//! 🖼️ The one byte framing of an inference request, result and result chunk: a small JSON header next to the raw bytes it
//! describes, so a document, a child or a result payload never travels as a JSON number array.
//!
//! Layout of a frame: the magic `SIF1`, the header length as `u32` little endian, the header JSON, then the body. The header
//! states the byte length of every segment; the body holds the segments in the order the header's owner documents. A result
//! larger than [`INFERENCE_CHUNK_BYTES`] travels as running outputs, each the magic `SIC1` and a piece of the frame, followed
//! by a final output holding the last piece.
//!
//! @see `🧬️schema/🔣️.json`

/// 🖼️ The first four bytes of one inference frame.
pub const INFERENCE_FRAME_MAGIC: [u8; 4] = *b"SIF1";

/// 🧩️ The first four bytes of one running output that carries a piece of a result frame.
pub const INFERENCE_CHUNK_MAGIC: [u8; 4] = *b"SIC1";

/// 📏️ The bytes one output carries at most before a result frame is split.
pub const INFERENCE_CHUNK_BYTES: usize = 1 << 20;

/// 🏷️ The magic and header length that precede the header JSON.
pub const INFERENCE_FRAME_PREFIX_BYTES: usize = 8;

/// 🧱️ The magic and header length of a frame whose header JSON is `header_bytes` long; `None` when the header cannot be framed.
pub fn inference_frame_prefix(header_bytes: usize) -> Option<[u8; INFERENCE_FRAME_PREFIX_BYTES]> {
    let length = u32::try_from(header_bytes).ok()?.to_le_bytes();
    let magic = INFERENCE_FRAME_MAGIC;
    Some([magic[0], magic[1], magic[2], magic[3], length[0], length[1], length[2], length[3]])
}

/// 📤️ Frames `header` and the segments it describes; `None` when the header cannot be framed.
pub fn encode_inference_frame(header: &[u8], segments: &[&[u8]]) -> Option<Vec<u8>> {
    let prefix = inference_frame_prefix(header.len())?;
    let mut frame = Vec::with_capacity(prefix.len() + header.len() + segments.iter().map(|segment| segment.len()).sum::<usize>());
    frame.extend_from_slice(&prefix);
    frame.extend_from_slice(header);
    for segment in segments {
        frame.extend_from_slice(segment);
    }
    Some(frame)
}

/// 📥️ Borrows the header JSON and the body of `frame`; `None` for anything but a complete frame prefix and header.
pub fn split_inference_frame(frame: &[u8]) -> Option<(&[u8], &[u8])> {
    let rest = frame.strip_prefix(&INFERENCE_FRAME_MAGIC)?;
    let (length, rest) = rest.split_first_chunk::<4>()?;
    let length = usize::try_from(u32::from_le_bytes(*length)).ok()?;
    (length <= rest.len()).then(|| rest.split_at(length))
}

/// ✂️ Takes the next `length` bytes of a frame body; `None` when the body is shorter than the header declared.
pub fn take_inference_segment<'a>(body: &mut &'a [u8], length: u64) -> Option<&'a [u8]> {
    let length = usize::try_from(length).ok()?;
    if length > body.len() {
        return None;
    }
    let (segment, rest) = body.split_at(length);
    *body = rest;
    Some(segment)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
