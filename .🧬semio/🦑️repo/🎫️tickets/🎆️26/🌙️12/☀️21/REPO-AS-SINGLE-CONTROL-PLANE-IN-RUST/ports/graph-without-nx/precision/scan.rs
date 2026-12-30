//! 🔍️ The text scanners of the precision engine: globs, script commands, manifests, dispatchers, routers and JSONC.

use super::{normalize, Host};
use serde_json::Value;
use std::collections::BTreeSet;

/// 📂️ Whether a path matches one input glob (`*`, `**`, `?`, `{a,b}`).
pub fn glob_matches(pattern: &str, path: &str) -> bool {
    fn expand(pattern: &str) -> Vec<String> {
        let Some(open) = pattern.find('{') else { return vec![pattern.to_owned()] };
        let (mut depth, mut from, mut choices) = (0usize, open + 1, Vec::new());
        for (at, mark) in pattern.char_indices().skip_while(|(at, _)| *at < open) {
            match mark {
                '{' => depth += 1,
                ',' if depth == 1 => { choices.push(&pattern[from..at]); from = at + 1; }
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        choices.push(&pattern[from..at]);
                        return choices.iter().flat_map(|choice| expand(&format!("{}{choice}{}", &pattern[..open], &pattern[at + 1..]))).collect();
                    }
                }
                _ => {}
            }
        }
        vec![pattern.to_owned()]
    }
    fn matches(pattern: &[char], path: &[char]) -> bool {
        match pattern {
            [] => path.is_empty(),
            ['*', '*', '/', rest @ ..] => matches(rest, path) || (0..path.len()).any(|at| path[at] == '/' && matches(rest, &path[at + 1..])),
            ['*', '*', rest @ ..] => (0..=path.len()).any(|at| matches(rest, &path[at..])),
            ['*', rest @ ..] => (0..=path.len()).take_while(|at| *at == 0 || path[at - 1] != '/').any(|at| matches(rest, &path[at..])),
            ['?', rest @ ..] => path.first().is_some_and(|held| *held != '/') && matches(rest, &path[1..]),
            [mark, rest @ ..] => path.first() == Some(mark) && matches(rest, &path[1..]),
        }
    }
    let path: Vec<char> = path.chars().collect();
    expand(pattern).iter().any(|pattern| matches(&pattern.chars().collect::<Vec<_>>(), &path))
}

/// 🌀️ The words of a script command, honoring single and double quotes.
pub fn command_tokens(command: &str) -> Vec<String> {
    let (mut tokens, mut rest) = (Vec::new(), command.trim_start());
    while let Some(first) = rest.chars().next() {
        let quoted = matches!(first, '"' | '\'').then(|| rest[1..].find(first)).flatten();
        let end = match quoted {
            Some(end) => { tokens.push(rest[1..1 + end].to_owned()); end + 2 }
            None => { let end = rest.find(char::is_whitespace).unwrap_or(rest.len()); tokens.push(rest[..end].to_owned()); end }
        };
        rest = rest[end..].trim_start();
    }
    tokens
}

/// 🧭️ The script and words of a `repo <script> <words…>` or runtime command.
pub fn command_words(command: &str) -> Option<(String, Vec<String>)> {
    let tokens = command_tokens(command);
    let program = tokens.first()?.as_str();
    if !["repo", "repo.exe", "repo.cmd", "bun", "bun.exe", "node", "node.exe"].contains(&program) { return None; }
    let index = (1..tokens.len()).find(|index| tokens[*index].ends_with("script.ts"))?;
    Some((tokens[index].clone(), tokens[index + 1..].to_vec()))
}

/// 🚏️ The words after the last script token of a command.
pub fn inner_command_words(command: &str) -> Option<Vec<String>> {
    let tokens = command_tokens(command);
    let index = tokens.iter().rposition(|token| token.ends_with("script.ts"))?;
    Some(tokens[index + 1..].to_vec())
}

/// 🦀️ The `[package] name` of a Cargo manifest text.
pub fn package_name(manifest: &str) -> Option<String> {
    let mut inside = false;
    for line in manifest.lines() {
        let line = line.trim();
        if let Some(header) = line.strip_prefix('[').and_then(|rest| rest.strip_suffix(']')).filter(|header| !header.contains(']')) {
            inside = header.trim() == "package";
        } else if inside {
            let value = line.strip_prefix("name").map(str::trim_start).and_then(|rest| rest.strip_prefix('=')).map(str::trim_start).and_then(|rest| rest.strip_prefix('"'));
            if let Some(name) = value.and_then(|rest| rest.split_once('"')).map(|(name, _)| name).filter(|name| !name.is_empty()) { return Some(name.to_owned()); }
        }
    }
    None
}

