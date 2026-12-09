//! 🎯 Binds `-p <package>` of a repository Cargo command to the manifest of the package, so a package of an isolated native workspace resolves and builds in the lane of that workspace.
//! @see 🧪️tests/🔣️.json
use std::fs;
use std::path::{Component, Path, PathBuf};

const INDEX: &str = "📋️build-owners.json";
const MAXIMUM_INDEX_BYTES: u64 = 64 << 20;
const MAXIMUM_MANIFEST_BYTES: u64 = 1 << 20;

/// 🗂️ The manifest and declared workspace of each name, from the owner index: exactly one Cargo owner per name whose manifest is a file, else `None` for that name.
fn locate(root: &Path, names: &[&str]) -> Vec<Option<(PathBuf, Option<String>)>> {
    let index = root.join(INDEX);
    let Ok(meta) = fs::metadata(&index) else { return vec![None; names.len()] };
    if meta.len() > MAXIMUM_INDEX_BYTES { return vec![None; names.len()]; }
    let Ok(text) = fs::read_to_string(&index) else { return vec![None; names.len()] };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else { return vec![None; names.len()] };
    let Some(owners) = value["owners"].as_array() else { return vec![None; names.len()] };
    names.iter().map(|wanted| {
        let mut named = owners.iter().filter(|owner| owner["name"].as_str() == Some(*wanted) && owner["manifest"].as_str().is_some_and(|manifest| manifest.ends_with("Cargo.toml")));
        let (Some(owner), None) = (named.next(), named.next()) else { return None };
        let manifest = root.join(owner["manifest"].as_str()?);
        if fs::metadata(&manifest).map_or(true, |meta| !meta.is_file() || meta.len() > MAXIMUM_MANIFEST_BYTES) { return None; }
        let (package, workspace) = package_keys(&fs::read_to_string(&manifest).ok()?);
        (package.as_deref() == Some(*wanted)).then_some((manifest, workspace))
    }).collect()
}

/// 🏠 Whether the repository root is itself a Cargo workspace.
fn root_workspace(root: &Path) -> bool {
    fs::read_to_string(root.join("Cargo.toml")).is_ok_and(|text| text.lines().any(|line| line.trim() == "[workspace]"))
}

fn selectors(head: &[String]) -> Option<Vec<&str>> {
    let mut names = Vec::new();
    let mut index = 1;
    while index < head.len() {
        let word = head[index].as_str();
        if word == "-p" || word == "--package" { names.push(head.get(index + 1)?.as_str()); index += 1; }
        else if let Some(name) = word.strip_prefix("--package=") { names.push(name); }
        index += 1;
    }
    Some(names)
}

fn package_keys(text: &str) -> (Option<String>, Option<String>) {
    let (mut inside, mut name, mut workspace) = (false, None, None);
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') { inside = line == "[package]"; continue; }
        if !inside { continue; }
        let Some((key, value)) = line.split_once('=') else { continue };
        let value = value.trim().split('#').next().unwrap_or("").trim().trim_matches('"');
        match key.trim() { "name" => name = Some(value.to_owned()), "workspace" => workspace = Some(value.to_owned()), _ => {} }
    }
    (name, workspace)
}

fn owner(manifest: &Path, declared: Option<&str>) -> Option<PathBuf> {
    let directory = manifest.parent()?;
    if let Some(declared) = declared { return Some(normal(&directory.join(declared))); }
    directory.ancestors().find(|candidate| fs::read_to_string(candidate.join("Cargo.toml")).is_ok_and(|text| text.lines().any(|line| line.trim() == "[workspace]"))).map(Path::to_path_buf)
}

fn normal(path: &Path) -> PathBuf {
    let mut parts: Vec<Component> = Vec::new();
    for part in path.components() {
        match part { Component::ParentDir if matches!(parts.last(), Some(Component::Normal(_))) => { parts.pop(); } Component::CurDir => {} other => parts.push(other) }
    }
    parts.iter().collect()
}

fn relative(from: &Path, to: &Path) -> PathBuf {
    let (from, to): (Vec<Component>, Vec<Component>) = (from.components().collect(), to.components().collect());
    let shared = from.iter().zip(&to).take_while(|(left, right)| left == right).count();
    let mut result: PathBuf = from[shared..].iter().map(|_| "..").collect();
    for part in &to[shared..] { result.push(part); }
    result
}

