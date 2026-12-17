//! 🧭 Shared checkout placement from observed devices.

use semio_framework_hash::sha256_hex;
use serde_json::Value;
use std::{path::{Path, PathBuf}, sync::LazyLock};

static POLICY: LazyLock<Value> = LazyLock::new(|| {
    let schema: Value = serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).expect("checkout snapshot schema");
    schema["definitions"]["Protocol"]["const"]["shortBase"].clone()
});

/// 🔤 Gives the authored key for an explicit placement override.
pub fn override_name() -> &'static str { POLICY["variable"].as_str().expect("checkout cache variable") }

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
        chosen.join(POLICY["chosenDirectory"].as_str()?)
    } else {
        let home = home?;
        let directory = POLICY["homeDirectory"].as_str()?;
        let candidates = [home.join(directory), root.parent().unwrap_or(root).join(directory)];
        let device = device_of(root);
        let selected = device.and_then(|device| candidates.iter().position(|path| device_of(path) == Some(device)));
        candidates.into_iter().nth(selected.unwrap_or_default())?
    };
    let digest = sha256_hex(root_text.as_bytes());
    let length = usize::try_from(POLICY["hashCharacters"].as_u64()?).ok()?;
    Some(base.join(digest.get(..length)?))
}
