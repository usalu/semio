//! 🧵️ The module hold of the shared worktree replica in Rust, the twin of `./🟦️.ts`: a changed TypeScript or JavaScript module that lost an export another module still imports, or that imports a relative target that does not exist, is held back for at most `holdMilliseconds`, released at once when it is consistent, and published with a `module-inconsistent` finding after the bound. Every number comes from `./🧬️schema/🔣️.json`.
//! @see ./🧬️schema/🔣️.json

use serde_json::{json, Value};
use std::{collections::{BTreeMap, BTreeSet, HashMap}, sync::LazyLock};

const SCHEMA: &str = include_str!("🧬️schema/🔣️.json");
const TEXTS: &str = include_str!("📖️texts/🔣️.json");

static POLICY: LazyLock<Policy> = LazyLock::new(|| Policy::from_value(&serde_json::from_str::<Value>(SCHEMA).expect("module hold schema")["definitions"]["Policy"]["const"]));
static MESSAGES: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(TEXTS).expect("module hold texts")["messages"].clone());

/// 📐️ The numbers of the module hold.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Policy { pub hold_milliseconds: u64, pub maximum_bytes: u64, pub warm_files: usize, pub warm_visits: usize, pub finding_milliseconds: u64, pub finding_limit: usize, pub extensions: Vec<String> }

impl Policy {
    /// 🔬️ The policy of its schema constant.
    pub fn from_value(value: &Value) -> Self {
        let number = |key: &str| value[key].as_u64().unwrap_or_else(|| panic!("module hold policy {key}"));
        Self { hold_milliseconds: number("holdMilliseconds"), maximum_bytes: number("maximumBytes"), warm_files: number("warmFiles") as usize, warm_visits: number("warmVisits") as usize, finding_milliseconds: number("findingMilliseconds"), finding_limit: number("findingLimit") as usize, extensions: value["extensions"].as_array().expect("extensions").iter().map(|item| item.as_str().expect("extension").to_owned()).collect() }
    }

    /// 📐️ The policy of the schema.
    pub fn standard() -> &'static Self { &POLICY }

    /// 🧾️ Tells whether a path is a module the hold reads: an extension of the policy and a size below the bound.
    pub fn eligible(&self, path: &str, bytes: u64) -> bool {
        bytes <= self.maximum_bytes && !path.contains("node_modules/") && !path.starts_with(".cache/") && !path.starts_with(".git/") && self.extensions.iter().any(|extension| path.ends_with(extension.as_str()))
    }
}

/// 📦️ One import: the specifier and the names taken from it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Import { pub spec: String, pub names: Vec<String> }

/// 📦️ What a module declares: its sorted exports, whether that set is open, and its imports.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Facts { pub exports: Vec<String>, pub open: bool, pub imports: Vec<Import> }

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind { Word, Str, Punct }

struct Token { kind: Kind, text: String }

fn identifier(char: char) -> bool { char as u32 > 127 || char == '$' || char == '_' || char.is_ascii_alphanumeric() }

fn tokenize(source: &str) -> Vec<Token> {
    let chars: Vec<char> = source.chars().collect();
    let (size, mut out, mut at) = (chars.len(), Vec::new(), 0usize);
    while at < size {
        let char = chars[at];
        if char == '/' && chars.get(at + 1) == Some(&'/') { while at < size && chars[at] != '\n' { at += 1; } continue; }
        if char == '/' && chars.get(at + 1) == Some(&'*') {
            at += 2;
            while at < size && !(chars[at] == '*' && chars.get(at + 1) == Some(&'/')) { at += 1; }
            at = if at >= size { size } else { at + 2 };
            continue;
        }
        if char == '"' || char == '\'' {
            let (mut cursor, mut text) = (at + 1, String::new());
            while cursor < size && chars[cursor] != char && chars[cursor] != '\n' {
                if chars[cursor] == '\\' { cursor += 2; continue; }
                text.push(chars[cursor]);
                cursor += 1;
            }
            at = cursor + 1;
            out.push(Token { kind: Kind::Str, text });
            continue;
        }
        if char == '`' {
            let mut cursor = at + 1;
            while cursor < size && chars[cursor] != '`' { if chars[cursor] == '\\' { cursor += 1; } cursor += 1; }
            at = cursor + 1;
            out.push(Token { kind: Kind::Str, text: String::new() });
            continue;
        }
        if identifier(char) {
            let mut cursor = at + 1;
            while cursor < size && identifier(chars[cursor]) { cursor += 1; }
            out.push(Token { kind: Kind::Word, text: chars[at..cursor].iter().collect() });
            at = cursor;
            continue;
        }
        if char == ' ' || char == '\t' || char == '\n' || char == '\r' { at += 1; continue; }
        out.push(Token { kind: Kind::Punct, text: char.to_string() });
        at += 1;
    }
    out
}

