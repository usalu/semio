//! 💬️ The `comment` rule: no line or block comment inside a definition. Docstrings in the native format, TODO items, region markers and tool directives stay.
//!
//! @see ../../🧬️schema/🔣️statutes.json (`rules`)

use super::Finding;
use semio_framework_repo_languages as languages;
use serde::Deserialize;
use std::collections::BTreeMap;

/// 🗨️ The `comment` rule as the catalog declares it.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommentRule {
    pub inline: String,
    pub block: String,
    pub languages: Vec<String>,
    pub containers: Vec<String>,
    pub member_lists: BTreeMap<String, Vec<String>>,
    pub exempt: Vec<String>,
}

#[derive(Clone, Copy, PartialEq)]
enum Frame {
    Container,
    Members,
    Body,
    Template,
}

/// 🧵️ The end of a quoted literal that opens at `at`: behind `quote`, or at the line end of a single-line literal.
fn quoted(bytes: &[u8], at: usize, quote: &[u8], escapes: bool, multiline: bool) -> usize {
    let mut index = at;
    while index < bytes.len() {
        if escapes && bytes[index] == b'\\' { index += 2; continue; }
        if bytes[index..].starts_with(quote) { return index + quote.len(); }
        if !multiline && bytes[index] == b'\n' { return index; }
        index += 1;
    }
    bytes.len()
}

/// 🎭️ The end of a template literal or of its text up to the next `${`, and whether an expression opened.
fn template(bytes: &[u8], at: usize) -> (usize, bool) {
    let mut index = at;
    while index < bytes.len() {
        match bytes[index] {
            b'\\' => index += 2,
            b'`' => return (index + 1, false),
            b'$' if bytes.get(index + 1) == Some(&b'{') => return (index + 2, true),
            _ => index += 1,
        }
    }
    (bytes.len(), false)
}

/// 🪢️ The end of a block comment whose opener ends at `at`.
fn block_end(bytes: &[u8], at: usize, nests: bool) -> usize {
    let (mut index, mut depth) = (at, 1);
    while index < bytes.len() {
        if bytes[index..].starts_with(b"*/") {
            index += 2;
            depth -= 1;
            if depth == 0 { return index; }
        } else if nests && bytes[index..].starts_with(b"/*") {
            index += 2;
            depth += 1;
        } else {
            index += 1;
        }
    }
    bytes.len()
}

/// 🧶️ The end of a Rust raw string that opens at `at`.
fn raw_string(bytes: &[u8], at: usize) -> Option<usize> {
    if bytes[at] != b'r' { return None; }
    let before = if at > 0 && bytes[at - 1] == b'b' { at - 1 } else { at };
    if before > 0 && (bytes[before - 1].is_ascii_alphanumeric() || bytes[before - 1] == b'_') { return None; }
    let hashes = bytes[at + 1..].iter().take_while(|byte| **byte == b'#').count();
    if bytes.get(at + 1 + hashes) != Some(&b'"') { return None; }
    let closer: Vec<u8> = std::iter::once(b'"').chain(std::iter::repeat(b'#').take(hashes)).collect();
    Some(quoted(bytes, at + 2 + hashes, &closer, false, true))
}

/// 🔤️ The end of the Rust character literal at `at`, or the next byte when the quote starts a lifetime.
fn character(bytes: &[u8], at: usize) -> usize {
    if bytes.get(at + 1) == Some(&b'\\') { return quoted(bytes, at + 1, b"'", true, false); }
    let width = match bytes.get(at + 1) { Some(0xf0..) => 4, Some(0xe0..) => 3, Some(0xc0..) => 2, _ => 1 };
    if bytes.get(at + 1 + width) == Some(&b'\'') { at + 2 + width } else { at + 1 }
}

/// ➗️ Whether a `/` after this code starts a regular expression.
fn starts_regex(code: &str) -> bool {
    let code = code.trim_end();
    let word = code.rsplit(|character: char| !character.is_ascii_alphanumeric() && character != '_').next().unwrap_or_default();
    ["return", "typeof", "case", "of", "in", "yield", "await", "throw", "else", "do"].contains(&word) || code.ends_with("=>") || code.chars().next_back().is_none_or(|last| "(,=:[!&|?{;+-*%~^".contains(last))
}

impl CommentRule {
    /// 🖼️ What the bracket behind the statement `head` opens.
    fn frame(&self, language: &str, head: &str) -> Frame {
        if head.contains('(') { return Frame::Body; }
        let has = |words: &[String]| head.split_whitespace().any(|token| words.iter().any(|word| word == token));
        if has(&self.containers) { return Frame::Container; }
        if self.member_lists.get(language).is_some_and(|words| has(words)) { Frame::Members } else { Frame::Body }
    }

