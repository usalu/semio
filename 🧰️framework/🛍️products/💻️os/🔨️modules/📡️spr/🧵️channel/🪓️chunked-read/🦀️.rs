//! 🪓️ Reads one value of any size across the app channel in bounded pieces. One answer is the header line
//! `{"total":…,"revision":…,"sha256":…}` followed by the bytes at the asked offset; the guest keeps the encoded
//! value for the running read, the host joins the pieces and proves them against the digest.

/// 📏️ The bytes one piece carries; with its header it stays under the host answer ceiling.
pub const CHUNKED_READ_BYTES: u64 = 1 << 22;
/// 🧱️ The largest value a host joins: a guest's whole linear memory.
pub const CHUNKED_READ_TOTAL_MAX_BYTES: u64 = 1 << 29;
/// ⏳️ The commands a guest answers between two pieces before it drops the value of a read that went quiet.
pub const CHUNKED_READ_IDLE_COMMANDS: u32 = 8;

/// 🚫️ Why a piece was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChunkedReadRefusal {
    Malformed,
    Changed,
    TooLarge,
    Digest,
}

/// 📦️ The encoded value a guest holds while one read of it runs.
pub struct ChunkedValue {
    key: String,
    revision: u64,
    sha256: String,
    value: Vec<u8>,
    idle: u32,
}

impl ChunkedValue {
    pub fn new(key: String, revision: u64, value: Vec<u8>) -> Self {
        Self { key, revision, sha256: semio_framework_hash::sha256_hex(&value), value, idle: 0 }
    }

    /// 🔁️ Whether this value still answers the read `key` at `revision`.
    pub fn matches(&self, key: &str, revision: u64) -> bool {
        self.key == key && self.revision == revision
    }

    /// ⌛️ Counts one command against the held value; true once it must be dropped, because its source moved on or the
    /// read went quiet. `revision` answers the current revision of the source the key names.
    pub fn lapses(&mut self, revision: impl FnOnce(&str) -> u64) -> bool {
        self.idle += 1;
        self.idle > CHUNKED_READ_IDLE_COMMANDS || revision(&self.key) != self.revision
    }

    /// ✂️ The answer for `length` bytes at `offset`, and whether it reached the end.
    pub fn answer(&mut self, offset: u64, length: u64) -> (Vec<u8>, bool) {
        self.idle = 0;
        let total = self.value.len();
        let start = usize::try_from(offset).unwrap_or(total).min(total);
        let end = start.saturating_add(usize::try_from(length.clamp(1, CHUNKED_READ_BYTES)).unwrap_or(total)).min(total);
        let mut answer = format!("{{\"total\":{total},\"revision\":{},\"sha256\":\"{}\"}}\n", self.revision, self.sha256).into_bytes();
        answer.extend_from_slice(&self.value[start..end]);
        (answer, end == total)
    }
}

#[derive(Clone, PartialEq, Eq)]
struct Header {
    total: u64,
    revision: u64,
    sha256: String,
}

/// 🧵️ The host's side of one read: the pieces joined so far.
#[derive(Default)]
pub struct ChunkedReadJoin {
    header: Option<Header>,
    value: Vec<u8>,
}

impl ChunkedReadJoin {
    /// 📍️ The offset the next piece starts at.
    pub fn offset(&self) -> u64 {
        self.value.len() as u64
    }

    /// 📊️ The joined share of the value, from 0 to 1.
    pub fn fraction(&self) -> f64 {
        self.header.as_ref().map_or(0.0, |header| if header.total == 0 { 1.0 } else { self.value.len() as f64 / header.total as f64 })
    }

    /// ➕️ Joins one answer; `true` once the whole value is here. [`ChunkedReadRefusal::Changed`] means the value changed
    /// underneath the read, which then starts again.
    pub fn push(&mut self, answer: &[u8]) -> Result<bool, ChunkedReadRefusal> {
        let split = answer.iter().position(|byte| *byte == b'\n').ok_or(ChunkedReadRefusal::Malformed)?;
        let header: serde_json::Value = serde_json::from_slice(&answer[..split]).map_err(|_| ChunkedReadRefusal::Malformed)?;
        let header = Header {
            total: header["total"].as_u64().ok_or(ChunkedReadRefusal::Malformed)?,
            revision: header["revision"].as_u64().ok_or(ChunkedReadRefusal::Malformed)?,
            sha256: header["sha256"].as_str().ok_or(ChunkedReadRefusal::Malformed)?.to_string(),
        };
        if header.total > CHUNKED_READ_TOTAL_MAX_BYTES {
            return Err(ChunkedReadRefusal::TooLarge);
        }
        if self.header.as_ref().is_some_and(|first| *first != header) {
            return Err(ChunkedReadRefusal::Changed);
        }
        let piece = &answer[split + 1..];
        let joined = self.value.len() as u64 + piece.len() as u64;
        if joined > header.total || (piece.is_empty() && joined < header.total) {
            return Err(ChunkedReadRefusal::Malformed);
        }
        self.value.extend_from_slice(piece);
        let done = joined == header.total;
        self.header = Some(header);
        Ok(done)
    }

    /// 🔏️ The whole value, proven against the digest every piece named.
    pub fn finish(self) -> Result<Vec<u8>, ChunkedReadRefusal> {
        match self.header {
            Some(header) if header.total == self.value.len() as u64 && header.sha256 == semio_framework_hash::sha256_hex(&self.value) => Ok(self.value),
            _ => Err(ChunkedReadRefusal::Digest),
        }
    }
}

/// 🗃️ The one value a document's files travel as: the pack's length, the pack, the event log.
pub fn encode_document_files(pack: &[u8], spr: &[u8]) -> Vec<u8> {
    let mut value = Vec::with_capacity(8 + pack.len() + spr.len());
    value.extend_from_slice(&(pack.len() as u64).to_le_bytes());
    value.extend_from_slice(pack);
    value.extend_from_slice(spr);
    value
}

/// 📂️ The pack and event log of [`encode_document_files`].
pub fn decode_document_files(value: &[u8]) -> Result<(Vec<u8>, Vec<u8>), ChunkedReadRefusal> {
    let (length, rest) = value.split_first_chunk::<8>().ok_or(ChunkedReadRefusal::Malformed)?;
    let length = usize::try_from(u64::from_le_bytes(*length)).ok().filter(|length| *length <= rest.len()).ok_or(ChunkedReadRefusal::Malformed)?;
    Ok((rest[..length].to_vec(), rest[length..].to_vec()))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
