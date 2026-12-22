//! 🏠️ Resolves the native dashboard's editor catalog through the workspace's authored provider.
use serde_json::Value;
use std::{fs, path::{Path, PathBuf}};

const MAX_METADATA: u64 = 8_388_608;

fn relative(value: &Value) -> Result<&Path, String> {
    let name = value.as_str().ok_or("Catalog path must be text")?;
    if name.encode_utf16().count() > 256 || name.split('/').any(|part| part.is_empty() || part == "." || part == "..")
        || name.chars().any(|c| matches!(c, '\\' | ':') || c.is_control()) {
        return Err("Catalog path must be workspace-relative".into());
    }
    Ok(Path::new(name))
}

fn read(workspace: &Path, path: &Path) -> Result<Value, String> {
    let path = workspace.join(path);
    let meta = fs::symlink_metadata(&path).map_err(|error| error.to_string())?;
    if !meta.is_file() || meta.len() > MAX_METADATA || !path.canonicalize().is_ok_and(|path| path.starts_with(workspace)) {
        return Err("Catalog metadata file authority refused".into());
    }
    let bytes = fs::read(&path).map_err(|error| error.to_string())?;
    serde_json::from_slice(&bytes).map_err(|error| format!("{}: {error}", path.display()))
}

fn publication_root(workspace: &Path, provider: &Value) -> Result<Option<PathBuf>, String> {
    let owner = relative(&provider["ownerRoot"])?;
    if !workspace.join(owner).try_exists().map_err(|error| error.to_string())? { return Ok(None); }
    let source = relative(&provider["sourcePath"])?;
    if !source.starts_with(owner) || source.file_name().and_then(|name| name.to_str()) != Some("🟦️.ts") {
        return Err("Catalog source must belong to its registered owner".into());
    }
    let source_file = workspace.join(source);
    if !fs::symlink_metadata(&source_file).is_ok_and(|metadata| metadata.is_file())
        || !source_file.canonicalize().is_ok_and(|path| path.starts_with(workspace)) {
        return Err("Regular registered catalog source required".into());
    }
    let manifest = read(workspace, &source.with_file_name("🔣️.json"))?;
    let publication_owner = relative(&manifest["ownerRoot"])?;
    let output = relative(&manifest["outputRoot"])?;
    if manifest["version"] != 1 || !publication_owner.starts_with(owner) || !source.starts_with(publication_owner)
        || output == publication_owner || !output.starts_with(publication_owner) {
        return Err("Catalog publication must belong to its registered source owner".into());
    }
    let path = workspace.join(output);
    for ancestor in path.ancestors().take_while(|path| *path != workspace) {
        match ancestor.canonicalize() {
            Ok(physical) if physical.starts_with(workspace) => break,
            Ok(_) => return Err("Catalog publication resolves outside the workspace".into()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error.to_string()),
        }
    }
    Ok(Some(path))
}

/// 🗂️ Reads the same owner-bound publication data selected by the playground tooling.
pub(super) fn workspace_catalog_root(workspace: &Path) -> Result<Option<PathBuf>, String> {
    let file = Path::new("📋️build-owners.json");
    if !workspace.join(file).try_exists().map_err(|error| error.to_string())? { return Ok(None); }
    let workspace = workspace.canonicalize().map_err(|error| error.to_string())?;
    let registry = read(&workspace, file)?;
    if registry["version"] != 1 { return Err("Unsupported catalog owner registry version".into()); }
    let providers = registry["catalogProviders"].as_array().filter(|rows| rows.len() <= 64).ok_or("Bounded catalog providers required")?;
    let mut selected = None;
    for provider in providers {
        if let Some(path) = publication_root(&workspace, provider)? {
            if selected.replace(path).is_some() { return Err("Exactly one workspace playground catalog publication required".into()); }
        }
    }
    Ok(selected)
}
