//! 🔎 Evaluates a bounded ASCII subset of worksheet regular expressions.

use super::{Calc, Eval, Expr, Val, VALUE, MAX_TEXT};
use super::super::{Fail, NA};

#[derive(Clone, Copy)]
enum Quantifier { One, Optional, Star, Plus }
#[derive(Clone, Copy)]
struct Token { mask: u128, quantifier: Quantifier }
struct Pattern { tokens: Vec<Token>, start: bool, end: bool }

fn bit(byte: u8) -> u128 { 1u128 << byte }
fn fold(mask: u128) -> u128 {
    let mut result = mask;
    for c in b'a'..=b'z' { if mask & (bit(c) | bit(c - 32)) != 0 { result |= bit(c) | bit(c - 32); } }
    result
}
fn escape(byte: u8) -> Option<u128> {
    Some(match byte {
        b'd' => (b'0'..=b'9').fold(0, |mask, c| mask | bit(c)),
        b'w' => (b'0'..=b'9').chain(b'A'..=b'Z').chain(b'a'..=b'z').fold(bit(b'_'), |mask, c| mask | bit(c)),
        b's' => [b' ', b'\t', b'\r', b'\n', 11, 12].into_iter().fold(0, |mask, c| mask | bit(c)),
        b'.' | b'[' | b']' | b'(' | b')' | b'{' | b'}' | b'*' | b'+' | b'?' | b'|' | b'^' | b'$' | b'\\' | b'-' => bit(byte),
        _ => return None,
    })
}
fn parse(pattern: &str, insensitive: bool) -> Option<Pattern> {
    if !pattern.is_ascii() || pattern.len() > 256 { return None; }
    let bytes = pattern.as_bytes(); let mut i = 0; let mut tokens: Vec<Token> = Vec::new();
    let start = bytes.first() == Some(&b'^'); if start { i += 1; }
    let mut end = false;
    while i < bytes.len() {
        let c = bytes[i]; i += 1;
        if c == b'$' && i == bytes.len() { end = true; break; }
        let mask = match c {
            b'.' => u128::MAX & !bit(b'\n'),
            b'\\' => { let value = escape(*bytes.get(i)?)?; i += 1; value },
            b'[' => {
                let mut mask = 0u128; let negated = bytes.get(i) == Some(&b'^'); if negated { i += 1; }
                let mut count = 0;
                while *bytes.get(i)? != b']' {
                    let first = *bytes.get(i)?; if matches!(first, b'\\' | b'[' | b'-') { return None; } i += 1;
                    if bytes.get(i) == Some(&b'-') && bytes.get(i + 1).is_some_and(|&last| last != b']') {
                        let last = *bytes.get(i + 1)?; if last < first || matches!(last, b'\\' | b'[') { return None; }
                        for value in first..=last { mask |= bit(value); } i += 2;
                    } else { mask |= bit(first); }
                    count += 1;
                }
                i += 1; if count == 0 { return None; }
                if insensitive { mask = fold(mask); }
                if negated { !mask } else { mask }
            }
            b'^' | b'$' | b'(' | b')' | b'{' | b'}' | b'|' | b'*' | b'+' | b'?' | b']' => return None,
            _ => bit(c),
        };
        let mask = if insensitive && c != b'[' { fold(mask) } else { mask };
        let mut repeat = 1usize;
        let quantifier = match bytes.get(i).copied() {
            Some(b'?') => { i += 1; Quantifier::Optional },
            Some(b'*') => { i += 1; Quantifier::Star },
            Some(b'+') => { i += 1; Quantifier::Plus },
            Some(b'{') => {
                i += 1; let begin = i; let mut count = 0usize;
                while let Some(&v) = bytes.get(i) { if !v.is_ascii_digit() { break; } count = count.checked_mul(10)?.checked_add((v-b'0') as usize)?; i += 1; }
                if i == begin || bytes.get(i) != Some(&b'}') || count > 32 { return None; }
                i += 1; repeat = count; Quantifier::One
            }
            _ => Quantifier::One,
        };
        if tokens.len().checked_add(repeat)? > 128 { return None; }
        for _ in 0..repeat { tokens.push(Token { mask, quantifier }); }
    }
    Some(Pattern { tokens, start, end })
}
struct Matcher { pattern: Pattern, input: Vec<u8>, grid: Vec<bool>, stride: usize }
impl Matcher {
    fn new(calc: &Calc<'_>, pattern: Pattern, input: &str) -> Eval<Self> {
        if !input.is_ascii() || input.len() > 8192 { return Err(Fail::Unsupported); }
        let stride = input.len() + 1;
        let cells = (pattern.tokens.len() + 1).checked_mul(stride).ok_or(Fail::Unsupported)?;
        if cells > 1_000_000 { return Err(Fail::Unsupported); }
        calc.spend(cells.saturating_mul(4) + input.len() + pattern.tokens.len())?;
        Ok(Self::build(pattern, input, stride, cells))
    }
    fn build(pattern: Pattern, input: &str, stride: usize, cells: usize) -> Self {
        let input = input.as_bytes().to_vec(); let mut grid = vec![false; cells]; let n = input.len();
        for p in 0..=n { grid[pattern.tokens.len()*stride+p] = !pattern.end || p == n || p + 1 == n && input[p] == b'\n'; }
        for i in (0..pattern.tokens.len()).rev() {
            let token = pattern.tokens[i];
            for p in (0..=n).rev() {
                let hit = p < n && token.mask & bit(input[p]) != 0;
                let next = hit && grid[(i+1)*stride+p+1];
                let more = hit && grid[i*stride+p+1];
                grid[i*stride+p] = match token.quantifier {
                    Quantifier::One => next,
                    Quantifier::Optional => grid[(i+1)*stride+p] || next,
                    Quantifier::Star => grid[(i+1)*stride+p] || more,
                    Quantifier::Plus => next || more,
                };
            }
        }
        Self { pattern, input, grid, stride }
    }
    fn find(&self, from: usize) -> Option<(usize, usize)> {
        let n = self.input.len();
        let start = (from..=n).find(|&p| (!self.pattern.start || p == 0) && self.grid[p])?;
        let mut p = start;
        for (i, token) in self.pattern.tokens.iter().enumerate() {
            let hit = |p: usize| p < n && token.mask & bit(self.input[p]) != 0;
            match token.quantifier {
                Quantifier::One => p += 1,
                Quantifier::Optional => if hit(p) && self.grid[(i+1)*self.stride+p+1] { p += 1; },
                Quantifier::Star => while hit(p) && self.grid[i*self.stride+p+1] { p += 1; },
                Quantifier::Plus => {
                    p += 1;
                    while hit(p) && (self.grid[(i+1)*self.stride+p+1] || self.grid[i*self.stride+p+1]) { p += 1; }
                }
            }
        }
        Some((start,p))
    }
}

