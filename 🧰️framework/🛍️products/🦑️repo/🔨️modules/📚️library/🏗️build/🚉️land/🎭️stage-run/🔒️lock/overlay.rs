//! 🪞 Materializes a bounded checkout at the shared stage overlay name.

use super::source::Observation;
use super::physical_lock::{PhysicalLock, PhysicalLockMode};
use semio_framework_filesystem_workspace::Workspace;
use semio_framework_hash::sha256_hex;
use serde::Deserialize;
use std::{fs, path::{Path, PathBuf}, sync::LazyLock};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Policy {
    prefix: String,
    writer_lock_suffix: String,
    native_marker: Marker,
    maximum_label_characters: usize,
    hash_characters: usize,
    maximum_overlay_characters: usize,
    fallback_label: String,
}

#[derive(Deserialize)]
struct Marker {
    path: String,
    text: String,
}

static POLICY: LazyLock<Policy> = LazyLock::new(|| {
    let schema: serde_json::Value = serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).expect("Stage overlay schema");
    serde_json::from_value(schema["definitions"]["Protocol"]["const"].clone()).expect("Stage overlay protocol")
});

#[path = "../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🏠️short-base/🦀️.rs"]
mod short_base;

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
    label.truncate(label.len().min(POLICY.maximum_label_characters));
    let label = if label.is_empty() { &POLICY.fallback_label } else { &label };
    let hash = sha256_hex(stage.to_str()?.as_bytes());
    Some(format!("{}{label}-{}", POLICY.prefix, hash.get(..POLICY.hash_characters)?))
}

/// 🧺 Supplies the checkout's physical placement context.
pub struct Placement<'a> {
    pub base: Option<&'a Path>,
    pub home: Option<&'a Path>,
    #[cfg(test)]
    pub(crate) test_path_limit: usize,
}

pub use short_base::override_name;

