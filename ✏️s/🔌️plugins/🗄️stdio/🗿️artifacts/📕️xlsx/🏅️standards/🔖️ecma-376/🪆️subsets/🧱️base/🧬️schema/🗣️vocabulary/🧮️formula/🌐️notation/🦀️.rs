//! 🌐️ Locale-specific worksheet formula notation without altering workbook parsing.

use std::{collections::HashMap, sync::LazyLock};

struct Names { to_local: HashMap<String, String>, to_canonical: HashMap<String, String>, errors: Vec<(String, String)> }

static GERMAN_NAMES: LazyLock<Names> = LazyLock::new(|| {
    let mut names = Names { to_local: HashMap::new(), to_canonical: HashMap::new(), errors: Vec::new() };
    for line in include_str!("🔣️names.tsv").lines() {
        let mut fields = line.split('\t');
        let (kind, canonical, local) = (fields.next().unwrap(), fields.next().unwrap(), fields.next().unwrap());
        match kind {
            "F" => { names.to_local.insert(canonical.into(), local.into()); names.to_canonical.insert(local.into(), canonical.into()); }
            "E" => names.errors.push((local.into(), canonical.into())),
            _ => unreachable!("invalid formula notation table"),
        }
    }
    names
});

#[derive(Clone, Copy)]
enum FormulaReason { Unexpected, TextOpen, BracketOpen, UnknownError, ValueExpected }
type FormulaRefusal = ();

const ERRORS: [&str; 9] = ["#CALC!", "#DIV/0!", "#N/A", "#NAME?", "#NULL!", "#NUM!", "#REF!", "#SPILL!", "#VALUE!"];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Notation {
    Canonical,
    German,
}

impl Notation {
    fn decimal(self) -> char {
        if self == Self::German { ',' } else { '.' }
    }

    fn separator(self) -> char {
        if self == Self::German { ';' } else { ',' }
    }

    fn column(self, symbol: char) -> bool {
        match self {
            Self::German => matches!(symbol, '.' | '\\'),
            Self::Canonical => symbol == ',',
        }
    }

    fn column_symbol(self) -> char {
        if self == Self::German { '.' } else { ',' }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Space,
    Literal,
    Reference,
    Function,
    Operator,
    Sign,
    Postfix,
    Colon,
    Open,
    Close,
    BraceOpen,
    BraceClose,
    Separator,
    Column,
    Row,
}

struct Token {
    kind: Kind,
    text: String,
}

struct Lexer {
    chars: Vec<char>,
    from: Notation,
    to: Notation,
}

fn refused(_: FormulaReason, _: usize) -> FormulaRefusal { () }

impl Lexer {
    fn slice(&self, start: usize, end: usize) -> String {
        self.chars[start..end].iter().collect()
    }

    fn word_end(&self, mut at: usize, braces: usize) -> usize {
        while self.chars.get(at).is_some_and(|c| c.is_alphanumeric() || matches!(c, '_' | '.' | '$' | '?') || (*c == '\\' && braces == 0)) {
            at += 1;
        }
        at
    }

    fn quoted_end(&self, start: usize, quote: char) -> Result<usize, FormulaRefusal> {
        let mut at = start + 1;
        while let Some(&symbol) = self.chars.get(at) {
            if symbol == quote {
                if self.chars.get(at + 1) != Some(&quote) {
                    return Ok(at + 1);
                }
                at += 1;
            }
            at += 1;
        }
        Err(refused(FormulaReason::TextOpen, start))
    }

    fn bracket_end(&self, start: usize) -> Result<usize, FormulaRefusal> {
        let mut depth = 0usize;
        let mut at = start;
        while let Some(&symbol) = self.chars.get(at) {
            match symbol {
                '\'' => at += 1,
                '[' => depth += 1,
                ']' => {
                    depth -= 1;
                    if depth == 0 {
                        return Ok(at + 1);
                    }
                }
                _ => {}
            }
            at += 1;
        }
        Err(refused(FormulaReason::BracketOpen, start))
    }

