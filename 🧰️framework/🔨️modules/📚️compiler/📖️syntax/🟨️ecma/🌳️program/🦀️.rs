//! 🌳️ First-party ECMAScript tokenizer and closed-syntax parser, a faithful port of `ecmaTokens`, `ecmaProgram` and their string and identifier decoders.
//! Offsets are `char` indices of the source instead of UTF-16 code units; they are only used to slice the source and to detect line breaks, so tokens, trees and verdicts are identical.
//! Unicode `ID_Start`/`ID_Continue` are approximated by `char::is_alphabetic` plus the common combining ranges; lone surrogate escapes decode to U+FFFD.
//! @see ../🟦️.ts
//! @see ../🧬️schema/🟦️.ts

use std::cell::Cell;

/// 🛑️ Cancellation probe hit while scanning.
struct Stop;

/// 🪙️ Lexical class of a token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind { Identifier, String, Number, Template, Regex, Punctuation, Invalid, Eof }

/// 🔣️ One source span.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span { pub text: String, pub start: usize, pub end: usize }

/// 🪙️ One token with its source range and template expressions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token { pub kind: Kind, pub text: String, pub start: usize, pub end: usize, pub expressions: Option<Vec<Span>> }

/// 🧶️ One binding pattern.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Pattern { pub start: usize, pub end: usize, pub names: Vec<String>, pub defaults: bool, pub destructured: bool, pub object_bindings: Option<Vec<(String, String)>> }

/// 🔗️ One imported binding.
#[derive(Debug, Clone, PartialEq)]
pub struct ImportBinding { pub local: String, pub imported: String, pub runtime: bool, pub module: String }

/// 🍃️ One object-literal property.
#[derive(Debug, Clone, PartialEq)]
pub struct Property { pub key: Option<Expr>, pub value: Expr, pub computed: Option<bool> }

/// 🌱️ One declared binding with its initializer.
#[derive(Debug, Clone, PartialEq)]
pub struct Declaration { pub pattern: Pattern, pub initializer: Expr }

/// 🔑️ A member property: a name or a computed expression.
#[derive(Debug, Clone, PartialEq)]
pub enum Prop { Name(String), Expr(Box<Expr>) }

/// 📦️ A function body: statements or one expression.
#[derive(Debug, Clone, PartialEq)]
pub enum Body { Block(Vec<Statement>), Expr(Box<Expr>) }

/// 🌿️ One expression node.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Expr {
    pub start: usize, pub end: usize, pub kind: String, pub is_async: Option<bool>, pub name: Option<String>, pub operator: Option<String>, pub value: Option<String>,
    pub object: Option<Box<Expr>>, pub property: Option<Prop>, pub optional: Option<bool>, pub callee: Option<Box<Expr>>, pub arguments: Option<Vec<Expr>>, pub elements: Option<Vec<Expr>>,
    pub properties: Option<Vec<Property>>, pub left: Option<Box<Expr>>, pub right: Option<Box<Expr>>, pub condition: Option<Box<Expr>>, pub when_true: Option<Box<Expr>>, pub when_false: Option<Box<Expr>>,
    pub parameters: Option<Vec<Pattern>>, pub body: Option<Body>, pub expressions: Option<Vec<Expr>>,
}

/// 🌳️ One statement node.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Statement {
    pub start: usize, pub end: usize, pub kind: String, pub is_async: Option<bool>, pub imports: Option<Vec<ImportBinding>>, pub name: Option<String>, pub base: Option<Expr>,
    pub parameters: Option<Vec<Pattern>>, pub body: Option<Vec<Statement>>, pub declarations: Option<Vec<Declaration>>, pub expression: Option<Expr>, pub then: Option<Box<Statement>>,
    pub otherwise: Option<Box<Statement>>, pub initializer: Option<Pattern>, pub iterable: Option<Expr>, pub statement: Option<Box<Statement>>,
}

fn is_space(c: char) -> bool { matches!(c, '\t'..='\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}') }

fn is_terminator(c: char) -> bool { matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}') }

fn id_start(c: char) -> bool { c == '$' || c == '_' || c.is_alphabetic() }

fn id_continue(c: char) -> bool {
    id_start(c) || c.is_ascii_digit() || (!c.is_ascii() && c.is_numeric()) || matches!(c, '\u{200c}' | '\u{200d}' | '\u{300}'..='\u{36f}' | '\u{483}'..='\u{487}' | '\u{591}'..='\u{5bd}' | '\u{1ab0}'..='\u{1aff}' | '\u{1dc0}'..='\u{1dff}' | '\u{20d0}'..='\u{20dc}' | '\u{fe00}'..='\u{fe0f}' | '\u{fe20}'..='\u{fe2f}' | '\u{203f}' | '\u{2040}')
}

fn slice(content: &[char], start: usize, end: usize) -> String {
    let end = end.min(content.len());
    if start >= end { String::new() } else { content[start..end].iter().collect() }
}

fn starts_with(content: &[char], at: usize, text: &str) -> bool {
    let mut index = at;
    for c in text.chars() { if content.get(index) != Some(&c) { return false; } index += 1; }
    true
}

fn unicode_escape(content: &[char], at: usize) -> Option<(u32, usize)> {
    if content.get(at) != Some(&'\\') || content.get(at + 1) != Some(&'u') { return None; }
    if content.get(at + 2) == Some(&'{') {
        let digits = content[at + 3..].iter().take_while(|c| c.is_ascii_hexdigit()).count();
        if !(1..=6).contains(&digits) || content.get(at + 3 + digits) != Some(&'}') { return None; }
        let value = u32::from_str_radix(&slice(content, at + 3, at + 3 + digits), 16).ok()?;
        return Some((value, digits + 4));
    }
    let hex = slice(content, at + 2, at + 6);
    (hex.chars().count() == 4 && hex.chars().all(|c| c.is_ascii_hexdigit())).then(|| (u32::from_str_radix(&hex, 16).unwrap_or(0), 6))
}

