//! 🧮️ Whether one edit of layer operations fits a shared drawing; twin of `🟦️.ts`. The one place of these limits.

use store::os_store::one_item::{ARTIFACT_STORE_EDIT_MAXIMUM_BYTES, ARTIFACT_STORE_OPERATION_MAXIMUM_BYTES};

/// 📨️ Bytes the store charges per operation on top of its content; mirrors its private envelope header charge.
pub const OPERATION_HEADER_BYTES: usize = 512;
/// 🧾️ Most operations of one edit, the envelope limit of one document-backbone batch.
pub const EDIT_OPERATIONS: usize = 8_192;

/// ⚖️ Whether the encoded lengths of one edit's operations fit: each alone, all with their headers, and their number.
pub fn fits(lengths: impl IntoIterator<Item = usize>) -> bool {
    let (mut total, mut count) = (0_usize, 0_usize);
    for length in lengths {
        total = total.saturating_add(length).saturating_add(OPERATION_HEADER_BYTES);
        count += 1;
        if length > ARTIFACT_STORE_OPERATION_MAXIMUM_BYTES || total > ARTIFACT_STORE_EDIT_MAXIMUM_BYTES || count > EDIT_OPERATIONS { return false; }
    }
    true
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
