//! 🔢 Parses locale-invariant worksheet VALUE inputs.

use super::{finite, Calc, Eval, Expr, Val, VALUE};
use super::super::{parse_number, Fail};

/// 🧮 Converts an invariant numeric form without assuming workbook culture.
pub(super) fn value(calc: &Calc<'_>, home: usize, arguments: &[Option<Expr>]) -> Eval<Val> {
    if arguments.len() != 1 { return Err(VALUE); }
    let input = calc.argument(home, arguments, 0)?;
    let text = match input {
        Val::Num(value) => return finite(value),
        Val::Bool(value) => return finite(if value { 1.0 } else { 0.0 }),
        Val::Empty => return Err(Fail::Unsupported),
        Val::Text(value) => value,
    };
    if text.len() > 4096 { return Err(Fail::Unsupported); }
    calc.spend(text.len())?;
    let text = text.trim_matches(' ');
    if text.is_empty() { return Err(VALUE); }
    let (body, percent) = text.strip_suffix('%').map_or((text, false), |value| (value, true));
    let bytes = body.as_bytes(); let mut position = 0;
    if matches!(bytes.first(), Some(b'+' | b'-')) { position += 1; }
    let start = position;
    while bytes.get(position).is_some_and(u8::is_ascii_digit) { position += 1; }
    if position == start { return Err(Fail::Unsupported); }
    if matches!(bytes.get(position), Some(b'e' | b'E')) {
        position += 1;
        if matches!(bytes.get(position), Some(b'+' | b'-')) { position += 1; }
        let exponent = position;
        while bytes.get(position).is_some_and(u8::is_ascii_digit) { position += 1; }
        if position == exponent { return Err(Fail::Unsupported); }
    }
    if position != bytes.len() { return Err(Fail::Unsupported); }
    let number = parse_number(body).ok_or(Fail::Unsupported)?;
    finite(if percent { number / 100.0 } else { number })
}