struct Tokens(Vec<Token>);

impl Tokens {
    fn word(&self, index: usize, text: Option<&str>) -> bool { self.0.get(index).is_some_and(|token| token.kind == Kind::Word && text.is_none_or(|text| token.text == text)) }
    fn punct(&self, index: usize, text: &str) -> bool { self.0.get(index).is_some_and(|token| token.kind == Kind::Punct && token.text == text) }
    fn string(&self, index: usize) -> bool { self.0.get(index).is_some_and(|token| token.kind == Kind::Str) }
    fn name(&self, index: usize) -> bool { self.word(index, None) || self.string(index) }
    fn text(&self, index: usize) -> String { self.0[index].text.clone() }

    fn named(&self, from: usize) -> (Vec<(String, String)>, usize) {
        let (mut names, mut at) = (Vec::new(), from + 1);
        while at < self.0.len() && !self.punct(at, "}") {
            if self.punct(at, ",") { at += 1; continue; }
            if self.word(at, Some("type")) && self.name(at + 1) && !self.word(at + 1, Some("as")) { at += 1; }
            if !self.name(at) { at += 1; continue; }
            let original = self.text(at);
            at += 1;
            let mut exported = original.clone();
            if self.word(at, Some("as")) && self.name(at + 1) { exported = self.text(at + 1); at += 2; }
            names.push((original, exported));
        }
        (names, at + 1)
    }
}

/// 🔬️ Reads the exports and the imports of a module source; a statement it does not understand adds nothing, so the facts only under-report.
pub fn parse(source: &str) -> Facts {
    let tokens = Tokens(tokenize(source));
    let (mut exports, mut imports, mut open) = (BTreeSet::new(), Vec::new(), false);
    let mut index = 0usize;
    while index < tokens.0.len() {
        if tokens.word(index, Some("import")) {
            if tokens.punct(index + 1, "(") || tokens.punct(index + 1, ".") { index += 1; continue; }
            if tokens.string(index + 1) { imports.push(Import { spec: tokens.text(index + 1), names: vec![] }); index += 2; continue; }
            let (mut at, mut taken) = (index + 1, Vec::new());
            if tokens.word(at, Some("type")) && !tokens.word(at + 1, Some("from")) && !tokens.punct(at + 1, ",") { at += 1; }
            if tokens.word(at, None) && !(tokens.word(at, Some("from")) && tokens.string(at + 1)) {
                taken.push("default".to_owned());
                at += 1;
                if tokens.punct(at, ",") { at += 1; }
            }
            if tokens.punct(at, "*") { at += 3; }
            else if tokens.punct(at, "{") { let (list, next) = tokens.named(at); taken.extend(list.into_iter().map(|item| item.0)); at = next; }
            if tokens.word(at, Some("from")) && tokens.string(at + 1) { imports.push(Import { spec: tokens.text(at + 1), names: taken }); index = at + 2; continue; }
            index += 1;
            continue;
        }
        if !tokens.word(index, Some("export")) { index += 1; continue; }
        let mut at = index + 1;
        index += 1;
        if tokens.word(at, Some("default")) { exports.insert("default".to_owned()); continue; }
        if tokens.punct(at, "*") {
            at += 1;
            if tokens.word(at, Some("as")) && tokens.name(at + 1) { exports.insert(tokens.text(at + 1)); at += 2; } else { open = true; }
            if tokens.word(at, Some("from")) && tokens.string(at + 1) { imports.push(Import { spec: tokens.text(at + 1), names: vec![] }); index = at + 2; }
            continue;
        }
        if tokens.word(at, Some("type")) && tokens.punct(at + 1, "{") { at += 1; }
        if tokens.punct(at, "{") {
            let (list, next) = tokens.named(at);
            for item in &list { exports.insert(item.1.clone()); }
            at = next;
            if tokens.word(at, Some("from")) && tokens.string(at + 1) { imports.push(Import { spec: tokens.text(at + 1), names: list.into_iter().map(|item| item.0).collect() }); index = at + 2; }
            continue;
        }
        while tokens.word(at, Some("declare")) || tokens.word(at, Some("async")) || tokens.word(at, Some("abstract")) { at += 1; }
        if tokens.word(at, Some("const")) && tokens.word(at + 1, Some("enum")) { at += 1; }
        if tokens.word(at, Some("function")) {
            at += 1;
            if tokens.punct(at, "*") { at += 1; }
            if tokens.word(at, None) { exports.insert(tokens.text(at)); }
            continue;
        }
        if ["class", "interface", "type", "enum", "namespace", "module"].iter().any(|word| tokens.word(at, Some(word))) {
            at += 1;
            if tokens.word(at, None) { exports.insert(tokens.text(at)); }
            continue;
        }
        if ["const", "let", "var"].iter().any(|word| tokens.word(at, Some(word))) {
            at += 1;
            if tokens.punct(at, "{") || tokens.punct(at, "[") { open = true; } else if tokens.word(at, None) { exports.insert(tokens.text(at)); }
        }
    }
    Facts { exports: exports.into_iter().collect(), open, imports }
}

