//! 🗂️ Expands the deepest declared suites for a changed source.
use super::super::{suites, JsonValue, Value, Workspace, SUITE_SCHEMA};
use super::CLASSIFIER;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::sync::LazyLock;

static PROTOCOL: LazyLock<Value> = LazyLock::new(|| {
    let schema: Value = serde_json::from_str(SUITE_SCHEMA).expect("suite schema");
    schema["definitions"]["Protocol"]["const"].clone()
});

fn discover(root: &Path, workspace: &Workspace, owner: &str, cancelled: &dyn Fn() -> bool) -> Option<BTreeSet<String>> {
    let mut found = BTreeSet::new();
    let mut pending = vec![(String::new(), false)];
    let skip = PROTOCOL["skippedDirectories"].as_array()?;
    while let Some((directory, inside)) = pending.pop() {
        if cancelled() { return None; }
        for entry in fs::read_dir(root.join(owner).join(&directory)).ok()? {
            if cancelled() { return None; }
            let entry = entry.ok()?;
            let name = entry.file_name().into_string().ok()?;
            let file = if directory.is_empty() { name.clone() } else { format!("{directory}/{name}") };
            let kind = entry.file_type().ok()?;
            if kind.is_dir() && !skip.iter().any(|skip| skip.as_str() == Some(&name)) {
                pending.push((file, inside || PROTOCOL["testDirectory"].as_str() == Some(&name)));
            } else if kind.is_file() && inside && name.ends_with(PROTOCOL["extension"].as_str()?) {
                let source = super::super::metadata(workspace, &format!("{owner}/{file}"), cancelled)??;
                if CLASSIFIER.as_ref()?.process.is_match_with_cancellation(&source, cancelled)? { found.insert(file); }
            }
        }
    }
    Some(found)
}

#[derive(Default)]
pub(super) struct Inventory(BTreeMap<String, BTreeSet<String>>);

impl Inventory {
    pub(super) fn expand(&mut self, root: &Path, workspace: &Workspace, file: &str,
        tables: &[(&str, &Value, JsonValue)], cancelled: &dyn Fn() -> bool) -> Option<(Vec<String>, Vec<String>)> {
        let Some((owner, policy, table, module)) = tables.iter().find_map(|(owner, policy, table)| {
            file.strip_prefix(owner)?.strip_prefix('/').map(|module| (*owner, *policy, table, module))
        }) else { return Some((Vec::new(), Vec::new())); };
        let mut depth = None;
        let mut chosen = Vec::new();
        for suite in table["suites"].as_array()? {
            let best = suite["trees"].as_array().into_iter().flatten().filter_map(JsonValue::as_str)
                .filter(|tree| module == *tree || module.strip_prefix(*tree).is_some_and(|tail| tail.starts_with('/')))
                .map(str::len).max();
            if best.is_none() || best < depth { continue; }
            if best > depth { chosen.clear(); depth = best; }
            chosen.push(suite);
        }
        if chosen.is_empty() { return Some((Vec::new(), Vec::new())); }
        if !self.0.contains_key(owner) { self.0.insert(owner.to_owned(), discover(root, workspace, owner, cancelled)?); }
        let discovered = self.0.get(owner)?;
        let helpers = table["helpers"].as_array()?;
        let mut files = BTreeSet::new();
        let mut names = Vec::new();
        for suite in &chosen {
            names.push(format!("{}:{}", policy["id"].as_str()?, suite["id"].as_str()?));
            for explicit in suite["files"].as_array().into_iter().flatten() {
                let path = explicit.as_str()?;
                if !discovered.contains(path) && !helpers.iter().any(|helper| helper == path) {
                    files.insert(format!("{owner}/{path}"));
                }
            }
        }
        for member in discovered {
            if cancelled() { return None; }
            if helpers.iter().any(|helper| helper == member.as_str()) { continue; }
            if suites::owners(table, member).iter().any(|found| chosen.iter().any(|suite| std::ptr::eq(*found, *suite))) {
                files.insert(format!("{owner}/{member}"));
            }
        }
        Some((files.into_iter().collect(), names))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_schema_validator::{parse_bounded_buffer, JsonBufferBounds};

    #[test]
    fn deepest_suites_expand_discovered_and_explicit_members() {
        let data: Value = serde_json::from_str(include_str!("../🧪️tests/suite-selection.json")).unwrap();
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let workspace = Workspace::new(root).unwrap();
        let table = data["table"].to_string();
        let table = parse_bounded_buffer(&table, JsonBufferBounds::for_bytes(table.len()), &|| false).unwrap();
        let policy = serde_json::json!({"id":"build"});
        let mut inventory = Inventory::default();
        let discovered = [data["tests"][0].as_str().unwrap(), data["table"]["helpers"][0].as_str().unwrap()];
        inventory.0.insert("build".into(), discovered.into_iter().map(str::to_owned).collect());
        let file = format!("build/{}", data["module"].as_str().unwrap());
        let (files, suites) = inventory.expand(root, &workspace, &file, &[("build", &policy, table)], &|| false).unwrap();
        let qualified = |field: &str, prefix: &str| data[field].as_array().unwrap().iter()
            .map(|name| format!("{prefix}{}", name.as_str().unwrap())).collect::<Vec<_>>();
        assert_eq!(files, qualified("tests", "build/"));
        assert_eq!(suites, qualified("suites", "build:"));
    }
}
