//! 📥️ Static module specifier scan of ECMAScript sources without a compiler: import and re-export declarations, dynamic `import()` and `require()` calls.

fn is_ident(byte: u8) -> bool { byte == b'_' || byte == b'$' || byte.is_ascii_alphanumeric() || byte >= 0x80 }

fn hex(digits: &mut impl Iterator<Item = char>, count: usize) -> Option<u32> {
    (0..count).try_fold(0u32, |value, _| Some(value * 16 + digits.next()?.to_digit(16)?))
}

/// 🔤️ The text a literal body names once its escape sequences are read.
pub(crate) fn unescaped(body: &str) -> String {
    if !body.contains('\\') { return body.to_owned(); }
    let (mut units, mut rest, mut buffer) = (Vec::new(), body.chars(), [0u16; 2]);
    while let Some(found) = rest.next() {
        let read = if found != '\\' { Some(u32::from(found)) } else {
            match rest.next() {
                Some('u') => {
                    let mut ahead = rest.clone();
                    if ahead.next() == Some('{') {
                        rest = ahead;
                        Some(rest.by_ref().take_while(|digit| *digit != '}').filter_map(|digit| digit.to_digit(16)).fold(0u32, |value, digit| value.saturating_mul(16).saturating_add(digit)))
                    } else {
                        hex(&mut rest, 4)
                    }
                }
                Some('x') => hex(&mut rest, 2),
                Some('n') => Some(10),
                Some('r') => Some(13),
                Some('t') => Some(9),
                other => other.map(u32::from),
            }
        };
        let Some(read) = read else { continue };
        match char::from_u32(read) {
            Some(character) => units.extend_from_slice(character.encode_utf16(&mut buffer)),
            None => units.extend(u16::try_from(read).ok()),
        }
    }
    String::from_utf16_lossy(&units)
}

struct Scan<'a> { text: &'a [u8], at: usize, computed: bool }

