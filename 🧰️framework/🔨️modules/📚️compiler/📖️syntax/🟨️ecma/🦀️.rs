//! 📥️ Reads extensionless relative module references from ECMAScript sources.

use std::collections::HashSet;

#[path = "🌳️program/🦀️.rs"]
pub mod program;

pub fn module_key(path: &str) -> &str {
    [".d.mts", ".mts", ".mjs", ".tsx", ".ts", ".js", ".jsx", ".cjs", ".cts"].iter()
        .find_map(|suffix| path.strip_suffix(suffix)).unwrap_or(path)
}

fn import_key(path: &str, specifier: &str) -> String {
    let directory = path.rsplit_once('/').map_or("", |(dir, _)| dir);
    let joined = if cfg!(windows) { specifier.replace('\\', "/") } else { specifier.to_owned() };
    let mut parts = Vec::new();
    for part in directory.split('/').chain(joined.split('/')) {
        match part {
            "" | "." => (),
            ".." if parts.last().is_some_and(|last| *last != "..") => { parts.pop(); },
            _ => parts.push(part),
        }
    }
    if parts.is_empty() { return ".".to_owned(); }
    let mut name = parts.join("/");
    if specifier.ends_with('/') { name.push('/'); }
    module_key(&name).to_owned()
}

fn whitespace(c: char) -> bool {
    matches!(c, '\t'..='\r' | ' ' | '\u{00a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' |
        '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
}

fn import_start(text: &str) -> Option<usize> {
    let mut prefix = text.trim_end_matches(whitespace);
    let mut opens = 0;
    while let Some(before) = prefix.strip_suffix('(') {
        opens += 1;
        if opens > 2 { return None; }
        prefix = before.trim_end_matches(whitespace);
    }
    for (word, minimum, maximum) in [("import", 0, 2), ("from", 0, 1), ("require", 1, 2)] {
        if let Some(before) = prefix.strip_suffix(word) {
            let at_boundary = before.as_bytes().last().is_none_or(|byte| !byte.is_ascii_alphanumeric() && *byte != b'_');
            return (at_boundary && (minimum..=maximum).contains(&opens)).then_some(before.len());
        }
    }
    None
}

pub fn relative_import_keys(path: &str, text: &str, cancelled: &dyn Fn() -> bool) -> Option<Vec<String>> {
    if cancelled() { return None; }
    let mut imports = Vec::new();
    let mut seen = HashSet::new();
    let mut candidates = ["\"./", "\"../", "'./", "'../", "`./", "`../"].map(|prefix| text.match_indices(prefix).peekable());
    let mut resume = 0;
    loop {
        let next = candidates.iter_mut().enumerate().filter_map(|(index, iterator)|
            iterator.peek().map(|(offset, _)| (*offset, index))).min();
        let Some((offset, index)) = next else { break; };
        candidates[index].next();
        if cancelled() { return None; }
        if offset < resume || import_start(&text[..offset]).is_none_or(|start| start < resume) { continue; }
        let specifier = &text[offset + 1..];
        let Some(end) = specifier.find(['\'', '"', '`', '\n']) else { continue; };
        if specifier.as_bytes()[end] == b'\n' { continue; }
        resume = offset + end + 2;
        let relative = import_key(path, &specifier[..end]);
        if seen.insert(relative.clone()) { imports.push(relative); }
    }
    Some(imports)
}
