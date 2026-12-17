//! 🔣️ Shared UTF-16 lexical operations for registered source scans.

use super::{ensure_open, whitespace, Cancelled};

const SPACE: u16 = b' ' as u16;

pub(super) const NEWLINE: u16 = b'\n' as u16;

pub(super) fn ascii_space(part: u16) -> bool {
    char::from_u32(u32::from(part)).is_some_and(whitespace)
}

pub(super) fn quote(part: u16) -> bool {
    part == u16::from(b'"') || part == u16::from(b'\'')
}

pub(super) fn skip_string(text: &[u16], start: usize) -> usize {
    let open = text[start];
    let mut at = start + 1;
    while let Some(&part) = text.get(at) {
        at += 1;
        if part == u16::from(b'\\') {
            at = (at + 1).min(text.len());
        } else if part == open || (part == NEWLINE && open != u16::from(b'"')) {
            break;
        }
    }
    at
}

pub(super) fn blank(range: &mut [u16]) {
    for part in range {
        if *part != NEWLINE {
            *part = SPACE;
        }
    }
}

pub(super) fn word(part: u16) -> bool {
    u8::try_from(part).is_ok_and(|part| part.is_ascii_alphanumeric() || matches!(part, b'_' | b'$'))
}

pub(super) fn argument(text: &[u16], start: usize, cancelled: &dyn Fn() -> bool) -> Result<(String, usize), Cancelled> {
    let mut depth = 0;
    let mut at = start;
    while let Some(&part) = text.get(at) {
        ensure_open(cancelled)?;
        if quote(part) || part == u16::from(b'\x60') {
            at = skip_string(text, at);
            continue;
        }
        match u8::try_from(part).ok() {
            Some(b'(' | b'[' | b'{') => depth += 1,
            Some(b')' | b']' | b'}') if depth > 0 => depth -= 1,
            Some(b')' | b']' | b'}' | b',') if depth == 0 => break,
            _ => {}
        }
        at += 1;
    }
    Ok((String::from_utf16_lossy(&text[start..at]).trim_matches(whitespace).to_owned(), at))
}

fn options_array(text: &[u16]) -> Option<usize> {
    let cmd = [u16::from(b'c'), u16::from(b'm'), u16::from(b'd')];
    for (offset, candidate) in text.windows(3).enumerate() {
        if candidate != cmd || offset > 0 && word(text[offset - 1]) && text[offset - 1] != u16::from(b'$') {
            continue;
        }
        let mut after = text.iter().enumerate().skip(offset + 3).filter(|(_, part)| !ascii_space(**part));
        if after.next().is_some_and(|(_, part)| *part == u16::from(b':')) {
            if let Some((at, part)) = after.next() {
                if *part == u16::from(b'[') {
                    return Some(at + 1);
                }
            }
        }
    }
    None
}

pub(super) fn array_command(first: &str, cancelled: &dyn Fn() -> bool) -> Result<Option<(String, String)>, Cancelled> {
    let array: Vec<_> = first.encode_utf16().collect();
    let start = match array.first().and_then(|part| u8::try_from(*part).ok()) {
        Some(b'[') => Some(1),
        Some(b'{') => options_array(&array),
        _ => None,
    };
    let Some(start) = start else { return Ok(None) };
    let (expression, _) = argument(&array, start, cancelled)?;
    let rest = String::from_utf16_lossy(&array[start + expression.encode_utf16().count()..]);
    Ok(Some((expression, rest)))
}