impl Scan<'_> {
    fn blank(&mut self) {
        loop {
            while self.at < self.text.len() && self.text[self.at].is_ascii_whitespace() { self.at += 1; }
            if self.text[self.at..].starts_with(b"//") {
                while self.at < self.text.len() && self.text[self.at] != b'\n' { self.at += 1; }
            } else if self.text[self.at..].starts_with(b"/*") {
                self.at += 2;
                while self.at < self.text.len() && !self.text[self.at..].starts_with(b"*/") { self.at += 1; }
                self.at = (self.at + 2).min(self.text.len());
            } else { return; }
        }
    }

    fn quoted(&mut self) -> Option<String> {
        let quote = *self.text.get(self.at)?;
        if quote != b'"' && quote != b'\'' { return None; }
        let start = self.at + 1;
        let mut end = start;
        while end < self.text.len() && self.text[end] != quote && self.text[end] != b'\n' { end += if self.text[end] == b'\\' { 2 } else { 1 }; }
        if end >= self.text.len() || self.text[end] != quote { self.at = end.min(self.text.len()); return None; }
        self.at = end + 1;
        std::str::from_utf8(&self.text[start..end]).ok().map(unescaped)
    }

    fn skip_literal(&mut self) {
        let quote = self.text[self.at];
        self.at += 1;
        while self.at < self.text.len() && self.text[self.at] != quote {
            if self.text[self.at] == b'\\' { self.at += 1; }
            if quote != b'`' && self.text.get(self.at) == Some(&b'\n') { break; }
            self.at += 1;
        }
        self.at = (self.at + 1).min(self.text.len());
    }

    fn word(&mut self) -> &str {
        let start = self.at;
        while self.at < self.text.len() && is_ident(self.text[self.at]) { self.at += 1; }
        std::str::from_utf8(&self.text[start..self.at]).unwrap_or("")
    }

    fn braces(&mut self) {
        let mut depth = 0usize;
        while self.at < self.text.len() {
            match self.text[self.at] {
                b'{' => depth += 1,
                b'}' => { depth = depth.saturating_sub(1); if depth == 0 { self.at += 1; return; } }
                b'"' | b'\'' => { self.skip_literal(); continue; }
                b'/' if matches!(self.text.get(self.at + 1), Some(b'/' | b'*')) => { self.blank(); continue; }
                _ => {}
            }
            self.at += 1;
        }
    }

    fn type_only(&mut self) -> bool {
        let at = self.at;
        self.blank();
        let typed = self.word() == "type" && {
            self.blank();
            match self.text.get(self.at) {
                Some(b'{' | b'*') => true,
                _ => {
                    let next = self.word().to_owned();
                    self.blank();
                    !next.is_empty() && !(next == "from" && matches!(self.text.get(self.at), Some(b'"' | b'\'')))
                }
            }
        };
        self.at = at;
        typed
    }

    fn template(&mut self) -> Option<String> {
        if self.text.get(self.at) != Some(&b'`') { return None; }
        let start = self.at + 1;
        self.skip_literal();
        let inner = self.text.get(start..self.at.saturating_sub(1))?;
        if inner.windows(2).any(|pair| pair == b"${") { return None; }
        std::str::from_utf8(inner).ok().map(unescaped)
    }

    fn argument(&mut self) -> Option<String> {
        self.blank();
        if self.text.get(self.at) == Some(&b')') { return None; }
        let literal = self.quoted().or_else(|| self.template());
        self.blank();
        if literal.is_some() && matches!(self.text.get(self.at), Some(b')' | b',')) { return literal; }
        self.computed = true;
        None
    }

    fn inline_types(&mut self) -> bool {
        let at = self.at;
        self.blank();
        let mut typed = self.text.get(self.at) == Some(&b'{');
        let mut elements = 0;
        self.at += 1;
        while typed {
            self.blank();
            if matches!(self.text.get(self.at), Some(b'}') | None) { break; }
            typed = self.type_element();
            while !matches!(self.text.get(self.at), Some(b',' | b'}') | None) {
                match self.text[self.at] {
                    b'"' | b'\'' => self.skip_literal(),
                    b'/' if matches!(self.text.get(self.at + 1), Some(b'/' | b'*')) => self.blank(),
                    _ => self.at += 1,
                }
            }
            if self.text.get(self.at) == Some(&b',') { self.at += 1; }
            elements += 1;
        }
        self.at = at;
        typed && elements > 0
    }

    /// 🔖️ `type a`, `type "a" as b` and `type as as b` are types; `type`, `type as` and `type as as` bind values.
    fn type_element(&mut self) -> bool {
        if self.word() != "type" { return false; }
        self.blank();
        if matches!(self.text.get(self.at), Some(b'"' | b'\'')) { return true; }
        let next = self.word();
        if next != "as" { return !next.is_empty(); }
        self.blank();
        let after = self.word();
        if after.is_empty() { return true; }
        if after != "as" { return false; }
        self.blank();
        !self.word().is_empty()
    }

    fn type_member(&mut self) -> bool {
        let at = self.at;
        self.blank();
        let mut member = false;
        if self.text.get(self.at) == Some(&b')') {
            self.at += 1;
            self.blank();
            if self.text.get(self.at) == Some(&b'.') {
                self.at += 1;
                self.blank();
                member = !matches!(self.word(), "" | "then" | "catch" | "finally");
            }
        }
        self.at = at;
        member
    }

    fn assignment(&mut self) {
        self.blank();
        if self.text.get(self.at) == Some(&b'=') { self.at += 1; self.blank(); self.word(); }
    }

    fn test_guard(&mut self) -> bool {
        let at = self.at;
        for token in ["(", "import.meta.vitest", ")"] {
            self.blank();
            if !self.text[self.at..].starts_with(token.as_bytes()) { self.at = at; return false; }
            self.at += token.len();
        }
        true
    }

    fn factory_call(&mut self) -> Option<String> {
        let at = self.at;
        self.blank();
        let mut depth = 0usize;
        let mut found = None;
        while let Some(&byte) = self.text.get(self.at) {
            match byte {
                b'"' | b'\'' | b'`' => { self.skip_literal(); continue; }
                b'(' => depth += 1,
                b')' if depth > 0 => depth -= 1,
                _ => {}
            }
            if depth == 0 { break; }
            self.at += 1;
        }
        if self.text.get(self.at) == Some(&b')') {
            self.at += 1;
            self.blank();
            if self.text.get(self.at) == Some(&b'(') { self.at += 1; found = self.argument(); }
        }
        self.at = at;
        found
    }

    fn template_text(&mut self) -> bool {
        while self.at < self.text.len() {
            match self.text[self.at] {
                b'\\' => self.at += 2,
                b'`' => { self.at += 1; return false; }
                b'$' if self.text.get(self.at + 1) == Some(&b'{') => { self.at += 2; return true; }
                _ => self.at += 1,
            }
        }
        self.at = self.text.len();
        false
    }

    fn regular_expression(&mut self) {
        let before = self.text[..self.at].trim_ascii_end();
        let asserted = before.strip_suffix(b"!").and_then(<[u8]>::last).is_some_and(|byte| is_ident(*byte) || b")]".contains(byte));
        let opens = before.last().is_none_or(|byte| !asserted && b"(,=:[!&|?{};+-*%^~>".contains(byte))
            || ["return", "typeof", "case", "throw", "yield", "await"].iter().any(|word| before.strip_suffix(word.as_bytes()).is_some_and(|rest| !rest.last().is_some_and(|byte| is_ident(*byte))));
        let mut end = self.at + 1;
        let mut class = false;
        while opens && end < self.text.len() && self.text[end] != b'\n' {
            match self.text[end] {
                b'\\' => end += 1,
                b'[' => class = true,
                b']' => class = false,
                b'/' if !class => { self.at = end + 1; return; }
                _ => {}
            }
            end += 1;
        }
        self.at += 1;
    }

    fn clause(&mut self, export: bool) -> Option<String> {
        let mut bound = false;
        loop {
            self.blank();
            let byte = *self.text.get(self.at)?;
            match byte {
                b'"' | b'\'' => return if bound || !export { self.quoted() } else { None },
                b'(' if !export => { self.at += 1; return self.argument(); }
                b'{' => { self.braces(); bound = true; }
                b'*' | b',' => { self.at += 1; bound = true; }
                _ if is_ident(byte) => {
                    let word = self.word().to_owned();
                    if export && !bound && word != "type" { return None; }
                    if word == "from" { bound = true; }
                    if !export { bound = true; }
                }
                _ => return None,
            }
        }
    }
}

