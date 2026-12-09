//! 🧮️ Hand-written equivalents of the JavaScript regular expressions the census applies to source text. Each function documents the
//! pattern it replaces; whitespace is the JavaScript `\s` class and word characters are ASCII, as with the `u` flag.
//! @see https://tc39.es/ecma262/#sec-regexp-regular-expression-objects

/// ␣️ JavaScript `\s`.
pub fn is_space(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
}

fn is_terminator(c: char) -> bool { matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}') }

fn word(byte: u8) -> bool { byte.is_ascii_alphanumeric() || byte == b'_' }

/// ✂️ `String.prototype.trim`.
pub fn trim(text: &str) -> &str { text.trim_matches(is_space) }

/// 📃️ `text.split(/\r?\n/u)`.
pub fn lines(text: &str) -> Vec<&str> { text.split('\n').map(|line| line.strip_suffix('\r').unwrap_or(line)).collect() }

fn after_space(text: &str, at: usize) -> usize { if !text.is_char_boundary(at) { return at; } at + text[at..].chars().take_while(|c| is_space(*c)).map(char::len_utf8).sum::<usize>() }

fn space_then(text: &str, at: usize) -> Option<usize> { let end = after_space(text, at); (end > at).then_some(end) }

fn boundary_before(text: &str, at: usize) -> bool { at == 0 || !word(text.as_bytes()[at - 1]) }

fn line_start(text: &str, at: usize) -> bool {
    let bytes = &text.as_bytes()[..at];
    bytes.is_empty() || matches!(bytes[bytes.len() - 1], b'\n' | b'\r') || bytes.ends_with(&[0xe2, 0x80, 0xa8]) || bytes.ends_with(&[0xe2, 0x80, 0xa9])
}

fn identifier(text: &str, at: usize, first: fn(u8) -> bool, rest: fn(u8) -> bool) -> Option<(usize, &str)> {
    let bytes = text.as_bytes();
    if !bytes.get(at).is_some_and(|byte| first(*byte)) { return None; }
    let end = at + 1 + bytes[at + 1..].iter().take_while(|byte| rest(**byte)).count();
    Some((end, &text[at..end]))
}

fn ident_first(byte: u8) -> bool { byte.is_ascii_alphabetic() || byte == b'_' }
fn ident_rest(byte: u8) -> bool { byte.is_ascii_alphanumeric() || byte == b'_' }
fn script_first(byte: u8) -> bool { ident_first(byte) || byte == b'$' }
fn script_rest(byte: u8) -> bool { ident_rest(byte) || byte == b'$' }
fn upper_first(byte: u8) -> bool { byte.is_ascii_uppercase() }

struct Shape<'a> {
    leads: &'a [&'a str],
    at_line_start: bool,
    default: bool,
    keywords: &'a [&'a str],
    first: fn(u8) -> bool,
    rest: fn(u8) -> bool,
}

fn declaration(text: &str, at: usize, shape: &Shape<'_>) -> Option<(usize, String)> {
    if !(if shape.at_line_start { line_start(text, at) } else { boundary_before(text, at) }) { return None; }
    for lead in shape.leads {
        let Some(mut next) = text[at..].starts_with(lead).then(|| at + lead.len()).and_then(|end| space_then(text, end)) else { continue };
        if shape.default && text[next..].starts_with("default") {
            if let Some(after) = space_then(text, next + "default".len()) { next = after; }
        }
        if shape.keywords.is_empty() {
            if let Some((end, name)) = identifier(text, next, shape.first, shape.rest) { return Some((end, name.to_owned())); }
            continue;
        }
        for keyword in shape.keywords {
            if !text[next..].starts_with(keyword) { continue; }
            if let Some(start) = space_then(text, next + keyword.len()) {
                if let Some((end, name)) = identifier(text, start, shape.first, shape.rest) { return Some((end, name.to_owned())); }
            }
        }
    }
    None
}

fn declarations(text: &str, shape: &Shape<'_>) -> Vec<String> {
    let (mut found, mut at) = (Vec::new(), 0);
    while at < text.len() {
        match text.is_char_boundary(at).then(|| declaration(text, at, shape)).flatten() {
            Some((end, name)) => { found.push(name); at = end; }
            None => at += 1,
        }
    }
    found
}

