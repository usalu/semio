//! 🔤️ Implements scalar worksheet text operations and enforces the cell text limit.

use super::{finite, Calc, Eval, Expr, Val, VALUE};

mod join;
mod search;
mod roman;
mod baht;
mod width;
mod regex;
mod hyperlink;
#[path = "value-number.rs"]
mod value_number;
#[path = "filter-xml.rs"]
mod filter_xml;

pub(super) const MAX_TEXT: usize = 32767;

impl Calc<'_> {
    pub(super) fn regex_function(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        regex::function(self, home, name, arguments)
    }

    pub(super) fn text_function(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        if name == "HYPERLINK" { return hyperlink::display(self, home, arguments); }
        if name == "VALUE" { return value_number::value(self, home, arguments); }
        let value = |position| self.argument(home, arguments, position);
        let text = |position| value(position).map(|value| value.text());
        let index = |position, minimum| {
            let number = value(position)?.number()?.trunc();
            if !number.is_finite() || number < minimum {
                return Err(VALUE);
            }
            Ok(number as usize)
        };
        let result = match (name, arguments.len()) {
            ("ASC" | "DBCS" | "JIS", 1) => {
                let input = text(0)?;
                self.spend(input.len())?;
                width::convert(&input, name != "ASC")?
            }
            ("BAHTTEXT", 1) => baht::baht_text(value(0)?.number()?)?,
            ("ENCODEURL", 1) => {
                let input = text(0)?;
                self.spend(input.len())?;
                encode_url(&input)?
            }
            ("LEFT" | "RIGHT", 1 | 2) => {
                let input = text(0)?;
                let count = if arguments.len() == 1 { 1 } else { index(1, 0.0)? };
                let start = if name == "LEFT" { 0 } else { input.chars().count().saturating_sub(count) };
                input.chars().skip(start).take(count).collect()
            }
            ("MID", 3) => text(0)?.chars().skip(index(1, 1.0)? - 1).take(index(2, 0.0)?).collect(),
            ("REPLACE", 4) => {
                let input = text(0)?;
                let start = byte_offset(&input, index(1, 1.0)? - 1);
                let end = start + byte_offset(&input[start..], index(2, 0.0)?);
                [&input[..start], &text(3)?, &input[end..]].concat()
            }
            ("SUBSTITUTE", 3 | 4) => {
                let input = text(0)?;
                let needle = text(1)?;
                let replacement = text(2)?;
                let occurrence = if arguments.len() == 4 { Some(index(3, 1.0)?) } else { None };
                if needle.is_empty() {
                    return Ok(Val::Text(input));
                }
                substitute(input, &needle, &replacement, occurrence)?
            }
            ("TRIM", 1) => text(0)?.split(' ').filter(|word| !word.is_empty()).collect::<Vec<_>>().join(" "),
            ("CLEAN", 1) => text(0)?.chars().filter(|&character| character >= '\u{20}').collect(),
            ("REPT", 2) => {
                let input = text(0)?;
                let count = index(1, 0.0)?;
                if input.is_empty() {
                    return Ok(Val::Text(input));
                }
                if input.chars().count().saturating_mul(count) > MAX_TEXT {
                    return Err(VALUE);
                }
                self.spend(input.len().saturating_mul(count).div_ceil(32))?;
                input.repeat(count)
            }
            ("EXACT", 2) => return Ok(Val::Bool(text(0)? == text(1)?)),
            ("PROPER", 1) => {
                let mut output = String::new();
                let mut word_start = true;
                for character in text(0)?.chars() {
                    if word_start {
                        output.extend(character.to_uppercase());
                    } else {
                        output.extend(character.to_lowercase());
                    }
                    word_start = !character.is_alphabetic();
                }
                output
            }
            ("SEARCH", 2 | 3) => {
                let needle = text(0)?;
                let input = text(1)?;
                let start = if arguments.len() == 2 { 0 } else { index(2, 1.0)? - 1 };
                return search::search(self, &needle, &input, start).and_then(|position| finite(position as f64));
            }
            ("ROMAN", 1 | 2) => {
                let form = match arguments.get(1).and_then(Option::as_ref) {
                    None => 0,
                    Some(argument) => match self.scalar(home, argument)? {
                        Val::Bool(true) => 0,
                        Val::Bool(false) => 4,
                        value => {
                            let style = value.number()?;
                            if !(0.0..5.0).contains(&style) { return Err(VALUE); }
                            style as u32
                        }
                    },
                };
                roman::format(value(0)?.number()?, form)?
            }
            ("ARABIC", 1) => return roman::parse(&text(0)?),
            ("NUMBERVALUE", 1..=3) => {
                let separator = |position, default| {
                    if arguments.get(position).is_some_and(Option::is_some) {
                        text(position)?.chars().next().ok_or(VALUE)
                    } else {
                        Ok(default)
                    }
                };
                let input = text(0)?;
                self.spend(input.len().div_ceil(32))?;
                return number_value(&input, separator(1, '.')?, separator(2, ',')?);
            }
            ("FIND", 2 | 3) => {
                let needle = text(0)?;
                let input = text(1)?;
                let start = if arguments.len() == 2 { 0 } else { index(2, 1.0)? - 1 };
                let length = input.chars().count();
                if start >= length && !(length == 0 && start == 0 && needle.is_empty()) {
                    return Err(VALUE);
                }
                let offset = byte_offset(&input, start);
                let position = input[offset..].find(&needle).ok_or(VALUE)?;
                return Ok(Val::Num((start + input[offset..offset + position].chars().count() + 1) as f64));
            }
            ("UNICHAR", 1) => char::from_u32(u32::try_from(index(0, 1.0)?).map_err(|_| VALUE)?).ok_or(VALUE)?.to_string(),
            ("UNICODE", 1) => return Ok(Val::Num(u32::from(text(0)?.chars().next().ok_or(VALUE)?) as f64)),
            ("T", 1) => match value(0)? {
                Val::Text(text) => text,
                _ => String::new(),
            },
            _ => return Err(VALUE),
        };
        if result.chars().count() > MAX_TEXT {
            return Err(VALUE);
        }
        Ok(Val::Text(result))
    }
}

