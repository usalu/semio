//! 🔍️ Implements a bounded case-insensitive substring search with Excel wildcard syntax.

use super::super::{criteria::{tokens, Token}, Calc, Eval, Fail, VALUE};

pub(super) fn search(calc: &Calc<'_>, needle: &str, input: &str, start: usize) -> Eval<usize> {
    let count = input.chars().count();
    if start >= count && !(count == 0 && start == 0 && needle.is_empty()) {
        return Err(VALUE);
    }
    let source = &input[super::byte_offset(input, start)..];
    if needle.is_empty() {
        return Ok(start + 1);
    }
    calc.spend((needle.len() + source.len()).div_ceil(32))?;
    if needle.is_ascii() && source.is_ascii() && !needle.contains(['?', '*', '~']) {
        return source.to_ascii_lowercase().find(&needle.to_ascii_lowercase()).map(|index| start + index + 1).ok_or(VALUE);
    }
    let pattern = tokens(needle);
    let source: Vec<char> = source.chars().collect();
    let mut limit = 1_000_000_usize;
    let mut next = 0;
    let mut first = None;
    for part in pattern.split(|token| matches!(token, Token::Many)) {
        if part.is_empty() {
            first.get_or_insert(0);
            continue;
        }
        let Some(last) = source.len().checked_sub(part.len()) else { return Err(VALUE) };
        let mut matched = None;
        for offset in next..=last {
            let mut same = true;
            for (token, source) in part.iter().zip(&source[offset..]) {
                limit = limit.checked_sub(1_usize).ok_or(Fail::Unsupported)?;
                calc.spend(1)?;
                match token {
                    Token::One => {}
                    Token::Literal(target) if target.to_lowercase().eq(source.to_lowercase()) => {}
                    _ => { same = false; break; }
                }
            }
            if same {
                matched = Some(offset);
                break;
            }
        }
        let offset = matched.ok_or(VALUE)?;
        first.get_or_insert(offset);
        next = offset + part.len();
    }
    Ok(start + first.unwrap_or(0) + 1)
}
