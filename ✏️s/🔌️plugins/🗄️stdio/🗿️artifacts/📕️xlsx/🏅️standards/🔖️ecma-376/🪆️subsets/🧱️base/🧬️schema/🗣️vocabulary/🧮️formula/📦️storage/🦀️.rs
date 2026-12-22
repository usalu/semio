//! 📦️ Translates supported future-function spellings between editor drafts and SpreadsheetML.

use super::parsed_formula;
use std::{borrow::Cow, iter::Peekable, str::CharIndices};

const FUNCTION_PREFIXES: &str = include_str!("future-functions.txt");
const GENERIC_PREFIX: &str = "_xlfn.";
const WORKSHEET_PREFIX: &str = "_xlfn._xlws.";

fn storage_prefix(name: &str) -> Option<&'static str> {
    FUNCTION_PREFIXES.lines().find_map(|line| {
        let (prefix, names) = line.split_once(' ')?;
        names.split_ascii_whitespace().any(|entry| name.eq_ignore_ascii_case(entry)).then_some(prefix)
    })
}

/// 📤️ Supplies standard storage spellings for future functions and spill references.
pub fn workbook_storage_formula(expression: &str) -> Cow<'_, str> {
    switch_notation(expression, true, storage_calls)
}

/// ✍️ Displays supported future functions and spill references in worksheet notation.
pub fn formula_editor_expression(expression: &str) -> Cow<'_, str> {
    switch_notation(expression, false, editor_calls)
}

fn storage_calls(expression: &str) -> Cow<'_, str> {
    rewrite_calls(expression, |name| storage_prefix(name).map(|prefix| (prefix, name)))
}

fn editor_calls(expression: &str) -> Cow<'_, str> {
    rewrite_calls(expression, |name| {
        [WORKSHEET_PREFIX, GENERIC_PREFIX].into_iter().find_map(|prefix| {
            let head = name.get(..prefix.len())?;
            if !head.eq_ignore_ascii_case(prefix) { return None; }
            let function = &name[prefix.len()..];
            storage_prefix(function).map(|_| ("", function))
        })
    })
}

fn switch_notation(expression: &str, store: bool, rewrite: for<'a> fn(&'a str) -> Cow<'a, str>) -> Cow<'_, str> {
    match rewrite_notation(expression, store) {
        Cow::Borrowed(text) => rewrite(text),
        Cow::Owned(text) => match rewrite(&text) {
            Cow::Borrowed(_) => Cow::Owned(text),
            Cow::Owned(rewritten) => Cow::Owned(rewritten),
        }
    }
}

fn rewrite_notation(expression: &str, store: bool) -> Cow<'_, str> {
    let contains = |term: &[u8]| expression.as_bytes().windows(term.len()).any(|window| window.eq_ignore_ascii_case(term));
    let possible = if store { expression.contains('#') || contains(b"GROUPBY(") || contains(b"PIVOTBY(") } else { contains(b"ANCHORARRAY(") || contains(b"_xleta.") };
    if !possible { return Cow::Borrowed(expression); }
    let body = expression.strip_prefix('=').unwrap_or(expression);
    let Some((_, Some(spans))) = parsed_formula(body, Some(Vec::new())) else { return Cow::Borrowed(expression); };
    if spans.iter().all(|span| span.stored == store) { return Cow::Borrowed(expression); }
    let offsets: Vec<_> = body.char_indices().map(|(index, _)| expression.len() - body.len() + index).chain(std::iter::once(expression.len())).collect();
    let mut result = String::new();
    let mut copied = 0;
    for span in spans.into_iter().filter(|span| span.stored != store) {
        let start = offsets[span.expression.start];
        let reference = expression[offsets[span.reference.start]..offsets[span.reference.end]].trim();
        result.push_str(&expression[copied..start]);
        if span.eta {
            if store { result.push_str("_xleta."); }
            result.push_str(reference);
        } else if store {
            result.push_str("_xlfn.ANCHORARRAY(");
            result.push_str(reference);
            result.push(')');
        } else {
            result.push_str(reference);
            result.push('#');
        }
        copied = offsets[span.expression.end];
    }
    result.push_str(&expression[copied..]);
    Cow::Owned(result)
}

fn rewrite_calls<'a>(expression: &'a str, rewrite: impl Fn(&'a str) -> Option<(&'static str, &'a str)>) -> Cow<'a, str> {
    let mut chars = expression.char_indices().peekable();
    let mut output = String::new();
    let mut copied = 0;
    while let Some((start, character)) = chars.next() {
        if matches!(character, '"' | '\'') {
            skip_quoted(&mut chars, character);
            continue;
        }
        if character == '[' {
            skip_brackets(&mut chars);
            continue;
        }
        if character.is_alphabetic() || matches!(character, '_' | '\\') {
            while chars.peek().is_some_and(|(_, next)| next.is_alphanumeric() || matches!(*next, '_' | '.' | '\\' | '$')) {
                chars.next();
            }
            let Some(&(end, '(')) = chars.peek() else {
                continue;
            };
            if expression[..start].ends_with(['!', '.', '$']) {
                continue;
            }
            if let Some((prefix, name)) = rewrite(&expression[start..end]) {
                output.push_str(&expression[copied..start]);
                output.push_str(prefix);
                output.push_str(name);
                copied = end;
            }
        }
    }
    if copied == 0 {
        return Cow::Borrowed(expression);
    }
    output.push_str(&expression[copied..]);
    Cow::Owned(output)
}

fn skip_quoted(chars: &mut Peekable<CharIndices<'_>>, quote: char) {
    while let Some((_, character)) = chars.next() {
        if character != quote {
            continue;
        }
        if chars.peek().is_some_and(|(_, next)| *next == quote) {
            chars.next();
        } else {
            break;
        }
    }
}

fn skip_brackets(chars: &mut Peekable<CharIndices<'_>>) {
    let mut level = 1;
    while let Some((_, character)) = chars.next() {
        match character {
            '\'' => {
                chars.next();
            }
            '[' => level += 1,
            ']' => {
                level -= 1;
                if level == 0 {
                    break;
                }
            }
            _ => {}
        }
    }
}
