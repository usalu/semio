//! 🌲️ Bounded discovery of physical test files below one repository directory.

use super::{repository_path, resolved_argument, table_ownership, text, JsonValue, Path, TableOwnership, Value, Workspace, EXTENSIONS, POLICY};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};

pub(super) struct Refusal(&'static str);
impl Refusal {
    pub(super) fn render(&self, language: &str, directory: &str) -> String {
        text(language, self.0, &[("directory", directory)])
    }
}

fn named_test(file: &str) -> bool {
    if file.split('/').any(|part| matches!(part, "🧫️fixtures" | "node_modules" | ".git" | ".cache" | ".🧬semio" | "target" | "dist" | "📤️dist" | "build" | "out" | ".venv" | "__pycache__" | "obj" | "bin" | "🗑️generated")) { return false; }
    let name = file.rsplit('/').next().unwrap_or(file);
    name.ends_with("_test.go") || (file.split('/').any(|part| part == "🧪️tests") && name.ends_with(".rs"))
        || [".test.ts", ".test.tsx", ".test.js", ".test.mjs", ".test.mts", ".spec.ts", ".spec.tsx", ".spec.js", ".spec.mjs", ".spec.mts", ".feature"].iter().any(|suffix| name.ends_with(suffix))
}

pub(super) fn select(root: &Path, cwd: &Path, directory: &str, workspace: &Workspace, tables: &[(&str, &Value, JsonValue)], cancelled: &dyn Fn() -> bool) -> Result<Vec<String>, Refusal> {
    let boundary = || Refusal("subtree.boundary");
    let local = resolved_argument(cwd, Path::new(directory)).ok_or_else(boundary)?;
    let candidate = if local.exists() { local } else { resolved_argument(root, Path::new(directory)).ok_or_else(boundary)? };
    let physical = std::fs::canonicalize(&candidate).map_err(|_| boundary())?;
    #[cfg(windows)]
    let physical = semio_framework_repo_workspace::strip_verbatim(&physical);
    if physical != candidate || !physical.is_dir() || physical == root { return Err(boundary()); }
    let relative = repository_path(physical.strip_prefix(root).map_err(|_| boundary())?).ok_or_else(boundary)?;
    if relative.is_empty() || physical.as_os_str().to_string_lossy().encode_utf16().count() > 256 { return Err(boundary()); }
    let limit = POLICY["limits"]["maximumFiles"].as_u64().unwrap_or(256) as usize;
    let mut pending = vec![relative];
    let mut selected = BTreeSet::new();
    let mut visited = 0usize;
    while let Some(folder) = pending.pop() {
        if cancelled() { return Err(Refusal("subtree.unavailable")); }
        let stop = AtomicBool::new(false);
        let entries = workspace.list(&folder, &stop, &mut |_| stop.store(cancelled(), Ordering::Release)).map_err(|_| Refusal("subtree.unavailable"))?;
        for entry in entries {
            if cancelled() { return Err(Refusal("subtree.unavailable")); }
            visited += 1;
            if visited > 65536 { return Err(Refusal("subtree.too-wide")); }
            let file = format!("{folder}/{}", entry.name);
            if file.split('/').any(|part| matches!(part, "🧫️fixtures" | "node_modules" | ".git" | ".cache" | ".🧬semio" | "target" | "dist" | "📤️dist" | "build" | "out" | ".venv" | "__pycache__" | "obj" | "bin" | "🗑️generated")) { continue; }
            if root.join(&file).as_os_str().to_string_lossy().encode_utf16().count() > 256 { return Err(boundary()); }
            let metadata = std::fs::symlink_metadata(root.join(&file)).map_err(|_| Refusal("subtree.unavailable"))?;
            if metadata.file_type().is_symlink() { return Err(boundary()); }
            if entry.directory { pending.push(file); continue; }
            if !metadata.is_file() { continue; }
            let declared = tables.iter().any(|(table_root, _, table)| file.strip_prefix(*table_root).and_then(|tail| tail.strip_prefix('/')).is_some_and(|module| matches!(table_ownership(table, module), TableOwnership::Suite(_))));
            let helper = tables.iter().any(|(table_root, _, table)| file.strip_prefix(*table_root).and_then(|tail| tail.strip_prefix('/')).is_some_and(|module| matches!(table_ownership(table, module), TableOwnership::Helper)));
            if !helper && EXTENSIONS.iter().any(|suffix| file.ends_with(*suffix)) && (declared || named_test(&file)) {
                selected.insert(file);
                if selected.len() > limit { return Err(Refusal("subtree.too-wide")); }
            }
        }
    }
    Ok(selected.into_iter().collect())
}

#[cfg(test)]
mod tests {
    use super::named_test;
    #[test]
    fn selects_registered_nested_file_and_excludes_declared_helper() {
        use super::{repository_path, select, Workspace};
        use crate::{OwnedJsonSchemaValidator, ValidationControl};
        use std::path::Path;
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|path| path.join("MODULE.bazel").is_file()).unwrap().canonicalize().unwrap();
        let table_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../⌨️command/🌲️subtree").canonicalize().unwrap();
        let directory = table_root.join("🧪️tests/📂️workspace");
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
        let (table, _) = OwnedJsonSchemaValidator::compile("{}").unwrap().validate_document_with_control(&fixture["workspace"]["table"].to_string(), &ValidationControl::default()).unwrap();
        let table_path = repository_path(table_root.strip_prefix(&root).unwrap()).unwrap();
        let policy = serde_json::Value::Null;
        let tables = [(table_path.as_str(), &policy, table)];
        let workspace = Workspace::new(&root).unwrap();
        let selected = match select(&root, &root, directory.to_str().unwrap(), &workspace, &tables, &|| false) { Ok(selected) => selected, Err(_) => panic!("nested subtree refused") };
        let prefix = repository_path(directory.strip_prefix(&root).unwrap()).unwrap();
        let expected: Vec<String> = fixture["workspace"]["selected"].as_array().unwrap().iter().map(|value| format!("{prefix}/{}", value.as_str().unwrap())).collect();
        assert_eq!(selected, expected);
    }

    #[test]
    fn selects_neutral_test_names_and_excludes_fixtures() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
        for row in fixture["cases"].as_array().unwrap() {
            assert_eq!(named_test(row["path"].as_str().unwrap()), row["selected"].as_bool().unwrap());
        }
    }
}
