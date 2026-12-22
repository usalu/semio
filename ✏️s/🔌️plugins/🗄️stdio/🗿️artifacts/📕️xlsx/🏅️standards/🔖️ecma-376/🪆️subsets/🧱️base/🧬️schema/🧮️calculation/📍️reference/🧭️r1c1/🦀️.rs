//! 🧭️ Parses local R1C1 reference text relative to a formula origin.

use super::{Area, Calc, Eval, Fail, REF, XLSX_MAX_COLUMN, XLSX_MAX_ROW};

pub(super) fn parse(calc: &Calc<'_>, home: usize, text: &str) -> Eval<Area> {
    let (origin_row, origin_col) = calc.origin.borrow().last().copied().ok_or(Fail::Unsupported)?;
    let (sheet, reference) = split_sheet(calc, home, text.trim())?;
    let (first, last) = reference.split_once(':').map_or((reference, reference), |(first, last)| (first, last));
    let first = cell(first, origin_row, origin_col)?;
    let last = cell(last, origin_row, origin_col)?;
    Ok(Area { first_sheet: sheet, last_sheet: sheet, rows: (first.0.min(last.0), first.0.max(last.0)), cols: (first.1.min(last.1), first.1.max(last.1)) })
}

fn split_sheet<'a>(calc: &Calc<'_>, home: usize, text: &'a str) -> Eval<(usize, &'a str)> {
    if let Some(quoted) = text.strip_prefix('\'') {
        let mut name = String::new();
        let mut chars = quoted.char_indices().peekable();
        while let Some((index, character)) = chars.next() {
            if character != '\'' { name.push(character); continue; }
            if chars.peek().is_some_and(|(_, next)| *next == '\'') { chars.next(); name.push('\''); continue; }
            let rest = quoted[index + 1..].strip_prefix('!').ok_or(REF)?;
            if name.contains(['[', ']']) { return Err(Fail::Unsupported); }
            if name.contains(':') { return Err(Fail::Unsupported); }
            return Ok((calc.sheet_index(&name)?, rest));
        }
        Err(REF)
    } else if let Some((name, reference)) = text.split_once('!') {
        if name.contains(['[', ']', ':']) { return Err(Fail::Unsupported); }
        if name.is_empty() || reference.contains('!') { return Err(REF); }
        Ok((calc.sheet_index(name)?, reference))
    } else {
        Ok((home, text))
    }
}

fn cell(text: &str, origin_row: u32, origin_col: u32) -> Eval<(u32, u32)> {
    let bytes = text.as_bytes();
    let mut at = 0;
    let row = axis(bytes, &mut at, b'R', i64::from(origin_row), i64::from(XLSX_MAX_ROW))?;
    let col = axis(bytes, &mut at, b'C', i64::from(origin_col) + 1, i64::from(XLSX_MAX_COLUMN) + 1)?;
    if at != bytes.len() { return Err(REF); }
    Ok((row as u32, col as u32 - 1))
}

fn axis(bytes: &[u8], at: &mut usize, prefix: u8, origin: i64, maximum: i64) -> Eval<i64> {
    if bytes.get(*at).map(u8::to_ascii_uppercase) != Some(prefix) { return Err(REF); }
    *at += 1;
    let value = if bytes.get(*at) == Some(&b'[') {
        *at += 1;
        let start = *at;
        if bytes.get(*at).is_some_and(|c| matches!(*c, b'+' | b'-')) { *at += 1; }
        let digits = *at;
        while bytes.get(*at).is_some_and(u8::is_ascii_digit) { *at += 1; }
        if *at == digits || bytes.get(*at) != Some(&b']') { return Err(REF); }
        let delta = std::str::from_utf8(&bytes[start..*at]).map_err(|_| REF)?.parse::<i64>().map_err(|_| REF)?;
        *at += 1;
        origin.checked_add(delta).ok_or(REF)?
    } else {
        let start = *at;
        while bytes.get(*at).is_some_and(u8::is_ascii_digit) { *at += 1; }
        if start == *at { origin } else { std::str::from_utf8(&bytes[start..*at]).map_err(|_| REF)?.parse::<i64>().map_err(|_| REF)? }
    };
    if !(1..=maximum).contains(&value) { return Err(REF); }
    Ok(value)
}
