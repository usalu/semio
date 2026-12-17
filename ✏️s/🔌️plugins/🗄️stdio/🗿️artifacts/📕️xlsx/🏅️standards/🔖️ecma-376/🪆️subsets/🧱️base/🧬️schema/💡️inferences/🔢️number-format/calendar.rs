//! 🗓️ Numeric calendar fields in custom SpreadsheetML cell formats.

use super::{calendar_date, clock_seconds, XlsxCellNumberFormat, LAST_CALENDAR_DAY_1900};
use semio_ui_locale::Locale;
use std::fmt::Write;

enum Token<'a> {
    Field { symbol: u8, width: usize },
    DateSeparator,
    Literal(&'a str),
}

fn token(code: &str) -> Option<(Token<'_>, &str)> {
    if let Some(quoted) = code.strip_prefix('"') {
        let end = quoted.find('"')?;
        return Some((Token::Literal(&quoted[..end]), &quoted[end + 1..]));
    }
    if let Some(escaped) = code.strip_prefix('\\') {
        let width = escaped.chars().next()?.len_utf8();
        return Some((Token::Literal(&escaped[..width]), &escaped[width..]));
    }
    let first = *code.as_bytes().first()?;
    let symbol = first.to_ascii_lowercase();
    if matches!(symbol, b'd' | b'm' | b'y' | b'h' | b's') {
        let width = code.bytes().take_while(|byte| byte.eq_ignore_ascii_case(&symbol)).count();
        let supported = if symbol == b'y' { matches!(width, 2 | 4) } else { width <= 2 };
        return supported.then(|| (Token::Field { symbol, width }, &code[width..]));
    }
    let value = match first {
        b'/' => Token::DateSeparator,
        b' ' | b'.' | b':' | b',' | b'-' => Token::Literal(&code[..1]),
        _ => return None,
    };
    Some((value, &code[1..]))
}

fn next_field(mut code: &str) -> Option<u8> {
    while !code.is_empty() {
        let (part, remaining) = token(code)?;
        if let Token::Field { symbol, .. } = part { return Some(symbol); }
        code = remaining;
    }
    None
}

/// 📆 Displays numeric calendar masks using the workbook date system and session locale.
pub(super) fn format_custom_calendar(value: f64, format: &XlsxCellNumberFormat, locale: Locale) -> Option<String> {
    if !(0.0..LAST_CALENDAR_DAY_1900 + 1.0).contains(&value) { return None; }
    let mut code = format.format_code.as_deref()?;
    let date = format.date_system.and_then(|system| calendar_date(value, system));
    let seconds = clock_seconds(value) as i64;
    let mut previous = None;
    let mut result = String::new();
    while !code.is_empty() {
        let (part, remaining) = token(code)?;
        match part {
            Token::Literal(text) => result.push_str(text),
            Token::DateSeparator => result.push(match locale { Locale::En => '/', Locale::De => '.' }),
            Token::Field { symbol, width } => {
                let part = match symbol {
                    b'h' => seconds / 3600,
                    b's' => seconds % 60,
                    b'm' if previous == Some(b'h') || next_field(remaining) == Some(b's') => seconds / 60 % 60,
                    b'm' => date?.1,
                    b'd' => date?.2,
                    b'y' if width == 2 => date?.0 % 100,
                    b'y' => date?.0,
                    _ => return None,
                };
                write!(result, "{part:0width$}").expect("writing to a string");
                previous = Some(symbol);
            }
        }
        code = remaining;
    }
    previous.map(|_| result)
}
