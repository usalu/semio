//! 🔤️ The one string order every discovery result uses: UTF-8 byte order, which equals code point order.
//! The TypeScript twin is `projectionByteCompare` in `🧱️path-projection-contracts`; both compare the UTF-8 bytes, never UTF-16 code units and never ICU collation, so the order is deterministic and language-neutral.
//! @see https://www.rfc-editor.org/rfc/rfc3629

use std::cmp::Ordering;

/// 🔢️ Compares two strings by their UTF-8 bytes.
pub fn byte_cmp(left: &str, right: &str) -> Ordering { left.as_bytes().cmp(right.as_bytes()) }
