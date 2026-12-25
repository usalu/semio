//! 🧮️ The formula text of a calculated question: numbers, "texts", `{questionId}` references, `+ - * /`, `&` to join and
//! parentheses. It reads into and writes from the playbook expression tree; the TypeScript twin `🟦️.ts` runs the same fixtures.

use crate::playbook::PlaybookExpr;
use semio_framework_value::{DslValue, Number};

/// 📏️ Characters one formula may have.
pub const FORMULA_MAX_CHARS: usize = 512;
/// 🪆️ Parentheses and signs one formula may nest.
pub const FORMULA_MAX_DEPTH: usize = 32;

struct Parser<'a> {
    text: &'a str,
    at: usize,
}

/// ♻️ Releases a parsed subtree that is not kept.
fn discard(expr: PlaybookExpr) {
    crate::playbook::retire_playbook_expr(expr);
}

fn number(value: f64) -> DslValue {
    if value.fract() == 0.0 && value.abs() < 9.0e15 { DslValue::Number(Number::Int(value as i64)) } else { DslValue::float(value) }
}

impl Parser<'_> {
    fn peek(&mut self) -> Option<char> {
        let rest = &self.text[self.at..];
        self.at += rest.len() - rest.trim_start().len();
        self.text[self.at..].chars().next()
    }

    fn eat(&mut self, symbol: char) -> bool {
        let found = self.peek() == Some(symbol);
        if found { self.at += symbol.len_utf8(); }
        found
    }

    fn joined(&mut self, depth: usize) -> Option<PlaybookExpr> {
        let mut items = vec![self.sum(depth)?];
        while self.eat('&') {
            match self.sum(depth) {
                Some(item) => items.push(item),
                None => {
                    items.into_iter().for_each(discard);
                    return None;
                }
            }
        }
        if items.len() == 1 { items.pop() } else { Some(PlaybookExpr::Concat { items }) }
    }

    fn sum(&mut self, depth: usize) -> Option<PlaybookExpr> {
        let mut left = self.product(depth)?;
        loop {
            let subtract = if self.eat('+') { false } else if self.eat('-') { true } else { return Some(left) };
            let Some(right) = self.product(depth) else {
                discard(left);
                return None;
            };
            let (first, second) = (Box::new(left), Box::new(right));
            left = if subtract { PlaybookExpr::Subtract { left: first, right: second } } else { PlaybookExpr::Add { left: first, right: second } };
        }
    }

    fn product(&mut self, depth: usize) -> Option<PlaybookExpr> {
        let mut left = self.factor(depth)?;
        loop {
            let divide = if self.eat('*') { false } else if self.eat('/') { true } else { return Some(left) };
            let Some(right) = self.factor(depth) else {
                discard(left);
                return None;
            };
            let (first, second) = (Box::new(left), Box::new(right));
            left = if divide { PlaybookExpr::Divide { left: first, right: second } } else { PlaybookExpr::Multiply { left: first, right: second } };
        }
    }

    fn factor(&mut self, depth: usize) -> Option<PlaybookExpr> {
        if depth > FORMULA_MAX_DEPTH { return None; }
        match self.peek()? {
            '(' => {
                self.at += 1;
                let inner = self.joined(depth + 1)?;
                if self.eat(')') { return Some(inner); }
                discard(inner);
                None
            }
            '-' => {
                self.at += 1;
                if self.peek().is_some_and(|next| next.is_ascii_digit()) { return self.number(true); }
                let operand = self.factor(depth + 1)?;
                Some(PlaybookExpr::Subtract { left: Box::new(PlaybookExpr::Const { value: number(0.0) }), right: Box::new(operand) })
            }
            '{' => {
                let rest = &self.text[self.at + 1..];
                let end = rest.find(['{', '}']).filter(|end| rest[*end..].starts_with('}'))?;
                let name = rest[..end].trim();
                if name.is_empty() { return None; }
                self.at += end + 2;
                Some(PlaybookExpr::Var { name: name.to_string() })
            }
            '"' => self.quoted(),
            next if next.is_ascii_digit() => self.number(false),
            _ => None,
        }
    }

    fn quoted(&mut self) -> Option<PlaybookExpr> {
        let mut value = String::new();
        let mut escaped = false;
        for (offset, character) in self.text[self.at + 1..].char_indices() {
            if escaped {
                value.push(character);
                escaped = false;
            } else if character == '\\' {
                escaped = true;
            } else if character == '"' {
                self.at += offset + 2;
                return Some(PlaybookExpr::Const { value: DslValue::String(value) });
            } else {
                value.push(character);
            }
        }
        None
    }

    fn number(&mut self, negative: bool) -> Option<PlaybookExpr> {
        let rest = &self.text[self.at..];
        let end = rest.find(|character: char| !character.is_ascii_digit() && character != '.').unwrap_or(rest.len());
        let digits = &rest[..end];
        if digits.ends_with('.') || digits.matches('.').count() > 1 { return None; }
        let value: f64 = digits.parse().ok().filter(|value: &f64| value.is_finite())?;
        self.at += end;
        Some(PlaybookExpr::Const { value: number(if negative { -value } else { value }) })
    }
}

/// 📖️ The expression `text` writes, or `None` when it is no formula.
pub fn parse(text: &str) -> Option<PlaybookExpr> {
    if text.chars().count() > FORMULA_MAX_CHARS { return None; }
    let mut parser = Parser { text, at: 0 };
    let expr = parser.joined(0)?;
    if parser.peek().is_none() { return Some(expr); }
    discard(expr);
    None
}

fn precedence(expr: &PlaybookExpr) -> u8 {
    match expr {
        PlaybookExpr::Concat { .. } => 1,
        PlaybookExpr::Add { .. } | PlaybookExpr::Subtract { .. } => 2,
        PlaybookExpr::Multiply { .. } | PlaybookExpr::Divide { .. } => 3,
        _ => 4,
    }
}

fn wrapped(expr: &PlaybookExpr, minimum: u8) -> Option<String> {
    let text = format(expr)?;
    Some(if precedence(expr) < minimum { format!("({text})") } else { text })
}

/// ✍️ The formula that reads back as `expr`; `None` for an expression no formula writes.
pub fn format(expr: &PlaybookExpr) -> Option<String> {
    let binary = |left: &PlaybookExpr, symbol: char, right: &PlaybookExpr| {
        let level = precedence(expr);
        Some(format!("{} {symbol} {}", wrapped(left, level)?, wrapped(right, level + 1)?))
    };
    match expr {
        PlaybookExpr::Const { value: DslValue::String(text) } => Some(format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))),
        PlaybookExpr::Const { value: value @ DslValue::Number(_) } => value.as_f64().map(|number| number.to_string()),
        PlaybookExpr::Var { name } => Some(format!("{{{name}}}")),
        PlaybookExpr::Add { left, right } => binary(left, '+', right),
        PlaybookExpr::Subtract { left, right } => binary(left, '-', right),
        PlaybookExpr::Multiply { left, right } => binary(left, '*', right),
        PlaybookExpr::Divide { left, right } => binary(left, '/', right),
        PlaybookExpr::Concat { items } => Some(items.iter().map(|item| wrapped(item, 2)).collect::<Option<Vec<_>>>()?.join(" & ")),
        _ => None,
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