/// 🔣️ The exported or public symbol names of one source file, by its extension.
pub fn public_symbols(rel: &str, content: &str) -> Vec<String> {
    if rel.ends_with(".rs") {
        return declarations(content, &Shape { leads: &["pub"], at_line_start: false, default: false, keywords: &["struct", "enum", "trait", "type", "fn", "const", "static", "mod"], first: ident_first, rest: ident_rest });
    }
    if rel.ends_with(".go") {
        return declarations(content, &Shape { leads: &["type", "func", "const", "var"], at_line_start: false, default: false, keywords: &[], first: upper_first, rest: ident_rest });
    }
    if rel.ends_with(".py") {
        return ["class", "def"].iter().flat_map(|lead| declarations(content, &Shape { leads: std::slice::from_ref(lead), at_line_start: true, default: false, keywords: &[], first: ident_first, rest: ident_rest })).collect();
    }
    if rel.ends_with(".cs") {
        return declarations(content, &Shape { leads: &["public"], at_line_start: false, default: false, keywords: &["class", "record", "struct", "interface", "enum"], first: ident_first, rest: ident_rest });
    }
    declarations(content, &Shape { leads: &["export"], at_line_start: false, default: true, keywords: &["class", "interface", "type", "enum", "function", "const", "let", "var"], first: script_first, rest: script_rest })
}

fn quoted_after(text: &str, at: usize, quotes: &[char]) -> Option<(usize, String)> {
    let first = text[at..].chars().next().filter(|c| quotes.contains(c))?;
    let start = at + first.len_utf8();
    let length = text[start..].find(['"', '\''])?;
    (length > 0).then(|| (start + length + 1, text[start..start + length].to_owned()))
}

fn skip_space(text: &str, at: usize) -> usize { after_space(text, at) }

fn from_clause(text: &str, mut at: usize) -> Option<(usize, String)> {
    loop {
        if let Some(from) = space_then(text, at).filter(|end| text[*end..].starts_with("from")) {
            if let Some(after) = space_then(text, from + 4) {
                if let Some(found) = quoted_after(text, after, &['"', '\'']) { return Some(found); }
            }
        }
        let next = text[at..].chars().next()?;
        if next == '"' || next == '\'' { return None; }
        at += next.len_utf8();
    }
}

fn import_export(text: &str, at: usize) -> Option<(usize, String)> {
    let keyword = ["import", "export"].iter().find(|keyword| text[at..].starts_with(**keyword))?;
    let end = at + keyword.len();
    let mut cut = after_space(text, end);
    while cut > end {
        if let Some(found) = from_clause(text, cut).or_else(|| quoted_after(text, cut, &['"', '\''])) { return Some(found); }
        cut = text[..cut].char_indices().next_back().map(|(index, _)| index)?;
    }
    None
}

fn call_specifier(text: &str, at: usize, name: &str) -> Option<(usize, String)> {
    if !text[at..].starts_with(name) { return None; }
    let open = skip_space(text, at + name.len());
    if !text[open..].starts_with('(') { return None; }
    let (end, specifier) = quoted_after(text, skip_space(text, open + 1), &['"', '\''])?;
    let close = skip_space(text, end);
    text[close..].starts_with(')').then(|| (close + 1, specifier))
}

fn each_match(text: &str, step: impl Fn(&str, usize) -> Option<(usize, String)>) -> Vec<String> {
    let (mut found, mut at) = (Vec::new(), 0);
    while at < text.len() {
        match text.is_char_boundary(at).then(|| step(text, at)).flatten() {
            Some((end, value)) => { found.push(value); at = end.max(at + 1); }
            None => at += 1,
        }
    }
    found
}

fn path_attribute(text: &str, at: usize) -> Option<(usize, String)> {
    text[at..].starts_with("#[path").then_some(())?;
    let equals = skip_space(text, at + 6);
    text[equals..].starts_with('=').then_some(())?;
    let start = skip_space(text, equals + 1);
    text[start..].starts_with('"').then_some(())?;
    let length = text[start + 1..].find('"')?;
    (length > 0 && text[start + 1 + length..].starts_with("\"]")).then(|| (start + length + 3, text[start + 1..start + 1 + length].to_owned()))
}