    /// 🔖️ The end of a sheet qualifier starting at `at`, including its `!`.
    fn qualifier_end(&self, at: usize, braces: usize) -> Result<Option<usize>, FormulaRefusal> {
        let bang = |end: usize| (self.chars.get(end) == Some(&'!')).then_some(end + 1);
        Ok(match self.chars[at] {
            '\'' => {
                let end = self.quoted_end(at, '\'')?;
                Some(bang(end).ok_or(refused(FormulaReason::Unexpected, end))?)
            }
            '[' => bang(self.word_end(self.bracket_end(at)?, braces)),
            _ => {
                let end = self.word_end(at, braces);
                if end == at {
                    None
                } else if self.chars.get(end) == Some(&':') {
                    bang(self.word_end(end + 1, braces))
                } else {
                    bang(end)
                }
            }
        })
    }

    fn error_at(&self, at: usize) -> Option<(usize, String)> {
        let rest: String = self.chars[at..].iter().take(12).collect::<String>().to_uppercase();
        let localized = GERMAN_NAMES.errors.iter().filter(|_| self.from == Notation::German).map(|(local, canonical)| (local.as_str(), canonical.as_str()));
        let (spelled, canonical) = localized.chain(ERRORS.iter().map(|error| (*error, *error))).find(|(spelled, _)| rest.starts_with(spelled))?;
        let written = if self.to == Notation::German { GERMAN_NAMES.errors.iter().find(|(_, known)| known == canonical).map_or(canonical, |(local, _)| local.as_str()) } else { canonical };
        Some((at + spelled.chars().count(), written.to_string()))
    }

    fn function_name(&self, word: &str) -> String {
        if self.from == self.to {
            return word.to_string();
        }
        let map = if self.from == Notation::German { &GERMAN_NAMES.to_canonical } else { &GERMAN_NAMES.to_local };
        map.get(&word.to_uppercase()).cloned().unwrap_or_else(|| word.to_string())
    }

    fn boolean(&self, word: &str) -> Option<String> {
        let is = |name: &str| word.to_uppercase() == name;
        let value = if is("TRUE") || (self.from == Notation::German && is("WAHR")) {
            true
        } else if is("FALSE") || (self.from == Notation::German && is("FALSCH")) {
            false
        } else {
            return None;
        };
        if self.from == self.to {
            return Some(word.to_string());
        }
        let spelled = match (value, self.to) {
            (true, Notation::German) => "WAHR",
            (false, Notation::German) => "FALSCH",
            (true, Notation::Canonical) => "TRUE",
            (false, Notation::Canonical) => "FALSE",
        };
        Some(spelled.to_string())
    }

    fn number_end(&self, mut at: usize) -> usize {
        let digits = |mut at: usize| {
            while self.chars.get(at).is_some_and(char::is_ascii_digit) {
                at += 1;
            }
            at
        };
        at = digits(at);
        if self.chars.get(at) == Some(&self.from.decimal()) {
            at = digits(at + 1);
        }
        if matches!(self.chars.get(at), Some('e' | 'E')) {
            let exponent = at + 1 + usize::from(matches!(self.chars.get(at + 1), Some('+' | '-')));
            if self.chars.get(exponent).is_some_and(char::is_ascii_digit) {
                at = digits(exponent);
            }
        }
        at
    }

