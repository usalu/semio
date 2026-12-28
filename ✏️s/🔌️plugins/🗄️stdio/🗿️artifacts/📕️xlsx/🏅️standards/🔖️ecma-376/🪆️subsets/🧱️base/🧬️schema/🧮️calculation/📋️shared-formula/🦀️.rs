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

fn sheet_span_at(chars: &[char], start: usize) -> Option<(String, String, usize)> {
    if chars.get(start) == Some(&'\'') {
        let end = quoted_end(chars, start, '\'');
        if end <= start + 2 || chars.get(end - 1) != Some(&'\'') || chars.get(end) != Some(&'!') { return None; }
        let mut name = String::new();
        let mut at = start + 1;
        while at < end - 1 {
            name.push(chars[at]);
            at += if chars[at] == '\'' { 2 } else { 1 };
        }
        if name.contains(['[', ']']) { return None; }
        let (left, right) = name.split_once(':')?;
        if left.is_empty() || right.is_empty() || right.contains(':') { return None; }
        return Some((left.to_string(), right.to_string(), end + 1));
    }
    let word = |c: &char| c.is_alphanumeric() || matches!(c, '_' | '.');
    let middle = start + chars[start..].iter().take_while(|c| word(c)).count();
    if middle == start || chars.get(middle) != Some(&':') { return None; }
    let next = middle + 1;
    let end = next + chars[next..].iter().take_while(|c| word(c)).count();
    if end == next || chars.get(end) != Some(&'!') { return None; }
    Some((chars[start..middle].iter().collect(), chars[next..end].iter().collect(), end + 1))
}

fn sheet_span_token(left: &str, right: &str) -> String {
    if sheet_name_token(left) == left && sheet_name_token(right) == right {
        format!("{left}:{right}!")
    } else {
        format!("'{}:{}'!", left.replace('\'', "''"), right.replace('\'', "''"))
    }
}

fn sheet_position(name: &str, order: &[&str]) -> Option<usize> {
    let name = name.to_lowercase();
    order.iter().position(|candidate| candidate.to_lowercase() == name)
}

fn surviving_span_endpoint<'a>(removed: &str, other: &str, order: &[&'a str]) -> Option<&'a str> {
    let start = sheet_position(removed, order)?;
    let end = sheet_position(other, order)?;
    match start.cmp(&end) {
        std::cmp::Ordering::Less => Some(order[start + 1]),
        std::cmp::Ordering::Greater => Some(order[start - 1]),
        std::cmp::Ordering::Equal => None,
    }
}

fn moved_span_endpoint_crosses(moved: &str, other: &str, index: usize, order: &[&str]) -> bool {
    let (Some(start), Some(end)) = (sheet_position(moved, order), sheet_position(other, order)) else { return false };
    (start < end && index >= end) || (start > end && index <= end)
}

fn removed_reference_end(chars: &[char], mut at: usize) -> usize {
    let error = ['#', 'R', 'E', 'F', '!'];
    if chars[at..].starts_with(&error) { return at + error.len(); }
    let reference_char = |c: char| c.is_alphanumeric() || matches!(c, '$' | '_' | '.');
    at += usize::from(chars.get(at) == Some(&'\\'));
    while chars.get(at).copied().is_some_and(reference_char) {
        at += 1;
    }
    if chars.get(at) == Some(&':') && chars.get(at + 1).copied().is_some_and(reference_char) {
        at += 1;
        while chars.get(at).copied().is_some_and(reference_char) {
            at += 1;
        }
    }
    at
}

/// 🏷️ Rewrites worksheet references after rename or removal. Removal uses the original
/// sheet order to move a deleted 3-D endpoint inward and invalidates references with no surviving sheet.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn rewrite_sheet_references(expr: &str, from: &str, to: Option<&str>, sheet_order: &[&str]) -> String {
    rewrite_local_sheet_references(expr, from, to, sheet_order, None)
}

/// ↕️ Replaces a moved 3-D endpoint with its inward neighbor when it crosses the other endpoint.
pub fn rewrite_moved_sheet_references(expr: &str, moved: &str, index: usize, sheet_order: &[&str]) -> String {
    rewrite_local_sheet_references(expr, moved, None, sheet_order, Some(index))
}

fn rewrite_local_sheet_references(expr: &str, from: &str, to: Option<&str>, sheet_order: &[&str], move_index: Option<usize>) -> String {
    let chars: Vec<char> = expr.chars().collect();
    let is_word = |c: char| c.is_alphanumeric() || matches!(c, '_' | '.' | '$');
    let from = from.to_lowercase();
    let same = |name: &str| name.to_lowercase() == from;
    let mut out = String::new();
    let mut at = 0;
    while at < chars.len() {
        let start = at;
        if let Some((left, right, end)) = sheet_span_at(&chars, start) {
            let (left_matches, right_matches) = (same(&left), same(&right));
            at = end;
            if (!left_matches && !right_matches) || move_index.is_some_and(|index| {
                let (moved, other) = if left_matches { (&left, &right) } else { (&right, &left) };
                !moved_span_endpoint_crosses(moved, other, index, sheet_order)
            }) {
                out.extend(&chars[start..end]);
            } else if let Some(new) = to {
                out.push_str(&sheet_span_token(if left_matches { new } else { &left }, if right_matches { new } else { &right }));
            } else {
                let first = if left_matches { surviving_span_endpoint(&left, &right, sheet_order) } else { Some(left.as_str()) };
                let last = if right_matches { surviving_span_endpoint(&right, &left, sheet_order) } else { Some(right.as_str()) };
                match (first, last) {
                    (Some(first), Some(last)) if first.to_lowercase() == last.to_lowercase() => out.push_str(&format!("{}!", sheet_name_token(first))),
                    (Some(first), Some(last)) => out.push_str(&sheet_span_token(first, last)),
                    _ => {
                        at = removed_reference_end(&chars, at);
                        out.push_str("#REF!");
                    }
                }
            }
            continue;
        }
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
        if move_index.is_some() || chars.get(at) != Some(&'!') || (!quoted && name.contains('$')) || !same(&name) {
            out.extend(&chars[start..at]);
            continue;
        }
        at += 1;
        match to {
            Some(new) => out.push_str(&format!("{}!", sheet_name_token(new))),
            None => {
                at = removed_reference_end(&chars, at);
                out.push_str("#REF!");
            }
        }
    }
    out
}

/// 🔖️ Spells a sheet name as a reference qualifier, quoted only where the bare name would not parse.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn sheet_name_token(name: &str) -> String {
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
        if !column.absolute && !row.absolute && (shifted_column(&column, 0).is_none() || shifted_row(&row, 0).is_none()) {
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
