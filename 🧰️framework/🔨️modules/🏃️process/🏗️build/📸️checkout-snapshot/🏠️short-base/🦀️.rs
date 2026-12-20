//! 🧭 Shared checkout placement from observed devices.

use semio_framework_hash::sha256_hex;
use semio_framework_filesystem_workspace::Workspace;
use serde_json::Value;
use std::{path::{Component, Path, PathBuf}, sync::LazyLock};

static POLICY: LazyLock<Value> = LazyLock::new(|| {
    let schema: Value = serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).expect("checkout snapshot schema");
    schema["definitions"]["Protocol"]["const"].clone()
});

fn short() -> &'static Value { &POLICY["shortBase"] }

/// 🔤 Gives the authored key for an explicit placement override.
pub fn override_name() -> &'static str { short()["variable"].as_str().expect("checkout cache variable") }

/// 📍 Selects one absolute short parent for cuts, snapshots and workspace overlays.
pub fn select_parent(
    root: &Path,
    home: Option<&Path>,
    chosen: Option<&Path>,
    device_of: impl Fn(&Path) -> Option<u64>,
) -> Option<PathBuf> {
    if !root.is_absolute() || home.is_some_and(|path| !path.is_absolute())
        || chosen.is_some_and(|path| !path.is_absolute()) { return None; }
    let root_text = root.to_str()?;
    let base = if let Some(chosen) = chosen {
        chosen.join(short()["chosenDirectory"].as_str()?)
    } else {
        let home = home?;
        let directory = short()["homeDirectory"].as_str()?;
        let candidates = [home.join(directory), root.parent().unwrap_or(root).join(directory)];
        let device = device_of(root);
        let selected = device.and_then(|device| candidates.iter().position(|path| device_of(path) == Some(device)));
        candidates.into_iter().nth(selected.unwrap_or_default())?
    };
    let digest = sha256_hex(root_text.as_bytes());
    let length = usize::try_from(short()["hashCharacters"].as_u64()?).ok()?;
    Some(base.join(digest.get(..length)?))
}

/// 🗂️ Selects the authored checkout snapshot directory from already resolved paths and observed devices.
pub fn select_snapshot_base(
    root: &Path,
    home: Option<&Path>,
    chosen: Option<&Path>,
    device_of: impl Fn(&Path) -> Option<u64>,
) -> Option<PathBuf> {
    Some(select_parent(root, home, chosen, device_of)?.join(POLICY["directory"].as_str()?))
}

fn absolute_spelling(path: &Path) -> Option<PathBuf> {
    let absolute = std::path::absolute(path).ok()?;
    #[cfg(windows)]
    let absolute = {
        let text = absolute.to_str()?;
        if let Some(share) = text.strip_prefix(r"\\?\UNC\") {
            PathBuf::from(format!(r"\\{share}"))
        } else if let Some(disk) = text.strip_prefix(r"\\?\") {
            PathBuf::from(disk)
        } else {
            absolute
        }
    };
    let mut result = PathBuf::new();
    for component in absolute.components() {
        match component {
            Component::ParentDir => { result.pop(); }
            Component::CurDir => {}
            component => result.push(component.as_os_str()),
        }
    }
    result.is_absolute().then_some(result)
}

/// 🧷️ Observes the device of the nearest directory whose lookup and opened descriptor agree.
pub fn nearest_device(path: &Path) -> Option<u64> {
    for ancestor in path.ancestors() {
        let Ok(resolved) = ancestor.canonicalize() else { continue; };
        let Some(identity) = Workspace::new(&resolved).ok().and_then(|owner| owner.root_identity().ok()) else { continue; };
        let current = ancestor.canonicalize().ok()?;
        let current_identity = Workspace::new(&current).ok()?.root_identity().ok()?;
        return (resolved == current && identity == current_identity).then_some(identity.0);
    }
    None
}

/// 🪞️ Resolves the managed snapshot base for the physical caller and its configured or nearest-device placement.
pub fn checkout_snapshot_base(
    root: &Path,
    home: Option<&Path>,
    chosen: Option<&Path>,
) -> Option<PathBuf> {
    if !root.is_absolute() { return None; }
    let root = absolute_spelling(root)?;
    let owner = Workspace::new(&root).ok()?;
    let identity = owner.root_identity().ok()?;
    let chosen = chosen.filter(|path| !path.as_os_str().is_empty());
    let (home, chosen) = match chosen {
        Some(path) => (None, Some(absolute_spelling(path)?)),
        None => (Some(absolute_spelling(home?)?), None),
    };
    let base = select_snapshot_base(&root, home.as_deref(), chosen.as_deref(), |path| {
        if path == root.as_path() { Some(identity.0) } else { nearest_device(path) }
    })?;
    (Workspace::new(&root).ok()?.root_identity().ok()? == identity).then_some(base)
}