fn python_relative(text: &str, at: usize) -> Option<(usize, String)> {
    if !line_start(text, at) || !text[at..].starts_with("from") { return None; }
    let start = space_then(text, at + 4)?;
    let length = text[start..].bytes().take_while(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.')).count();
    let spec = &text[start..start + length];
    if length < 2 || !spec.starts_with('.') { return None; }
    let tail = space_then(text, start + length)?;
    text[tail..].starts_with("import").then(|| (start + length, spec.to_owned()))
}

fn project_reference(text: &str, at: usize) -> Option<(usize, String)> {
    let start = text[at..].starts_with("<ProjectReference").then(|| space_then(text, at + "<ProjectReference".len())).flatten()?;
    let value = text[start..].strip_prefix("Include=\"")?;
    let length = value.find('"')?;
    (length > 0 && !value[..length].contains('"')).then(|| (start + 9 + length + 1, value[..length].to_owned()))
}

fn go_quoted(text: &str, at: usize) -> Option<(usize, String)> {
    if !text[at..].starts_with('"') { return None; }
    let length = text[at + 1..].find(['"', '\n'])?;
    (length > 0 && text[at + 1 + length..].starts_with('"')).then(|| (at + length + 2, text[at + 1..at + 1 + length].to_owned()))
}

/// 📥️ The import specifiers of one source file, by its extension.
pub fn import_specifiers(rel: &str, content: &str) -> Vec<String> {
    if rel.ends_with(".rs") { return each_match(content, path_attribute); }
    if rel.ends_with(".py") { return each_match(content, python_relative); }
    if rel.ends_with(".csproj") { return each_match(content, project_reference); }
    if rel.ends_with(".go") { return each_match(content, go_quoted); }
    let mut found = each_match(content, import_export);
    found.extend(each_match(content, |text, at| call_specifier(text, at, "import")));
    found.extend(each_match(content, |text, at| call_specifier(text, at, "require")));
    found
}

fn relative_use(text: &str, at: usize) -> Option<(usize, String)> {
    if !boundary_before(text, at) { return None; }
    let mut next = at;
    if text[next..].starts_with("pub") { if let Some(after) = space_then(text, next + 3) { if text[after..].starts_with("use") { next = after; } } }
    if !text[next..].starts_with("use") { return None; }
    let start = space_then(text, next + 3)?;
    let head = ["super", "self"].iter().find(|head| text[start..].starts_with(**head))?;
    let body = start + head.len();
    if !text[body..].starts_with("::") { return None; }
    let length = text[body + 2..].find(';')?;
    (length > 0).then(|| (body + 2 + length + 1, text[start..body + 2 + length].to_owned()))
}

/// 📕️ The `use super::…` and `use self::…` paths of one Rust file, whitespace collapsed.
pub fn relative_uses(content: &str) -> Vec<String> {
    each_match(content, relative_use).into_iter().map(|path| collapse(&path)).collect()
}

fn collapse(text: &str) -> String {
    let mut out = String::new();
    let mut spaced = false;
    for c in text.chars() {
        if is_space(c) { spaced = true; } else { if spaced && !out.is_empty() { out.push(' '); } spaced = false; out.push(c); }
    }
    out
}

fn fold(c: char) -> char { match c { '\u{17f}' => 's', '\u{212a}' => 'k', other => other.to_ascii_lowercase() } }

fn word_at(text: &str, at: usize, name: &str, suffixes: &[&str]) -> bool {
    if !boundary_before(text, at) || !text[at..].starts_with(name) { return false; }
    let end_ok = |end: usize| end >= text.len() || !word(text.as_bytes()[end]);
    suffixes.iter().any(|suffix| text[at + name.len()..].starts_with(suffix) && end_ok(at + name.len() + suffix.len())) || end_ok(at + name.len())
}

fn method_at(text: &str, at: usize, name: &str) -> bool {
    text[at..].starts_with('.') && text[at + 1..].starts_with(name) && text[skip_space(text, at + 1 + name.len())..].starts_with('(')
}

/// 🔌️ Whether a line mentions mounting (`\bmount(?:ed|ing)?\b|\.mount\s*\(`, case-insensitive).
pub fn mentions_mount(line: &str) -> bool {
    let folded: String = line.chars().map(fold).collect();
    folded.char_indices().any(|(at, _)| word_at(&folded, at, "mount", &["ed", "ing"]) || method_at(&folded, at, "mount"))
}

/// 🧾️ Whether a line mentions registration (`\bregister(?:ed|ing)?\b|\.register\s*\(|plugin_exports!|inventory::submit`, case-insensitive).
pub fn mentions_registration(line: &str) -> bool {
    let folded: String = line.chars().map(fold).collect();
    folded.contains("plugin_exports!") || folded.contains("inventory::submit")
        || folded.char_indices().any(|(at, _)| word_at(&folded, at, "register", &["ed", "ing"]) || method_at(&folded, at, "register"))
}

/// 🧷️ Whether the content calls `register(` or `mount(` (`\b(?:register|mount)\s*\(`).
pub fn calls_register_or_mount(content: &str) -> bool {
    ["register", "mount"].iter().any(|name| content.match_indices(name).any(|(at, _)| boundary_before(content, at) && content[skip_space(content, at + name.len())..].starts_with('(')))
}

fn strip_blocks(text: &str) -> String {
    let (mut out, mut at) = (String::new(), 0);
    while let Some(open) = text[at..].find("/*") {
        match text[at + open + 2..].find("*/") {
            Some(close) => { out.push_str(&text[at..at + open]); at += open + 2 + close + 2; }
            None => break,
        }
    }
    out.push_str(&text[at..]);
    out
}

fn strip_line_comments(text: &str, marker: &str, blocked: Option<char>) -> String {
    let (mut out, mut at) = (String::new(), 0);
    while at < text.len() {
        let c = text[at..].chars().next().unwrap_or(' ');
        let width = c.len_utf8();
        let start = if line_start(text, at) && text[at..].starts_with(marker) { Some(at) } else if is_space(c) && text[at + width..].starts_with(marker) { Some(at + width) } else { None };
        match start.filter(|start| blocked.is_none_or(|blocked| !text[start + marker.len()..].starts_with(blocked))) {
            Some(start) => { out.push_str(&text[at..start]); at = text[start..].find(is_terminator).map_or(text.len(), |end| start + end); }
            None => { out.push(c); at += width; }
        }
    }
    out
}

/// 🧬️ Source text with comments and whitespace removed, the key of duplicate evidence.
pub fn normalize_duplicate(content: &str) -> String {
    let text = strip_line_comments(&strip_line_comments(&strip_blocks(content), "//", None), "#", Some('['));
    text.chars().filter(|c| !is_space(*c)).collect()
}

/// 🧼️ JSON with comments and trailing commas removed, as `semanticJson` reads tool configuration.
pub fn relaxed_json(content: &str) -> String {
    let text = strip_line_comments(&strip_blocks(content), "//", None);
    let (mut out, mut at) = (String::new(), 0);
    while at < text.len() {
        let c = text[at..].chars().next().unwrap_or(' ');
        if c == ',' {
            let after = after_space(&text, at + 1);
            if text[after..].starts_with(['}', ']']) { at = after; continue; }
        }
        out.push(c);
        at += c.len_utf8();
    }
    out
}

/// 🐹️ The module path of a `go.mod` (`/^module\s+(\S+)/mu`).
pub fn go_module(content: &str) -> Option<String> {
    (0..content.len()).filter(|at| content.is_char_boundary(*at) && line_start(content, *at) && content[*at..].starts_with("module")).find_map(|at| {
        let start = space_then(content, at + 6)?;
        let length = content[start..].find(is_space).unwrap_or(content.len() - start);
        (length > 0).then(|| content[start..start + length].to_owned())
    })
}

/// 🧵️ The first unquoted-run match end helper for `semanticRuntimeEvidence`: the 1-based lines satisfying a predicate.
pub fn evidence(rel: &str, content: &str, predicate: fn(&str) -> bool) -> Vec<String> {
    lines(content).iter().enumerate().filter(|(_, line)| predicate(line)).map(|(index, _)| format!("{rel}:{}", index + 1)).collect()
}

/// 🪆️ The first `#[path = "…"]` attribute of a line.
pub fn path_attribute_in(line: &str) -> Option<String> {
    (0..line.len()).filter(|at| line.is_char_boundary(*at)).find_map(|at| path_attribute(line, at)).map(|(_, path)| path)
}

/// 📦️ The first `mod name;` or `mod name {` of a line, with its terminator.
pub fn module_declaration(line: &str) -> Option<(String, char)> {
    line.match_indices("mod").find_map(|(at, _)| {
        let start = space_then(line, at + 3)?;
        let (end, name) = identifier(line, start, ident_first, ident_rest)?;
        let terminator = line[skip_space(line, end)..].chars().next().filter(|c| matches!(c, ';' | '{'))?;
        Some((name.to_owned(), terminator))
    })
}
