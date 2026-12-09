//! 📥️ Static module specifier scan of ECMAScript sources without a compiler: import and re-export declarations, dynamic `import()` and `require()` calls.

fn is_ident(byte: u8) -> bool { byte == b'_' || byte == b'$' || byte.is_ascii_alphanumeric() || byte >= 0x80 }

struct Scan<'a> { text: &'a [u8], at: usize }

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
        std::str::from_utf8(&self.text[start..end]).ok().map(str::to_owned)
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
                _ => {}
            }
            self.at += 1;
        }
    }

    fn clause(&mut self, export: bool) -> Option<String> {
        let mut bound = false;
        loop {
            self.blank();
            let byte = *self.text.get(self.at)?;
            match byte {
                b'"' | b'\'' => return if bound || !export { self.quoted() } else { None },
                b'(' if !export => { self.at += 1; self.blank(); return self.quoted(); }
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
pub fn specifiers(source: &str) -> Vec<String> {
    let mut scan = Scan { text: source.as_bytes(), at: 0 };
    let mut found = Vec::new();
    while scan.at < scan.text.len() {
        let byte = scan.text[scan.at];
        if byte == b'/' && matches!(scan.text.get(scan.at + 1), Some(b'/' | b'*')) { scan.blank(); continue; }
        if byte == b'"' || byte == b'\'' || byte == b'`' { scan.skip_literal(); continue; }
        if !is_ident(byte) { scan.at += 1; continue; }
        let start = scan.at;
        let previous = if start == 0 { b' ' } else { scan.text[start - 1] };
        let word = scan.word().to_owned();
        if previous == b'.' || is_ident(previous) { continue; }
        match word.as_str() {
            "import" | "export" => { if let Some(specifier) = scan.clause(word == "export") { found.push(specifier); } }
            "require" => {
                scan.blank();
                if scan.text.get(scan.at) == Some(&b'(') { scan.at += 1; scan.blank(); if let Some(specifier) = scan.quoted() { found.push(specifier); } }
            }
            _ => {}
        }
    }
    found
}
