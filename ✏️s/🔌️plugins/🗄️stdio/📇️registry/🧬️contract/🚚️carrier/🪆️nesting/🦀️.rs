//! 🪆️ Refuses hostile nesting in one linear pass, before a recursive parser sees the file. {@link https://owasp.org/www-community/attacks/XML_Denial_of_Service_Attacks}

/// 🪆️ Refuses more than `maximum` open brackets outside strings. `quote` delimits strings and `escape` protects the byte after it; a format without an escape byte (ISO 10303-21) doubles its quotes and may hold `/* */` comments, which are skipped.
pub fn bounded_nesting(bytes: &[u8], quote: u8, escape: Option<u8>, maximum: usize) -> Result<(), String> {
    let (mut depth, mut quoted, mut index) = (0usize, false, 0usize);
    while let Some(&byte) = bytes.get(index) {
        if quoted && Some(byte) == escape {
            index += 1;
        } else if byte == quote {
            quoted = !quoted;
        } else if !quoted && escape.is_none() && bytes[index..].starts_with(b"/*") {
            index += 3 + bytes[index + 2..].windows(2).position(|pair| pair == b"*/").unwrap_or(bytes.len());
        } else if !quoted && matches!(byte, b'(' | b'[' | b'{') {
            depth += 1;
            if depth > maximum {
                return Err(format!("nesting exceeds {maximum} levels at byte {index}"));
            }
        } else if !quoted && matches!(byte, b')' | b']' | b'}') {
            depth = depth.saturating_sub(1);
        }
        index += 1;
    }
    Ok(())
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