/// 💬️ The contents of the string literals a quote opens; a double-quoted literal ends on its line, a template may span lines.
pub fn quoted(text: &str, quote: char) -> Vec<String> {
    let marks: Vec<char> = text.chars().collect();
    let (mut found, mut at) = (Vec::new(), 0);
    while at < marks.len() {
        if marks[at] != quote { at += 1; continue; }
        let mut end = at + 1;
        while end < marks.len() && marks[end] != quote && (quote == '`' || marks[end] != '\n') { end += if marks[end] == '\\' { 2 } else { 1 }; }
        if marks.get(end) == Some(&quote) {
            found.push(marks[at + 1..end].iter().collect());
            at = end + 1;
        } else { at += 1; }
    }
    found
}

fn word_mark(mark: char) -> bool { mark.is_ascii_alphanumeric() || mark == '_' }

/// 🔤️ The positions where a word stands on its own.
fn words<'a>(text: &'a str, word: &'a str) -> impl Iterator<Item = usize> + 'a {
    text.match_indices(word).map(|(at, _)| at).filter(move |at| !text[..*at].chars().next_back().is_some_and(word_mark) && !text[at + word.len()..].chars().next().is_some_and(word_mark))
}

/// 🏃️ Whether a source text calls one of the Cargo runners.
pub fn runs_cargo(text: &str) -> bool { ["testCargo", "captureCargo", "runCargo", "runRepositoryCargoTests"].iter().any(|name| words(text, name).next().is_some()) }

/// 🧲️ The index just after the bracket closing the opener before `from`; strings and comments are skipped.
fn balanced_end(source: &str, from: usize, open: u8, close: u8) -> Option<usize> {
    let bytes = source.as_bytes();
    let (mut depth, mut at) = (1usize, from);
    while at < bytes.len() && depth > 0 {
        let byte = bytes[at];
        if byte == open { depth += 1; }
        else if byte == close { depth -= 1; }
        else if matches!(byte, b'"' | b'\'' | b'`') {
            at += 1;
            while at < bytes.len() && bytes[at] != byte { if bytes[at] == b'\\' { at += 1; } at += 1; }
        } else if bytes[at..].starts_with(b"//") {
            while at < bytes.len() && bytes[at] != b'\n' { at += 1; }
        } else if bytes[at..].starts_with(b"/*") {
            at = source.get(at + 2..).and_then(|rest| rest.find("*/")).map_or(bytes.len(), |end| at + 2 + end + 1);
        }
        at += 1;
    }
    (depth == 0).then_some(at)
}

fn expect<'a>(text: &'a str, token: &str) -> Option<&'a str> { text.trim_start().strip_prefix(token) }

/// 🪪️ The class a router registers under a command word.
pub fn router_class_name(source: &str, word: &str) -> Option<String> {
    source.match_indices("register(").find_map(|(at, head)| {
        let rest = expect(&source[at + head.len()..], "\"")?.strip_prefix(word)?.strip_prefix('"')?;
        let name: String = expect(rest, ",")?.trim_start().chars().take_while(|mark| word_mark(*mark)).collect();
        (!name.is_empty()).then_some(name)
    })
}

/// 📃️ The text of a class declaration up to its balanced closing brace.
pub fn router_class_body(source: &str, name: &str) -> Option<String> {
    words(source, "class").find_map(|at| {
        let rest = source[at + 5..].trim_start().strip_prefix(name)?;
        if rest.chars().next().is_some_and(word_mark) { return None; }
        let brace = source.len() - rest.len() + rest.find('{')?;
        let end = balanced_end(source, brace + 1, b'{', b'}')?;
        Some(source[at..end].to_owned())
    })
}