fn identifier_end(content: &[char], start: usize) -> usize {
    let (mut index, mut first) = (start, true);
    while index < content.len() {
        let (mut value, mut width) = (content[index], 1);
        if value == '\\' && content.get(index + 1) == Some(&'u') {
            let Some((point, escaped)) = unicode_escape(content, index) else { break };
            if point > 0x10ffff { break; }
            let Some(decoded) = char::from_u32(point) else { break };
            (value, width) = (decoded, escaped);
        }
        if !(if first { id_start(value) } else { id_continue(value) }) { break; }
        index += width;
        first = false;
    }
    index
}

/// 🧵️ Decodes a strict quoted literal without executing source; `None` for anything outside the strict grammar.
pub fn string_value(text: &str) -> Option<String> {
    let chars: Vec<char> = text.chars().collect();
    let quote = *chars.first()?;
    let limit = chars.len().checked_sub(1)?;
    if limit < 1 || !matches!(quote, '\'' | '"') || chars[limit] != quote { return None; }
    let mut value = String::new();
    let mut index = 1;
    while index < limit {
        let c = chars[index];
        if c == quote || c == '\n' || c == '\r' { return None; }
        if c != '\\' { value.push(c); index += 1; continue; }
        index += 1;
        let next = *chars.get(index)?;
        if index >= limit { return None; }
        if matches!(next, '\n' | '\u{2028}' | '\u{2029}') { index += 1; continue; }
        if next == '\r' { if chars.get(index + 1) == Some(&'\n') { index += 1; } index += 1; continue; }
        if next.is_ascii_digit() {
            if next != '0' || chars.get(index + 1).is_some_and(char::is_ascii_digit) { return None; }
            value.push('\0'); index += 1; continue;
        }
        let simple = match next { 'n' => Some('\n'), 'r' => Some('\r'), 't' => Some('\t'), 'b' => Some('\u{8}'), 'f' => Some('\u{c}'), 'v' => Some('\u{b}'), _ => None };
        if let Some(simple) = simple { value.push(simple); index += 1; continue; }
        if next == 'x' || next == 'u' {
            if next == 'u' && chars.get(index + 1) == Some(&'{') {
                let end = chars[index + 2..].iter().position(|c| *c == '}').map(|offset| index + 2 + offset)?;
                if end >= limit { return None; }
                let hex = slice(&chars, index + 2, end);
                if hex.is_empty() || hex.len() > 6 || !hex.chars().all(|c| c.is_ascii_hexdigit()) { return None; }
                let point = u32::from_str_radix(&hex, 16).ok()?;
                if point > 0x10ffff { return None; }
                value.push(char::from_u32(point).unwrap_or('\u{fffd}'));
                index = end + 1;
                continue;
            }
            let width = if next == 'x' { 2 } else { 4 };
            let hex = slice(&chars, index + 1, index + 1 + width);
            if index + width >= limit || hex.chars().count() != width || !hex.chars().all(|c| c.is_ascii_hexdigit()) { return None; }
            value.push(char::from_u32(u32::from_str_radix(&hex, 16).ok()?).unwrap_or('\u{fffd}'));
            index += width + 1;
            continue;
        }
        value.push(next);
        index += 1;
    }
    Some(value)
}

fn identifier_value(token: &Token) -> Option<String> {
    let chars: Vec<char> = token.text.chars().collect();
    if token.kind != Kind::Identifier || identifier_end(&chars, 0) != chars.len() || chars.is_empty() { return None; }
    let (mut value, mut index) = (String::new(), 0);
    while index < chars.len() {
        if chars[index] != '\\' { value.push(chars[index]); index += 1; continue; }
        let (point, width) = unicode_escape(&chars, index)?;
        value.push(char::from_u32(point)?);
        index += width;
    }
    Some(value)
}

struct Scan { tokens: Vec<Token>, index: usize, closed: bool, valid: bool }

struct Lexer<'a> { content: &'a [char], offset: usize, cancelled: &'a dyn Fn() -> bool }

struct State { tokens: Vec<Token>, parens: Vec<bool>, braces: Vec<bool>, regex_allowed: bool, closed_paren_regex: bool }

const OPERATORS: [&str; 32] = [">>>=", "**=", "===", "!==", "??=", "&&=", "||=", "<<=", ">>=", ">>>", "...", "=>", "?.", "??", "&&", "||", "<=", ">=", "==", "!=", "++", "--", "+=", "-=", "*=", "/=", "%=", "&=", "|=", "^=", "**", "<<"];

impl State {
    fn text_at(&self, from_end: usize) -> Option<&str> { self.tokens.len().checked_sub(from_end).map(|at| self.tokens[at].text.as_str()) }

    fn emit(&mut self, offset: usize, content: &[char], kind: Kind, start: usize, end: usize, expressions: Option<Vec<Span>>) {
        let text = slice(content, start, end);
        let previous = self.tokens.last().map(|token| token.text.clone());
        self.tokens.push(Token { kind, text: text.clone(), start: offset + start, end: offset + end, expressions });
        match kind {
            Kind::Identifier => self.regex_allowed = matches!(text.as_str(), "return" | "throw" | "case" | "yield" | "await" | "delete" | "void" | "typeof" | "new" | "in" | "instanceof" | "of" | "else" | "do"),
            Kind::Punctuation => self.punctuation(&text, previous.as_deref()),
            _ => self.regex_allowed = false,
        }
    }

