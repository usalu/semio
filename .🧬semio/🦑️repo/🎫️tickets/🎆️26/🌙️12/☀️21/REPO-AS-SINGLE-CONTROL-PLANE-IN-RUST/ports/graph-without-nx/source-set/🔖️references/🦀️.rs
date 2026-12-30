//! 🦀️ Module mounts and include expressions of one Rust source, independent of its location.

/// 🔤️ One token; `string` marks string and character literals, whose text never opens a bracket.
struct Token {
    text: String,
    string: bool,
    identifier: bool,
}

/// 📎️ The argument of an include macro as far as it is literal.
pub enum Include {
    Text(String),
    Manifest,
    Parts(Vec<Include>),
}

/// 🌿️ A `mod` item: inline with children, out of line without.
pub struct Module {
    pub name: String,
    pub path: Option<String>,
    pub test: bool,
    pub modules: Option<Vec<Module>>,
}

/// 🧾️ What one source mounts and includes; `test` marks and `file_test` name what only exists under `cfg(test)`.
pub struct References {
    pub includes: Vec<Include>,
    pub modules: Vec<Module>,
    pub emitted: usize,
    pub test_includes: Vec<usize>,
    pub file_test: bool,
}

const DYNAMIC: &str = "Dynamic Rust include requires explicit source inputs";

fn space(value: char) -> bool { value != '\u{85}' && (value.is_whitespace() || value == '\u{feff}') }

fn raw(text: &str) -> Option<(usize, usize)> {
    let prefix = usize::from(text.starts_with(['b', 'c']));
    let rest = text[prefix..].strip_prefix('r')?;
    let hashes = rest.len() - rest.trim_start_matches('#').len();
    rest[hashes..].starts_with('"').then_some((prefix + 1 + hashes + 1, hashes))
}

fn character(text: &str) -> Option<usize> {
    let prefix = usize::from(text.starts_with('b'));
    let body = text[prefix..].strip_prefix('\'')?;
    let mut characters = body.chars();
    let length = match characters.next()? {
        '\\' => {
            let escaped = characters.next()?;
            let hex = |count: usize| body.get(2..2 + count).is_some_and(|digits| digits.bytes().all(|byte| byte.is_ascii_hexdigit()));
            match escaped {
                'u' if body[2..].starts_with('{') && body[3..].find('}').is_some_and(|end| end > 0 && body[3..3 + end].bytes().all(|byte| byte.is_ascii_hexdigit() || byte == b'_')) && body[3..].find('}').is_some_and(|end| body[4 + end..].starts_with('\'')) => 4 + body[3..].find('}')?,
                'x' if hex(2) && body[4..].starts_with('\'') => 4,
                '\n' => return None,
                _ => 1 + escaped.len_utf8(),
            }
        }
        '\'' | '\n' => return None,
        other => other.len_utf8(),
    };
    body[length..].starts_with('\'').then_some(prefix + 1 + length + 1)
}

fn word(text: &str) -> Option<usize> {
    let prefix = if text.starts_with("r#") { 2 } else { 0 };
    let start = |value: char| value == '_' || value.is_alphabetic();
    let (prefix, first) = match text[prefix..].chars().next().filter(|value| start(*value)) {
        Some(first) => (prefix, first),
        None => (0, text.chars().next().filter(|value| start(*value))?),
    };
    let rest = &text[prefix + first.len_utf8()..];
    Some(text.len() - rest.len() + rest.find(|value: char| !(value == '_' || value.is_alphanumeric())).unwrap_or(rest.len()))
}

fn unescape(body: &str) -> String {
    let mut output = String::with_capacity(body.len());
    let mut rest = body;
    while let Some(at) = rest.find('\\') {
        output.push_str(&rest[..at]);
        rest = &rest[at + 1..];
        let Some(next) = rest.chars().next() else { output.push('\\'); break };
        if next == '\n' || rest.starts_with("\r\n") {
            rest = rest.trim_start_matches(space);
            continue;
        }
        let braced = (next == 'u').then(|| rest[1..].strip_prefix('{').and_then(|tail| tail.split_once('}'))).flatten().filter(|(digits, _)| !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_hexdigit() || byte == b'_'));
        if let Some((digits, tail)) = braced {
            output.extend(u32::from_str_radix(&digits.replace('_', ""), 16).ok().and_then(char::from_u32));
            rest = tail;
            continue;
        }
        if let Some(value) = (next == 'x').then(|| rest.get(1..3).and_then(|digits| u8::from_str_radix(digits, 16).ok())).flatten() {
            output.push(char::from(value));
            rest = &rest[3..];
            continue;
        }
        output.push(match next { 'n' => '\n', 'r' => '\r', 't' => '\t', '0' => '\0', other => other });
        rest = &rest[next.len_utf8()..];
    }
    output.push_str(rest);
    output
}

