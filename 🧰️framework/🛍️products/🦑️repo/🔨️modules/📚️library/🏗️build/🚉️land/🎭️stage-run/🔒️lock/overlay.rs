//! 🪞 Materializes a bounded checkout at the shared stage overlay name.

use super::source::Observation;
use super::physical_lock::PhysicalLock;
use semio_framework_filesystem_workspace::Workspace;
use semio_framework_hash::sha256_hex;
use std::{fs, path::{Path, PathBuf}};

pub fn canonical(path: &Path) -> Option<PathBuf> {
    let physical = path.canonicalize().ok()?;
    #[cfg(windows)]
    {
        let value = physical.to_str()?;
        if let Some(local) = value.strip_prefix(r"\\?\") {
            if local.as_bytes().get(1) != Some(&b':') { return None; }
            return Some(PathBuf::from(local));
        }
    }
    Some(physical)
}

pub struct Overlay {
    pub path: PathBuf,
    pub workspace: Workspace,
    pub lock: PhysicalLock,
}

fn name(stage: &Path, lane: &str) -> Option<String> {
    let mut label = String::new();
    let mut separator = false;
    for character in lane.chars() {
        if character.is_ascii_alphanumeric() || "._-".contains(character) {
            if separator && !label.is_empty() { label.push('-'); }
            separator = false;
            if !label.is_empty() || character.is_ascii_alphanumeric() { label.push(character); }
        } else {
            separator = true;
        }
    }
    if separator && !label.is_empty() { label.push('-'); }
    label.truncate(label.len().min(16));
    if label.is_empty() { label.push_str("stage"); }
    Some(format!("st-{label}-{}", &sha256_hex(stage.to_str()?.as_bytes())[..6]))
}

/// 🛤 Uses the authored short override. The retained owner handles other root configurations.
pub fn path(root: &Path, stage: &Path, lane: &str, base: &Path) -> Option<PathBuf> {
    if !base.is_absolute() || base.starts_with(stage)
        || base.components().any(|component| component == std::path::Component::ParentDir) { return None; }
    if base.starts_with(root) && !base.starts_with(root.join(".cache")) { return None; }
    let identity = sha256_hex(root.to_str()?.as_bytes());
    let overlay = base.join("o").join(&identity[..4]).join(name(stage, lane)?);
    (overlay.to_str()?.encode_utf16().count() <= 64).then_some(overlay)
}

/// 🔐 Claims the same persistent writer lock as all Stage commands.
pub fn create(
    path: &Path,
    directory: &str,
    files: &Observation,
    manifest: &[u8],
    staged_lock: Option<&[u8]>,
    cancelled: &dyn Fn() -> bool,
) -> Option<Overlay> {
    let parent = path.parent()?;
    let cargo = path.join(directory);
    let maximum = super::source::bound("maximumPathUnits") as usize;
    if cancelled() || files.files.keys().any(|name| {
        cargo.join(name).to_str().is_none_or(|name| name.encode_utf16().count() > maximum)
    }) { return None; }
    fs::create_dir_all(parent).ok()?;
    if canonical(parent)? != parent { return None; }
    let lock = PhysicalLock::open(&PathBuf::from(format!("{}.lock", path.to_str()?))).ok()?;
    if !lock.try_take().ok()? || path.symlink_metadata().is_ok() { return None; }
    fs::create_dir(path).ok()?;
    let workspace = Workspace::new(path).ok()?;
    if !directory.is_empty() { fs::create_dir_all(&cargo).ok()?; }
    for (name, (_, bytes)) in &files.files {
        if cancelled() { return None; }
        if matches!(name.as_str(), "Cargo.toml" | "Cargo.lock") { continue; }
        let destination = cargo.join(name);
        fs::create_dir_all(destination.parent()?).ok()?;
        fs::write(destination, bytes).ok()?;
    }
    fs::write(cargo.join("Cargo.toml"), manifest).ok()?;
    if let Some(bytes) = staged_lock.or_else(|| files.files.get("Cargo.lock").map(|(_, bytes)| bytes.as_slice())) {
        fs::write(cargo.join("Cargo.lock"), bytes).ok()?;
    }
    Some(Overlay { path: path.to_owned(), workspace, lock })
}