/// 📥️ The module specifiers a source text names, in order of appearance.
pub fn specifiers(source: &str) -> Vec<String> { scan_source(source, true).0 }

/// 🏃️ The specifiers that remain once type-only declarations are erased.
pub fn value_specifiers(source: &str) -> Vec<String> { scan_source(source, false).0 }

/// 🎲️ Whether a source loads a module whose name is not one literal.
pub fn computed(source: &str) -> bool { scan_source(source, false).1 }

fn scan_source(source: &str, types: bool) -> (Vec<String>, bool) {
    let mut scan = Scan { text: source.as_bytes(), at: 0, computed: false };
    let mut found = Vec::new();
    let (mut depth, mut substitutions, mut muted) = (0usize, Vec::new(), None::<usize>);
    while scan.at < scan.text.len() {
        let byte = scan.text[scan.at];
        match byte {
            b'/' if matches!(scan.text.get(scan.at + 1), Some(b'/' | b'*')) => scan.blank(),
            b'/' => scan.regular_expression(),
            b'"' | b'\'' => scan.skip_literal(),
            b'`' => { scan.at += 1; if scan.template_text() { substitutions.push(depth); } }
            b'{' => { depth += 1; scan.at += 1; }
            b'}' if substitutions.last() == Some(&depth) => {
                substitutions.pop();
                scan.at += 1;
                if scan.template_text() { substitutions.push(depth); }
            }
            b'}' => { depth = depth.saturating_sub(1); if muted == Some(depth) { muted = None; } scan.at += 1; }
            b';' => { if muted == Some(depth) { muted = None; } scan.at += 1; }
            _ if !is_ident(byte) => scan.at += 1,
            _ => {
                let start = scan.at;
                let previous = if start == 0 { b' ' } else { scan.text[start - 1] };
                let word = scan.word().to_owned();
                if previous == b'.' && !scan.text[..start].ends_with(b"...") || is_ident(previous) { continue; }
                let specifier = match word.as_str() {
                    "if" => { if !types && scan.test_guard() { muted = muted.or(Some(depth)); } None }
                    "import" | "export" => {
                        let erased = !types && (scan.type_only() || word == "import" && scan.inline_types());
                        let specifier = scan.clause(word == "export");
                        if erased && word == "import" { scan.assignment(); }
                        let queried = !types && word == "import" && specifier.is_some() && (scan.type_member() || scan.text[..start].trim_ascii_end().ends_with(b"typeof"));
                        specifier.filter(|_| !erased && !queried)
                    }
                    "require" => {
                        scan.blank();
                        if scan.text.get(scan.at) == Some(&b'(') { scan.at += 1; scan.argument() } else { None }
                    }
                    "createRequire" => scan.factory_call(),
                    _ => None,
                };
                if muted.is_none() { found.extend(specifier); }
            }
        }
    }
    (found, scan.computed)
}

#[cfg(test)]
mod tests {
    use super::{specifiers, value_specifiers};
    use serde_json::{json, Value};
    use std::collections::BTreeSet;

    #[test]
    fn the_scanner_names_what_typescript_names() {
        let cases: Value = serde_json::from_str(include_str!("inputs/scanner.json")).unwrap();
        for case in cases["cases"].as_array().unwrap() {
            let source = case["source"].as_str().unwrap();
            let set = |found: Vec<String>| json!(found.into_iter().collect::<BTreeSet<_>>());
            assert_eq!(set(value_specifiers(source)), case["run"], "run: {}", case["name"]);
            assert_eq!(set(specifiers(source)), case["all"], "all: {}", case["name"]);
        }
    }
}
