//! 🌳️ The code of the agent of the scheduler this checkout runs: the closure of its entry modules over relative imports, each file named by its path below the library folder and the SHA-256 of its bytes, hashed once more; the first sixteen characters are the `treeCode` of the fleet fact. Files the memory of the sidecars already knows (same size and modification time) are not read again.
//!
//! @see ../../../../🌐️remote-execution/🛰️sidecar/🧮️closure/🟦️.ts `createSidecarClosureWatchV1`

use semio_framework_io_ordered_json::Json;
use semio_framework_repo_fleet_identity::primitives::{hex, sha256};
use semio_framework_repo_fleet_status::access::Q;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};

const LIBRARY: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const SIDECAR: &str = "🏗️build/🌐️remote-execution/🛰️sidecar";
const ROLE: &str = "👷️agent";

struct Known { size: u64, modified: f64, sha256: String, imports: Vec<(String, bool)> }

fn normalized(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part { Component::ParentDir => { out.pop(); } Component::CurDir => {} other => out.push(other.as_os_str()) }
    }
    out
}

fn stamp(path: &Path) -> Option<(u64, f64)> {
    let facts = std::fs::metadata(path).ok()?;
    let modified = facts.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?;
    Some((facts.len(), modified.as_nanos() as f64 / 1e6))
}

fn memory(file: &Path) -> BTreeMap<PathBuf, Known> {
    let Some(records) = std::fs::read_to_string(file).ok().and_then(|text| Json::parse(&text)) else { return BTreeMap::new() };
    records.entries().iter().filter_map(|(path, row)| {
        let (size, modified) = row.at("stamp").text().split_once(':')?;
        let imports = row.at("imports").list().iter().map(|item| (item.at("specifier").text().to_owned(), item.at("dynamic").flag())).collect();
        Some((PathBuf::from(path), Known { size: size.parse().ok()?, modified: modified.parse().ok()?, sha256: row.at("sha256").text().to_owned(), imports }))
    }).collect()
}

fn quoted(text: &str, at: usize) -> Option<(&str, usize)> {
    let rest = text[at..].trim_start();
    let start = text.len() - rest.len();
    let quote = rest.chars().next().filter(|quote| matches!(quote, '"' | '\'' | '`'))?;
    let end = rest[1..].find(quote)?;
    Some((&rest[1..1 + end], start + end + 2))
}

fn uncommented(source: &str) -> String {
    let characters: Vec<char> = source.chars().collect();
    let mut out = String::with_capacity(source.len());
    let mut at = 0;
    while at < characters.len() {
        let character = characters[at];
        match (character, characters.get(at + 1)) {
            ('/', Some('/')) => { while at < characters.len() && characters[at] != '\n' { at += 1; } }
            ('/', Some('*')) => { at += 2; while at + 1 < characters.len() && !(characters[at] == '*' && characters[at + 1] == '/') { at += 1; } at += 2; out.push(' '); }
            ('/', _) if out.trim_end().chars().next_back().is_none_or(|last| "=(,:[!&|?{};".contains(last)) || out.trim_end().ends_with("return") => {
                at += 1;
                let mut class = false;
                while at < characters.len() && characters[at] != '\n' && (class || characters[at] != '/') {
                    match characters[at] { '\\' => at += 1, '[' => class = true, ']' => class = false, _ => {} }
                    at += 1;
                }
                at += 1;
                out.push_str(" 0 ");
            }
            ('"' | '\'' | '`', _) => {
                let before = out.trim_end();
                let keep = ["from", "import", "import("].iter().any(|word| before.ends_with(word));
                out.push(character);
                at += 1;
                while at < characters.len() && characters[at] != character && (character == '`' || characters[at] != '\n') {
                    if characters[at] == '\\' && at + 1 < characters.len() { at += 1; }
                    if keep { out.push(characters[at]); }
                    at += 1;
                }
                if at < characters.len() { out.push(characters[at]); at += 1; }
            }
            _ => { out.push(character); at += 1; }
        }
    }
    out
}

fn word_before(text: &str, at: usize) -> bool { text[..at].chars().next_back().is_some_and(|character| character.is_alphanumeric() || matches!(character, '_' | '$' | '.')) }

fn type_only(clause: &str) -> bool {
    let clause = clause.trim();
    let named = clause.strip_prefix('{').and_then(|rest| rest.strip_suffix('}'));
    match named {
        Some(list) => { let items: Vec<&str> = list.split(',').map(str::trim).filter(|item| !item.is_empty()).collect(); !items.is_empty() && items.iter().all(|item| item.starts_with("type ")) }
        None => clause.strip_prefix("type").is_some_and(|rest| rest.starts_with(|character: char| character.is_whitespace() || matches!(character, '{' | '*'))),
    }
}

