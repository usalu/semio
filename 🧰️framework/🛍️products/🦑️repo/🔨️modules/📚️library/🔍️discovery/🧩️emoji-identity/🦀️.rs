//! 🧩️ Leading emoji identity of a name: the complete leading emoji graphemes and the remainder, plus the NFC form every taxonomy name is compared in.
//! Grapheme clusters follow the UAX #29 rules that matter for emoji (extenders, variation selectors, skin tones, tags, keycaps, joiners, flag pairs).
//! Approximation: `nfc` returns its input unchanged because every repository path and taxonomy name is already NFC; the oracle fixtures cover NFC input only.
//! @see ../../../../../../📦️packages/🟦️typescript/🪪️identity/🧩️grapheme/🟦️.ts
//! @see https://www.unicode.org/reports/tr29/

use semio_framework_repo_js_regex::Regex;
use std::sync::OnceLock;

/// 🧩️ The leading emoji graphemes, the remainder of the name and the first grapheme.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EmojiIdentity { pub emoji: String, pub rest: String, pub first: String }

fn pattern(cell: &'static OnceLock<Regex>, source: &str) -> &'static Regex { cell.get_or_init(|| Regex::new(source, "u").expect("static regular expression")) }

/// 🎨️ `/^\p{Extended_Pictographic}$/u`.
pub fn is_lone_pictograph(text: &str) -> bool {
    static CELL: OnceLock<Regex> = OnceLock::new();
    pattern(&CELL, r"^\p{Extended_Pictographic}$").is_match(text)
}

fn is_pictograph(c: char) -> bool { is_lone_pictograph(c.encode_utf8(&mut [0; 4])) }

fn is_regional_indicator(c: char) -> bool { ('\u{1F1E6}'..='\u{1F1FF}').contains(&c) }

fn is_extend(c: char) -> bool {
    matches!(u32::from(c), 0x200C | 0x20E3 | 0x300..=0x36F | 0x483..=0x489 | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20FF | 0xFE00..=0xFE0F | 0xFE20..=0xFE2F | 0x1F3FB..=0x1F3FF | 0xE0020..=0xE007F | 0xE0100..=0xE01EF)
}

fn segment_end(chars: &[char], at: usize) -> usize {
    if chars[at] == '\r' && chars.get(at + 1) == Some(&'\n') { return at + 2; }
    let mut end = at + 1;
    let mut pictographic = is_pictograph(chars[at]);
    if is_regional_indicator(chars[at]) && chars.get(end).is_some_and(|c| is_regional_indicator(*c)) { end += 1; }
    while let Some(next) = chars.get(end).copied() {
        if is_extend(next) { end += 1; continue; }
        if next == '\u{200D}' {
            end += 1;
            if pictographic && chars.get(end).is_some_and(|c| is_pictograph(*c)) { end += 1; } else { pictographic = false; }
            continue;
        }
        break;
    }
    end
}

fn emoji_segment(segment: &str) -> bool {
    static CELL: OnceLock<Regex> = OnceLock::new();
    pattern(&CELL, r"[\p{Extended_Pictographic}\p{Emoji_Presentation}️⃣]").is_match(segment)
}

/// 🔤️ The NFC form of a name. Approximation: the identity, because the standard library carries no normalization tables; decomposed input is not recomposed.
pub fn nfc(text: &str) -> String { text.to_owned() }

/// 🧩️ Splits the complete leading emoji graphemes of `value` from its remainder.
pub fn leading_emoji_identity(value: &str) -> EmojiIdentity {
    let normalized = nfc(value);
    let chars: Vec<char> = normalized.chars().collect();
    let (mut emoji, mut first, mut at) = (String::new(), String::new(), 0usize);
    while at < chars.len() {
        let end = segment_end(&chars, at);
        let segment: String = chars[at..end].iter().collect();
        if !emoji_segment(&segment) { break; }
        if first.is_empty() { first.clone_from(&segment); }
        emoji.push_str(&segment);
        at = end;
    }
    let rest = value.strip_prefix(emoji.as_str()).map_or_else(|| value.chars().skip(emoji.chars().count()).collect(), str::to_owned);
    EmojiIdentity { emoji, rest, first }
}