/// 🛤 Resolves the owned short path on the checkout device.
pub fn path(root: &Path, stage: &Path, lane: &str, placement: &Placement<'_>, cancelled: &dyn Fn() -> bool) -> Option<PathBuf> {
    let base = placement.base;
    if base.is_some_and(|base| !base.is_absolute() || base.starts_with(stage)
        || base.components().any(|component| component == std::path::Component::ParentDir)
        || (base.starts_with(root) && !base.starts_with(root.join(".cache")))) { return None; }
    let home = placement.home.and_then(canonical);
    let device = |path: &Path| Workspace::new(path).ok()?.root_identity().ok().map(|(device, _)| device);
    if cancelled() { return None; }
    let parent = short_base::select_parent(root, home.as_deref(), base, |path| {
        path.ancestors().find_map(device)
    })?;
    let overlay = parent.join(name(stage, lane)?);
    let maximum = POLICY.maximum_overlay_characters;
    #[cfg(test)]
    let maximum = maximum.max(placement.test_path_limit);
    (!overlay.starts_with(stage) && overlay.to_str()?.encode_utf16().count() <= maximum).then_some(overlay)
}
/// 🔐 Claims the same persistent writer lock as all Stage commands.
pub fn create(
    path: &Path,
    directory: &str,
    files: &Observation,
    manifest: &[u8],
    staged_lock: Option<&[u8]>,
    replacements: &std::collections::BTreeMap<&str, &[u8]>,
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
    let lock = PhysicalLock::open(&PathBuf::from(format!("{}{}", path.to_str()?, POLICY.writer_lock_suffix))).ok()?;
    if !lock.try_take(PhysicalLockMode::Exclusive).ok()? { return None; }
    let root = Workspace::new(parent).ok()?;
    let relative = |name| if directory.is_empty() { name } else { format!("{directory}/{name}") };
    let mut entries = Vec::with_capacity(files.files.len() + 1);
    for (name, (_, bytes)) in &files.files {
        if matches!(name.as_str(), "Cargo.toml" | "Cargo.lock") { continue; }
        entries.push((relative(name.clone()), replacements.get(name.as_str()).copied().unwrap_or(bytes)));
    }
    entries.push((relative("Cargo.toml".to_owned()), manifest));
    if let Some(bytes) = staged_lock.or_else(|| files.files.get("Cargo.lock").map(|(_, bytes)| bytes.as_slice())) {
        entries.push((relative("Cargo.lock".to_owned()), bytes));
    }
    let marker = &POLICY.native_marker;
    if entries.iter().any(|(name, _)| name == &marker.path) { return None; }
    entries.push((marker.path.clone(), marker.text.as_bytes()));
    let bytes = entries.iter().try_fold(0u64, |total, (_, bytes)| total.checked_add(bytes.len() as u64))?;
    if bytes > super::source::bound("maximumBytes") { return None; }
    let entries = entries.iter().map(|(name, bytes)| (name.as_str(), *bytes)).collect::<Vec<_>>();
    let workspace = match path.symlink_metadata() {
        Ok(_) => {
            let workspace = Workspace::new(path).ok()?;
            if !matches_tree(path, &workspace, &entries, cancelled) { return None; }
            workspace
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound =>
            root.publish_new_tree(path.file_name()?.to_str()?, &entries, cancelled).ok()?,
        Err(_) => return None,
    };
    if Workspace::new(path).ok()?.root_identity().ok()? != workspace.root_identity().ok()?
        || lock.verify().is_err() { return None; }
    Some(Overlay { path: path.to_owned(), workspace, lock })
}


fn matches_tree(path: &Path, workspace: &Workspace, expected: &[(&str, &[u8])], cancelled: &dyn Fn() -> bool) -> bool {
    fn parent(path: &str) -> Option<&str> { path.rsplit_once('/').map(|(head, _)| head) }
    let directories = expected.iter().flat_map(|(path, _)| {
        std::iter::successors(parent(path), |directory| parent(directory))
    }).collect::<std::collections::BTreeSet<_>>();
    super::source::scan(path, workspace, false, cancelled).is_some_and(|observed| {
        observed.directories.iter().map(String::as_str).eq(directories)
            && observed.files.len() == expected.len() && expected.iter().all(|(path, bytes)| {
            observed.files.get(*path).is_some_and(|(_, seen)| seen.as_slice() == *bytes)
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlay_names_match_the_shared_fixture() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🔣️overlay-paths.json")).unwrap();
        for row in fixture["cases"].as_array().unwrap() {
            let stage = Path::new(row["stage"].as_str().unwrap());
            assert_eq!(name(stage, row["lane"].as_str().unwrap()).as_deref(), row["name"].as_str());
        }
    }

    #[test]
    fn overlay_reuse_matches_the_shared_custody_cases() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/overlay-cache.json")).unwrap();
        let expected = fixture["expected"].as_object().unwrap();
        let entries = expected.iter().map(|(name, text)| (name.as_str(), text.as_str().unwrap().as_bytes())).collect::<Vec<_>>();
        let scratch = std::env::temp_dir().join(format!("stage-reuse-{}", std::process::id()));
        fs::create_dir(&scratch).unwrap();
        for row in fixture["cases"].as_array().unwrap() {
            let path = scratch.join(row["name"].as_str().unwrap());
            fs::create_dir(&path).unwrap();
            let mut observed = expected.clone();
            for (name, value) in row["changes"].as_object().unwrap() {
                if value.is_null() { observed.remove(name); }
                else { observed.insert(name.clone(), value.clone()); }
            }
            for (name, text) in observed { fs::write(path.join(name), text.as_str().unwrap()).unwrap(); }
            if let Some(directory) = row["directory"].as_str() { fs::create_dir(path.join(directory)).unwrap(); }
            let workspace = Workspace::new(&path).unwrap();
            assert_eq!(matches_tree(&path, &workspace, &entries, &|| false), row["reuse"].as_bool().unwrap());
        }
        fs::remove_dir_all(scratch).unwrap();
    }

}