/// 🎯 The words of a Cargo command with `--manifest-path <manifest of the package>` bound after the subcommand, or the words unchanged: no package selector, an explicit manifest, a working directory outside the repository, a package that is no repository package or is declared twice, packages of different workspaces, and packages of the workspace at the repository root, which Cargo resolves itself.
pub fn bind(root: &Path, cwd: &Path, words: &[String]) -> Vec<String> {
    let delimiter = words.iter().position(|word| word == "--").unwrap_or(words.len());
    let head = &words[..delimiter];
    if words.iter().any(|word| word == "--manifest-path" || word.starts_with("--manifest-path=")) || !cwd.starts_with(root) { return words.to_vec(); }
    let Some(names) = selectors(head).filter(|names| !names.is_empty()) else { return words.to_vec() };
    let Some(rows) = locate(root, &names).into_iter().collect::<Option<Vec<_>>>() else { return words.to_vec() };
    let owners: Vec<Option<PathBuf>> = rows.iter().map(|(manifest, declared)| owner(manifest, declared.as_deref())).collect();
    let Some(first) = owners[0].as_ref().filter(|first| owners.iter().all(|owner| owner.as_ref() == Some(*first))) else { return words.to_vec() };
    if normal(first) == normal(root) && root_workspace(root) { return words.to_vec(); }
    let mut bound = vec![words[0].clone(), "--manifest-path".to_owned(), relative(cwd, &rows[0].0).to_string_lossy().into_owned()];
    bound.extend_from_slice(&words[1..]);
    bound
}

/// 🏛️ The Cargo workspace manifest, relative to the repository root with `/` separators, that owns every package of `names`: the owner the profile policy is registered for; `None` when a package is unknown or the packages differ in owner.
pub fn workspace_owner(root: &Path, names: &[String]) -> Option<String> {
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let rows = locate(root, &names).into_iter().collect::<Option<Vec<_>>>()?;
    let owners: Vec<PathBuf> = rows.iter().map(|(manifest, declared)| owner(manifest, declared.as_deref())).collect::<Option<_>>()?;
    let first = owners.first().filter(|first| owners.iter().all(|owner| normal(owner) == normal(first)))?;
    let inside = normal(first).strip_prefix(normal(root)).ok()?.join("Cargo.toml");
    Some(inside.components().map(|part| part.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn words(row: &Value, key: &str) -> Vec<String> { row[key].as_array().unwrap().iter().map(|word| word.as_str().unwrap().to_owned()).collect() }

    #[test]
    fn follows_the_shared_vector() {
        let fixture: Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
        for tree in fixture["trees"].as_array().unwrap() {
            let root = std::env::temp_dir().join(format!("semio-package-manifest-{}-{}", std::process::id(), tree["name"].as_str().unwrap().replace(' ', "-")));
            let _ = fs::remove_dir_all(&root);
            for (path, text) in tree["files"].as_object().unwrap() {
                fs::create_dir_all(root.join(path).parent().unwrap()).unwrap();
                fs::write(root.join(path), text.as_str().unwrap()).unwrap();
            }
            for row in tree["cases"].as_array().unwrap() {
                fs::create_dir_all(root.join(row["cwd"].as_str().unwrap())).unwrap();
                assert_eq!(bind(&root, &root.join(row["cwd"].as_str().unwrap()), &words(row, "args")), words(row, "expected"), "{} / {}", tree["name"], row["name"]);
            }
            let outside = words(&fixture["outside"], "args");
            assert_eq!(bind(&root, Path::new(fixture["outside"]["cwd"].as_str().unwrap()), &outside), outside);
            let _ = fs::remove_dir_all(&root);
        }
    }

    #[test]
    fn reads_the_package_keys_of_a_manifest() {
        let text = "[package]\nname = \"a\" # note\nworkspace = \"../..\"\n[dependencies]\nname = \"b\"\n";
        assert_eq!(package_keys(text), (Some("a".to_owned()), Some("../..".to_owned())));
    }
}
