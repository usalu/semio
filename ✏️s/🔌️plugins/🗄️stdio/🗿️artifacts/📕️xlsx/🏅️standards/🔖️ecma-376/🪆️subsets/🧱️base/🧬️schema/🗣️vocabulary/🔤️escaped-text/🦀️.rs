//! 🔤️ SpreadsheetML ST_Xstring element text.

use std::{borrow::Cow, fmt::Write};

fn escape_digits(text: &str) -> Option<&str> {
    let tail = text.strip_prefix("_x")?;
    let digits = tail.as_bytes().get(..4)?;
    digits.iter().all(u8::is_ascii_hexdigit).then(|| &tail[..4])
}

fn escaped_unit(text: &str) -> Option<u16> {
    (text.as_bytes().get(6) == Some(&b'_')).then_some(())?;
    u16::from_str_radix(escape_digits(text)?, 16).ok()
}

fn escaped_char(first: u16, tail: &str) -> Option<(char, usize)> {
    if let Some(ch) = char::from_u32(u32::from(first)) {
        return Some((ch, 7));
    }
    if !(0xD800..=0xDBFF).contains(&first) {
        return None;
    }
    let second = escaped_unit(tail).filter(|unit| (0xDC00..=0xDFFF).contains(unit))?;
    let code = 0x10000 + ((u32::from(first) - 0xD800) << 10) + u32::from(second) - 0xDC00;
    char::from_u32(code).map(|ch| (ch, 14))
}

/// 📖️ Decodes each Xstring escape exactly once, preserving malformed escape spellings.
pub fn decode_cell_text(text: &str) -> Cow<'_, str> {
    let mut output = None;
    let mut copied = 0;
    let mut next = 0;
    while let Some(found) = text[next..].find("_x") {
        let start = next + found;
        let Some(unit) = escaped_unit(&text[start..]) else {
            next = start + 2;
            continue;
        };
        if let Some((ch, len)) = escaped_char(unit, &text[start + 7..]) {
            let output = output.get_or_insert_with(|| String::with_capacity(text.len()));
            output.push_str(&text[copied..start]);
            output.push(ch);
            copied = start + len;
            next = copied;
        } else {
            next = start + 7;
        }
    }
    match output {
        Some(mut output) => {
            output.push_str(&text[copied..]);
            Cow::Owned(output)
        }
        None => Cow::Borrowed(text),
    }
}

fn requires_codepoint_escape(ch: char) -> bool {
    matches!(ch, '\u{0}'..='\u{8}' | '\u{b}'..='\u{1f}' | '\u{fffe}' | '\u{ffff}')
}

fn needs_escape(ch: char, remaining: &str) -> bool {
    requires_codepoint_escape(ch)
        || (ch == '_' && escape_digits(remaining).is_some() && remaining[6..].chars().next().is_some_and(|tail| tail == '_' || requires_codepoint_escape(tail)))
}

/// 🖋️ Encodes XML-invalid characters, carriage returns and literal escape-shaped text.
pub fn encode_cell_text(text: &str) -> Cow<'_, str> {
    let Some((start, _)) = text.char_indices().find(|&(at, ch)| needs_escape(ch, &text[at..])) else {
        return Cow::Borrowed(text);
    };
    let mut output = String::with_capacity(text.len());
    output.push_str(&text[..start]);
    let remaining = &text[start..];
    for (at, ch) in remaining.char_indices() {
        if needs_escape(ch, &remaining[at..]) {
            write!(output, "_x{:04X}_", u32::from(ch)).expect("writing to a String succeeds");
        } else {
            output.push(ch);
        }
    }
    Cow::Owned(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_generated_escape_does_not_complete_an_unterminated_literal_token() {
        assert_eq!(encode_cell_text("_x0041\r"), "_x005F_x0041_x000D_");
        assert_eq!(decode_cell_text("_x005F_x0041_x000D_"), "_x0041\r");
        assert_eq!(encode_cell_text("_x0041\n"), "_x0041\n");
    }

    #[test]
    fn a_malformed_unicode_token_owns_its_closing_underscore() {
        assert_eq!(decode_cell_text("_xD83D_x0041_"), "_xD83D_x0041_");
    }

    #[test]
    fn preserves_literal_escape_spellings_and_xml_control_characters() {
        for (value, xml) in [
            ("_x0041_", "_x005F_x0041_"),
            ("First\rSecond", "First_x000D_Second"),
            ("\t\n\u{0}\u{ffff}", "\t\n_x0000__xFFFF_"),
            ("_x0041_x0042_", "_x005F_x0041_x005F_x0042_"),
            ("  中文🙂  ", "  中文🙂  "),
        ] {
            assert_eq!(encode_cell_text(value), xml);
            assert_eq!(decode_cell_text(xml), value);
        }
        assert_eq!(decode_cell_text("_xD83D__xDE42_"), "🙂");
        assert_eq!(decode_cell_text("_xD83D__x0041_"), "_xD83D_A");
        assert_eq!(decode_cell_text("_x界11_"), "_x界11_");
    }
}