const KNOWN_EXTENSIONS: [&str; 9] = [".ts", ".tsx", ".mts", ".cts", ".js", ".jsx", ".mjs", ".cjs", ".json"];

/// 🧭️ The tree paths a relative import specifier of `importer` may mean: the spelled path, its TypeScript twin for a JavaScript spelling, and the usual extensions and index files for a bare one. Bare package specifiers have none.
pub fn candidates(importer: &str, spec: &str) -> Vec<String> {
    if !(spec == "." || spec == ".." || spec.starts_with("./") || spec.starts_with("../")) { return vec![]; }
    let mut parts: Vec<&str> = importer.split('/').collect();
    parts.pop();
    for segment in spec.split('/') {
        if segment.is_empty() || segment == "." { continue; }
        if segment == ".." { if parts.is_empty() { return vec![]; } parts.pop(); } else { parts.push(segment); }
    }
    let base = parts.join("/");
    if base.is_empty() { return vec![]; }
    let (dot, slash) = (base.rfind('.'), base.rfind('/'));
    let extension = match (dot, slash) { (Some(dot), Some(slash)) if dot > slash => &base[dot..], (Some(dot), None) => &base[dot..], _ => "" };
    let mut out = vec![base.clone()];
    let swaps: &[&str] = match extension { ".js" => &[".ts", ".tsx"], ".jsx" => &[".tsx"], ".mjs" => &[".mts"], ".cjs" => &[".cts"], _ => &[] };
    if !swaps.is_empty() { let stem = &base[..base.len() - extension.len()]; for swap in swaps { out.push(format!("{stem}{swap}")); } }
    else if !KNOWN_EXTENSIONS.contains(&extension) { for suffix in [".ts", ".tsx", ".mts", ".js", ".mjs", ".json", "/index.ts", "/index.js"] { out.push(format!("{base}{suffix}")); } }
    out
}

