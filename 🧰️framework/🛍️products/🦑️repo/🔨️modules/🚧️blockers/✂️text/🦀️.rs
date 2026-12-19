//! ✂️ Well-formed text for the blocker log: cutting by code point and finding lone surrogate escapes in encoded JSON, the Rust twin of `🟦️.ts` and `🐍️.py`. A Rust `str` is valid UTF-8 by construction; the escape scan is the parity of the TypeScript guard.
//!
//! @see ./🧪️vectors.json
//! @see https://www.rfc-editor.org/rfc/rfc8259#section-8.2

/// ✂️ The first `maximum` code points of a text.
pub fn cut_code_points(text: &str, maximum: usize) -> &str {
    text.char_indices().nth(maximum).map_or(text, |(end, _)| &text[..end])
}

fn unit(bytes: &[u8], at: usize) -> Option<u32> {
    if bytes.get(at) != Some(&b'\\') || bytes.get(at + 1) != Some(&b'u') {
        return None;
    }
    let digits = std::str::from_utf8(bytes.get(at + 2..at + 6)?).ok()?;
    if !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(digits, 16).ok()
}

/// 🔎️ The byte index of the first lone surrogate escape in encoded JSON text, if any; an escaped backslash is skipped.
pub fn lone_surrogate_escape(encoded: &str) -> Option<usize> {
    let bytes = encoded.as_bytes();
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] != b'\\' {
            at += 1;
            continue;
        }
        match unit(bytes, at) {
            Some(0xd800..=0xdbff) => match unit(bytes, at + 6) {
                Some(0xdc00..=0xdfff) => at += 12,
                _ => return Some(at),
            },
            Some(0xdc00..=0xdfff) => return Some(at),
            Some(_) => at += 6,
            None => at += 2,
        }
    }
    None
}

/// ✅️ Whether encoded JSON text carries no lone surrogate escape.
pub fn well_formed_json(encoded: &str) -> bool {
    lone_surrogate_escape(encoded).is_none()
}