    fn punctuation(&mut self, text: &str, previous: Option<&str>) {
        match text {
            "(" => {
                let length = self.tokens.len();
                let lower = length.saturating_sub(5);
                let preceding = &self.tokens[lower..length - 1];
                let function_at = preceding.iter().rposition(|token| token.text == "function");
                let head = function_at.map(|at| lower + at);
                let declaration = head.is_some_and(|head| {
                    let tail = &self.tokens[head + 1..length - 1];
                    let skip = if head >= 1 && self.tokens[head - 1].text == "async" { 2 } else { 1 };
                    let before = head.checked_sub(skip).map(|at| self.tokens[at].text.as_str());
                    tail.iter().filter(|token| token.text != "*").count() <= 1 && tail.iter().all(|token| token.text == "*" || token.kind == Kind::Identifier) && before.is_none_or(|word| matches!(word, ";" | "{" | "}" | "export" | "default"))
                });
                let control = matches!(previous.unwrap_or(""), "if" | "while" | "for" | "with" | "switch" | "catch");
                self.parens.push(control || previous == Some("await") && self.text_at(3) == Some("for") || declaration);
                self.regex_allowed = true;
            }
            ")" => { self.closed_paren_regex = self.parens.pop().unwrap_or(false); self.regex_allowed = self.closed_paren_regex; }
            "{" => {
                self.braces.push(previous.is_none() || previous == Some(")") && self.closed_paren_regex || matches!(previous, Some(";" | "else" | "try" | "finally" | "do")));
                self.regex_allowed = true;
            }
            "}" => self.regex_allowed = self.braces.pop().unwrap_or(false),
            _ => self.regex_allowed = !matches!(text, "]" | "." | "?." | "++" | "--"),
        }
    }
}

impl Lexer<'_> {
    fn tick(&self, index: usize) -> Result<(), Stop> { if index % 1024 == 0 && (self.cancelled)() { Err(Stop) } else { Ok(()) } }

    fn digits(&self, index: &mut usize, valid: &mut bool, accepts: fn(char) -> bool) -> Result<usize, Stop> {
        let (c, mut count) = (self.content, 0);
        while *index < c.len() && (accepts(c[*index]) || c[*index] == '_') {
            self.tick(*index)?;
            if c[*index] == '_' && (count == 0 || !accepts(c[*index - 1]) || !c.get(*index + 1).is_some_and(|next| accepts(*next))) { *valid = false; } else if c[*index] != '_' { count += 1; }
            *index += 1;
        }
        Ok(count)
    }

    fn fail(&self, tokens: Vec<Token>, start: usize) -> Scan {
        let c = self.content;
        let mut tokens = tokens;
        tokens.push(Token { kind: Kind::Invalid, text: slice(c, start, c.len()), start: self.offset + start, end: self.offset + c.len(), expressions: None });
        Scan { tokens, index: c.len(), closed: false, valid: false }
    }

    fn scan(&self, initial: usize, interpolation: bool) -> Result<Scan, Stop> {
        let c = self.content;
        let mut state = State { tokens: Vec::new(), parens: Vec::new(), braces: Vec::new(), regex_allowed: true, closed_paren_regex: false };
        let mut index = initial;
        while index < c.len() {
            if (self.cancelled)() { return Err(Stop); }
            let (start, ch, next) = (index, c[index], c.get(index + 1).copied());
            if is_space(ch) { index += 1; continue; }
            if index == 0 && ch == '#' && next == Some('!') || ch == '/' && next == Some('/') {
                index += 2;
                while index < c.len() && !is_terminator(c[index]) { self.tick(index)?; index += 1; }
                continue;
            }
            if ch == '/' && next == Some('*') {
                index += 2;
                while index < c.len() && !starts_with(c, index, "*/") { self.tick(index)?; index += 1; }
                if index >= c.len() { return Ok(self.fail(state.tokens, start)); }
                index += 2;
                continue;
            }
            if interpolation && ch == '}' && state.braces.is_empty() { return Ok(Scan { tokens: state.tokens, index, closed: true, valid: true }); }
            if ch == '\'' || ch == '"' {
                index += 1;
                let mut closed = false;
                while index < c.len() {
                    self.tick(index)?;
                    let value = c[index];
                    index += 1;
                    if value == ch { closed = true; break; }
                    if value == '\n' || value == '\r' { return Ok(self.fail(state.tokens, start)); }
                    if value == '\\' { if c.get(index) == Some(&'\r') && c.get(index + 1) == Some(&'\n') { index += 1; } index += 1; }
                }
                if !closed || string_value(&slice(c, start, index)).is_none() { return Ok(self.fail(state.tokens, start)); }
                state.emit(self.offset, c, Kind::String, start, index, None);
                continue;
            }
            if ch == '`' {
                let mut expressions = Vec::new();
                index += 1;
                let mut closed = false;
                while index < c.len() {
                    self.tick(index)?;
                    let value = c[index];
                    if value == '`' { index += 1; closed = true; break; }
                    if value == '\\' { index += if c.get(index + 1) == Some(&'\r') && c.get(index + 2) == Some(&'\n') { 3 } else { 2 }; continue; }
                    if value == '$' && c.get(index + 1) == Some(&'{') {
                        let expression_start = index + 2;
                        let expression = self.scan(expression_start, true)?;
                        if !expression.valid || !expression.closed { return Ok(self.fail(state.tokens, start)); }
                        expressions.push(Span { text: slice(c, expression_start, expression.index), start: self.offset + expression_start, end: self.offset + expression.index });
                        index = expression.index + 1;
                        continue;
                    }
                    index += 1;
                }
                if !closed { return Ok(self.fail(state.tokens, start)); }
                state.emit(self.offset, c, Kind::Template, start, index, Some(expressions));
                continue;
            }
            if ch == '/' && next != Some('=') && state.regex_allowed {
                index += 1;
                let (mut bracket, mut closed) = (false, false);
                while index < c.len() {
                    self.tick(index)?;
                    let value = c[index];
                    index += 1;
                    if is_terminator(value) { return Ok(self.fail(state.tokens, start)); }
                    if value == '\\' { index += 1; continue; }
                    if value == '[' { bracket = true; } else if value == ']' { bracket = false; } else if value == '/' && !bracket { closed = true; break; }
                }
                if !closed { return Ok(self.fail(state.tokens, start)); }
                while index < c.len() && (id_continue(c[index]) || c[index] == '$') { index += 1; }
                state.emit(self.offset, c, Kind::Regex, start, index, None);
                continue;
            }
            let end = identifier_end(c, index);
            if end > index { index = end; state.emit(self.offset, c, Kind::Identifier, start, index, None); continue; }
            if ch == '\\' { return Ok(self.fail(state.tokens, start)); }
            if ch.is_ascii_digit() || ch == '.' && next.is_some_and(|n| n.is_ascii_digit()) {
                let (mut valid, mut integral) = (true, true);
                if ch == '0' && next.is_some_and(|n| matches!(n, 'x' | 'X' | 'b' | 'B' | 'o' | 'O')) {
                    index += 2;
                    let accepts: fn(char) -> bool = match next.map(|n| n.to_ascii_lowercase()) { Some('x') => |c| c.is_ascii_hexdigit(), Some('b') => |c| matches!(c, '0' | '1'), _ => |c| matches!(c, '0'..='7') };
                    let count = self.digits(&mut index, &mut valid, accepts)?;
                    valid = count > 0 && valid;
                } else {
                    let count = self.digits(&mut index, &mut valid, |c| c.is_ascii_digit())?;
                    if ch == '0' && next.is_some_and(|n| n.is_ascii_digit()) { valid = false; }
                    if c.get(index) == Some(&'.') {
                        integral = false;
                        index += 1;
                        if self.digits(&mut index, &mut valid, |c| c.is_ascii_digit())? == 0 && count == 0 { valid = false; }
                    }
                    if matches!(c.get(index), Some('e' | 'E')) {
                        integral = false;
                        index += 1;
                        if matches!(c.get(index), Some('+' | '-')) { index += 1; }
                        let count = self.digits(&mut index, &mut valid, |c| c.is_ascii_digit())?;
                        valid = count > 0 && valid;
                    }
                }
                if c.get(index) == Some(&'n') { valid = valid && integral; index += 1; }
                if !valid || matches!(c.get(index), Some('\\' | '_')) || c.get(index).is_some_and(|value| *value == '$' || id_continue(*value)) { return Ok(self.fail(state.tokens, start)); }
                state.emit(self.offset, c, Kind::Number, start, index, None);
                continue;
            }
            let operator = OPERATORS.iter().find(|value| starts_with(c, index, value)).copied().or_else(|| starts_with(c, index, ">>").then_some(">>"));
            index += operator.map_or(1, |value| value.chars().count());
            state.emit(self.offset, c, Kind::Punctuation, start, index, None);
        }
        Ok(Scan { tokens: state.tokens, index, closed: !interpolation, valid: !interpolation })
    }
}

