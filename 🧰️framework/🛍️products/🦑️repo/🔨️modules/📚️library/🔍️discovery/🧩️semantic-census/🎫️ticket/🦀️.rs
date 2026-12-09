//! 🎫️ Ticket directory resolution for the census output: a ticket id `YYYY/MM/DD/SLUG` is resolved through the real directory entries
//! below `.🧬semio/🦑️repo/🎫️tickets`, because the mounts carry emoji prefixes that are never constructed.
//! @see https://www.unicode.org/reports/tr51/#Emoji_Properties_and_Data_Files

use crate::paths::{compare, entries, join, real};

/// 🎨️ Unicode `Extended_Pictographic` for the leading code point of a ticket mount.
pub fn is_pictographic(c: char) -> bool {
    matches!(u32::from(c),
        0xA9 | 0xAE | 0x203C | 0x2049 | 0x2122 | 0x2139 | 0x2194..=0x2199 | 0x21A9..=0x21AA | 0x231A..=0x231B | 0x2328 | 0x2388 | 0x23CF | 0x23E9..=0x23F3 | 0x23F8..=0x23FA | 0x24C2
        | 0x25AA..=0x25AB | 0x25B6 | 0x25C0 | 0x25FB..=0x25FE | 0x2600..=0x2605 | 0x2607..=0x2612 | 0x2614..=0x2685 | 0x2690..=0x2705 | 0x2708..=0x2712 | 0x2714 | 0x2716 | 0x271D | 0x2721 | 0x2728
        | 0x2733..=0x2734 | 0x2744 | 0x2747 | 0x274C | 0x274E | 0x2753..=0x2755 | 0x2757 | 0x2763..=0x2767 | 0x2795..=0x2797 | 0x27A1 | 0x27B0 | 0x27BF | 0x2934..=0x2935 | 0x2B05..=0x2B07
        | 0x2B1B..=0x2B1C | 0x2B50 | 0x2B55 | 0x3030 | 0x303D | 0x3297 | 0x3299 | 0x1F000..=0x1F0FF | 0x1F10D..=0x1F10F | 0x1F12F | 0x1F16C..=0x1F171 | 0x1F17E..=0x1F17F | 0x1F18E
        | 0x1F191..=0x1F19A | 0x1F1AD..=0x1F1E5 | 0x1F201..=0x1F20F | 0x1F21A | 0x1F22F | 0x1F232..=0x1F23A | 0x1F23C..=0x1F23F | 0x1F249..=0x1F3FA | 0x1F400..=0x1F53D | 0x1F546..=0x1F64F
        | 0x1F680..=0x1F6FF | 0x1F774..=0x1F77F | 0x1F7D5..=0x1F7FF | 0x1F80C..=0x1F80F | 0x1F848..=0x1F84F | 0x1F85A..=0x1F85F | 0x1F888..=0x1F88F | 0x1F8AE..=0x1F8FF | 0x1F90C..=0x1F93A
        | 0x1F93C..=0x1F945 | 0x1F947..=0x1FAFF | 0x1FC00..=0x1FFFD)
}

fn plain(name: &str) -> &str {
    let mut chars = name.chars();
    match chars.next() { Some(first) if is_pictographic(first) => chars.as_str().strip_prefix('\u{fe0f}').unwrap_or(chars.as_str()), _ => name }
}

/// 🎫️ Resolves the directory of a ticket id, or the message that explains why it cannot be resolved.
pub fn directory(root: &str, ticket: &str) -> Result<String, String> {
    let parts: Vec<&str> = ticket.split('/').filter(|part| !part.is_empty()).collect();
    if parts.len() != 4 { return Err(format!("[taxonomy] ticket id must be YYYY/MM/DD/TICKETSLUG, got {}.", semio_framework_io_ordered_json::Json::str(ticket).compact())); }
    let mut current = real(&join(&join(root, ".🧬semio/🦑️repo"), "🎫️tickets")).ok_or_else(|| "[taxonomy] the ticket directory does not exist.".to_owned())?;
    for part in parts {
        let mut rows: Vec<String> = entries(&current).into_iter().filter(|row| row.1).map(|row| row.0).collect();
        rows.sort_by(|left, right| compare(left, right));
        let found = rows.into_iter().find(|name| name == part || plain(name) == part)
            .ok_or_else(|| format!("[taxonomy] ticket segment {} does not exist below {current}.", semio_framework_io_ordered_json::Json::str(part).compact()))?;
        current = real(&join(&current, &found)).ok_or_else(|| format!("[taxonomy] ticket segment {part} cannot be resolved."))?;
    }
    Ok(current)
}