/// 🌿️ The `if (segments[0] === "word")` branch of a class body: its braces, or its line.
pub fn router_branch(body: &str, word: &str) -> Option<String> {
    words(body, "if").find_map(|at| {
        let rest = expect(expect(expect(&body[at + 2..], "(")?, "segments[0]")?, "===")?;
        let rest = expect(rest, "\"")?.strip_prefix(word)?.strip_prefix('"')?;
        let after = &rest[rest.find(')')? + 1..];
        let end = match after.trim_start().strip_prefix('{') {
            Some(inside) => balanced_end(body, body.len() - inside.len(), b'{', b'}')?,
            None => body[at..].find('\n').map_or(body.len(), |end| at + end),
        };
        Some(body[at..end].to_owned())
    })
}

/// 🍱️ The top-level `const NAME = [ … ]` arrays of a source that the text mentions.
pub fn router_constants(source: &str, text: &str) -> String {
    let (mut extra, mut at) = (String::new(), 0);
    for line in source.split_inclusive('\n') {
        let start = at;
        at += line.len();
        let head = line.strip_prefix("export").map(str::trim_start).unwrap_or(line);
        let Some(rest) = head.strip_prefix("const").filter(|rest| rest.starts_with(char::is_whitespace)).map(str::trim_start) else { continue };
        let name: String = rest.chars().take_while(|mark| word_mark(*mark)).collect();
        let Some(assign) = source[start..].find('=') else { continue };
        let tail = source[start + assign + 1..].trim_start();
        if name.is_empty() || !tail.starts_with('[') || words(text, &name).next().is_none() { continue; }
        let from = source.len() - tail.len() + 1;
        if let Some(end) = balanced_end(source, from, b'[', b']') { extra.push('\n'); extra.push_str(&source[start..end]); }
    }
    extra
}

/// 🔖️ What one dispatcher branch names.
#[derive(Clone)]
pub struct Branch { pub key: String, pub subject: Option<String>, pub crates: Vec<String>, pub paths: Vec<String>, pub cargo: bool }

/// 🛤️ Cargo packages, repository path literals and whether a source text runs Cargo.
pub struct Literals { pub crates: Vec<String>, pub paths: Vec<String>, pub cargo: bool }

/// 🛤️ Reads the literals of a source text.
pub fn literal_facts(text: &str) -> Literals {
    let literals = quoted(text, '"');
    let joined = words_open(text, "join(").map(|rest| quoted(&rest[..rest.find(')').unwrap_or(0)], '"').join("/"));
    let templates = quoted(text, '`').into_iter().flat_map(|template| {
        let mut parts = Vec::new();
        let mut rest = template.as_str();
        while let Some((head, tail)) = rest.split_once("${").and_then(|(head, tail)| tail.split_once('}').map(|(_, tail)| (head, tail))) { parts.push(head.to_owned()); rest = tail; }
        parts.push(rest.to_owned());
        parts
    });
    let mut crates = Vec::new();
    for flag in ["\"-p\"", "\"--package\""] {
        for (at, _) in text.match_indices(flag) {
            let name = expect(&text[at + flag.len()..], ",").and_then(|rest| expect(rest, "\"")).and_then(|rest| rest.split_once('"')).map(|(name, _)| name).filter(|name| !name.is_empty());
            if let Some(name) = name { crates.push((at, name.to_owned())); }
        }
    }
    crates.sort();
    let mut seen = BTreeSet::new();
    let crates = crates.into_iter().map(|(_, name)| name).filter(|name| seen.insert(name.clone())).collect();
    let admitted = |literal: &str| literal.contains('/') && !literal.contains(|mark: char| mark.is_whitespace() || matches!(mark, '*' | '?'))
        && !["http:", "https:", "@", "//"].iter().any(|head| literal.starts_with(head));
    let mut paths: Vec<String> = Vec::new();
    for literal in literals.into_iter().chain(joined).chain(templates) { if admitted(&literal) && !paths.contains(&literal) { paths.push(literal); } }
    Literals { crates, paths, cargo: words(text, "runCargo").next().is_some() || text.contains("\"cargo\"") }
}

fn words_open<'a>(text: &'a str, head: &'a str) -> impl Iterator<Item = &'a str> + 'a {
    text.match_indices(head).filter(|(at, _)| !text[..*at].chars().next_back().is_some_and(word_mark)).map(move |(at, _)| &text[at + head.len()..])
}

fn branch_head(line: &str) -> Option<(&str, String, Option<String>)> {
    let rest = line.trim_start();
    let indent = &line[..line.len() - rest.len()];
    let (key, rest) = rest.strip_prefix("if (segments[0] === \"")?.split_once('"')?;
    let subject = rest.strip_prefix(" && segments[1] === \"").and_then(|rest| rest.split_once('"')).map(|(subject, _)| subject.to_owned());
    (!key.is_empty()).then(|| (indent, key.to_owned(), subject))
}