/// 🧾️ Tells whether a path is read for its syntax: a family (script extension of the policy, `.rs`, `.json`) and a size below the bound.
pub fn syntax_eligible(policy: &Policy, path: &str, bytes: u64) -> bool {
    bytes <= policy.maximum_bytes && !path.contains("node_modules/") && !path.starts_with(".cache/") && !path.starts_with(".git/") && family(policy, path).is_some()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Family { Script, Rust, Json }

fn family(policy: &Policy, path: &str) -> Option<Family> {
    if policy.extensions.iter().any(|extension| path.ends_with(extension.as_str())) { Some(Family::Script) }
    else if path.ends_with(".rs") { Some(Family::Rust) }
    else if path.ends_with(".json") { Some(Family::Json) }
    else { None }
}

struct Frame { c: char, line: usize, col: usize, tl: usize, tc: usize }

fn closer(open: char) -> char { match open { '(' => ')', '[' => ']', _ => '}' } }

fn word_char(c: char) -> bool { c as u32 > 127 || c == '$' || c == '_' || c.is_ascii_alphanumeric() }

fn word_start(c: char) -> bool { c as u32 > 127 || c == '$' || c == '_' || c.is_ascii_alphabetic() }

struct Cursor { chars: Vec<char>, i: usize, line: usize, col: usize }

impl Cursor {
    fn new(text: &str) -> Self { Self { chars: text.chars().collect(), i: 0, line: 1, col: 1 } }
    fn at(&self, offset: usize) -> char { self.chars.get(self.i + offset).copied().unwrap_or('\0') }
    fn more(&self) -> bool { self.i < self.chars.len() }
    fn step(&mut self) { if self.at(0) == '\n' { self.line += 1; self.col = 1; } else { self.col += 1; } self.i += 1; }
    fn starts_with(&self, text: &str) -> bool { self.i + text.chars().count() <= self.chars.len() && text.chars().enumerate().all(|(offset, c)| self.at(offset) == c) }
}

fn template(cursor: &mut Cursor, stack: &mut Vec<Frame>, start_line: usize, start_col: usize) -> Option<String> {
    while cursor.more() {
        let ch = cursor.at(0);
        if ch == '\\' { cursor.step(); if cursor.more() { cursor.step(); } continue; }
        if ch == '`' { cursor.step(); return None; }
        if ch == '$' && cursor.at(1) == '{' { stack.push(Frame { c: 'T', line: cursor.line, col: cursor.col, tl: start_line, tc: start_col }); cursor.step(); cursor.step(); return None; }
        cursor.step();
    }
    Some(format!("unterminated-string at {start_line}:{start_col}"))
}

const REGEX_AFTER_WORD: [&str; 13] = ["return", "typeof", "case", "in", "of", "delete", "void", "throw", "new", "else", "do", "yield", "await"];
const REGEX_AFTER_CHAR: &str = "(,=:[&|?{};+-*%<>~^";

fn scan_script(text: &str) -> Option<String> {
    let mut cursor = Cursor::new(text);
    let (mut stack, mut prev, mut prev2, mut word): (Vec<Frame>, char, char, String) = (Vec::new(), '\0', '\0', String::new());
    while cursor.more() {
        let ch = cursor.at(0);
        if ch == '/' && cursor.at(1) == '/' { while cursor.more() && cursor.at(0) != '\n' { cursor.step(); } continue; }
        if ch == '/' && cursor.at(1) == '*' {
            let (start_line, start_col) = (cursor.line, cursor.col);
            cursor.step(); cursor.step();
            let mut closed = false;
            while cursor.more() { if cursor.at(0) == '*' && cursor.at(1) == '/' { cursor.step(); cursor.step(); closed = true; break; } cursor.step(); }
            if !closed { return Some(format!("unterminated-comment at {start_line}:{start_col}")); }
            continue;
        }
        if ch == '"' || ch == '\'' {
            let (start_line, start_col) = (cursor.line, cursor.col);
            cursor.step();
            let mut closed = false;
            while cursor.more() && cursor.at(0) != '\n' {
                if cursor.at(0) == '\\' { cursor.step(); if cursor.more() { cursor.step(); } continue; }
                if cursor.at(0) == ch { cursor.step(); closed = true; break; }
                cursor.step();
            }
            if !closed { return Some(format!("unterminated-string at {start_line}:{start_col}")); }
            prev2 = prev; prev = 'a'; word.clear();
            continue;
        }
        if ch == '`' {
            let (start_line, start_col) = (cursor.line, cursor.col);
            cursor.step();
            if let Some(error) = template(&mut cursor, &mut stack, start_line, start_col) { return Some(error); }
            prev2 = prev; prev = 'a'; word.clear();
            continue;
        }
        if ch == '(' || ch == '[' || ch == '{' { stack.push(Frame { c: ch, line: cursor.line, col: cursor.col, tl: 0, tc: 0 }); cursor.step(); prev2 = prev; prev = ch; word.clear(); continue; }
        if ch == ')' || ch == ']' || ch == '}' {
            let Some(top) = stack.pop() else { return Some(format!("unexpected-delimiter {ch} at {}:{}", cursor.line, cursor.col)) };
            if top.c == 'T' {
                if ch != '}' { return Some(format!("mismatched-delimiter {ch} at {}:{}", cursor.line, cursor.col)); }
                cursor.step();
                if let Some(error) = template(&mut cursor, &mut stack, top.tl, top.tc) { return Some(error); }
                prev2 = prev; prev = 'a'; word.clear();
                continue;
            }
            if closer(top.c) != ch { return Some(format!("mismatched-delimiter {ch} at {}:{}", cursor.line, cursor.col)); }
            cursor.step(); prev2 = prev; prev = ch; word.clear();
            continue;
        }
        if ch == '/' {
            let regex = prev == '\0' || REGEX_AFTER_CHAR.contains(prev) || (prev == '!' && !(prev2 != '\0' && "a)]".contains(prev2))) || (prev == 'a' && REGEX_AFTER_WORD.contains(&word.as_str()));
            if regex {
                let saved = (cursor.i, cursor.line, cursor.col);
                cursor.step();
                let (mut in_class, mut closed) = (false, false);
                while cursor.more() && cursor.at(0) != '\n' {
                    let c = cursor.at(0);
                    if c == '\\' { cursor.step(); if cursor.more() && cursor.at(0) != '\n' { cursor.step(); } continue; }
                    if c == '[' { in_class = true; } else if c == ']' { in_class = false; } else if c == '/' && !in_class { cursor.step(); closed = true; break; }
                    cursor.step();
                }
                if closed { prev2 = prev; prev = 'a'; word.clear(); continue; }
                (cursor.i, cursor.line, cursor.col) = saved;
            }
            cursor.step(); prev2 = prev; prev = '/'; word.clear();
            continue;
        }
        if word_start(ch) || ch.is_ascii_digit() {
            let from = cursor.i;
            while cursor.more() && word_char(cursor.at(0)) { cursor.step(); }
            word = cursor.chars[from..cursor.i].iter().collect();
            prev2 = prev;
            prev = 'a';
            continue;
        }
        if ch == ' ' || ch == '\t' || ch == '\n' || ch == '\r' { cursor.step(); continue; }
        prev2 = prev; prev = ch; word.clear(); cursor.step();
    }
    let top = stack.pop()?;
    Some(if top.c == 'T' { format!("unterminated-string at {}:{}", top.tl, top.tc) } else { format!("unclosed-delimiter {} at {}:{}", top.c, top.line, top.col) })
}

fn scan_rust(text: &str) -> Option<String> {
    let mut cursor = Cursor::new(text);
    let mut stack: Vec<Frame> = Vec::new();
    while cursor.more() {
        let ch = cursor.at(0);
        if ch == '/' && cursor.at(1) == '/' { while cursor.more() && cursor.at(0) != '\n' { cursor.step(); } continue; }
        if ch == '/' && cursor.at(1) == '*' {
            let (start_line, start_col, mut depth) = (cursor.line, cursor.col, 0i32);
            while cursor.more() {
                if cursor.at(0) == '/' && cursor.at(1) == '*' { depth += 1; cursor.step(); cursor.step(); continue; }
                if cursor.at(0) == '*' && cursor.at(1) == '/' { depth -= 1; cursor.step(); cursor.step(); if depth == 0 { break; } continue; }
                cursor.step();
            }
            if depth != 0 { return Some(format!("unterminated-comment at {start_line}:{start_col}")); }
            continue;
        }
        if ch == '"' {
            let (start_line, start_col) = (cursor.line, cursor.col);
            cursor.step();
            let mut closed = false;
            while cursor.more() {
                if cursor.at(0) == '\\' { cursor.step(); if cursor.more() { cursor.step(); } continue; }
                if cursor.at(0) == '"' { cursor.step(); closed = true; break; }
                cursor.step();
            }
            if !closed { return Some(format!("unterminated-string at {start_line}:{start_col}")); }
            continue;
        }
        if ch == '\'' {
            if cursor.at(1) == '\\' {
                cursor.step(); cursor.step(); if cursor.more() { cursor.step(); }
                let mut guard = 0;
                while cursor.more() && cursor.at(0) != '\'' && cursor.at(0) != '\n' && guard < 12 { cursor.step(); guard += 1; }
                if cursor.at(0) == '\'' { cursor.step(); }
                continue;
            }
            if cursor.i + 2 < cursor.chars.len() && cursor.at(2) == '\'' && cursor.at(1) != '\n' { cursor.step(); cursor.step(); cursor.step(); continue; }
            cursor.step();
            continue;
        }
        if ch == '(' || ch == '[' || ch == '{' { stack.push(Frame { c: ch, line: cursor.line, col: cursor.col, tl: 0, tc: 0 }); cursor.step(); continue; }
        if ch == ')' || ch == ']' || ch == '}' {
            let Some(top) = stack.pop() else { return Some(format!("unexpected-delimiter {ch} at {}:{}", cursor.line, cursor.col)) };
            if closer(top.c) != ch { return Some(format!("mismatched-delimiter {ch} at {}:{}", cursor.line, cursor.col)); }
            cursor.step();
            continue;
        }
        if word_start(ch) {
            let (from, start_line, start_col) = (cursor.i, cursor.line, cursor.col);
            while cursor.more() && word_char(cursor.at(0)) { cursor.step(); }
            let run: String = cursor.chars[from..cursor.i].iter().collect();
            if run == "r" || run == "br" || run == "cr" {
                let (mut offset, mut hashes) = (0usize, 0usize);
                while cursor.at(offset) == '#' { hashes += 1; offset += 1; }
                if cursor.at(offset) == '"' {
                    for _ in 0..=offset { cursor.step(); }
                    let close = format!("\"{}", "#".repeat(hashes));
                    let mut closed = false;
                    while cursor.more() { if cursor.starts_with(&close) { for _ in 0..close.chars().count() { cursor.step(); } closed = true; break; } cursor.step(); }
                    if !closed { return Some(format!("unterminated-string at {start_line}:{start_col}")); }
                }
            }
            continue;
        }
        cursor.step();
    }
    let top = stack.pop()?;
    Some(format!("unclosed-delimiter {} at {}:{}", top.c, top.line, top.col))
}

/// 🩻️ The syntax error of a file, or `None` when it parses: the structural scan of its family (the same as in TypeScript, which adds the Bun transpiler as a second opinion for scripts); JSON is parsed strictly (`invalid-json`). Other files are never judged, and neither is a file of NUL bytes only (torn storage after a power loss, restored from the store by the apply path, never an edit in progress).
pub fn syntax_error(policy: &Policy, path: &str, text: &str) -> Option<String> {
    let family = family(policy, path)?;
    if !text.is_empty() && text.bytes().all(|byte| byte == 0) {
        return None;
    }
    match family {
        Family::Json => serde_json::from_str::<Value>(text).err().map(|_| "invalid-json".to_owned()),
        Family::Rust => scan_rust(text),
        Family::Script => scan_script(text),
    }
}

/// ⚖️ What the index finds in a module: consistent, a lost export that a live importer still takes, or a relative import without a target.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verdict { pub reason: &'static str, pub detail: Option<String>, pub importer: Option<String> }

/// 🗂️ The incremental export and import index: what every module exported when it was last published, and which module imports which names from which target.
#[derive(Default)]
pub struct Index { baseline: HashMap<String, Vec<String>>, specs: HashMap<String, BTreeSet<String>>, reverse: HashMap<String, BTreeMap<String, BTreeSet<String>>>, keys: HashMap<String, Vec<String>> }

impl Index {
    /// 👁️ Records the imports of the current disk content of a module, replacing its earlier ones.
    pub fn observe(&mut self, path: &str, facts: &Facts) {
        for key in self.keys.remove(path).unwrap_or_default() {
            if let Some(row) = self.reverse.get_mut(&key) { row.remove(path); if row.is_empty() { self.reverse.remove(&key); } }
        }
        let mut keys = Vec::new();
        for item in &facts.imports {
            for candidate in candidates(path, &item.spec) {
                let row = self.reverse.entry(candidate.clone()).or_default();
                if !row.contains_key(path) { keys.push(candidate); }
                row.entry(path.to_owned()).or_default().extend(item.names.iter().cloned());
            }
        }
        self.keys.insert(path.to_owned(), keys);
    }

    /// 📌️ Remembers the exports of the published content of a module.
    pub fn commit(&mut self, path: &str, facts: &Facts) { self.baseline.insert(path.to_owned(), facts.exports.clone()); self.specs.insert(path.to_owned(), facts.imports.iter().map(|item| item.spec.clone()).collect()); }

    /// 🔎️ The importer with the smallest path that still exists and imports `path`.
    pub fn live_importer(&self, path: &str, exists: &dyn Fn(&str) -> bool) -> Option<String> {
        self.reverse.get(path)?.keys().find(|from| from.as_str() != path && exists(from)).cloned()
    }

    /// 🕳️ Forgets what a deleted module exported and imported.
    pub fn forget(&mut self, path: &str) { self.baseline.remove(path); self.specs.remove(path); self.observe(path, &Facts::default()); }

    /// ⚖️ Judges the new content of a module against what was published and what the tree imports.
    pub fn judge(&self, path: &str, facts: &Facts, exists: &dyn Fn(&str) -> bool) -> Verdict {
        if let (Some(before), false, Some(row)) = (self.baseline.get(path), facts.open, self.reverse.get(path)) {
            for name in before {
                if facts.exports.contains(name) { continue; }
                if let Some(importer) = row.iter().find(|(from, names)| from.as_str() != path && names.contains(name) && exists(from)).map(|(from, _)| from.clone()) {
                    return Verdict { reason: "lost-export", detail: Some(name.clone()), importer: Some(importer) };
                }
            }
        }
        let known = self.specs.get(path);
        for item in &facts.imports {
            if known.is_some_and(|specs| specs.contains(&item.spec)) { continue; }
            let paths = candidates(path, &item.spec);
            if !paths.is_empty() && !paths.iter().any(|candidate| exists(candidate)) { return Verdict { reason: "missing-import", detail: Some(item.spec.clone()), importer: None }; }
        }
        Verdict { reason: "consistent", detail: None, importer: None }
    }
}

/// 🚦️ What happens with a changed module now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision { pub action: &'static str, pub verdict: Verdict, pub released: bool }

impl Decision {
    /// 🔬️ The JSON object of the fixture.
    pub fn to_value(&self) -> Value { json!({"action": self.action, "reason": self.verdict.reason, "detail": self.verdict.detail, "importer": self.verdict.importer, "released": self.released}) }
}

struct Forced { since_ms: u64, verdict: Verdict }

/// 🛑️ The hold of the half-finished modules of one replica.
pub struct Hold { pub index: Index, policy: Policy, held: HashMap<String, u64>, forced: BTreeMap<String, Forced>, broken: BTreeSet<String> }

impl Default for Hold { fn default() -> Self { Self::new(Policy::standard().clone()) } }

impl Hold {
    /// 🆕️ A hold with the given policy.
    pub fn new(policy: Policy) -> Self { Self { index: Index::default(), policy, held: HashMap::new(), forced: BTreeMap::new(), broken: BTreeSet::new() } }

    /// 🚦️ Decides what happens with a changed module now: it passes when consistent (and its content becomes the published baseline), waits while it is not, and is forced through when the wait reached the bound.
    pub fn decide(&mut self, path: &str, facts: &Facts, exists: &dyn Fn(&str) -> bool, now: u64) -> Decision {
        self.index.observe(path, facts);
        let verdict = self.index.judge(path, facts, exists);
        self.broken.remove(path);
        self.settle(path, verdict, now, |index| index.commit(path, facts))
    }

    /// 🗑️ Decides what happens with the delete of a module now: it passes when no live module imports it any more (the index forgets it), waits while one does, and is forced through at the bound.
    pub fn decide_delete(&mut self, path: &str, exists: &dyn Fn(&str) -> bool, now: u64) -> Decision {
        let verdict = match self.index.live_importer(path, exists) { None => Verdict { reason: "consistent", detail: None, importer: None }, Some(importer) => Verdict { reason: "deleted-module", detail: None, importer: Some(importer) } };
        self.settle(path, verdict, now, |index| index.forget(path))
    }

    /// 🩻️ Decides what happens with a file whose syntax was checked: it passes when it parses (and its earlier syntax hold ends), waits while it does not, and is forced through at the bound. A file that was already published unparsable is not held again.
    pub fn decide_syntax(&mut self, path: &str, error: Option<&str>, now: u64) -> Decision {
        let consistent = Verdict { reason: "consistent", detail: None, importer: None };
        match error {
            None => { self.broken.remove(path); self.settle(path, consistent, now, |_| {}) }
            Some(_) if self.broken.contains(path) => self.settle(path, consistent, now, |_| {}),
            Some(error) => {
                let verdict = Verdict { reason: "syntax-error", detail: Some(error.to_owned()), importer: None };
                let decision = self.settle(path, verdict, now, |_| {});
                if decision.action == "force" { self.broken.insert(path.to_owned()); }
                decision
            }
        }
    }

    fn settle(&mut self, path: &str, verdict: Verdict, now: u64, commit: impl FnOnce(&mut Index)) -> Decision {
        let was = self.held.get(path).copied();
        if verdict.reason == "consistent" {
            self.held.remove(path);
            self.forced.remove(path);
            commit(&mut self.index);
            return Decision { action: "pass", verdict, released: was.is_some() };
        }
        let since = was.unwrap_or(now);
        if now.saturating_sub(since) >= self.policy.hold_milliseconds {
            self.held.remove(path);
            self.forced.insert(path.to_owned(), Forced { since_ms: since, verdict: verdict.clone() });
            commit(&mut self.index);
            return Decision { action: "force", verdict, released: false };
        }
        self.held.insert(path.to_owned(), since);
        Decision { action: "hold", verdict, released: false }
    }

    /// 🩺️ The bilingual findings of the modules published inconsistent, oldest first; a finding ends when the module is consistent again or after the policy age.
    pub fn findings(&mut self, origin: &str, now: u64) -> Vec<Value> {
        let age = self.policy.finding_milliseconds + self.policy.hold_milliseconds;
        self.forced.retain(|_, row| now.saturating_sub(row.since_ms) < age);
        let mut rows: Vec<(&String, &Forced)> = self.forced.iter().collect();
        rows.sort_by(|left, right| left.1.since_ms.cmp(&right.1.since_ms).then_with(|| left.0.cmp(right.0)));
        rows.into_iter().take(self.policy.finding_limit).map(|(path, row)| {
            let variables = [("path", path.clone()), ("detail", row.verdict.detail.clone().unwrap_or_default()), ("importer", row.verdict.importer.clone().unwrap_or_default()), ("seconds", ((self.policy.hold_milliseconds + 500) / 1000).to_string())];
            let key = format!("finding.module-inconsistent.{}", row.verdict.reason);
            let sample: Vec<String> = match &row.verdict.importer { Some(importer) => vec![path.clone(), importer.clone()], None => vec![path.clone()] };
            json!({"version": 1, "kind": "module-inconsistent", "origin": origin, "reason": row.verdict.reason, "count": 1, "sinceMs": row.since_ms, "sample": sample, "en": text("en", &key, &variables), "de": text("de", &key, &variables)})
        }).collect()
    }

    /// 📊️ How many modules wait.
    pub fn waiting(&self) -> usize { self.held.len() }
}

/// 💬️ Renders one catalogue message in one language; no language is assumed.
pub fn text(language: &str, key: &str, variables: &[(&str, String)]) -> String {
    let message = MESSAGES[key][language].as_str().unwrap_or_else(|| panic!("declared module hold message required: {key}"));
    let (mut out, mut rest) = (String::new(), message);
    while let Some(open) = rest.find('{') {
        let close = rest[open..].find('}').map(|offset| open + offset).unwrap_or_else(|| panic!("unclosed variable in {key}"));
        out.push_str(&rest[..open]);
        out.push_str(&variables.iter().find(|(name, _)| *name == &rest[open + 1..close]).unwrap_or_else(|| panic!("module hold message variable missing: {}", &rest[open + 1..close])).1);
        rest = &rest[close + 1..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
