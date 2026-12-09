//! 📖️ Readers of the TypeScript already on disk: the declared interface and alias types a parser must satisfy, and the parsers a file already declares, imports or promises.
//! @see ../🟦️.ts
//! @see ../📖️declared-types/🟦️.ts

use crate::json_text::{escape_regexp, regex, trim, trim_end, Ordered};
use std::collections::HashSet;

const GRAPHQL_KEYWORDS: &str = "type|input|enum|interface|union|scalar";

fn strip_type_prefix(element: &str) -> String { regex(r"^type\s+", "u").replace_first(element, &mut |_| String::new()) }

fn export_lists(source: &str, pattern: &str) -> Vec<String> {
    let found = regex(pattern, "gmu");
    found.find_iter(source).iter().map(|matched| matched.group(source, 1).unwrap_or("").to_owned()).collect()
}

/// 🔎️ True when an export list of the file exports `name` under that name, whichever name it carries inside.
pub fn reexports(source: &str, name: &str) -> bool {
    for list in export_lists(source, r"^[ \t]*export\s*(?:type\s*)?\{([^}]*)\}") {
        for element in list.split(',') {
            let cleaned = strip_type_prefix(trim(element));
            let parts = regex(r"\s+as\s+", "u").split(&cleaned);
            if parts.last().is_some_and(|last| trim(last) == name) { return true; }
        }
    }
    false
}

/// 🪢️ The local binding a file exports as `name` through an export list without `from`, or `None`.
pub fn reexported_binding(source: &str, name: &str) -> Option<String> {
    for list in export_lists(source, r"^[ \t]*export\s*(?:type\s*)?\{([^}]*)\}(?!\s*from)") {
        for element in list.split(',') {
            let cleaned = strip_type_prefix(trim(element));
            let parts: Vec<String> = regex(r"\s+as\s+", "u").split(&cleaned).iter().map(|part| trim(part).to_owned()).collect();
            let local = parts.first().cloned().unwrap_or_default();
            let exported = parts.get(1).cloned().unwrap_or_else(|| local.clone());
            if exported == name && !local.is_empty() { return Some(local); }
        }
    }
    None
}

fn rust_reexport(source: &str, name: &str) -> bool {
    let path = r"[A-Za-z_][A-Za-z0-9_]*(?:\s*::\s*[A-Za-z_][A-Za-z0-9_]*)*";
    regex(&format!(r"^\s*pub\s+use\s+(?![^;\n]*[{{*]){path}\s*::\s*(?:{name}|[A-Za-z_][A-Za-z0-9_]*\s+as\s+{name})\s*;"), "mu").is_match(source)
}

/// 🍃️ True when `source` already declares `name` in the leaf language of `format`.
pub fn declares(format: &str, source: &str, name: &str) -> bool {
    let escaped = escape_regexp(name);
    match format {
        "🛰️protobuf" => regex(&format!(r"^\s*message\s+{escaped}\b"), "m").is_match(source),
        "🔗️graphql" => regex(&format!(r"^\s*(?:{GRAPHQL_KEYWORDS})\s+{escaped}\b"), "m").is_match(source),
        "🦀️rust" => regex(&format!(r"^\s*pub\s+(?:struct|enum|type)\s+{escaped}\b"), "mu").is_match(source) || rust_reexport(source, &escaped),
        _ => regex(&format!(r"^\s*(?:export\s+)?(?:declare\s+)?(?:interface|type|const|class)\s+{escaped}\b"), "m").is_match(source) || reexports(source, name),
    }
}

/// 📄️ True when the file exports `parse<name>`, declared there or re-exported under that name.
pub fn declares_parser(source: &str, name: &str) -> bool {
    regex(&format!(r"^\s*export\s+(?:(?:async\s+)?function|const|let|declare\s+function)\s+parse{}\b", escape_regexp(name)), "m").is_match(source) || reexports(source, &format!("parse{name}"))
}

/// 🗂️ True when the file has `parse<name>` in scope: exported or private, hand-written or projected earlier, or re-exported under that name.
pub fn defines_parser(source: &str, name: &str) -> bool {
    regex(&format!(r"^\s*(?:export\s+)?(?:(?:async\s+)?function|const|let)\s+parse{}\b", escape_regexp(name)), "m").is_match(source) || reexports(source, &format!("parse{name}"))
}

/// 📥️ True when the file imports `parse<name>`.
pub fn imports_parser(source: &str, name: &str) -> bool {
    regex(&format!(r"import\s*(?:type\s*)?\{{[^}}]*\bparse{}\b[^}}]*\}}\s*from", escape_regexp(name)), "u").is_match(source)
}