    /// 🔎️ One finding per comment inside a definition of a file in a language the rule reads.
    pub fn check(&self, path: &str, content: &str) -> Vec<Finding> {
        let Some(language) = languages::language_for_path(path) else { return Vec::new() };
        let name = language.name.as_str();
        if !self.languages.iter().any(|known| known == name) { return Vec::new(); }
        let (python, rust, ecma, go, csharp) = (name == "python", name == "rust", name == "typescript", name == "go", name == "csharp");
        let bytes = content.as_bytes();
        let prefix = language.comment_prefix.as_bytes();
        let (mut at, mut line, mut counted, mut line_start, mut todo) = (0, 1i64, 0, 0, 0i64);
        let (mut frames, mut definitions, mut code, mut findings) = (Vec::new(), Vec::new(), String::new(), Vec::new());
        let mut indented = 0;
        while at < bytes.len() {
            for index in counted..at {
                if bytes[index] == b'\n' { line += 1; line_start = index + 1; }
            }
            counted = at;
            let rest = &bytes[at..];
            let byte = bytes[at];
            if python && at == line_start && frames.is_empty() {
                let full = content[at..].split('\n').next().unwrap_or_default();
                let trimmed = full.trim_start();
                if !trimmed.is_empty() && !trimmed.starts_with('#') {
                    indented = full.len() - trimmed.len();
                    definitions.retain(|known| *known < indented);
                    if ["def ", "class ", "async def "].iter().any(|keyword| trimmed.starts_with(keyword)) { definitions.push(indented); }
                }
            }
            let line_comment = rest.starts_with(prefix) && !(ecma && at > 0 && bytes[at - 1] == b':');
            let block_comment = !python && rest.starts_with(b"/*");
            if line_comment || block_comment {
                let end = if block_comment { block_end(bytes, at + 2, rust) } else { rest.iter().position(|byte| *byte == b'\n').map_or(bytes.len(), |length| at + length) };
                let text = &content[at..end];
                let body = text[if block_comment { 2 } else { prefix.len() }..].trim_start_matches(['*', '!', ' ', '\t']);
                let own_line = content[line_start..at].trim().is_empty();
                let docstring = if block_comment { (text.starts_with("/**") && text.len() > 4) || (rust && text.starts_with("/*!")) } else { (rust && (text.starts_with("//!") || (text.starts_with("///") && !text.starts_with("////")))) || (csharp && text.starts_with("///")) };
                let marked = body.starts_with("TODO") || (own_line && !block_comment && todo > 0 && line == todo + 1);
                if marked { todo = line; }
                let tool = ["#region", "#endregion"].iter().any(|marker| body.starts_with(marker)) || language.skip_directives.iter().chain(&self.exempt).any(|directive| body.starts_with(directive.as_str()));
                let inside = if python {
                    let indent = if own_line { at - line_start } else { indented };
                    !frames.is_empty() || definitions.iter().any(|known| *known < indent)
                } else {
                    frames.iter().any(|frame| *frame != Frame::Container)
                };
                let member = own_line && frames.last() == Some(&Frame::Members);
                if inside && !docstring && !member && !marked && !tool {
                    let statute = if block_comment { &self.block } else { &self.inline };
                    findings.push(Finding { line, excerpt: text.lines().next().unwrap_or_default().trim_end().to_string(), ..Finding::at(statute, path) });
                }
                at = end;
                continue;
            }
            if python && (rest.starts_with(b"\"\"\"") || rest.starts_with(b"'''")) {
                at = quoted(bytes, at + 3, &rest[..3], true, true);
            } else if let Some(end) = rust.then(|| raw_string(bytes, at)).flatten() {
                at = end;
            } else if csharp && (rest.starts_with(b"@\"") || rest.starts_with(b"$@\"")) {
                let mut end = quoted(bytes, at + if byte == b'$' { 3 } else { 2 }, b"\"", false, true);
                while bytes.get(end) == Some(&b'"') { end = quoted(bytes, end + 1, b"\"", false, true); }
                at = end;
            } else if byte == b'"' {
                at = quoted(bytes, at + 1, b"\"", true, rust);
            } else if byte == b'\'' {
                at = if rust { character(bytes, at) } else { quoted(bytes, at + 1, b"'", true, false) };
            } else if byte == b'`' && go {
                at = quoted(bytes, at + 1, b"`", false, true);
            } else if (byte == b'`' && ecma) || (byte == b'}' && frames.last() == Some(&Frame::Template)) {
                if byte == b'}' { frames.pop(); }
                let (end, opened) = template(bytes, at + 1);
                code.clear();
                if opened { frames.push(Frame::Template); } else { code.push('_'); }
                at = end;
            } else if ecma && byte == b'/' && rest.get(1) != Some(&b'>') && starts_regex(&code) {
                let (mut end, mut class) = (at + 1, false);
                while end < bytes.len() && bytes[end] != b'\n' && (class || bytes[end] != b'/') {
                    match bytes[end] { b'\\' => end += 1, b'[' => class = true, b']' => class = false, _ => {} }
                    end += 1;
                }
                at = end + 1;
            } else {
                match byte {
                    b'{' | b'(' | b'[' => {
                        frames.push(if byte == b'[' { Frame::Body } else { self.frame(name, &code) });
                        if byte == b'{' { code.clear(); } else { code.push(char::from(byte)); }
                    }
                    b'}' | b')' | b']' => {
                        frames.pop();
                        if byte == b')' { code.push(')'); } else { code.clear(); }
                    }
                    b';' => code.clear(),
                    _ if byte.is_ascii() => code.push(char::from(byte)),
                    _ => code.push('_'),
                }
                at += 1;
            }
        }
        findings
    }
}
