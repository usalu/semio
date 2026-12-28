//! 📏️ The own source size of a compile unit in lines: the modules its root file reaches through `mod name;` declarations, else every Rust file below the root directory without skipped directories and nested packages; never the packages that share the taxonomy folder of the root.
//! @see ../../../../📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts (`sourceKlocV1`)
//! @see ../../../../📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🧊️cold-class (the corpus every implementation of this size must reproduce)

use std::collections::HashSet;
use std::path::{Path, PathBuf};

#[derive(PartialEq)]
enum Token { Word(String), Text(String), Mark(char) }

/// 🔤️ The words, plain string literals and marks of a Rust source without comments, so a `mod` inside a comment or a string never declares a module.
fn tokens(text: &str) -> Vec<Token> {
    let (chars, mut at, mut found) = (text.chars().collect::<Vec<_>>(), 0, Vec::new());
    while at < chars.len() {
        let character = chars[at];
        if character == '/' && chars.get(at + 1) == Some(&'/') { while at < chars.len() && chars[at] != '\n' { at += 1; } }
        else if character == '/' && chars.get(at + 1) == Some(&'*') {
            let mut depth = 0;
            while at < chars.len() {
                if chars[at] == '/' && chars.get(at + 1) == Some(&'*') { depth += 1; at += 2; }
                else if chars[at] == '*' && chars.get(at + 1) == Some(&'/') { depth -= 1; at += 2; if depth == 0 { break; } }
                else { at += 1; }
            }
        } else if character == '"' {
            let (mut value, mut closed) = (String::new(), false);
            at += 1;
            while at < chars.len() && !closed {
                match chars[at] { '\\' => at += 2, '"' => { closed = true; at += 1; } other => { value.push(other); at += 1; } }
            }
            found.push(Token::Text(value));
        } else if character.is_alphanumeric() || character == '_' {
            let start = at;
            while at < chars.len() && (chars[at].is_alphanumeric() || chars[at] == '_') { at += 1; }
            found.push(Token::Word(chars[start..at].iter().collect()));
        } else {
            if !character.is_whitespace() { found.push(Token::Mark(character)); }
            at += 1;
        }
    }
    found
}

/// 📜️ The `mod name;` declarations of a source as (directory below the file's module directory, module name, `#[path]` text), inline modules adding their names to the directory.
fn declarations(text: &str) -> Vec<(Vec<String>, String, Option<String>)> {
    let (tokens, mut inline, mut found, mut path) = (tokens(text), Vec::<Option<String>>::new(), Vec::new(), None);
    for at in 0..tokens.len() {
        match &tokens[at] {
            Token::Mark('{') => inline.push(match (at.checked_sub(2).and_then(|back| tokens.get(back)), tokens.get(at.wrapping_sub(1))) { (Some(Token::Word(keyword)), Some(Token::Word(name))) if keyword == "mod" => Some(name.clone()), _ => None }),
            Token::Mark('}') => { inline.pop(); }
            Token::Word(keyword) if keyword == "path" && tokens.get(at + 1) == Some(&Token::Mark('=')) => if let Some(Token::Text(value)) = tokens.get(at + 2) { path = Some(value.clone()); },
            Token::Word(keyword) if keyword == "mod" => if let (Some(Token::Word(name)), Some(Token::Mark(';'))) = (tokens.get(at + 1), tokens.get(at + 2)) {
                found.push((inline.iter().flatten().cloned().collect(), name.clone(), path.take()));
            },
            _ => {}
        }
    }
    found
}

fn newlines(bytes: &[u8]) -> u64 { bytes.iter().filter(|&&byte| byte == b'\n').count() as u64 }

/// 📚️ The lines of the modules `entry` reaches (a crate root and a mounted file keep their modules beside them whatever their name, as the compiler reads them), `None` when a declared module has no file or is ambiguous (the closure then needs the compiler).
fn closure(entry: &Path) -> Option<u64> {
    let (mut seen, mut queue, mut lines) = (HashSet::new(), vec![(entry.to_path_buf(), true)], 0);
    while let Some((file, root)) = queue.pop() {
        if !seen.insert(file.clone()) { continue; }
        let bytes = std::fs::read(&file).ok()?;
        lines += newlines(&bytes);
        let name = file.file_name()?.to_str()?;
        let parent = file.parent()?;
        let own = if root || name == "mod.rs" { parent.to_path_buf() } else { parent.join(name.trim_end_matches(".rs")) };
        for (inline, module, mounted) in declarations(&String::from_utf8_lossy(&bytes)) {
            let below = inline.iter().fold(own.clone(), |base, part| base.join(part));
            match mounted {
                Some(mounted) => queue.push((parent.join(inline.iter().collect::<PathBuf>()).join(mounted), true)),
                None => {
                    let found: Vec<PathBuf> = [below.join(format!("{module}.rs")), below.join(&module).join("mod.rs")].into_iter().filter(|candidate| candidate.is_file()).collect();
                    if found.len() != 1 { return None; }
                    queue.push((found.into_iter().next()?, false));
                }
            }
        }
    }
    Some(lines)
}

/// 📦️ Whether a directory is a package of its own: it holds a manifest, or its package folder holds one for a language.
fn package(entries: &[std::fs::DirEntry], manifest: &str, folder: &str) -> bool {
    entries.iter().any(|entry| entry.file_name() == manifest || entry.file_name() == folder && std::fs::read_dir(entry.path()).is_ok_and(|mut languages| languages.any(|language| language.is_ok_and(|language| language.path().join(manifest).is_file()))))
}

/// 🚶️ The lines of every Rust file below `root` without the skipped directories and without nested packages.
fn walk(root: &Path, skipped: &[&str], extension: &str, manifest: &str, folder: &str) -> u64 {
    let (mut stack, mut lines) = (vec![(root.to_path_buf(), false)], 0);
    while let Some((directory, nested)) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&directory) else { continue };
        let entries: Vec<_> = entries.flatten().collect();
        if nested && package(&entries, manifest, folder) { continue; }
        for entry in entries {
            let name = entry.file_name().to_string_lossy().into_owned();
            let Ok(kind) = entry.file_type() else { continue };
            if kind.is_dir() { if !skipped.contains(&name.as_str()) { stack.push((entry.path(), true)); } }
            else if name.ends_with(extension) { lines += std::fs::read(entry.path()).map_or(0, |bytes| newlines(&bytes)); }
        }
    }
    lines
}

/// 📏️ The own source size in lines of the unit whose root file is `source`.
pub fn source_lines(source: &str, skipped: &[&str], extension: &str, manifest: &str, folder: &str) -> u64 {
    let entry = Path::new(source);
    closure(entry).unwrap_or_else(|| entry.parent().map_or(0, |root| walk(root, skipped, extension, manifest, folder)))
}
