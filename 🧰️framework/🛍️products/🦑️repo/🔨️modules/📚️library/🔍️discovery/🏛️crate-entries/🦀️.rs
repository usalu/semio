//! 🏛️ Rust crate entries: every marked Rust package with the crate-root file its manifest declares, its role, owner and plugin id.
//! @see ../⚖️laws/🧩️plugin-consistency/🏛️foundation/🟦️.ts

use crate::collation::byte_cmp;
use crate::owner_markers::strip_emoji;
use crate::repository_scan::{discover_packages, DiscoveredPackage};
use crate::source_access::normalize_path;
use crate::taxonomy::Taxonomy;
use crate::Stop;
use std::collections::BTreeMap;
use std::path::Path;

/// 🏗️ One discovered Rust crate; `plugin_id` is empty outside plugin owners.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrateRef {
    pub dir: String,
    /// 🚪️ Empty when the manifest declares no entry file the repository contains.
    pub lib_rel_path: String,
    pub target_rel_paths: Vec<String>,
    pub role: String,
    pub owner_rel: String,
    pub plugin_id: String,
}

fn last_segment(path: &str) -> &str { path.rsplit('/').next().unwrap_or(path) }

/// 🔌️ Owner directories of every `plugin` package, longest first.
pub fn plugin_owner_dirs(packages: &[DiscoveredPackage]) -> Vec<String> {
    let mut owners: Vec<String> = Vec::new();
    for package in packages.iter().filter(|package| package.role == "plugin") {
        if !owners.contains(&package.owner_rel) { owners.push(package.owner_rel.clone()); }
    }
    owners.sort_by_key(|owner| std::cmp::Reverse(owner.len()));
    owners
}

/// 🔑️ The ASCII plugin slug owning a path, empty outside every plugin owner.
pub fn scope_key(owners: &[String], rel_path: &str) -> String {
    let norm = rel_path.replace('\\', "/");
    owners.iter().find(|owner| norm == **owner || norm.starts_with(&format!("{owner}/"))).map_or_else(String::new, |owner| strip_emoji(last_segment(owner)))
}

/// 🚦️ Findings of crates outside plugin owners land as `low`; plugin findings keep the rule's priority.
pub fn new_surface_priority<'a>(crate_ref: &CrateRef, plugin_priority: &'a str) -> &'a str { if crate_ref.plugin_id.is_empty() { "low" } else { plugin_priority } }

fn header_is_target(line: &str) -> bool {
    let Some(rest) = line.trim().strip_prefix('[') else { return false };
    let rest = rest.strip_prefix('[').unwrap_or(rest);
    let Some(rest) = ["lib", "bin", "test", "bench", "example"].iter().find_map(|name| rest.strip_prefix(name)) else { return false };
    matches!(rest, "]" | "]]")
}

fn declared_path(line: &str) -> Option<&str> {
    let rest = line.trim().strip_prefix("path")?.trim_start().strip_prefix('=')?.trim_start().strip_prefix('"')?;
    let end = rest.find('"')?;
    (end > 0 && rest[end + 1..].trim().is_empty()).then(|| &rest[..end])
}

/// 🎯️ Every target `path` a manifest declares (`[lib]`, `[[bin]]`, `[[test]]`, `[[bench]]`, `[[example]]`), repo-relative, in manifest order.
fn declared_target_paths(root: &Path, manifest_dir: &str) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(root.join(manifest_dir).join("Cargo.toml")) else { return Vec::new() };
    let lines: Vec<&str> = text.lines().collect();
    let mut paths = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        if !header_is_target(line) { continue; }
        for next in &lines[index + 1..] {
            if next.trim_start().starts_with('[') { break; }
            if let Some(declared) = declared_path(next) {
                let joined = normalize_path(&root.join(manifest_dir).join(declared));
                paths.push(joined.strip_prefix(root).unwrap_or(&joined).to_string_lossy().replace('\\', "/"));
                break;
            }
        }
    }
    paths
}

fn entry_path(root: &Path, taxonomy: &Taxonomy, manifest_dir: &str, owner_rel: &str) -> Result<Option<String>, Stop> {
    if let Some(first) = declared_target_paths(root, manifest_dir).into_iter().next() { return Ok(Some(first)); }
    let contracts = taxonomy.get("ecosystems").get("🦀️rust").map(|row| row["entryContractIds"].clone()).unwrap_or_default();
    for id in contracts.as_array().into_iter().flatten().filter_map(|id| id.as_str()) {
        let entry = taxonomy.contract_filename(Some(id)).ok_or_else(|| Stop::Failed(format!("[taxonomy] unknown filename contract {}.", serde_json::json!(id))))?;
        if root.join(manifest_dir).join(&entry).exists() { return Ok(Some(format!("{manifest_dir}/{entry}"))); }
        if root.join(owner_rel).join(&entry).exists() { return Ok(Some(format!("{owner_rel}/{entry}"))); }
    }
    Ok(None)
}

/// 🔎️ Every marked Rust crate, sorted by directory. A crate whose manifest declares no entry file the repository contains keeps an empty `lib_rel_path` for the caller to report.
pub fn discover_crate_dirs(root: &Path, taxonomy: &Taxonomy, cancelled: &dyn Fn() -> bool, progress: &dyn Fn(usize)) -> Result<Vec<CrateRef>, Stop> {
    let packages = discover_packages(root, taxonomy, cancelled, progress)?;
    let owners = plugin_owner_dirs(&packages);
    let mut found = BTreeMap::new();
    for package in packages.iter().filter(|package| package.lang == "🦀️rust") {
        if cancelled() { return Err(Stop::Cancelled); }
        found.insert(package.package_rel.clone(), CrateRef {
            dir: package.package_rel.clone(), lib_rel_path: entry_path(root, taxonomy, &package.package_rel, &package.owner_rel)?.unwrap_or_default(), target_rel_paths: declared_target_paths(root, &package.package_rel), role: package.role.clone(),
            owner_rel: package.owner_rel.clone(), plugin_id: scope_key(&owners, &package.owner_rel),
        });
    }
    let mut crates: Vec<CrateRef> = found.into_values().collect();
    crates.sort_by(|a, b| byte_cmp(&a.dir, &b.dir));
    Ok(crates)
}