/// 🏁️ The span `[start, end)` of `export function parse<name>` in `source`, from its first line through the line that closes it at column 0; `None` when the function is missing or another declaration starts before it closes.
pub fn parser_range(source: &str, name: &str) -> Option<(usize, usize)> {
    let head = regex(&format!(r"^export function parse{}\(", escape_regexp(name)), "m").find_at(source, 0)?;
    let line_end = source[head.start..].find('\n')? + head.start;
    let first = &source[head.start..line_end];
    if trim_end(first).ends_with('}') && first.matches('{').count() == first.matches('}').count() { return Some((head.start, line_end + 1)); }
    let mut at = line_end + 1;
    while at < source.len() {
        let next = source[at..].find('\n').map(|offset| offset + at);
        let line = &source[at..next.unwrap_or(source.len())];
        if line == "}" { return Some((head.start, next.map_or(source.len(), |end| end + 1))); }
        if ["export ", "function ", "const ", "let ", "class ", "interface ", "type ", "import ", "//#"].iter().any(|prefix| line.starts_with(prefix)) { return None; }
        next?;
        at = next? + 1;
    }
    None
}

/// 🔒️ The guard prefix a file already states (`export class <prefix>Refusal`), which new parsers must call.
pub fn existing_helper(source: &str) -> Option<String> {
    let found = regex(r"^export class (\w+)Refusal extends Error", "gm");
    for matched in found.find_iter(source) {
        let prefix = matched.group(source, 1).unwrap_or("");
        if regex(&format!(r"^export const {}Object\b", escape_regexp(prefix)), "m").is_match(source) { return Some(prefix.to_owned()); }
    }
    None
}

/// 🧱️ Removes block and line comments.
pub fn scrub(text: &str) -> String {
    let blocks = regex(r"/\*[\s\S]*?\*/", "u").replace_all(text, &mut |_| String::new());
    regex(r"//[^\n]*", "u").replace_all(&blocks, &mut |_| String::new())
}

/// 🧽️ A field type as plain text: no `import(...)` qualifier, no trailing `| undefined`, no leading `readonly`.
pub fn normalize_type(text: &str) -> String {
    let unqualified = regex(r"import\([^)]*\)\.", "u").replace_all(trim(text), &mut |_| String::new());
    let without_undefined = regex(r"\s*\|\s*undefined\s*$", "u").replace_first(&unqualified, &mut |_| String::new());
    trim(&regex(r"^readonly\s+", "u").replace_first(&without_undefined, &mut |_| String::new())).to_owned()
}

fn split_at_top(text: &str, separator: char, opens: &str, closes: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut nesting = 0i32;
    for c in text.chars() {
        nesting += if opens.contains(c) { 1 } else if closes.contains(c) { -1 } else { 0 };
        if c == separator && nesting == 0 { parts.push(trim(&current).to_owned()); current.clear(); } else { current.push(c); }
    }
    parts.push(trim(&current).to_owned());
    parts.into_iter().filter(|part| !part.is_empty()).collect()
}

/// 🎚️ The members of a union type at its top level (`A | B<C | D>` has two).
pub fn union_members(text: &str) -> Vec<String> { split_at_top(text, '|', "[({<", "])}>") }

/// ✂️ Splits at the commas that sit outside every bracket pair.
pub fn split_top(text: &str) -> Vec<String> { split_at_top(text, ',', "[({<", "])}>") }

const LIBRARY_GENERICS: [&str; 10] = ["Array", "ReadonlyArray", "Record", "Readonly", "Partial", "Required", "Set", "ReadonlySet", "Map", "ReadonlyMap"];

/// 🧬️ True when `text` instantiates a generic type of the codebase (`Box<Point>`, or an alias that does).
pub fn instantiates_generic(text: &str, alias_of: &dyn Fn(&str) -> Option<String>, depth: usize) -> bool {
    if depth > 8 { return false; }
    let element_pattern = regex(r"^([A-Za-z_$][\w$]*)\s*<([\s\S]*)>$", "u");
    let bare = regex(r"^[A-Za-z_$][\w$]*$", "u");
    for member in union_members(&normalize_type(text)) {
        let mut element = member.as_str();
        while let Some(rest) = element.strip_suffix("[]") { element = rest; }
        let element = trim(element);
        if element.starts_with('[') && element.ends_with(']') {
            if split_top(&element[1..element.len() - 1]).iter().any(|entry| instantiates_generic(entry, alias_of, depth + 1)) { return true; }
            continue;
        }
        match element_pattern.find_at(element, 0) {
            None => {
                let alias = if bare.is_match(element) { alias_of(element) } else { None };
                if alias.is_some_and(|text| instantiates_generic(&text, alias_of, depth + 1)) { return true; }
            }
            Some(open) => {
                let name = open.group(element, 1).unwrap_or("");
                if !LIBRARY_GENERICS.contains(&name) || split_top(open.group(element, 2).unwrap_or("")).iter().any(|entry| instantiates_generic(entry, alias_of, depth + 1)) { return true; }
            }
        }
    }
    false
}