    fn tokens(&self) -> Result<Vec<Token>, FormulaRefusal> {
        let mut tokens: Vec<Token> = Vec::new();
        let mut at = 0;
        let mut braces = 0usize;
        while at < self.chars.len() {
            let c = self.chars[at];
            let next_is_digit = self.chars.get(at + 1).is_some_and(char::is_ascii_digit);
            let (kind, end, text) = if c.is_whitespace() {
                (Kind::Space, at + 1, c.to_string())
            } else if c == '"' {
                let end = self.quoted_end(at, '"')?;
                (Kind::Literal, end, self.slice(at, end))
            } else if let Some(operand) = self.qualifier_end(at, braces)? {
                let error = self.error_at(operand);
                let end = error.as_ref().map_or_else(|| self.word_end(operand, braces), |(end, _)| *end);
                if end == operand {
                    return Err(refused(FormulaReason::ValueExpected, operand));
                }
                let text = error.map_or_else(|| self.slice(at, end), |(_, value)| format!("{}{value}", self.slice(at, operand)));
                (Kind::Reference, end, text)
            } else if c == '[' {
                let end = self.bracket_end(at)?;
                (Kind::Reference, end, self.slice(at, end))
            } else if c.is_ascii_digit() || (c == self.from.decimal() && next_is_digit) {
                let end = self.number_end(at);
                if self.chars.get(end).is_some_and(|next| next.is_alphabetic() || *next == '_') {
                    return Err(refused(FormulaReason::Unexpected, end));
                }
                let number = self.slice(at, end).replace(self.from.decimal(), &self.to.decimal().to_string());
                (Kind::Literal, end, number)
            } else if c == '#' {
                let spill = tokens.last().is_some_and(|token| token.kind == Kind::Reference);
                match self.error_at(at) {
                    Some((end, written)) => (Kind::Literal, end, written),
                    None if spill => (Kind::Postfix, at + 1, "#".into()),
                    None => return Err(refused(FormulaReason::UnknownError, at)),
                }
            } else if c.is_alphabetic() || matches!(c, '_' | '$') || (c == '\\' && braces == 0) {
                let end = self.word_end(at + 1, braces);
                let word = self.slice(at, end);
                let after = end + self.chars[end..].iter().take_while(|c| c.is_whitespace()).count();
                if self.chars.get(end) == Some(&'[') {
                    let end = self.bracket_end(end)?;
                    (Kind::Reference, end, self.slice(at, end))
                } else if self.chars.get(after) == Some(&'(') {
                    (Kind::Function, end, self.function_name(&word))
                } else if let Some(written) = self.boolean(&word) {
                    (Kind::Literal, end, written)
                } else {
                    (Kind::Reference, end, word)
                }
            } else if braces > 0 && self.from.column(c) {
                (Kind::Column, at + 1, self.to.column_symbol().to_string())
            } else if braces > 0 && c == ';' {
                (Kind::Row, at + 1, ";".into())
            } else if c == self.from.separator() {
                (Kind::Separator, at + 1, self.to.separator().to_string())
            } else {
                let two = self.slice(at, (at + 2).min(self.chars.len()));
                if matches!(two.as_str(), "<>" | "<=" | ">=") {
                    (Kind::Operator, at + 2, two)
                } else {
                    let kind = match c {
                        '+' | '-' => Kind::Sign,
                        '*' | '/' | '^' | '&' | '=' | '<' | '>' => Kind::Operator,
                        '%' => Kind::Postfix,
                        ':' => Kind::Colon,
                        '@' => Kind::Sign,
                        '(' => Kind::Open,
                        ')' => Kind::Close,
                        '{' => Kind::BraceOpen,
                        '}' => Kind::BraceClose,
                        _ => return Err(refused(FormulaReason::Unexpected, at)),
                    };
                    (kind, at + 1, c.to_string())
                }
            };
            match kind {
                Kind::BraceOpen => braces += 1,
                Kind::BraceClose => braces = braces.saturating_sub(1),
                _ => {}
            }
            tokens.push(Token { kind, text });
            at = end;
        }
        Ok(tokens)
    }
}


fn translate(body: &str, from: Notation, to: Notation) -> Option<String> {
    if body.len() > 32_768 || body.chars().take(8_193).count() > 8_192 { return None; }
    let lexer = Lexer { chars: body.chars().collect(), from, to };
    Some(lexer.tokens().ok()?.into_iter().map(|token| token.text).collect())
}

/// 📥️ Converts German formula notation into invariant worksheet notation.
pub fn formula_from_german(body: &str) -> Option<String> { translate(body, Notation::German, Notation::Canonical) }

/// 📤️ Converts invariant worksheet notation into German formula notation.
pub fn formula_to_german(body: &str) -> Option<String> { translate(body, Notation::Canonical, Notation::German) }
