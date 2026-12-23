//! 📝️ Grid inference request and commit encodings.
use crate::host::inferences::Grid2dInferenceJob;

/// 📏️ A chunk takes further text while it is shorter than this, so few retained chunks carry the whole result.
const CHUNK_FILL_BYTES: usize = 12 * 1024;

/// 🧱️ One piece of the result text and where the encoding stands once it is written.
pub(crate) struct EncodedChunk {
    pub(crate) bytes: Vec<u8>,
    pub(crate) phase: u8,
    pub(crate) cursor: usize,
    pub(crate) entries: usize,
}

impl Grid2dInferenceJob {
    pub(crate) fn encode_chunk(&self) -> Option<EncodedChunk> {
        let (mut phase, mut cursor, mut entries) = (self.encode_phase, self.cursor, 0);
        if phase > 2 {
            return None;
        }
        let mut text = String::with_capacity(CHUNK_FILL_BYTES);
        while phase < 3 && text.len() < CHUNK_FILL_BYTES {
            let count = match phase {
                0 => 0,
                1 => self.assignments.len(),
                _ => self.cell_count(),
            };
            if cursor < count {
                if cursor > 0 {
                    text.push(',');
                }
                text.push_str(&self.encode_entry(phase, cursor));
                cursor += 1;
                entries += 1;
                continue;
            }
            match phase {
                0 => text.push_str(r#"{"assignments":["#),
                1 => text.push_str(&format!(r#"],"contradiction":{},"entropy":["#, self.contradiction)),
                _ => text.push_str("]}"),
            }
            phase += 1;
            cursor = 0;
        }
        Some(EncodedChunk { bytes: text.into_bytes(), phase, cursor, entries })
    }

    fn encode_entry(&self, phase: u8, index: usize) -> String {
        if phase == 1 {
            let (x, y, tile) = &self.assignments[index];
            return format!("[{x},{y},{}]", semio_framework_pack_json::to_json_string(tile));
        }
        let width = self.snapshot.width as usize;
        let (x, y) = ((index % width) as u32, (index / width) as u32);
        format!("[{x},{y},{}]", semio_framework_pack_json::to_json_string(&self.cell_entropy(x, y)))
    }
}

pub fn decode_inference_value<T:semio_framework_value::FromValue>(text:&str)->Result<T,String> {
    semio_framework_pack_json::from_json_str(text,semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error|error.to_string())
}

pub(crate) fn encode_inference_value<T:semio_framework_value::ToValue>(value:&T)->String {
    semio_framework_pack_json::to_json_string(value)
}
