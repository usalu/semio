//! 📋️ Shared-formula expansion: a dependent `<f t="shared" si>` cell has the formula of its master translated by the offset between the two cells.
//! Relative reference parts shift, `$`-anchored parts stay, and a reference pushed off the grid becomes `#REF!`, exactly as Excel and LibreOffice expand a fill-down group.
//! See [ECMA-376 §18.3.1.40](https://ecma-international.org/publications-and-standards/standards/ecma-376/).

use semio_s_artifact_stdio_xlsx_base_vocabulary::{column_index, column_letter, XLSX_MAX_COLUMN, XLSX_MAX_ROW};

/// 🧭️ The master of one shared-formula group: its formula text and its own coordinates (1-based row, 0-based column).
#[derive(Clone, Debug, PartialEq)]
pub struct SharedMaster {
    pub expr: String,
    pub row: u32,
    pub col: u32,
}

/// 📋️ The formula `master` spells at the cell (`row`, `col`).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn expand_shared_formula(master: &SharedMaster, row: u32, col: u32) -> String {
    translate_formula(&master.expr, i64::from(row) - i64::from(master.row), i64::from(col) - i64::from(master.col))
}

/// ↔️ Moves relative cell, row and column references in `expr` while preserving qualifiers, literals and absolute parts.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn translate_formula(expr: &str, d_row: i64, d_col: i64) -> String {
    let chars: Vec<char> = expr.chars().collect();
    let mut out = String::with_capacity(expr.len());
    let mut at = 0;
    while at < chars.len() {
        let c = chars[at];
        if c == '"' || c == '\'' {
            let end = quoted_end(&chars, at, c);
            out.extend(&chars[at..end]);
            at = end;
            continue;
        }
        if c == '[' {
            let end = bracketed_end(&chars, at);
            out.extend(&chars[at..end]);
            at = end;
            continue;
        }
        let boundary = at == 0 || !(chars[at - 1].is_alphanumeric() || matches!(chars[at - 1], '_' | '.' | '$'));
        if boundary && (c == '$' || c.is_ascii_alphanumeric()) {
            if let Some((text, end)) = reference_at(&chars, at, d_row, d_col) {
                out.push_str(&text);
                at = end;
                continue;
            }
        }
        if c.is_alphanumeric() || matches!(c, '_' | '.') {
            while at < chars.len() && (chars[at].is_alphanumeric() || matches!(chars[at], '_' | '.')) {
                out.push(chars[at]);
                at += 1;
            }
            continue;
        }
        out.push(c);
        at += 1;
    }
    out
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn quoted_end(chars: &[char], start: usize, quote: char) -> usize {
    let mut at = start + 1;
    while at < chars.len() {
        if chars[at] == quote {
            if chars.get(at + 1) == Some(&quote) {
                at += 2;
                continue;
            }
            return at + 1;
        }
        at += 1;
    }
    chars.len()
}

fn bracketed_end(chars: &[char], start: usize) -> usize {
    let mut depth = 1;
    let mut at = start + 1;
    while let Some(&symbol) = chars.get(at) {
        at += 1;
        match symbol {
            '\'' if matches!(chars.get(at), Some('[' | ']' | '\'')) => at += 1,
            '[' => depth += 1,
            ']' => {
                depth -= 1;
                if depth == 0 { break; }
            }
            _ => {}
        }
    }
    at
}

/// 🔗️ Preserves a bracketed identifier and any external worksheet qualifier that directly follows it.
/// See [MS-XLSX formula grammar](https://learn.microsoft.com/en-us/openspecs/office_standards/ms-xlsx/3d025add-118d-4413-9856-ab65712ec1b0).
fn bracketed_sheet_reference_end(chars: &[char], start: usize) -> usize {
    let end = bracketed_end(chars, start);
    let name_end = |start: usize| {
        start + chars[start..].iter().take_while(|c| !c.is_whitespace() && !matches!(c, '!' | ':' | ',' | ';' | '^' | '*' | '/' | '+' | '-' | '&' | '=' | '<' | '>' | '%' | '[' | ']' | '{' | '}' | '(' | ')' | '\'' | '"' | '\\' | '?')).count()
    };
    let first = name_end(end);
    let last = if first > end && chars.get(first) == Some(&':') { name_end(first + 1) } else { first };
    if chars.get(last) == Some(&'!') { last + 1 } else { end }
}