/// 🪓️ Splits a dispatcher source into its `if (segments[0] === "key")` branches.
pub fn dispatch_branches(source: &str) -> Vec<Branch> {
    let lines: Vec<&str> = source.split('\n').collect();
    let mut found = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let Some((indent, key, subject)) = branch_head(line) else { continue };
        let mut end = index;
        if line.trim_end().ends_with('{') {
            let closing = format!("{indent}}}");
            end = index + 1;
            while end < lines.len() && lines[end] != closing { end += 1; }
        }
        let facts = literal_facts(&lines[index..lines.len().min(end + 1)].join("\n"));
        found.push(Branch { key, subject, crates: facts.crates, paths: facts.paths, cargo: facts.cargo });
    }
    found
}

/// 🔎️ The branches the dispatcher segments select.
pub fn selected_branches(branches: Vec<Branch>, segments: &[String]) -> Vec<Branch> {
    branches.into_iter().filter(|branch| Some(&branch.key) == segments.first() && branch.subject.as_ref().is_none_or(|subject| Some(subject) == segments.get(1))).collect()
}

/// 🔗️ Resolves branch path literals to existing paths, directly, below the base or below a directory literal; returns resolved and unresolved.
pub fn resolve_literals(paths: &[String], host: &dyn Host, base: &str) -> (Vec<String>, Vec<String>) {
    let extension = |path: &str| path.rsplit_once('.').is_some_and(|(_, tail)| !tail.is_empty() && tail.bytes().all(|byte| byte.is_ascii_lowercase()));
    let directories: Vec<String> = paths.iter().filter(|path| !path.starts_with('.')).map(|path| normalize(path)).filter(|path| host.exists(path) && !extension(path)).collect();
    let (mut resolved, mut unresolved) = (BTreeSet::new(), Vec::new());
    for literal in paths {
        let relative = normalize(&format!("{base}/{literal}"));
        let direct = if literal.starts_with('.') { relative.clone() } else { normalize(literal) };
        if host.exists(&direct) { resolved.insert(direct); continue; }
        if !base.is_empty() && !literal.starts_with('/') && host.exists(&relative) { resolved.insert(relative); continue; }
        let joined: Vec<String> = directories.iter().map(|directory| normalize(&format!("{directory}/{literal}"))).filter(|path| host.exists(path)).collect();
        if !joined.is_empty() { resolved.extend(joined); }
        else if literal.starts_with('/') || [".ts", ".tsx", ".mts", ".json"].iter().any(|end| literal.ends_with(end)) { unresolved.push(literal.clone()); }
    }
    let ordered = |mut values: Vec<String>| { values.sort_by(|left, right| left.encode_utf16().cmp(right.encode_utf16())); values };
    (ordered(resolved.into_iter().filter(|path| !path.is_empty()).collect()), ordered(unresolved))
}

/// 📜️ Parses JSON that may carry comments and trailing commas.
pub fn parse_jsonc(text: &str) -> Result<Value, String> {
    let marks: Vec<char> = text.chars().collect();
    let (mut output, mut quote, mut at) = (String::new(), false, 0);
    while at < marks.len() {
        let mark = marks[at];
        if quote {
            output.push(mark);
            if mark == '\\' { at += 1; output.extend(marks.get(at)); } else if mark == '"' { quote = false; }
        } else if mark == '"' {
            quote = true;
            output.push(mark);
        } else if mark == '/' && marks.get(at + 1) == Some(&'/') {
            while at < marks.len() && marks[at] != '\n' { at += 1; }
        } else if mark == '/' && marks.get(at + 1) == Some(&'*') {
            at += 2;
            while at < marks.len() && !(marks[at] == '*' && marks.get(at + 1) == Some(&'/')) { at += 1; }
            at += 1;
        } else { output.push(mark); }
        at += 1;
    }
    let mut pieces = output.split(',');
    let mut cleaned = pieces.next().unwrap_or_default().to_owned();
    for piece in pieces {
        if !piece.trim_start().starts_with(['}', ']']) { cleaned.push(','); }
        cleaned.push_str(piece);
    }
    serde_json::from_str(&cleaned).map_err(|error| error.to_string())
}
