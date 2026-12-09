//! 🪆️ Subset ownership discovery: every top-level subset directory of every plugin artifact standard, as repo-relative paths.
//! @see 🟦️.ts

use semio_framework_repo_discovery::taxonomy::Taxonomy;
use std::path::Path;

const PLUGINS: &str = "✏️s/🔌️plugins";

fn subdirectories(path: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(path).into_iter().flatten().flatten().filter(|entry| entry.path().is_dir()).map(|entry| entry.file_name().to_string_lossy().into_owned()).collect();
    names.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    names
}

fn slug(text: &str) -> bool {
    let mut characters = text.chars();
    characters.next().is_some_and(|first| first.is_ascii_lowercase() || first.is_ascii_digit()) && characters.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '.' | '-'))
}

/// 🔖️ True when `name` is a subset directory of the `🪆️subsets` owner `owner`: an override roster entry, the any directory or a prefixed slug.
pub fn subset_directory(taxonomy: &Taxonomy, owner: &str, name: &str) -> bool {
    if let Some(overrides) = taxonomy.document()["subsetDirectoryOverrides"][owner].as_object() { return overrides.values().any(|value| value.as_str() == Some(name)); }
    let text = |key: &str, default: &'static str| taxonomy.document()[key].as_str().unwrap_or(default).to_owned();
    if name == text("subsetAnyDirName", "✳️any") { return true; }
    let prefix = text("subsetDirPrefix", "✳️");
    name.strip_prefix(&prefix).is_some_and(slug)
}

/// 🪆️ Lists the top-level subset directories of every plugin.
pub fn list_top_level_subset_dirs(root: &Path, taxonomy: &Taxonomy) -> Vec<String> {
    let text = |key: &str, default: &'static str| taxonomy.document()[key].as_str().unwrap_or(default).to_owned();
    let (artifacts, standards, subsets, standard_prefix) = (text("artifactsDirName", "🗿️artifacts"), text("standardsDirName", "🏅️standards"), text("subsetsDirName", "🪆️subsets"), text("standardDirPrefix", "🔖️"));
    let mut found = Vec::new();
    for plugin in subdirectories(&root.join(PLUGINS)) {
        for artifact in subdirectories(&root.join(PLUGINS).join(&plugin).join(&artifacts)) {
            for standard in subdirectories(&root.join(PLUGINS).join(&plugin).join(&artifacts).join(&artifact).join(&standards)).into_iter().filter(|name| name.starts_with(&standard_prefix)) {
                let owner = format!("{PLUGINS}/{plugin}/{artifacts}/{artifact}/{standards}/{standard}/{subsets}");
                for subset in subdirectories(&root.join(&owner)).into_iter().filter(|name| subset_directory(taxonomy, &owner, name)) { found.push(format!("{owner}/{subset}")); }
            }
        }
    }
    found
}