fn lex(content: &[char], offset: usize, cancelled: &dyn Fn() -> bool) -> Option<Vec<Token>> {
    let lexer = Lexer { content, offset, cancelled };
    let mut tokens = lexer.scan(0, false).ok()?.tokens;
    tokens.push(Token { kind: Kind::Eof, text: String::new(), start: offset + content.len(), end: offset + content.len(), expressions: None });
    Some(tokens)
}

/// 🧱️ Tokenizes source with `char` ranges; `None` when cancelled.
pub fn tokens(content: &str, cancelled: &dyn Fn() -> bool) -> Option<Vec<Token>> { lex(&content.chars().collect::<Vec<_>>(), 0, cancelled) }

fn semantic_tokens(content: &[char], offset: usize, cancelled: &dyn Fn() -> bool) -> Option<Vec<Token>> {
    Some(lex(content, offset, cancelled)?.into_iter().map(|token| if token.kind == Kind::Identifier { let text = identifier_value(&token).unwrap_or_default(); Token { text, ..token } } else { token }).collect())
}

/// 🧱️ Tokens whose identifier spellings are decoded; `None` when cancelled.
pub fn semantic_token_list(content: &str, cancelled: &dyn Fn() -> bool) -> Option<Vec<Token>> { semantic_tokens(&content.chars().collect::<Vec<_>>(), 0, cancelled) }

struct Parser<'a> { tokens: Vec<Token>, index: usize, source: Vec<char>, offset: usize, cancelled: &'a dyn Fn() -> bool, stopped: Cell<bool> }

type Row = Option<Statement>;

fn rank_of(operator: &str) -> i32 {
    match operator {
        "=" | "??=" | "+=" | "-=" | "*=" | "/=" => 1, "??" => 3, "||" => 4, "&&" => 5, "===" | "!==" | "==" | "!=" => 6, "<" | "<=" | ">" | ">=" => 7, "+" | "-" => 8, "*" | "/" | "%" => 9, _ => 0,
    }
}

fn expr(kind: &str) -> Expr { Expr { kind: kind.to_owned(), ..Expr::default() } }

fn boxed(value: Expr) -> Option<Box<Expr>> { Some(Box::new(value)) }

