//! 🎨️ Emoji presentation and cluster rules shared by the commit workflow.

/// 🎨️ Strips emoji and text presentation selectors for stable identity comparisons.
pub fn normalize(value: &str) -> String {
    value.chars().filter(|c| !matches!(c, '\u{FE0E}' | '\u{FE0F}')).collect()
}

const PICTOGRAPHIC: &[(u32, u32)] = &[
    (0xA9, 0xA9), (0xAE, 0xAE), (0x203C, 0x203C), (0x2049, 0x2049), (0x2122, 0x2122), (0x2139, 0x2139), (0x2194, 0x2199), (0x21A9, 0x21AA),
    (0x231A, 0x231B), (0x2328, 0x2328), (0x2388, 0x2388), (0x23CF, 0x23CF), (0x23E9, 0x23F3), (0x23F8, 0x23FA), (0x24C2, 0x24C2), (0x25AA, 0x25AB),
    (0x25B6, 0x25B6), (0x25C0, 0x25C0), (0x25FB, 0x25FE), (0x2600, 0x2605), (0x2607, 0x2612), (0x2614, 0x2685), (0x2690, 0x2705), (0x2708, 0x2712),
    (0x2714, 0x2714), (0x2716, 0x2716), (0x271D, 0x271D), (0x2721, 0x2721), (0x2728, 0x2728), (0x2733, 0x2734), (0x2744, 0x2744), (0x2747, 0x2747),
    (0x274C, 0x274C), (0x274E, 0x274E), (0x2753, 0x2755), (0x2757, 0x2757), (0x2763, 0x2767), (0x2795, 0x2797), (0x27A1, 0x27A1), (0x27B0, 0x27B0),
    (0x27BF, 0x27BF), (0x2934, 0x2935), (0x2B05, 0x2B07), (0x2B1B, 0x2B1C), (0x2B50, 0x2B50), (0x2B55, 0x2B55), (0x3030, 0x3030), (0x303D, 0x303D),
    (0x3297, 0x3297), (0x3299, 0x3299), (0x1F000, 0x1F0FF), (0x1F10D, 0x1F10F), (0x1F12F, 0x1F12F), (0x1F16C, 0x1F171), (0x1F17E, 0x1F17F),
    (0x1F18E, 0x1F18E), (0x1F191, 0x1F19A), (0x1F1AD, 0x1F1E5), (0x1F201, 0x1F20F), (0x1F21A, 0x1F21A), (0x1F22F, 0x1F22F), (0x1F232, 0x1F23A),
    (0x1F23C, 0x1F23F), (0x1F249, 0x1F3FA), (0x1F400, 0x1F53D), (0x1F546, 0x1F64F), (0x1F680, 0x1F6FF), (0x1F774, 0x1F77F), (0x1F7D5, 0x1F7FF),
    (0x1F80C, 0x1F80F), (0x1F848, 0x1F84F), (0x1F85A, 0x1F85F), (0x1F888, 0x1F88F), (0x1F8AE, 0x1F8FF), (0x1F90C, 0x1F93A), (0x1F93C, 0x1F945),
    (0x1F947, 0x1FAFF), (0x1FC00, 0x1FFFD),
];

/// 🔎️ Whether a character has the Unicode property `Extended_Pictographic`.
pub fn is_pictographic(c: char) -> bool {
    let code = c as u32;
    PICTOGRAPHIC
        .binary_search_by(|&(low, high)| if code < low { std::cmp::Ordering::Greater } else if code > high { std::cmp::Ordering::Less } else { std::cmp::Ordering::Equal })
        .is_ok()
}

/// 🔢️ Byte length of the emoji cluster at the start of `text`: one pictograph followed by selectors and joined pictographs.
pub fn cluster_len(text: &str) -> Option<usize> {
    let first = text.chars().next()?;
    if !is_pictographic(first) {
        return None;
    }
    let mut end = first.len_utf8();
    loop {
        let mut it = text[end..].chars();
        match it.next() {
            Some('\u{FE0F}') => end += 3,
            Some('\u{200D}') => match it.next() {
                Some(next) if is_pictographic(next) => end += 3 + next.len_utf8(),
                _ => break,
            },
            _ => break,
        }
    }
    Some(end)
}

/// 🔢️ Number of consecutive emoji clusters at the start of `text`.
pub fn leading_cluster_count(text: &str) -> usize {
    let mut rest = text;
    let mut count = 0;
    while let Some(len) = cluster_len(rest) {
        count += 1;
        rest = &rest[len..];
    }
    count
}

/// 🔖️ Number of emoji clusters anywhere in `text`.
pub fn cluster_count(text: &str) -> usize {
    let mut index = 0;
    let mut count = 0;
    while index < text.len() {
        match cluster_len(&text[index..]) {
            Some(len) => {
                count += 1;
                index += len;
            }
            None => index += text[index..].chars().next().map_or(1, char::len_utf8),
        }
    }
    count
}