/// 🔎️ The relative module specifiers of a source as the transpiler of the runtime reports them: static imports, re-exports and literal dynamic imports (each with whether it is only dynamic), without comments, type-only imports and type positions.
pub fn imports_of(source: &str) -> Vec<(String, bool)> {
    let text = uncommented(source);
    let mut found: Vec<(String, bool)> = Vec::new();
    let mut note = |specifier: &str, dynamic: bool| {
        if !(specifier.starts_with("./") || specifier.starts_with("../")) { return; }
        match found.iter_mut().find(|(known, _)| known == specifier) { Some(row) => row.1 = row.1 && dynamic, None => found.push((specifier.to_owned(), dynamic)) }
    };
    for (at, _) in text.match_indices("import(") {
        if word_before(&text, at) || text[..at].trim_end().ends_with("typeof") { continue; }
        let Some((specifier, end)) = quoted(&text, at + 7) else { continue };
        let after = text[end..].trim_start().strip_prefix(')').and_then(|rest| rest.strip_prefix('.')).unwrap_or("");
        if after.starts_with(|character: char| character.is_uppercase()) { continue; }
        note(specifier, true);
    }
    for (at, _) in text.match_indices("from") {
        if word_before(&text, at) { continue; }
        let Some((specifier, _)) = quoted(&text, at + 4) else { continue };
        let start = ["import", "export"].iter().filter_map(|keyword| text[..at].rmatch_indices(keyword).find(|(position, _)| !word_before(&text, *position) && text[position + keyword.len()..].starts_with(|character: char| character.is_whitespace() || matches!(character, '{' | '*'))).map(|(position, _)| (position, keyword.len()))).max();
        let Some((position, length)) = start else { continue };
        if type_only(&text[position + length..at]) { continue; }
        note(specifier, false);
    }
    for (at, _) in text.match_indices("import") {
        if word_before(&text, at) { continue; }
        let after = text[at + 6..].trim_start();
        if after.starts_with(['"', '\'']) { if let Some((specifier, _)) = quoted(&text, at + 6) { note(specifier, false); } }
    }
    found
}

fn utf16_order(left: &String, right: &String) -> std::cmp::Ordering { left.encode_utf16().cmp(right.encode_utf16()) }

/// 🌳️ The sorted lines of the closure of the agent role below a checkout (path below the library, a space and the SHA-256 of the bytes); `None` when its entry modules are absent.
pub fn closure_lines(root: &Path, memory_file: &Path) -> Option<Vec<String>> {
    let library = root.join(LIBRARY);
    let sidecar = library.join(SIDECAR);
    let own = sidecar.join("🟦️.ts");
    let entries = [own.clone(), sidecar.join(ROLE).join("🟦️.ts")];
    let known = memory(memory_file);
    let prefix = library.to_string_lossy().into_owned();
    let (mut files, mut stack): (BTreeMap<PathBuf, String>, Vec<PathBuf>) = (BTreeMap::new(), entries.to_vec());
    let mut visited: BTreeSet<PathBuf> = BTreeSet::new();
    while let Some(path) = stack.pop() {
        if !visited.insert(path.clone()) { continue; }
        let Some((size, modified)) = stamp(&path) else { continue };
        let (digest, imports) = match known.get(&path).filter(|row| row.size == size && (row.modified - modified).abs() < 0.01) {
            Some(row) => (row.sha256.clone(), row.imports.clone()),
            None => {
                let Ok(bytes) = std::fs::read(&path) else { continue };
                let digest = hex(&sha256(&bytes));
                let scripted = path.extension().and_then(|extension| extension.to_str()).is_some_and(|extension| matches!(extension, "ts" | "tsx" | "mts" | "js" | "mjs")) && !path.to_string_lossy().ends_with(".d.mts") && !path.to_string_lossy().ends_with(".d.ts");
                let imports = match known.get(&path).filter(|row| row.sha256 == digest) { Some(row) => row.imports.clone(), None if scripted => imports_of(&String::from_utf8_lossy(&bytes)), None => Vec::new() };
                (digest, imports)
            }
        };
        files.insert(path.clone(), digest);
        for (specifier, dynamic) in imports {
            if dynamic && path == own { continue; }
            let next = normalized(&path.parent().unwrap_or(Path::new("/")).join(&specifier));
            if next.exists() && !visited.contains(&next) { stack.push(next); }
        }
    }
    if files.is_empty() { return None; }
    let mut lines: Vec<String> = files.iter().filter(|(path, _)| !path.to_string_lossy().replace('\\', "/").contains("/📖️texts/"))
        .map(|(path, digest)| { let text = path.to_string_lossy().into_owned(); let relative = text.strip_prefix(&prefix).unwrap_or(&text).replace('\\', "/"); format!("{relative} {digest}") }).collect();
    lines.sort_by(utf16_order);
    Some(lines)
}

/// 🌳️ The digest of the closure of the agent role below a checkout; `None` when its entry modules are absent.
pub fn closure_digest(root: &Path, memory_file: &Path) -> Option<String> { closure_lines(root, memory_file).map(|lines| hex(&sha256(lines.join("\n").as_bytes()))) }

/// 🌳️ The `treeCode` of the fleet fact: the first sixteen characters of the closure digest.
pub fn tree_code(root: &Path, memory_file: &Path) -> Option<String> { closure_digest(root, memory_file).map(|digest| digest[..16].to_owned()) }
