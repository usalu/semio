//! ✂️ Bounded literal delimiter splitting.

use super::{Calc, Eval, Fail, MAX_ARRAY_FORMULA_CELLS};

pub(super) fn split_text(calc: &Calc<'_>, text: &str, columns: &[String], rows: &[String], ignore_empty: bool, insensitive: bool) -> Eval<Vec<Vec<String>>> {
    let delimiters = columns.iter().map(|value| (value, false)).chain(rows.iter().map(|value| (value, true))).map(|(value, row)| (value, row, value.chars().count(), value.to_lowercase())).collect::<Vec<_>>();
    let weight = delimiters.iter().try_fold(0usize, |total, (value, _, _, _)| total.checked_add(value.len())).ok_or(Fail::Unsupported)?;
    let work = text.len().checked_mul(weight.max(1)).ok_or(Fail::Unsupported)?;
    if work > 1_000_000 { return Err(Fail::Unsupported); }
    calc.spend(work)?;
    let mut result = Vec::new();
    let mut row = Vec::new();
    let (mut position, mut start, mut cells) = (0, 0, 0usize);
    while position < text.len() {
        let suffix = &text[position..];
        let mut matched = None;
        for (delimiter, row_delimiter, chars, lower) in &delimiters {
            let length = if insensitive {
                let mut indices = suffix.char_indices();
                let mut end = Some(0);
                for _ in 0..*chars { end = indices.next().map(|(index, ch)| index + ch.len_utf8()); if end.is_none() { break; } }
                end.filter(|end| suffix[..*end].to_lowercase() == *lower)
            } else { suffix.starts_with(delimiter.as_str()).then_some(delimiter.len()) };
            if let Some(length) = length { matched = Some((length, *row_delimiter)); break; }
        }
        if let Some((length, row_delimiter)) = matched {
            let field = &text[start..position];
            if !ignore_empty || !field.is_empty() {
                cells += 1;
                if cells > MAX_ARRAY_FORMULA_CELLS { return Err(Fail::Unsupported); }
                row.push(field.to_owned());
            }
            if row_delimiter && (!ignore_empty || !row.is_empty()) { result.push(std::mem::take(&mut row)); }
            position += length;
            start = position;
        } else {
            position += suffix.chars().next().ok_or(Fail::Unsupported)?.len_utf8();
        }
    }
    let field = &text[start..];
    if !ignore_empty || !field.is_empty() {
        cells += 1;
        if cells > MAX_ARRAY_FORMULA_CELLS { return Err(Fail::Unsupported); }
        row.push(field.to_owned());
    }
    if !ignore_empty || !row.is_empty() { result.push(row); }
    Ok(result)
}

