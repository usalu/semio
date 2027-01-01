//! 🔪️ Splits text into lexemes; total on every input, so highlighting also works on unfinished text.
use crate::parser::{Code, SyntaxError};

/// 📏️ Longest text in bytes.
pub const MAXIMUM_BYTES: usize = 4096;
/// 🎟️ Most tokens of one expression.
pub const MAXIMUM_TOKENS: usize = 512;

/// 🔑️ Words that are not names unless quoted, in any case.
pub(crate) const KEYWORDS: [&str; 7] = ["and", "or", "not", "in", "true", "false", "null"];

const SYMBOLS: [&str; 17] = ["!=", "<=", ">=", "=", "<", ">", "+", "-", "*", "/", "%", "(", ")", "[", "]", ",", "."];

/// 🧱️ The lexical class of a lexeme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Class {
    Number,
    Text,
    Word,
    Quoted,
    Parameter,
    Symbol(&'static str),
    Unknown,
}

/// 🧷️ A lexeme with its byte span and, when malformed, the reason.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Lexeme {
    pub class: Class,
    pub start: usize,
    pub end: usize,
    pub defect: Option<SyntaxError>,
}

/// 🪪️ Whether a name needs no backticks after `.` or `$`.
pub(crate) fn plain(name: &str) -> bool {
    name.starts_with(|first: char| first.is_ascii_alphabetic() || first == '_') && name.bytes().all(word_byte)
}

/// 🔐️ Whether a word is reserved.
pub(crate) fn keyword(word: &str) -> bool {
    KEYWORDS.iter().any(|keyword| keyword.eq_ignore_ascii_case(word))
}

fn word_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

fn run(bytes: &[u8], mut at: usize, holds: impl Fn(u8) -> bool) -> usize {
    while bytes.get(at).is_some_and(|byte| holds(*byte)) {
        at += 1;
    }
    at
}

/// 🧵️ The end of a quoted run and its first defect.
fn quoted(text: &str, start: usize) -> (usize, Option<SyntaxError>) {
    let bytes = text.as_bytes();
    let quote = bytes[start];
    let mut defect = None;
    let mut at = start + 1;
    while at < bytes.len() {
        if bytes[at] == b'\\' && quote != b'`' {
            let next = text[at + 1..].chars().next();
            if !matches!(next, Some('\\' | '\'' | '"' | 'n' | 'r' | 't')) && next.is_some() {
                defect = defect.or(Some(SyntaxError { code: Code::UnknownEscape, start: at, end: at + 1 + next.map_or(0, char::len_utf8) }));
            }
            at += 1 + next.map_or(0, char::len_utf8);
        } else if bytes[at] == quote {
            if quote == b'`' && bytes.get(at + 1) == Some(&b'`') {
                at += 2;
                continue;
            }
            let empty = (quote == b'`' && at == start + 1).then_some(SyntaxError { code: Code::EmptyName, start, end: at + 1 });
            return (at + 1, defect.or(empty));
        } else {
            at += 1;
        }
    }
    let code = if quote == b'`' { Code::UnterminatedName } else { Code::UnterminatedText };
    (bytes.len(), Some(SyntaxError { code, start, end: bytes.len() }))
}

fn number(text: &str, start: usize) -> (usize, Option<SyntaxError>) {
    let bytes = text.as_bytes();
    let digit = |at: usize| bytes.get(at).is_some_and(u8::is_ascii_digit);
    let digits = |at: usize| run(bytes, at, |byte| byte.is_ascii_digit());
    let mut end = digits(start);
    if bytes.get(end) == Some(&b'.') && digit(end + 1) {
        end = digits(end + 1);
    }
    if matches!(bytes.get(end), Some(b'e' | b'E')) {
        let exponent = end + 1 + usize::from(matches!(bytes.get(end + 1), Some(b'+' | b'-')));
        if digit(exponent) {
            end = digits(exponent);
        }
    }
    let tail = run(bytes, end, |byte| word_byte(byte) || byte == b'.');
    let token = &text[start..end];
    let finite = tail == end && (token.bytes().all(|byte| byte.is_ascii_digit()) || token.parse::<f64>().is_ok_and(f64::is_finite));
    (tail, (!finite).then_some(SyntaxError { code: Code::InvalidNumber, start, end: tail }))
}

