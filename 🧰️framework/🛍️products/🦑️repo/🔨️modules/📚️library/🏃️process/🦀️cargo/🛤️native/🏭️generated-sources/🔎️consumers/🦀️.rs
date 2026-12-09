//! 🔎️ The Rust crates that consume generated output, found from their sources: the module tree of every crate target (`mod x;`, `#[path = "…"]`) and the files of `include!`, `include_str!` and `include_bytes!` with a literal path, compared with the ignored output roots of every owned generator contract. A crate that reaches an output without being one of the `nativeConsumers` of its contract would be compiled before its producer ran.
//! @see ../🧬️schema/generated.json

use super::{policy, Contract};
use semio_framework_repo_cargo_lanes::{normalize, posix};
use semio_framework_toml_syntax::Value as Toml;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// 🧩️ One reference of a Rust source: a file module (`mod x;`, with its `#[path]`) or an included file.
#[derive(Debug, PartialEq, Eq)]
pub enum Reference { Module { name: String, path: Option<String> }, Include(String) }

fn identifier(byte: u8) -> bool { byte.is_ascii_alphanumeric() || byte == b'_' }

fn blank(bytes: &[u8], mut at: usize) -> usize {
    while bytes.get(at).is_some_and(u8::is_ascii_whitespace) { at += 1; }
    at
}

fn literal(bytes: &[u8], at: usize) -> Option<(String, usize)> {
    (bytes.get(at) == Some(&b'"')).then(|| bytes[at + 1..].iter().position(|byte| *byte == b'"' || *byte == b'\n').filter(|length| bytes[at + 1 + length] == b'"').map(|length| (String::from_utf8_lossy(&bytes[at + 1..at + 1 + length]).into_owned(), at + length + 2))).flatten()
}

fn attribute(bytes: &[u8], at: usize) -> Option<(String, usize)> {
    let open = blank(bytes, at + 1);
    (bytes.get(open) == Some(&b'[')).then_some(())?;
    let word = blank(bytes, open + 1);
    (bytes.get(word..word + 4) == Some(b"path")).then_some(())?;
    let equals = blank(bytes, word + 4);
    (bytes.get(equals) == Some(&b'=')).then_some(())?;
    let (path, end) = literal(bytes, blank(bytes, equals + 1))?;
    let close = blank(bytes, end);
    (bytes.get(close) == Some(&b']')).then(|| (path, close + 1))
}

/// 🔎️ The module and include references of a Rust source text, in order; comments are skipped, so a mention in a string may only add a reference.
pub fn references(source: &str) -> Vec<Reference> {
    let bytes = source.as_bytes();
    let (mut found, mut at, mut pending) = (Vec::new(), 0, None);
    let keywords: Vec<&str> = policy()["rustModuleKeywords"].as_array().expect("keywords").iter().filter_map(|value| value.as_str()).collect();
    let macros: Vec<&str> = policy()["rustIncludeMacros"].as_array().expect("macros").iter().filter_map(|value| value.as_str()).collect();
    while at < bytes.len() {
        let byte = bytes[at];
        if byte == b'/' && bytes.get(at + 1) == Some(&b'/') && (at == 0 || bytes[at - 1] != b':') { at += bytes[at..].iter().position(|byte| *byte == b'\n').unwrap_or(bytes.len() - at); continue; }
        if byte == b'/' && bytes.get(at + 1) == Some(&b'*') { at += source[at + 2..].find("*/").map_or(bytes.len() - at, |end| end + 4); continue; }
        if byte == b'#' { if let Some((path, end)) = attribute(bytes, at) { pending = Some(path); at = end; continue; } }
        if matches!(byte, b';' | b'{' | b'}') { pending = None; }
        if !identifier(byte) || (at > 0 && identifier(bytes[at - 1])) { at += 1; continue; }
        let end = at + bytes[at..].iter().take_while(|byte| identifier(**byte)).count();
        let word = String::from_utf8_lossy(&bytes[at..end]).into_owned();
        if keywords.contains(&word.as_str()) {
            let name_at = blank(bytes, end);
            let name_end = name_at + bytes[name_at..].iter().take_while(|byte| identifier(**byte)).count();
            if name_end > name_at && bytes.get(blank(bytes, name_end)) == Some(&b';') { found.push(Reference::Module { name: String::from_utf8_lossy(&bytes[name_at..name_end]).into_owned(), path: pending.take() }); }
        } else if macros.contains(&word.as_str()) && bytes.get(blank(bytes, end)) == Some(&b'!') {
            let open = blank(bytes, blank(bytes, end) + 1);
            if bytes.get(open) == Some(&b'(') { if let Some((path, _)) = literal(bytes, blank(bytes, open + 1)) { found.push(Reference::Include(path)); } }
        }
        at = end;
    }
    found
}

