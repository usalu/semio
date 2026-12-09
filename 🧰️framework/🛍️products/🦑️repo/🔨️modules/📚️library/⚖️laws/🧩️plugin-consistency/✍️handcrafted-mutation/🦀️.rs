//! ✍️ Example hygiene laws of the handcrafted grammar: empty or envelope-only example assets and example Rust leaves no `🦀️.rs` wires
//! in through `#[path]`.
//! @see ../../../🚨️policy/🔖️breach/🦀️.rs

use semio_framework_repo_discovery::crate_entries::CrateRef;
use semio_framework_repo_discovery::source_access::{list_dir, normalize_path, walk_rel_files};
use semio_framework_repo_discovery::taxonomy::Taxonomy;
use semio_framework_repo_discovery::Stop;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::Breach;

const EXAMPLES_SEGMENT: &str = "/📚️examples/";

/// 🕳️ Every `.semio` asset below `📚️examples/**/🖼️assets/` of 64 bytes or fewer.
pub fn empty_example_breaches(root: &Path, taxonomy: &Taxonomy, cancelled: &dyn Fn() -> bool, progress: &dyn Fn(usize)) -> Result<Vec<Breach>, Stop> {
    let assets = format!("/{}/", taxonomy.text("exampleAssetsDirName"));
    let files = walk_rel_files(root, taxonomy, &[""], &|rel, name| {
        let rel = rel.replace('\\', "/");
        name.ends_with(".semio") && (rel.contains(EXAMPLES_SEGMENT) || rel.starts_with("📚️examples/")) && rel.contains(&assets)
    }, cancelled, progress)?;
    Ok(files.into_iter().filter_map(|rel| {
        let size = std::fs::metadata(root.join(&rel)).ok()?.len();
        (size <= 64).then(|| Breach::new(format!("empty-example-{rel}"), "handcrafted-grammar/empty-example", &rel, "high", format!("\"{rel}\" is an empty/envelope-only example asset ({size} bytes ≤ 64)"), format!("\"{rel}\" ist ein leeres Beispiel-Asset ohne Nutzlast ({size} Bytes ≤ 64)")))
    }).collect())
}

fn path_attribute(line: &str) -> Option<&str> {
    let rest = &line[line.find("#[path")? + 6..];
    let rest = rest.trim_start().strip_prefix('=')?.trim_start().strip_prefix('"')?;
    let end = rest.find('"')?;
    (end > 0 && rest[end + 1..].starts_with(']')).then(|| &rest[..end])
}

fn module_name(line: &str) -> Option<&str> {
    let rest = line.strip_prefix("pub").filter(|rest| rest.starts_with(char::is_whitespace)).map_or(line, str::trim_start);
    let rest = rest.strip_prefix("mod")?;
    if !rest.starts_with(char::is_whitespace) { return None; }
    let rest = rest.trim_start();
    let end = rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(rest.len());
    (end > 0 && !rest.starts_with(|c: char| c.is_ascii_digit())).then(|| &rest[..end])
}

/// 🔗️ Every module file a glue file reaches through `mod` declarations and `#[path]` attributes, as absolute normalized paths.
pub fn collect_glue_path_targets(glue: &Path) -> HashSet<PathBuf> {
    let mut declared = HashSet::new();
    let Ok(text) = std::fs::read_to_string(glue) else { return declared };
    let lib_dir = glue.parent().unwrap_or(Path::new("")).to_path_buf();
    let mut bases = vec![lib_dir.clone()];
    let mut pending: Option<String> = None;
    for raw in text.lines() {
        let line = raw.trim();
        if let Some(path) = path_attribute(line) { pending = Some(path.to_owned()); continue; }
        if let Some(name) = module_name(line) {
            let base = bases.last().unwrap_or(&lib_dir).clone();
            let resolved = match pending.take().as_deref() { None => base.join(name), Some(".") => base, Some(path) => normalize_path(&base.join(path)) };
            let as_file = if resolved.to_string_lossy().ends_with(".rs") { resolved.clone() } else { PathBuf::from(format!("{}.rs", resolved.display())) };
            let as_mod = resolved.join("mod.rs");
            declared.insert(normalize_path(&if as_file.exists() || !as_mod.exists() { as_file.clone() } else { as_mod }));
            if line.contains('{') { bases.push(if resolved.to_string_lossy().ends_with(".rs") { resolved.parent().unwrap_or(&resolved).to_path_buf() } else { resolved }); }
            continue;
        }
        pending = None;
        for _ in line.matches('{') { bases.push(bases.last().unwrap_or(&lib_dir).clone()); }
        for _ in line.matches('}') { if bases.len() > 1 { bases.pop(); } }
    }
    declared
}

/// ☠️ Every `.rs` below `📚️examples` that is neither a crate entry nor reached by a `🦀️.rs` through `#[path]`.
pub fn dead_example_leaf_breaches(root: &Path, taxonomy: &Taxonomy, crates: &[CrateRef], cancelled: &dyn Fn() -> bool, progress: &dyn Fn(usize)) -> Result<Vec<Breach>, Stop> {
    let mut owners: Vec<&str> = Vec::new();
    for owner in crates.iter().map(|crate_ref| crate_ref.owner_rel.as_str()).filter(|owner| !owner.is_empty()) { if !owners.contains(&owner) { owners.push(owner); } }
    let glue_roots: Vec<&str> = if owners.is_empty() { vec!["✏️s/🔌️plugins"] } else { owners.clone() };
    let mut reachable = HashSet::new();
    for crate_ref in crates {
        for entry in std::iter::once(&crate_ref.lib_rel_path).chain(&crate_ref.target_rel_paths).filter(|entry| !entry.is_empty()) {
            reachable.insert(normalize_path(&root.join(entry)));
            reachable.extend(collect_glue_path_targets(&root.join(entry)));
        }
    }
    for glue in walk_rel_files(root, taxonomy, &glue_roots, &|_, name| name == "🦀️.rs", cancelled, progress)? { reachable.extend(collect_glue_path_targets(&root.join(glue))); }
    let framework = list_dir(root).into_iter().map(|(name, _)| name).find(|name| name.ends_with("framework"));
    let example_roots: Vec<&str> = if !owners.is_empty() { owners } else if let Some(name) = framework.as_deref() { vec!["✏️s/🔌️plugins", name] } else { vec!["✏️s/🔌️plugins"] };
    let files = walk_rel_files(root, taxonomy, &example_roots, &|rel, name| name.ends_with(".rs") && rel.replace('\\', "/").contains(EXAMPLES_SEGMENT), cancelled, progress)?;
    Ok(files.into_iter().filter(|rel| !reachable.contains(&normalize_path(&root.join(rel)))).map(|rel| {
        Breach::new(format!("dead-example-leaf-{rel}"), "taxonomy/dead-example-leaf", &rel, "high", format!("\"{rel}\" is not reachable via #[path] from any 🦀️.rs"), format!("\"{rel}\" ist über #[path] von keinem 🦀️.rs erreichbar"))
    }).collect())
}