fn encode_url(input: &str) -> Eval<String> {
    let digit = b"0123456789ABCDEF";
    let mut output = String::with_capacity(input.len().min(MAX_TEXT));
    for byte in input.bytes() {
        let safe = byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~');
        if output.len() + if safe { 1 } else { 3 } > MAX_TEXT { return Err(VALUE); }
        if safe {
            output.push(char::from(byte));
        } else {
            output.extend(['%', char::from(digit[usize::from(byte >> 4)]), char::from(digit[usize::from(byte & 15)])]);
        }
    }
    Ok(output)
}

fn number_value(input: &str, decimal: char, group: char) -> Eval<Val> {
    if decimal == group || decimal == '%' || group == '%' {
        return Err(VALUE);
    }
    let compact: String = input.chars().filter(|&ch| ch != ' ').collect();
    if compact.is_empty() {
        return finite(0.0);
    }
    let body = compact.trim_end_matches('%');
    let percent = compact.len() - body.len();
    let mut normalized = String::with_capacity(body.len());
    let mut decimal_seen = false;
    let mut exponent_seen = false;
    for ch in body.chars() {
        if ch == decimal {
            if decimal_seen || exponent_seen { return Err(VALUE); }
            normalized.push('.');
            decimal_seen = true;
        } else if ch == group {
            if decimal_seen || exponent_seen { return Err(VALUE); }
        } else if ch.is_ascii_digit() || matches!(ch, '+' | '-' | 'e' | 'E') {
            exponent_seen |= matches!(ch, 'e' | 'E');
            normalized.push(ch);
        } else {
            return Err(VALUE);
        }
    }
    let mut value = normalized.parse::<f64>().map_err(|_| VALUE)?;
    for group in (0..percent).step_by(150) {
        value /= 100.0_f64.powi((percent - group).min(150) as i32);
    }
    finite(value)
}

fn byte_offset(input: &str, index: usize) -> usize {
    input.char_indices().nth(index).map_or(input.len(), |(offset, _)| offset)
}

fn substitute(input: String, needle: &str, replacement: &str, occurrence: Option<usize>) -> Eval<String> {
    if let Some(occurrence) = occurrence {
        let Some((start, _)) = input.match_indices(needle).nth(occurrence - 1) else {
            return Ok(input);
        };
        return Ok([&input[..start], replacement, &input[start + needle.len()..]].concat());
    }
    let mut output = String::new();
    let mut last = 0;
    let mut length = 0;
    let replacement_length = replacement.chars().count();
    for (start, _) in input.match_indices(needle) {
        let unchanged = &input[last..start];
        length += unchanged.chars().count() + replacement_length;
        if length > MAX_TEXT {
            return Err(VALUE);
        }
        output.push_str(unchanged);
        output.push_str(replacement);
        last = start + needle.len();
    }
    output.push_str(&input[last..]);
    Ok(output)
}