/// 🔬 Evaluates the scalar, ASCII-safe PCRE subset of the worksheet regex functions.
pub(super) fn function(calc: &Calc<'_>, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
    let (minimum, maximum, option) = match name { "REGEXTEST" => (2,3,2), "REGEXEXTRACT" => (2,4,3), "REGEXREPLACE" => (3,5,4), _ => return Err(Fail::Unsupported) };
    if !(minimum..=maximum).contains(&arguments.len()) { return Err(VALUE); }
    let input = calc.argument(home, arguments, 0)?.text();
    let pattern = calc.argument(home, arguments, 1)?.text();
    let optional = |index: usize, default: f64| -> Eval<f64> { if arguments.get(index).and_then(Option::as_ref).is_none() { Ok(default) } else { calc.argument(home, arguments, index)?.number() } };
    let case = optional(option, 0.0)?;
    if case != 0.0 && case != 1.0 { return Err(Fail::Unsupported); }
    if name == "REGEXEXTRACT" && optional(2, 0.0)? != 0.0 { return Err(Fail::Unsupported); }
    let pattern = parse(&pattern, case == 1.0).ok_or(Fail::Unsupported)?;
    let matcher = Matcher::new(calc, pattern, &input)?;
    if name == "REGEXTEST" { return Ok(Val::Bool(matcher.find(0).is_some())); }
    if name == "REGEXEXTRACT" {
        let (start,end) = matcher.find(0).ok_or(NA)?;
        return Ok(Val::Text(input[start..end].to_owned()));
    }
    let replacement = calc.argument(home, arguments, 2)?.text();
    calc.spend(replacement.len())?;
    if (replacement.contains('$') || replacement.contains('\\')) || matcher.pattern.tokens.iter().all(|token| matches!(token.quantifier, Quantifier::Optional | Quantifier::Star)) { return Err(Fail::Unsupported); }
    let occurrence = optional(3, 0.0)?;
    if !occurrence.is_finite() || occurrence.fract() != 0.0 || occurrence.abs() > 8192.0 { return Err(Fail::Unsupported); }
    let mut matches = Vec::new(); let mut from = 0;
    while let Some((start,end)) = matcher.find(from) { if start == end { return Err(Fail::Unsupported); } matches.push((start,end)); from = end; if from >= input.len() { break; } }
    let selected = if occurrence == 0.0 { None } else if occurrence > 0.0 { Some(occurrence as isize - 1) } else { Some(matches.len() as isize + occurrence as isize) };
    let mut count = input.len(); let replacement_chars = replacement.chars().count(); let mut byte_count = input.len();
    for (index, &(start,end)) in matches.iter().enumerate() {
        if selected.is_none_or(|value| value == index as isize) {
            count = count.checked_sub(end - start).and_then(|n| n.checked_add(replacement_chars)).ok_or(VALUE)?;
            byte_count = byte_count.checked_sub(end - start).and_then(|n| n.checked_add(replacement.len())).ok_or(VALUE)?;
        }
    }
    if count > MAX_TEXT { return Err(VALUE); }
    calc.spend(byte_count)?;
    let mut output = String::with_capacity(byte_count); let mut prior = 0;
    for (index, (start,end)) in matches.into_iter().enumerate() {
        if selected.is_none_or(|value| value == index as isize) { output.push_str(&input[prior..start]); output.push_str(&replacement); prior = end; }
    }
    output.push_str(&input[prior..]);
    if count > MAX_TEXT { return Err(VALUE); }
    Ok(Val::Text(output))
}

#[cfg(test)]
mod tests {
    use super::{parse, Matcher};
    fn find(input: &str, pattern: &str, insensitive: bool) -> Option<(usize, usize)> {
        let pattern = parse(pattern, insensitive).unwrap();
        let stride = input.len() + 1; let cells = (pattern.tokens.len() + 1) * stride;
        Matcher::build(pattern, input, stride, cells).find(0)
    }
    #[test]
    fn greedy_and_anchored() {
        assert_eq!(find("item 123 and 55", "[0-9]+", false), Some((5, 8)));
        assert_eq!(find("aaa", "a+a", false), Some((0, 3)));
        assert_eq!(find("aaab", "a*b", false), Some((0, 4)));
        assert_eq!(find("alfalfa", "[0-9]", false), None);
        assert_eq!(find("ABC", "[^a]", true), Some((1, 2)));
        assert_eq!(find("(378) 555-4195", r"^\([0-9]{3}\) [0-9]{3}-[0-9]{4}$", false), Some((0, 14)));
        assert!(parse("(a+)", false).is_none());
        assert!(parse("a*?", false).is_none());
    }
}