fn tokens(source: &str) -> Result<Vec<Token>, String> {
    let mut output = Vec::new();
    let mut at = 0;
    while at < source.len() {
        let rest = &source[at..];
        let first = rest.chars().next().expect("character");
        let mut push = |text: &str, string: bool, identifier: bool| output.push(Token { text: text.to_owned(), string, identifier });
        if space(first) {
            at += first.len_utf8();
        } else if rest.starts_with("//") {
            at += rest.find('\n').unwrap_or(rest.len());
        } else if rest.starts_with("/*") {
            let (mut depth, mut end) = (1usize, 2);
            while end < rest.len() && depth > 0 {
                if rest[end..].starts_with("/*") { depth += 1; end += 2; } else if rest[end..].starts_with("*/") { depth -= 1; end += 2; } else { end += rest[end..].chars().next().map_or(1, char::len_utf8); }
            }
            at += end;
        } else if let Some((start, hashes)) = raw(rest) {
            let delimiter = format!("\"{}", "#".repeat(hashes));
            let end = rest[start..].find(&delimiter).ok_or("Unterminated Rust raw string")?;
            push(&rest[start..start + end], true, false);
            at += start + end + delimiter.len();
        } else if rest.starts_with('"') || rest.starts_with("b\"") || rest.starts_with("c\"") {
            let start = if first == '"' { 0 } else { 1 };
            let bytes = rest.as_bytes();
            let mut end = start + 1;
            while end < bytes.len() && bytes[end] != b'"' { end += if bytes[end] == b'\\' { 2 } else { 1 }; }
            let closed = end < bytes.len();
            let body = &rest[(start + 1).min(rest.len())..if closed { end } else { rest.len() }];
            let body = if closed { body } else { body.char_indices().next_back().map_or("", |(last, _)| &body[..last]) };
            push(&unescape(body), true, false);
            at += if closed { end + 1 } else { rest.len() };
        } else if let Some(length) = character(rest) {
            push(&rest[..length], true, false);
            at += length;
        } else if let Some(length) = word(rest) {
            push(&rest[..length], false, true);
            at += length;
        } else {
            push(&rest[..first.len_utf8()], false, false);
            at += first.len_utf8();
        }
    }
    Ok(output)
}

struct Source {
    tokens: Vec<Token>,
    pairs: Vec<Option<usize>>,
}

impl Source {
    fn text(&self, at: usize) -> &str { self.tokens.get(at).map_or("", |token| &token.text) }

    fn pair(&self, at: usize) -> Option<usize> { self.pairs.get(at).copied().flatten() }

    fn literal(&self, start: usize, end: usize) -> Result<Include, String> {
        if self.tokens.get(start).is_some_and(|token| token.string) && start + 1 == end { return Ok(Include::Text(self.text(start).to_owned())); }
        if self.text(start) == "env" && self.text(start + 1) == "!" && self.text(start + 3) == "CARGO_MANIFEST_DIR" { return Ok(Include::Manifest); }
        if self.text(start) != "concat" || self.text(start + 1) != "!" { return Err(DYNAMIC.to_owned()); }
        let mut parts = Vec::new();
        let (mut from, mut at) = (start + 3, start + 3);
        while at + 1 < end {
            if let Some(close) = self.pair(at) {
                at = close + 1;
                continue;
            }
            if self.text(at) == "," {
                parts.push(self.literal(from, at)?);
                from = at + 1;
            }
            at += 1;
        }
        if from + 1 < end { parts.push(self.literal(from, end - 1)?); }
        Ok(Include::Parts(parts))
    }

    fn requires_test(&self, at: usize) -> (bool, usize) {
        let text = self.text(at);
        match self.pair(at + 1).filter(|_| self.text(at + 1) == "(") {
            Some(close) => {
                let mut gated = false;
                let mut inner = at + 2;
                while text == "all" && inner < close {
                    let (test, next) = self.requires_test(inner);
                    gated |= test;
                    inner = next + usize::from(self.text(next) == ",");
                }
                (gated, close + 1)
            }
            None => {
                let valued = self.text(at + 1) == "=";
                (text == "test" && !valued, at + if valued { 3 } else { 1 })
            }
        }
    }

    fn emits_mount(&self, from: usize, to: usize) -> bool {
        (from..to).any(|at| {
            if self.tokens.get(at).is_none_or(|token| token.string) { return false; }
            let named = if self.text(at) == "mod" && self.text(at + 1) == "$" { at + 2 } else { at + 1 };
            if self.text(at) == "mod" && self.tokens.get(named).is_some_and(|token| token.identifier) && self.text(named + 1) == ";" { return true; }
            if self.text(at) == "#" && (self.text(at + 1) == "[" || self.text(at + 1) == "!" && self.text(at + 2) == "[") {
                let open = if self.text(at + 1) == "[" { at + 1 } else { at + 2 };
                return self.text(open + 1) == "path" && self.text(open + 2) == "=";
            }
            false
        })
    }

