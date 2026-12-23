//! 📏️ The own source size of a compile unit in lines: the modules its root file reaches through `mod name;` declarations, else every Rust file below the root directory without skipped directories and the folders of other packages; never the packages that share the taxonomy folder of the root.
//! @see ../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts (`sourceKlocV1`)
//! @see ../🧪️tests/🧊️cold-class (the corpus every implementation of this size must reproduce)

use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};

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

/// 📜️ The `mod name;` declarations of a source as (directory below the file's module directory, module name, `#[path]` text), inline modules adding their `#[path]` text, else their name, to the directory.
fn declarations(text: &str) -> Vec<(Vec<String>, String, Option<String>)> {
    let (tokens, mut inline, mut found, mut path) = (tokens(text), Vec::<Option<String>>::new(), Vec::new(), None);
    for at in 0..tokens.len() {
        match &tokens[at] {
            Token::Mark('{') => inline.push(match (at.checked_sub(2).and_then(|back| tokens.get(back)), tokens.get(at.wrapping_sub(1))) { (Some(Token::Word(keyword)), Some(Token::Word(name))) if keyword == "mod" => Some(path.take().unwrap_or_else(|| name.clone())), _ => None }),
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

/// 🧹️ `path` with `.` and `..` resolved by name, as rustc reads a `#[path]` below an inline module whose directory does not exist.
fn lexical(path: &Path) -> PathBuf {
    path.components().fold(PathBuf::new(), |mut found, part| {
        match part {
            Component::CurDir => {}
            Component::ParentDir if matches!(found.components().next_back(), Some(Component::Normal(_))) => { found.pop(); }
            other => found.push(other),
        }
        found
    })
}

/// 📚️ The lines of the modules `entry` reaches; a root and a mounted file own their directory, any other module file the directory of its name. `Err` names the module that has no file or two, or the file that cannot be read.
fn closure(entry: &Path) -> Result<u64, String> {
    let (mut seen, mut queue, mut lines) = (HashSet::new(), vec![(lexical(entry), true)], 0);
    while let Some((file, owner)) = queue.pop() {
        if !seen.insert(file.clone()) { continue; }
        let bytes = std::fs::read(&file).map_err(|error| format!("{}: {error}", file.display()))?;
        lines += newlines(&bytes);
        let (parent, stem) = (file.parent().unwrap_or(Path::new("")), file.file_stem().unwrap_or_default());
        let own = if owner || stem == "mod" { parent.to_path_buf() } else { parent.join(stem) };
        for (inline, module, mounted) in declarations(&String::from_utf8_lossy(&bytes)) {
            let below = inline.iter().fold(own.clone(), |base, part| base.join(part));
            match mounted {
                Some(mounted) => queue.push((lexical(&if inline.is_empty() { parent } else { &below }.join(mounted)), true)),
                None => {
                    let found: Vec<PathBuf> = [below.join(format!("{module}.rs")), below.join(&module).join("mod.rs")].into_iter().map(|candidate| lexical(&candidate)).filter(|candidate| candidate.is_file()).collect();
                    let [file] = found.as_slice() else { return Err(format!("{}: mod {module} has {} files", file.display(), found.len())) };
                    queue.push((file.clone(), false));
                }
            }
        }
    }
    Ok(lines)
}

/// 📦️ Whether a directory belongs to another package: it holds a manifest, or its package directory holds one per language.
fn packaged(directory: &Path, manifest: &str, packages: &str) -> bool {
    directory.join(manifest).is_file() || std::fs::read_dir(directory.join(packages)).is_ok_and(|entries| entries.flatten().any(|entry| entry.path().join(manifest).is_file()))
}

/// 🚶️ The lines of every Rust file below `root` without the skipped directories and the directories of other packages.
fn walk(root: &Path, skipped: &[&str], extension: &str, manifest: &str, packages: &str) -> u64 {
    let (mut stack, mut lines) = (vec![(lexical(root), false)], 0);
    while let Some((directory, nested)) = stack.pop() {
        if nested && packaged(&directory, manifest, packages) { continue; }
        let Ok(entries) = std::fs::read_dir(&directory) else { continue };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let Ok(kind) = entry.file_type() else { continue };
            if kind.is_dir() { if !skipped.contains(&name.as_str()) { stack.push((entry.path(), true)); } }
            else if name.ends_with(extension) { lines += std::fs::read(entry.path()).map_or(0, |bytes| newlines(&bytes)); }
        }
    }
    lines
}

/// 📏️ The own source size in lines of the unit whose root file is `source`; `report` hears why the module closure could not be read.
pub fn source_lines(source: &str, skipped: &[&str], extension: &str, manifest: &str, packages: &str, report: &dyn Fn(&str)) -> u64 {
    let entry = Path::new(source);
    closure(entry).unwrap_or_else(|reason| {
        report(&reason);
        entry.parent().map_or(0, |root| walk(root, skipped, extension, manifest, packages))
    })
}
