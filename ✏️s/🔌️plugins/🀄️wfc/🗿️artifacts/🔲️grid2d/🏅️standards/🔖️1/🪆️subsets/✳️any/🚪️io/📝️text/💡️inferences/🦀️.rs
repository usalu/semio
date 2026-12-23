//! 📝️ Grid inference request and commit encodings.
use crate::host::inferences::Grid2dInferenceJob;

/// 📏️ A chunk takes further entries while it is shorter than this, so one retained item carries many of them.
const CHUNK_FILL_BYTES: usize = 8 * 1024;

impl Grid2dInferenceJob {
    /// 🧱️ The next piece of the result text and the number of entries it holds.
    pub(crate) fn encode_chunk(&self) -> Option<(Vec<u8>, usize)> {
        let (count, tail) = match self.encode_phase {
            0 => return Some((br#"{"assignments":["#.to_vec(), 0)),
            1 => (self.assignments.len(), format!(r#"],"contradiction":{},"entropy":["#, self.contradiction)),
            2 => (self.cell_count(), "]}".to_string()),
            _ => return None,
        };
        if self.cursor >= count {
            return Some((tail.into_bytes(), 0));
        }
        let mut chunk = String::with_capacity(CHUNK_FILL_BYTES);
        let mut next = self.cursor;
        while next < count && chunk.len() < CHUNK_FILL_BYTES {
            if next > 0 {
                chunk.push(',');
            }
            chunk.push_str(&self.encode_entry(next));
            next += 1;
        }
        Some((chunk.into_bytes(), next - self.cursor))
    }

    fn encode_entry(&self, index: usize) -> String {
        if self.encode_phase == 1 {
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