    fn scope(&self, start: usize, end: usize, top: bool, gated: &mut Vec<(usize, usize)>, file_test: &mut bool) -> Result<Vec<Module>, String> {
        let mut modules = Vec::new();
        let mut at = start;
        while at < end {
            let (mut path, mut test, first) = (None, false, at);
            while self.text(at) == "#" {
                let inner = self.text(at + 1) == "!";
                let open = if inner { at + 2 } else { at + 1 };
                let Some(close) = self.pair(open) else { break };
                if self.text(open + 1) == "cfg_attr" && (open + 2..close).any(|token| self.text(token) == "path") { return Err("Conditional Rust mount requires conservative source inputs".to_owned()); }
                if self.text(open + 1) == "path" && self.text(open + 2) == "=" && self.tokens.get(open + 3).is_some_and(|token| token.string) { path = Some(self.text(open + 3).to_owned()); }
                if self.text(open + 1) == "cfg" && self.text(open + 2) == "(" && self.pair(open + 2).is_some() && self.requires_test(open + 3).0 {
                    if !inner { test = true; } else if top { *file_test = true; }
                }
                at = close + 1;
            }
            if self.text(at) == "pub" {
                at += 1;
                if self.text(at) == "(" { at = self.pair(at).unwrap_or(at) + 1; }
            }
            if self.text(at) == "mod" && self.tokens.get(at + 1).is_some_and(|token| token.identifier) {
                let name = self.text(at + 1);
                let name = name.strip_prefix("r#").unwrap_or(name).to_owned();
                let boundary = at + 2;
                if self.text(boundary) == "{" {
                    if let Some(close) = self.pair(boundary) {
                        let children = self.scope(boundary + 1, close, false, gated, file_test)?;
                        modules.push(Module { name, path, test, modules: Some(children) });
                        if test { gated.push((first, close)); }
                        at = close + 1;
                        continue;
                    }
                }
                if self.text(boundary) == ";" {
                    modules.push(Module { name, path, test, modules: None });
                    if test { gated.push((first, boundary)); }
                    at = boundary + 1;
                    continue;
                }
            }
            let (declares, body) = (self.text(at) == "macro_rules", at);
            while at < end && self.text(at) != ";" && self.text(at) != "{" { at = self.pair(at).unwrap_or(at) + 1; }
            if declares && self.emits_mount(body, if self.text(at) == "{" { self.pair(at).unwrap_or(at) } else { at }) { return Err("Generated Rust modules require conservative source inputs".to_owned()); }
            at = self.pair(at).unwrap_or(at) + 1;
            if test { gated.push((first, at)); }
        }
        Ok(modules)
    }
}

/// 🧾️ Reads the mounts and includes of one source, or refuses what has no static reading.
pub fn references(source: &str) -> Result<References, String> {
    let tokens = tokens(source)?;
    let mut pairs = vec![None; tokens.len()];
    let mut open = Vec::new();
    for (at, token) in tokens.iter().enumerate().filter(|(_, token)| !token.string) {
        match token.text.as_str() {
            "(" | "[" | "{" => open.push(at),
            ")" | "]" | "}" => { if let Some(from) = open.pop() { pairs[from] = Some(at); } }
            _ => {}
        }
    }
    let source = Source { tokens, pairs };
    let quoted: Vec<(usize, usize)> = (0..source.tokens.len()).filter(|&at| source.tokens[at].identifier && matches!(source.text(at), "quote" | "quote_spanned" | "parse_quote" | "parse_quote_spanned") && source.text(at + 1) == "!").filter_map(|at| Some((at + 2, source.pair(at + 2)?))).collect();
    let (mut includes, mut places, mut emitted) = (Vec::new(), Vec::new(), 0);
    for at in 0..source.tokens.len().saturating_sub(3) {
        if !source.tokens[at].identifier || !matches!(source.text(at), "include" | "include_str" | "include_bytes") || source.text(at + 1) != "!" { continue; }
        if quoted.iter().any(|&(from, to)| at > from && at < to) {
            emitted += 1;
            continue;
        }
        if let Some(end) = source.pair(at + 2) {
            places.push(at);
            includes.push(source.literal(at + 3, if source.text(end - 1) == "," { end - 1 } else { end })?);
        }
    }
    let (mut gated, mut file_test) = (Vec::new(), false);
    let modules = source.scope(0, source.tokens.len(), true, &mut gated, &mut file_test)?;
    let test_includes = places.iter().enumerate().filter(|entry| gated.iter().any(|&(from, to)| *entry.1 >= from && *entry.1 <= to)).map(|(index, _)| index).collect();
    Ok(References { includes, modules, emitted, test_includes, file_test })
}