/// ⏭️ The first lexeme at or after `from`.
pub(crate) fn next(text: &str, from: usize) -> Option<Lexeme> {
    let bytes = text.as_bytes();
    let start = run(bytes, from, |byte| matches!(byte, b' ' | b'\t' | b'\r' | b'\n'));
    let first = *bytes.get(start)?;
    let word = |at: usize| run(bytes, at, word_byte);
    let (class, end, defect) = match first {
        b'0'..=b'9' => {
            let (end, defect) = number(text, start);
            (Class::Number, end, defect)
        }
        b'\'' | b'"' | b'`' => {
            let (end, defect) = quoted(text, start);
            (if first == b'`' { Class::Quoted } else { Class::Text }, end, defect)
        }
        b'$' if bytes.get(start + 1) == Some(&b'`') => {
            let (end, defect) = quoted(text, start + 1);
            (Class::Parameter, end, defect)
        }
        b'$' => {
            let named = bytes.get(start + 1).is_some_and(|byte| byte.is_ascii_alphabetic() || *byte == b'_');
            let end = if named { word(start + 1) } else { start + 1 };
            (Class::Parameter, end, (!named).then_some(SyntaxError { code: Code::EmptyName, start, end }))
        }
        _ if first.is_ascii_alphabetic() || first == b'_' => (Class::Word, word(start), None),
        _ => match SYMBOLS.iter().find(|symbol| bytes[start..].starts_with(symbol.as_bytes())) {
            Some(symbol) => (Class::Symbol(symbol), start + symbol.len(), None),
            None => {
                let end = start + text[start..].chars().next().map_or(1, char::len_utf8);
                (Class::Unknown, end, Some(SyntaxError { code: Code::UnexpectedCharacter, start, end }))
            }
        },
    };
    Some(Lexeme { class, start, end, defect })
}

/// 📚️ The lexemes of `text`, lazily.
pub(crate) fn lexemes(text: &str) -> impl Iterator<Item = Lexeme> + '_ {
    std::iter::successors(next(text, 0), move |last| next(text, last.end))
}

/// 🔓️ The name or text a lexeme stands for, also when its closing quote is missing.
pub(crate) fn content(lexeme: &str) -> String {
    let body = lexeme.strip_prefix('$').unwrap_or(lexeme);
    let Some(quote @ ('\'' | '"' | '`')) = body.chars().next() else { return body.to_string() };
    let mut found = String::new();
    let mut characters = body[1..].chars();
    while let Some(character) = characters.next() {
        if character == '\\' && quote != '`' {
            found.extend(characters.next().map(|escaped| match escaped {
                'n' => '\n',
                'r' => '\r',
                't' => '\t',
                other => other,
            }));
        } else if character == quote {
            if characters.next() != Some('`') {
                break;
            }
            found.push('`');
        } else {
            found.push(character);
        }
    }
    found
}

/// 🎨️ What a token is, for highlighting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenKind {
    Number,
    Text,
    Keyword,
    Operator,
    Punctuation,
    Variable,
    Property,
    Parameter,
    Function,
    Invalid,
}

/// 🖍️ A classified byte span.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TokenSpan {
    pub kind: TokenKind,
    pub start: usize,
    pub end: usize,
}

/// 🌈️ Classifies every token; text beyond a limit is one invalid span.
pub fn tokens(text: &str) -> Vec<TokenSpan> {
    let mut limit = text.len().min(MAXIMUM_BYTES);
    while !text.is_char_boundary(limit) {
        limit -= 1;
    }
    let mut found = Vec::new();
    let mut after_dot = false;
    let mut lexemes = lexemes(&text[..limit]).peekable();
    while let Some(lexeme) = lexemes.next() {
        if found.len() == MAXIMUM_TOKENS {
            found.push(TokenSpan { kind: TokenKind::Invalid, start: lexeme.start, end: text.len() });
            return found;
        }
        let name = if after_dot { TokenKind::Property } else { TokenKind::Variable };
        let kind = match lexeme.class {
            Class::Number if lexeme.defect.is_some() => TokenKind::Invalid,
            Class::Number => TokenKind::Number,
            Class::Text => TokenKind::Text,
            Class::Parameter => TokenKind::Parameter,
            Class::Quoted => name,
            Class::Word if !after_dot && keyword(&text[lexeme.start..lexeme.end]) => TokenKind::Keyword,
            Class::Word if !after_dot && lexemes.peek().is_some_and(|next| next.class == Class::Symbol("(")) => TokenKind::Function,
            Class::Word => name,
            Class::Symbol("(" | ")" | "[" | "]" | "," | ".") => TokenKind::Punctuation,
            Class::Symbol(_) => TokenKind::Operator,
            Class::Unknown => TokenKind::Invalid,
        };
        after_dot = lexeme.class == Class::Symbol(".");
        found.push(TokenSpan { kind, start: lexeme.start, end: lexeme.end });
    }
    if limit < text.len() {
        found.push(TokenSpan { kind: TokenKind::Invalid, start: limit, end: text.len() });
    }
    found
}