/// 🏷️ Rewrites every reference to sheet `from` in formula text `expr` the way Excel does: a rename (`to` is `Some`) swaps the sheet prefix and adds or drops its quotes as the new name requires,
/// a removal (`to` is `None`) turns the whole reference into `#REF!`. String literals and other sheets whose names merely share a prefix are left alone.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn rewrite_sheet_references(expr: &str, from: &str, to: Option<&str>) -> String {
    let chars: Vec<char> = expr.chars().collect();
    let is_word = |c: char| c.is_alphanumeric() || matches!(c, '_' | '.' | '$');
    let same = |name: &str| name.to_lowercase() == from.to_lowercase();
    let mut out = String::new();
    let mut at = 0;
    while at < chars.len() {
        let start = at;
        let (name, quoted) = match chars[at] {
            '[' => {
                at = bracketed_sheet_reference_end(&chars, start);
                out.extend(&chars[start..at]);
                continue;
            }
            '"' => {
                at = quoted_end(&chars, at, '"');
                out.extend(&chars[start..at]);
                continue;
            }
            '\'' => {
                at += 1;
                let mut name = String::new();
                while at < chars.len() && (chars[at] != '\'' || chars.get(at + 1) == Some(&'\'')) {
                    name.push(chars[at]);
                    at += if chars[at] == '\'' { 2 } else { 1 };
                }
                at = (at + 1).min(chars.len());
                (name, true)
            }
            c if is_word(c) => {
                while at < chars.len() && is_word(chars[at]) {
                    at += 1;
                }
                (chars[start..at].iter().collect(), false)
            }
            c => {
                out.push(c);
                at += 1;
                continue;
            }
        };
        if chars.get(at) != Some(&'!') || (!quoted && name.contains('$')) || !same(&name) {
            out.extend(&chars[start..at]);
            continue;
        }
        at += 1;
        match to {
            Some(new) => out.push_str(&format!("{}!", sheet_name_token(new))),
            None => {
                while at < chars.len() && (chars[at].is_alphanumeric() || chars[at] == '$') {
                    at += 1;
                }
                if chars.get(at) == Some(&':') && chars.get(at + 1).is_some_and(|c| c.is_alphanumeric() || *c == '$') {
                    at += 1;
                    while at < chars.len() && (chars[at].is_alphanumeric() || chars[at] == '$') {
                        at += 1;
                    }
                }
                out.push_str("#REF!");
            }
        }
    }
    out
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn sheet_name_token(name: &str) -> String {
    let lower = name.to_lowercase();
    let r1c1 = |rest: &str, marker: char| {
        let rest = rest.trim_start_matches(|c: char| c.is_ascii_digit());
        rest.is_empty() || rest.strip_prefix(marker).is_some_and(|tail| tail.chars().all(|c| c.is_ascii_digit()))
    };
    let reference_like = reference_like(name) || matches!(lower.as_str(), "true" | "false") || lower.strip_prefix('r').is_some_and(|rest| r1c1(rest, 'c')) || lower.strip_prefix('c').is_some_and(|rest| rest.chars().all(|c| c.is_ascii_digit()));
    let plain = name.chars().next().is_some_and(|c| c.is_alphabetic() || c == '_') && name.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '.')) && !reference_like;
    if plain { name.to_string() } else { format!("'{}'", name.replace('\'', "''")) }
}


// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn reference_like(name: &str) -> bool {
    let letters = name.trim_end_matches(|c: char| c.is_ascii_digit());
    let digits = &name[letters.len()..];
    letters.len() <= 3 && column_index(letters).is_some_and(|col| col <= XLSX_MAX_COLUMN) && digits.parse::<u32>().is_ok_and(|row| (1..=XLSX_MAX_ROW).contains(&row))
}