fn member_parts(body: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut nesting = 0i32;
    for c in scrub(body).chars() {
        nesting += if "{[(<".contains(c) { 1 } else if "}])>".contains(c) { -1 } else { 0 };
        if ";,\n".contains(c) && nesting == 0 && current.contains(':') { parts.push(std::mem::take(&mut current)); }
        else if ";,\n".contains(c) && nesting == 0 { if c == '\n' { current.push(' '); } }
        else { current.push(c); }
    }
    parts.push(current);
    parts
}

fn member_pattern() -> std::rc::Rc<semio_framework_repo_js_regex::Regex> { regex(r"^\s*(?:readonly\s+)?([A-Za-z_$][A-Za-z0-9_$]*)(\??)\s*:\s*([\s\S]+?)\s*$", "u") }

/// 📋️ `field: type` members of an interface body or an inline object type.
pub fn member_types(body: &str) -> Ordered<String> {
    let mut found = Ordered::new();
    let pattern = member_pattern();
    for part in member_parts(body) {
        if let Some(field) = pattern.find_at(&part, 0) { found.insert(field.group(&part, 1).unwrap_or(""), normalize_type(field.group(&part, 3).unwrap_or(""))); }
    }
    found
}

/// ❎️ Which members of an interface body or an inline object type are marked optional (`name?: …`).
pub fn member_optionality(body: &str) -> Ordered<bool> {
    let mut found = Ordered::new();
    let pattern = member_pattern();
    for part in member_parts(body) {
        if let Some(field) = pattern.find_at(&part, 0) { found.insert(field.group(&part, 1).unwrap_or(""), field.group(&part, 2) == Some("?")); }
    }
    found
}

fn interface_body(source: &str, name: &str) -> Option<String> {
    let found = regex(&format!(r"^export interface {}\b[^{{]*\{{", escape_regexp(name)), "m").find_at(source, 0)?;
    let start = found.end;
    let mut depth = 1i32;
    let mut at = start;
    let bytes = source.as_bytes();
    while at < bytes.len() && depth != 0 {
        depth += match bytes[at] { b'{' => 1, b'}' => -1, _ => 0 };
        at += 1;
    }
    Some(source[start..at.saturating_sub(1).max(start)].to_owned())
}

/// ❓️ Which fields an already-written `export interface <name>` marks optional, or `None` when it declares none.
pub fn declared_optional_fields(source: &str, name: &str) -> Option<Ordered<bool>> {
    let found = member_optionality(&interface_body(source, name)?);
    if found.is_empty() { None } else { Some(found) }
}

/// ⌨️ The type text every field of an already-written `export interface <name>` declares.
pub fn declared_types(source: &str, name: &str) -> Ordered<String> { interface_body(source, name).map_or_else(Ordered::new, |body| member_types(&body)) }

/// ➡️ The right-hand side of a one-line `type <name> = …;` alias, normalised.
pub fn alias_text(source: &str, name: &str) -> Option<String> {
    let found = regex(&format!(r"^\s*(?:export\s+)?type\s+{}\s*=\s*([^;\n]+);?\s*$", escape_regexp(name)), "m").find_at(source, 0)?;
    Some(normalize_type(found.group(source, 1).unwrap_or("")))
}

fn alias_body(source: &str, pattern: &str) -> Option<String> {
    let found = regex(pattern, "m").find_at(source, 0)?;
    let from = found.end;
    let rest = &source[from..];
    let end = regex(r"[;]\s*$|\n(?=\S)", "m").find_at(rest, 0);
    Some(scrub(&rest[..end.map_or(rest.len(), |matched| matched.start)]))
}

fn object_bodies(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut nesting = 0i32;
    let mut start: Option<usize> = None;
    for (index, c) in text.char_indices() {
        if c == '{' { if nesting == 0 { start = Some(index + 1); } nesting += 1; }
        else if c == '}' {
            nesting -= 1;
            if nesting == 0 { if let Some(begin) = start { found.push(text[begin..index].to_owned()); } }
        }
    }
    found
}

/// 🔃️ For `export type <name> = | { … } | …`, the member types of every object variant, in order.
pub fn alias_members(source: &str, name: &str) -> Vec<Ordered<String>> {
    alias_body(source, &format!(r"^\s*(?:export\s+)?type\s+{}\s*=\s*", escape_regexp(name))).map_or_else(Vec::new, |text| object_bodies(&text).iter().map(|body| member_types(body)).collect())
}

/// 🗝️ For `export type <name> = | { key: Type } | …`, the declared type of each single-field variant, by key.
pub fn alias_variants(source: &str, name: &str) -> Ordered<String> {
    let mut found = Ordered::new();
    let Some(text) = alias_body(source, &format!(r"^export type {}\s*=\s*", escape_regexp(name))) else { return found };
    for body in object_bodies(&text) {
        let members = member_types(&body);
        if members.len() == 1 { for (key, kind) in members.iter() { found.insert(key, kind.clone()); } }
    }
    found
}

/// 🧰️ A set of names, for callers that only test membership.
pub fn name_set(names: &[&str]) -> HashSet<String> { names.iter().map(|name| (*name).to_owned()).collect() }
