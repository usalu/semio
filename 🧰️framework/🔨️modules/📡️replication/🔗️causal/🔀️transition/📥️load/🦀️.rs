//! 📥️ A whole-document load as a history fact: the document on the other side of the load, kept as compressed bytes, so undo
//! returns to the replaced document and redo returns to the loaded one.
//!
//! The store writes the record and restores it; the history fold only orders it.
//!
//! @see ./🧬️schema/🔣️.json

use semio_framework_value::ByteReadSource;

/// 🏷️ The transition tag a load is encoded under.
pub const HISTORY_LOAD_TAG: u64 = 7;

/// 📦️ The other side of one whole-document load. With `redo` false it is the document the load replaced, restored by the
/// undo that reaches `head` again. With `redo` true it is the loaded document an undo put away, restored by a redo at `head`
/// while the history still holds exactly `edits` edits. `head` is the last applied edit of the document that holds the record,
/// `None` with no edit applied. `archive` is the raw DEFLATE of a document archive `archive_bytes` long.
#[derive(Clone, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct HistoryLoad {
    pub redo: bool,
    pub head: Option<String>,
    pub edits: u64,
    pub archive_bytes: u64,
    pub archive: Vec<u8>,
}

/// 🏷️ The fields of a [`HistoryLoad`] that decide whether it is due, read without copying its archive.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryLoadHeader {
    pub redo: bool,
    pub head: Option<String>,
    pub edits: u64,
}

impl HistoryLoadHeader {
    /// ⏱️ Whether an undo (`redo` false) or a redo (`redo` true) of a document whose last applied edit is `head` and whose
    /// history holds `edits` edits restores this record's archive. A new edit ends the redo for good.
    pub fn is_due(&self, head: Option<&str>, edits: u64) -> bool {
        self.head.as_deref() == head && (!self.redo || self.edits == edits)
    }
}

fn read_varint(source: &(impl ByteReadSource + ?Sized), position: &mut usize) -> Option<u64> {
    let mut value = 0u64;
    for shift in (0..64).step_by(7) {
        let byte = source.byte_at(*position)?;
        *position += 1;
        value |= u64::from(byte & 0x7f) << shift;
        if byte < 0x80 {
            return Some(value);
        }
    }
    None
}

/// 👁️ The header of a transition payload that is a load, `None` for every other or a truncated payload.
pub fn peek_history_load(payload: &(impl ByteReadSource + ?Sized)) -> Option<HistoryLoadHeader> {
    let mut position = 0;
    if read_varint(payload, &mut position)? != HISTORY_LOAD_TAG {
        return None;
    }
    let redo = match payload.byte_at(position)? {
        0 => false,
        1 => true,
        _ => return None,
    };
    position += 1;
    let head = match payload.byte_at(position)? {
        0 => {
            position += 1;
            None
        }
        1 => {
            position += 1;
            let length = usize::try_from(read_varint(payload, &mut position)?).ok()?;
            if length > payload.byte_len().saturating_sub(position) {
                return None;
            }
            let mut text = Vec::with_capacity(length);
            for _ in 0..length {
                text.push(payload.byte_at(position)?);
                position += 1;
            }
            Some(String::from_utf8(text).ok()?)
        }
        _ => return None,
    };
    let edits = read_varint(payload, &mut position)?;
    Some(HistoryLoadHeader { redo, head, edits })
}