struct Part {
    absolute: bool,
    value: String,
    end: usize,
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn part_at(chars: &[char], at: usize, digits: bool) -> Option<Part> {
    let absolute = chars.get(at) == Some(&'$');
    let start = at + usize::from(absolute);
    let mut end = start;
    while end < chars.len() && if digits { chars[end].is_ascii_digit() } else { chars[end].is_ascii_alphabetic() } {
        end += 1;
    }
    (end > start).then(|| Part { absolute, value: chars[start..end].iter().collect(), end })
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn continues_identifier(chars: &[char], at: usize) -> bool {
    chars.get(at).is_some_and(|c| c.is_alphanumeric() || matches!(c, '_' | '(' | '!' | '.' | '['))
}

fn precedes_sheet_qualifier(chars: &[char], at: usize) -> bool {
    if chars.get(at) != Some(&':') { return false; }
    let tail = at + 1;
    if chars.get(tail) == Some(&'[') {
        let bracket_end = bracketed_end(chars, tail);
        let end = bracketed_sheet_reference_end(chars, tail);
        return end > bracket_end && chars.get(end - 1) == Some(&'!');
    }
    let end = if chars.get(tail) == Some(&'\'') {
        quoted_end(chars, tail, '\'')
    } else {
        tail + chars[tail..].iter().take_while(|c| c.is_alphanumeric() || matches!(c, '_' | '.')).count()
    };
    end > tail && chars.get(end) == Some(&'!')
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn shifted_column(part: &Part, d_col: i64) -> Option<String> {
    let index = column_index(&part.value).filter(|index| *index <= XLSX_MAX_COLUMN && part.value.len() <= 3)?;
    if part.absolute {
        return Some(format!("${}", column_letter(index)));
    }
    let moved = i64::from(index).checked_add(d_col)?;
    (0..=i64::from(XLSX_MAX_COLUMN)).contains(&moved).then(|| column_letter(moved as u32))
}

fn shifted_row(part: &Part, d_row: i64) -> Option<String> {
    let row: i64 = part.value.parse().ok()?;
    let within_grid = |row| (1..=i64::from(XLSX_MAX_ROW)).contains(&row);
    if !within_grid(row) { return None; }
    if part.absolute { return Some(format!("${row}")); }
    let moved = row.checked_add(d_row)?;
    within_grid(moved).then(|| moved.to_string())
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn reference_at(chars: &[char], at: usize, d_row: i64, d_col: i64) -> Option<(String, usize)> {
    if let Some(first) = part_at(chars, at, true) {
        if chars.get(first.end) != Some(&':') { return None; }
        let last = part_at(chars, first.end + 1, true)?;
        if continues_identifier(chars, last.end) { return None; }
        let text = match (shifted_row(&first, d_row), shifted_row(&last, d_row)) {
            (Some(left), Some(right)) => format!("{left}:{right}"),
            _ => "#REF!".to_string(),
        };
        return Some((text, last.end));
    }
    let column = part_at(chars, at, false)?;
    let moved_column = shifted_column(&column, d_col);
    if let Some(row) = part_at(chars, column.end, true) {
        if continues_identifier(chars, row.end) || precedes_sheet_qualifier(chars, row.end) {
            return None;
        }
        let text = match (moved_column, shifted_row(&row, d_row)) {
            (Some(col), Some(row)) => format!("{col}{row}"),
            _ => "#REF!".to_string(),
        };
        return Some((text, row.end));
    }
    if chars.get(column.end) == Some(&':') {
        let other = part_at(chars, column.end + 1, false)?;
        if continues_identifier(chars, other.end) || part_at(chars, other.end, true).is_some() {
            return None;
        }
        let text = match (moved_column, shifted_column(&other, d_col)) {
            (Some(left), Some(right)) => format!("{left}:{right}"),
            _ => "#REF!".to_string(),
        };
        return Some((text, other.end));
    }
    None
}