impl Parser<'_> {
    fn peek(&self, offset: usize) -> &Token {
        let last = &self.tokens[self.tokens.len() - 1];
        if self.stopped.get() { return last; }
        self.tokens.get(self.index + offset).unwrap_or(last)
    }

    fn is(&self, offset: usize, text: &str) -> bool { self.peek(offset).text == text }

    fn eof(&self) -> bool { self.peek(0).kind == Kind::Eof }

    fn take(&mut self) -> Token {
        if (self.cancelled)() { self.stopped.set(true); }
        let token = self.tokens.get(self.index).unwrap_or(&self.tokens[self.tokens.len() - 1]).clone();
        self.index += 1;
        token
    }

    fn consume(&mut self, text: &str) -> bool { if self.is(0, text) { self.take(); true } else { false } }

    fn previous_end(&self, fallback: usize) -> usize { self.tokens.get(self.index.saturating_sub(1)).map_or(fallback, |token| token.end) }

    fn line_break(&self, start: usize, end: usize) -> bool {
        let (from, to) = (start.saturating_sub(self.offset), end.saturating_sub(self.offset).min(self.source.len()));
        from < to && self.source[from..to].iter().any(|c| is_terminator(*c))
    }

    fn node(&self, mut row: Expr, start: usize) -> Expr { row.start = start; row.end = self.previous_end(start); row }

    fn statement_node(&self, mut row: Statement, start: usize) -> Statement { row.start = start; row.end = self.previous_end(start); row }

    fn matching(&self, open: usize, left: &str, right: &str) -> Option<usize> {
        let mut depth = 0i32;
        for index in open..self.tokens.len() {
            if self.tokens[index].text == left { depth += 1; } else if self.tokens[index].text == right { depth -= 1; if depth == 0 { return Some(index); } }
        }
        None
    }

    fn after_match(&self, open: usize) -> Option<&Token> {
        match self.matching(open, "(", ")") { Some(close) => self.tokens.get(close + 1), None => self.tokens.first() }
    }

    fn chunks(&self, tokens: &[Token]) -> Vec<Vec<Token>> {
        let mut rows: Vec<Vec<Token>> = vec![Vec::new()];
        let (mut round, mut square, mut curly, mut angle) = (0i32, 0i32, 0i32, 0i32);
        for token in tokens {
            match token.text.as_str() {
                "(" => round += 1, ")" => round -= 1, "[" => square += 1, "]" => square -= 1, "{" => curly += 1, "}" => curly -= 1, "<" => angle += 1, ">" => angle = (angle - 1).max(0), _ => {}
            }
            if token.text == "," && round == 0 && square == 0 && curly == 0 && angle == 0 { rows.push(Vec::new()); } else { rows.last_mut().map(|row| row.push(token.clone())); }
        }
        rows.into_iter().filter(|row| !row.is_empty()).collect()
    }

    fn pattern(&self, tokens: &[Token]) -> Option<Pattern> {
        let mut values: Vec<Token> = tokens.to_vec();
        if values.first().is_some_and(|token| token.text == "...") { values.remove(0); }
        let assignment = values.iter().position(|token| token.text == "=");
        let defaults = assignment.is_some();
        if let Some(at) = assignment { values.truncate(at); }
        let (start, end) = (tokens.first().map_or(self.peek(0).start, |token| token.start), tokens.last().map_or(self.peek(0).start, |token| token.end));
        let text = |at: usize| values.get(at).map(|token| token.text.as_str());
        if values.first().is_some_and(|token| token.kind == Kind::Identifier) {
            let named = values.len() == 1 || text(1) == Some(":") && values.len() > 2 || text(1) == Some("?") && (values.len() == 2 || text(2) == Some(":") && values.len() > 3);
            return named.then(|| Pattern { start, end, names: vec![values[0].text.clone()], defaults, destructured: false, object_bindings: None });
        }
        if !(matches!(text(0), Some("{" | "[")) && matches!(values.last().map(|token| token.text.as_str()), Some("}" | "]"))) { return None; }
        let inner = &values[1..values.len() - 1];
        let members = self.chunks(inner);
        let mut names = Vec::new();
        for row in &members { names.push(row.iter().rfind(|token| token.kind == Kind::Identifier && token.text != "type")?.text.clone()); }
        let simple = text(0) == Some("{") && members.iter().all(|row| row.len() == 1 && row[0].kind == Kind::Identifier || row.len() == 3 && row[0].kind == Kind::Identifier && row[1].text == ":" && row[2].kind == Kind::Identifier);
        let object_bindings = simple.then(|| members.iter().map(|row| (row[0].text.clone(), row[row.len() - 1].text.clone())).collect());
        Some(Pattern { start, end, names, defaults: defaults || values.iter().any(|token| token.text == "="), destructured: true, object_bindings })
    }

    fn parameters(&self, tokens: &[Token]) -> Option<Vec<Pattern>> {
        let mut rows = Vec::new();
        for chunk in self.chunks(tokens) {
            if chunk.iter().any(|token| token.text == "@") { return None; }
            rows.push(self.pattern(&chunk)?);
        }
        Some(rows)
    }

    fn expression_list(&mut self, end: &str) -> Option<Vec<Expr>> {
        let mut rows = Vec::new();
        if self.consume(end) { return Some(rows); }
        while !self.eof() {
            let start = self.peek(0).start;
            let spread = self.consume("...");
            let value = self.expression(0)?;
            rows.push(if spread { self.node(Expr { object: boxed(value), ..expr("spread") }, start) } else { value });
            if self.consume(end) { return Some(rows); }
            if !self.consume(",") { return None; }
            if self.consume(end) { return Some(rows); }
        }
        None
    }

    fn primary(&mut self) -> Option<Expr> {
        let start = self.peek(0).start;
        let value = self.primary_value()?;
        Some(self.node(value, start))
    }

    fn primary_value(&mut self) -> Option<Expr> {
        let token = self.peek(0).clone();
        if token.text == "async" && !self.line_break(token.end, self.peek(1).start) && (self.is(1, "(") && self.after_match(self.index + 1).is_some_and(|after| after.text == "=>") || self.peek(1).kind == Kind::Identifier && self.is(2, "=>") || self.is(1, "function")) {
            self.take();
            let value = self.primary_value()?;
            return matches!(value.kind.as_str(), "arrow" | "function").then(|| Expr { is_async: Some(true), ..value });
        }
        if token.text == "function" {
            self.take();
            let name = if self.peek(0).kind == Kind::Identifier { Some(self.take().text) } else { None };
            if !self.consume("(") { return None; }
            let close = self.matching(self.index - 1, "(", ")")?;
            let parameters = self.parameters(&self.tokens[self.index..close].to_vec())?;
            while self.index <= close { self.take(); }
            let body = self.block()?;
            return Some(Expr { name, parameters: Some(parameters), body: Some(Body::Block(body)), ..expr("function") });
        }
        if matches!(token.text.as_str(), "await" | "!" | "+" | "-" | "delete" | "yield") {
            self.take();
            let object = self.expression(9)?;
            return Some(Expr { operator: Some(token.text), object: boxed(object), ..expr("unary") });
        }
        if token.text == "new" {
            self.take();
            let mut callee = self.primary();
            while callee.is_some() && self.consume(".") {
                let property = self.take();
                if property.kind != Kind::Identifier { return None; }
                let object = callee.take()?;
                let start = object.start;
                callee = Some(self.node(Expr { object: boxed(object), property: Some(Prop::Name(property.text)), ..expr("member") }, start));
            }
            let callee = callee?;
            if !self.consume("(") { return None; }
            let arguments = self.expression_list(")")?;
            return Some(Expr { callee: boxed(callee), arguments: Some(arguments), ..expr("new") });
        }
        if token.text == "(" {
            let close = self.matching(self.index, "(", ")");
            if let Some(close) = close.filter(|close| *close > self.index && self.tokens.get(close + 1).is_some_and(|after| after.text == "=>")) {
                let parameters = self.parameters(&self.tokens[self.index + 1..close].to_vec())?;
                while self.index <= close + 1 { self.take(); }
                let body = if self.is(0, "{") { Body::Block(self.block()?) } else { Body::Expr(Box::new(self.expression(0)?)) };
                return Some(Expr { parameters: Some(parameters), body: Some(body), ..expr("arrow") });
            }
            self.take();
            let inner = self.expression(0)?;
            if !self.consume(")") { return None; }
            return Some(Expr { object: boxed(inner), ..expr("parenthesized") });
        }
        if token.text == "[" {
            self.take();
            let elements = self.expression_list("]")?;
            return Some(Expr { elements: Some(elements), ..expr("array") });
        }
        if token.text == "{" { return self.object_literal(); }
        if token.kind == Kind::Template {
            self.take();
            let mut expressions = Vec::new();
            for span in token.expressions.clone().unwrap_or_default() {
                let source: Vec<char> = span.text.chars().collect();
                let tokens = semantic_tokens(&source, span.start, self.cancelled)?;
                let mut parser = Parser { tokens, index: 0, source, offset: span.start, cancelled: self.cancelled, stopped: Cell::new(false) };
                let value = parser.expression(0)?;
                if !parser.eof() { return None; }
                expressions.push(value);
            }
            return Some(Expr { value: Some(token.text), expressions: Some(expressions), ..expr("template") });
        }
        if matches!(token.kind, Kind::String | Kind::Number | Kind::Regex) || matches!(token.text.as_str(), "true" | "false" | "null" | "undefined") {
            self.take();
            return Some(Expr { value: Some(token.text), ..expr(if token.kind == Kind::Regex { "regex" } else { "literal" }) });
        }
        if token.kind != Kind::Identifier { return None; }
        self.take();
        if self.consume("=>") {
            let body = if self.is(0, "{") { Body::Block(self.block()?) } else { Body::Expr(Box::new(self.expression(0)?)) };
            let pattern = Pattern { start: token.start, end: token.end, names: vec![token.text], defaults: false, destructured: false, object_bindings: None };
            return Some(Expr { parameters: Some(vec![pattern]), body: Some(body), ..expr("arrow") });
        }
        Some(Expr { name: Some(token.text), ..expr("identifier") })
    }

    fn object_literal(&mut self) -> Option<Expr> {
        self.take();
        let mut properties = Vec::new();
        let done = |properties| Some(Expr { properties: Some(properties), ..expr("object") });
        if self.consume("}") { return done(properties); }
        while !self.eof() {
            let start = self.peek(0).start;
            if self.consume("...") {
                let value = self.expression(0)?;
                properties.push(Property { key: None, value: self.node(Expr { object: boxed(value), ..expr("spread") }, start), computed: None });
            } else {
                let (key, computed);
                if self.consume("[") {
                    computed = true;
                    key = self.expression(0)?;
                    if !self.consume("]") { return None; }
                } else {
                    computed = false;
                    let name = self.take();
                    if !matches!(name.kind, Kind::Identifier | Kind::String | Kind::Number) { return None; }
                    let identifier = name.kind == Kind::Identifier;
                    key = Expr { start: name.start, end: name.end, name: identifier.then(|| name.text.clone()), value: Some(name.text.clone()), ..expr(if identifier { "identifier" } else { "literal" }) };
                }
                if self.consume(":") {
                    let value = self.expression(0)?;
                    properties.push(Property { key: Some(key), value, computed: Some(computed) });
                } else if key.kind == "identifier" { properties.push(Property { key: Some(key.clone()), value: key, computed: Some(computed) }); } else { return None; }
            }
            if self.consume("}") { return done(properties); }
            if !self.consume(",") { return None; }
            if self.consume("}") { return done(properties); }
        }
        None
    }

    fn annotation(&mut self) -> Option<String> {
        let start = self.peek(0).start;
        let mut stack: Vec<&'static str> = Vec::new();
        let mut consumed = false;
        while !self.eof() {
            let (text, kind) = (self.peek(0).text.clone(), self.peek(0).kind);
            if stack.is_empty() && matches!(text.as_str(), "," | ")" | ";" | "=" | "=>" | "as" | "satisfies" | "+" | "-" | "*" | "/" | "===" | "!==" | "&&" | "||" | "??") { break; }
            let closer = match text.as_str() { "{" => Some("}"), "[" => Some("]"), "(" => Some(")"), "<" => Some(">"), _ => None };
            if let Some(closer) = closer { stack.push(closer); }
            else if matches!(text.as_str(), "}" | "]" | ")" | ">") { if stack.pop() != Some(text.as_str()) { return None; } }
            else if !matches!(kind, Kind::Identifier | Kind::String | Kind::Number) && !matches!(text.as_str(), ":" | ";" | "?" | "|" | "&" | "." | "," | "=>") { return None; }
            self.take();
            consumed = true;
        }
        let end = self.tokens.get(self.index.checked_sub(1)?)?.end;
        (consumed && stack.is_empty()).then(|| slice(&self.source, start.saturating_sub(self.offset), end.saturating_sub(self.offset)))
    }

    fn expression_value(&mut self, minimum: i32) -> Option<Expr> {
        let mut left = self.primary()?;
        loop {
            let start = left.start;
            if self.is(0, ".") || self.is(0, "?.") {
                let optional = self.take().text == "?.";
                let property = self.take();
                if property.kind != Kind::Identifier { return None; }
                left = self.node(Expr { object: boxed(left), property: Some(Prop::Name(property.text)), optional: Some(optional), ..expr("member") }, start);
                continue;
            }
            if self.consume("[") {
                let property = self.expression(0)?;
                if !self.consume("]") { return None; }
                left = self.node(Expr { object: boxed(left), property: Some(Prop::Expr(Box::new(property))), ..expr("member") }, start);
                continue;
            }
            if self.consume("(") {
                let arguments = self.expression_list(")")?;
                left = self.node(Expr { callee: boxed(left), arguments: Some(arguments), ..expr("call") }, start);
                continue;
            }
            if self.consume("!") { left = self.node(Expr { object: boxed(left), ..expr("nonnull") }, start); continue; }
            if minimum < 8 && (self.is(0, "as") || self.is(0, "satisfies")) {
                let operator = self.take().text;
                let value = self.annotation()?;
                left = self.node(Expr { operator: Some(operator), value: Some(value), object: boxed(left), ..expr("assertion") }, start);
                continue;
            }
            let operator = self.peek(0).text.clone();
            let rank = rank_of(&operator);
            if rank <= minimum { break; }
            self.take();
            let right = self.expression(rank - i32::from(rank == 1))?;
            left = self.node(Expr { operator: Some(operator), left: boxed(left), right: boxed(right), ..expr(if rank == 1 { "assignment" } else { "binary" }) }, start);
        }
        if minimum == 0 && self.consume("?") {
            let when_true = self.expression(0)?;
            if !self.consume(":") { return None; }
            let when_false = self.expression(0)?;
            let start = left.start;
            left = self.node(Expr { condition: boxed(left), when_true: boxed(when_true), when_false: boxed(when_false), ..expr("conditional") }, start);
        }
        Some(left)
    }

    fn expression(&mut self, minimum: i32) -> Option<Expr> {
        let start = self.peek(0).start;
        let value = self.expression_value(minimum)?;
        Some(self.node(value, start))
    }

    fn variable(&mut self, kind: &str) -> Row {
        self.take();
        let mut declarations = Vec::new();
        loop {
            let start = self.index;
            let (mut round, mut square, mut curly) = (0i32, 0i32, 0i32);
            while !self.eof() {
                let text = self.peek(0).text.clone();
                match text.as_str() { "(" => round += 1, ")" => round -= 1, "[" => square += 1, "]" => square -= 1, "{" => curly += 1, "}" => curly -= 1, _ => {} }
                if text == "=" && round == 0 && square == 0 && curly == 0 { break; }
                self.take();
            }
            if !self.consume("=") { return None; }
            let pattern = self.pattern(&self.tokens[start..(self.index - 1).max(start)]);
            let initializer = self.expression(0);
            declarations.push(Declaration { pattern: pattern?, initializer: initializer? });
            if !self.consume(",") { break; }
        }
        self.consume(";");
        Some(Statement { declarations: Some(declarations), ..stmt(kind) })
    }

    fn import_statement(&mut self) -> Row {
        self.take();
        if self.peek(0).kind == Kind::String { self.take(); self.consume(";"); return Some(Statement { imports: Some(Vec::new()), ..stmt("import") }); }
        let mut rows: Vec<(String, String, bool)> = Vec::new();
        let clause_type = self.consume("type");
        if self.peek(0).kind == Kind::Identifier && !self.is(0, "from") {
            let local = self.take().text;
            rows.push((local, "default".to_owned(), !clause_type));
            self.consume(",");
        }
        if self.consume("*") {
            if !self.consume("as") || self.peek(0).kind != Kind::Identifier { return None; }
            let local = self.take().text;
            rows.push((local, "*".to_owned(), !clause_type));
        } else if self.consume("{") {
            while !self.consume("}") {
                let type_only = self.consume("type");
                let imported = self.take();
                if imported.kind != Kind::Identifier { return None; }
                let mut local = imported.text.clone();
                if self.consume("as") {
                    let alias = self.take();
                    if alias.kind != Kind::Identifier { return None; }
                    local = alias.text;
                }
                rows.push((local, imported.text, !clause_type && !type_only));
                if !self.consume(",") && !self.is(0, "}") { return None; }
            }
        }
        if !self.consume("from") || self.peek(0).kind != Kind::String { return None; }
        let module = string_value(&self.take().text)?;
        self.consume(";");
        let imports = rows.into_iter().map(|(local, imported, runtime)| ImportBinding { local, imported, runtime, module: module.clone() }).collect();
        Some(Statement { imports: Some(imports), ..stmt("import") })
    }

    fn skip_annotation(&mut self) { if self.consume(":") { while !self.is(0, "{") && !self.eof() { self.take(); } } }

    fn class_statement(&mut self) -> Row {
        self.take();
        let name = self.take();
        if name.kind != Kind::Identifier || !self.consume("extends") { return None; }
        let base = self.expression(10)?;
        if !self.consume("{") { return None; }
        let mut methods = Vec::new();
        while !self.consume("}") {
            if self.is(0, "@") || self.eof() { return None; }
            self.consume("async");
            let method = self.take();
            if method.text != "run" || !self.consume("(") { return None; }
            let close = self.matching(self.index - 1, "(", ")")?;
            let parameters = self.parameters(&self.tokens[self.index..close])?;
            self.index = close + 1;
            self.skip_annotation();
            let body = self.block()?;
            let row = self.statement_node(Statement { name: Some("run".to_owned()), parameters: Some(parameters), body: Some(body), ..stmt("method") }, method.start);
            methods.push(row);
        }
        (methods.len() == 1).then(|| Statement { name: Some(name.text), base: Some(base), body: Some(methods), ..stmt("class") })
    }

    fn function_statement(&mut self) -> Row {
        self.take();
        let name = self.take();
        if name.kind != Kind::Identifier || !self.consume("(") { return None; }
        let close = self.matching(self.index - 1, "(", ")")?;
        let parameters = self.parameters(&self.tokens[self.index..close])?;
        self.index = close + 1;
        self.skip_annotation();
        let body = self.block()?;
        Some(Statement { name: Some(name.text), parameters: Some(parameters), body: Some(body), ..stmt("function") })
    }

    fn if_statement(&mut self) -> Row {
        self.take();
        if !self.consume("(") { return None; }
        let expression = self.expression(0)?;
        if !self.consume(")") { return None; }
        let then = self.statement()?;
        let otherwise = if self.consume("else") { self.statement().map(Box::new) } else { None };
        Some(Statement { expression: Some(expression), then: Some(Box::new(then)), otherwise, ..stmt("if") })
    }

    fn for_statement(&mut self) -> Row {
        self.take();
        if !self.consume("(") { return None; }
        if self.take().text != "const" { return None; }
        let start = self.index;
        while !self.is(0, "of") && !self.eof() { self.take(); }
        let initializer = self.pattern(&self.tokens[start..self.index.min(self.tokens.len())])?;
        if !self.consume("of") { return None; }
        let iterable = self.expression(0)?;
        if !self.consume(")") { return None; }
        let statement = self.statement()?;
        Some(Statement { initializer: Some(initializer), iterable: Some(iterable), statement: Some(Box::new(statement)), ..stmt("for") })
    }

    fn block(&mut self) -> Option<Vec<Statement>> {
        if !self.consume("{") { return None; }
        let mut rows = Vec::new();
        loop {
            while self.consume(";") {}
            if self.consume("}") { break; }
            rows.push(self.statement()?);
        }
        Some(rows)
    }

    fn statement(&mut self) -> Option<Statement> {
        while self.consume(";") {}
        let start = self.peek(0).start;
        let value = self.statement_value()?;
        Some(self.statement_node(value, start))
    }

    fn statement_value(&mut self) -> Row {
        let text = self.peek(0).text.clone();
        if self.eof() || text == "}" { return None; }
        if matches!(text.as_str(), "while" | "do" | "switch" | "try" | "catch" | "finally" | "break" | "continue" | "with" | "debugger" | "interface" | "type") { return None; }
        if text == "import" && !self.is(1, "(") { return self.import_statement(); }
        if self.consume("export") { let statement = self.statement()?; return Some(Statement { statement: Some(Box::new(statement)), ..stmt("export") }); }
        if text == "async" && self.is(1, "function") && !self.line_break(self.peek(0).end, self.peek(1).start) {
            self.take();
            let value = self.function_statement()?;
            return Some(Statement { is_async: Some(true), ..value });
        }
        match text.as_str() {
            "function" => return self.function_statement(),
            "@" => return None,
            "class" => return self.class_statement(),
            "const" | "let" | "var" => return self.variable(&text),
            "if" => return self.if_statement(),
            "for" => return self.for_statement(),
            "{" => { let body = self.block()?; return Some(Statement { body: Some(body), ..stmt("block") }); }
            "return" => {
                let keyword = self.take();
                if self.consume(";") || self.eof() || self.is(0, "}") || self.line_break(keyword.end, self.peek(0).start) { return Some(stmt("return")); }
                let expression = self.expression(0)?;
                self.consume(";");
                return Some(Statement { expression: Some(expression), ..stmt("return") });
            }
            "throw" => {
                let keyword = self.take();
                if self.line_break(keyword.end, self.peek(0).start) { return None; }
                let expression = self.expression(0)?;
                self.consume(";");
                return Some(Statement { expression: Some(expression), ..stmt("throw") });
            }
            _ => {}
        }
        let expression = self.expression(0)?;
        self.consume(";");
        Some(Statement { expression: Some(expression), ..stmt("expression") })
    }

    fn program(&mut self) -> Option<Vec<Statement>> {
        let mut rows = Vec::new();
        while !self.eof() {
            while self.consume(";") {}
            if self.eof() { break; }
            rows.push(self.statement()?);
        }
        Some(rows)
    }
}

fn stmt(kind: &str) -> Statement { Statement { kind: kind.to_owned(), ..Statement::default() } }

/// 🌲️ Returns a complete closed syntax tree, or `None` for unresolved syntax, an invalid token or cancellation.
pub fn program(content: &str, cancelled: &dyn Fn() -> bool) -> Option<Vec<Statement>> {
    let source: Vec<char> = content.chars().collect();
    let tokens = semantic_tokens(&source, 0, cancelled)?;
    if tokens.iter().any(|token| token.kind == Kind::Invalid) { return None; }
    let mut parser = Parser { tokens, index: 0, source, offset: 0, cancelled, stopped: Cell::new(false) };
    let rows = parser.program();
    if parser.stopped.get() { None } else { rows }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