fn declared_path(table: &Toml, key: &str) -> Vec<String> { table.get(key).items().iter().filter_map(|row| row.get("path").text().map(str::to_owned)).collect() }

fn roots(directory: &Path) -> Vec<PathBuf> {
    let Some(table) = std::fs::read_to_string(directory.join("Cargo.toml")).ok().and_then(|source| semio_framework_toml_syntax::parse(&source, &|| false).ok()) else { return Vec::new() };
    let mut found: Vec<PathBuf> = vec![directory.join(table.get("lib").get("path").text().unwrap_or("src/lib.rs")), directory.join("src/main.rs")];
    if let Some(build) = table.get("package").get("build").text() { found.push(directory.join(build)); } else { found.push(directory.join("build.rs")); }
    for kind in policy()["rustCargoTargets"].as_array().expect("targets").iter().filter_map(|value| value.as_str()) { found.extend(declared_path(&table, kind).into_iter().map(|path| directory.join(path))); }
    for folder in ["src/bin", "tests", "benches", "examples"] { found.extend(std::fs::read_dir(directory.join(folder)).into_iter().flatten().flatten().map(|entry| entry.path()).filter(|path| path.extension().is_some_and(|extension| extension == "rs"))); }
    found.into_iter().map(|path| normalize(&path)).collect()
}

fn is_file(path: &Path) -> bool { std::fs::symlink_metadata(path).is_ok_and(|facts| facts.is_file()) }

/// 🌳️ Every file the module tree of the crate directory reaches and every file its include macros name, whether the file exists yet or not (an ignored output may be missing).
pub fn reached(directory: &Path) -> BTreeSet<PathBuf> {
    let (mut seen, mut stack) = (BTreeSet::new(), roots(directory).into_iter().filter(|path| is_file(path)).map(|path| (path, true)).collect::<Vec<_>>());
    while let Some((file, root)) = stack.pop() {
        if !seen.insert(file.clone()) { continue; }
        let Ok(bytes) = std::fs::read(&file) else { continue };
        let (base, name) = (file.parent().map(Path::to_owned).unwrap_or_default(), file.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default());
        let own = if root || name == "mod.rs" { base.clone() } else { base.join(name.trim_end_matches(".rs")) };
        for reference in references(&String::from_utf8_lossy(&bytes)) {
            match reference {
                Reference::Include(path) => { seen.insert(normalize(&base.join(path))); }
                Reference::Module { name, path } => {
                    let options = match path { Some(path) => vec![normalize(&base.join(path))], None => vec![own.join(format!("{name}.rs")), own.join(&name).join("mod.rs")] };
                    match options.iter().find(|option| is_file(option)) { Some(found) => stack.push((found.clone(), false)), None => seen.extend(options) }
                }
            }
        }
    }
    seen
}

/// 🚨️ One undeclared consumer: the crate directory, the contract id and the output file it reaches (relative to the root, `/`-separated).
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Undeclared { pub directory: String, pub id: String, pub file: String }

/// 🚨️ The crates of `directories` (relative to the root) that reach an ignored output root of an owned contract while not being among its `nativeConsumers`.
pub fn undeclared(root: &Path, directories: &[String], contracts: &[(String, Contract)]) -> Vec<Undeclared> {
    let outputs: Vec<(&str, PathBuf)> = contracts.iter().filter(|(_, contract)| contract.ownership.as_deref() == Some("owned")).flat_map(|(id, contract)| contract.output_roots.iter().flatten().filter(|output| output.inclusion.as_deref() == Some("ignored")).map(move |output| (id.as_str(), normalize(&output.path.split('/').fold(PathBuf::new(), |path, part| path.join(part)))))).collect();
    let declared: BTreeMap<&str, BTreeSet<&str>> = contracts.iter().map(|(id, contract)| (id.as_str(), contract.native_consumers.iter().flatten().map(String::as_str).collect())).collect();
    let mut found = BTreeSet::new();
    for directory in directories {
        for file in reached(&normalize(&root.join(directory))) {
            let Ok(relative) = file.strip_prefix(root) else { continue };
            for (id, output) in &outputs {
                if relative.starts_with(output) && !declared[id].contains(directory.as_str()) { found.insert(Undeclared { directory: directory.clone(), id: (*id).to_owned(), file: posix(relative) }); }
            }
        }
    }
    found.into_iter().collect()
}
