//! 🧭 Shared checkout placement from observed devices and an owned overlay volume.

use semio_framework_hash::sha256_hex;
use serde_json::Value;
use std::{borrow::Cow, path::{Path, PathBuf}, sync::LazyLock};

static POLICY: LazyLock<Value> = LazyLock::new(|| {
    let schema: Value = serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).expect("checkout snapshot schema");
    schema["definitions"]["Protocol"]["const"]["shortBase"].clone()
});
static VOLUME: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../💽️volume/🔣️.json")).expect("overlay volume policy")
});

/// 💽️ Gives the authored key for disabling the overlay volume.
pub fn volume_switch() -> &'static str { VOLUME["variable"].as_str().expect("overlay volume switch") }

/// 🚦 Represents the observed placement options before creating or mounting anything.
pub enum Volume {
    Disabled,
    Ready(PathBuf),
    Pending,
}

/// 📀 Finds an already prepared, physically mounted and marked overlay volume.
pub fn observe_volume(
    platform: &str,
    home: &Path,
    setting: Option<&str>,
    device_of: impl Fn(&Path) -> Option<u64>,
    is_file: impl Fn(&Path) -> bool,
    matches_marker: impl Fn(&Path, &str, &[u8]) -> bool,
) -> Volume {
    if setting.is_some() && setting == VOLUME["off"].as_str()
        || !VOLUME["platforms"].as_array().expect("overlay volume platforms").iter().any(|entry| entry == platform) {
        return Volume::Disabled;
    }
    let mount = home.join(VOLUME["directory"].as_str().expect("overlay mount directory"));
    let image = home.join(VOLUME["image"].as_str().expect("overlay image"));
    let distinct = device_of(&mount).zip(device_of(home)).is_some_and(|(mounted, base)| mounted != base);
    let marked = VOLUME["markers"].as_array().expect("overlay volume markers").iter().all(|marker| {
        let path = marker["path"].as_str().expect("overlay marker name");
        let text = marker["text"].as_str().expect("overlay marker bytes");
        matches_marker(&mount, path, text.as_bytes())
    });
    if is_file(&image) && distinct && marked { Volume::Ready(mount) } else { Volume::Pending }
}
/// 🔤 Gives the authored key for an explicit placement override.
pub fn override_name() -> &'static str { POLICY["variable"].as_str().expect("checkout cache variable") }

/// 📍 Selects one absolute short parent for cuts, snapshots and workspace overlays.
pub fn select_parent(
    root: &Path,
    home: Option<&Path>,
    chosen: Option<&Path>,
    volume: Option<&Path>,
    device_of: impl Fn(&Path) -> Option<u64>,
) -> Option<PathBuf> {
    if !root.is_absolute() || home.is_some_and(|path| !path.is_absolute())
        || chosen.is_some_and(|path| !path.is_absolute())
        || volume.is_some_and(|path| !path.is_absolute()) { return None; }
    let root_text = root.to_str()?;
    let identity: Cow<'_, str> = match (volume, chosen) {
        (Some(_), Some(chosen)) => Cow::Owned(format!("{}\n{root_text}", chosen.to_str()?)),
        _ => Cow::Borrowed(root_text),
    };
    let base = if let Some(volume) = volume {
        volume.join(VOLUME["bases"].as_str()?)
    } else if let Some(chosen) = chosen {
        chosen.join(POLICY["chosenDirectory"].as_str()?)
    } else {
        let home = home?;
        let directory = POLICY["homeDirectory"].as_str()?;
        let candidates = [home.join(directory), root.parent().unwrap_or(root).join(directory)];
        let device = device_of(root);
        let selected = device.and_then(|device| candidates.iter().position(|path| device_of(path) == Some(device)));
        candidates.into_iter().nth(selected.unwrap_or_default())?
    };
    let digest = sha256_hex(identity.as_bytes());
    let length = usize::try_from(POLICY["hashCharacters"].as_u64()?).ok()?;
    Some(base.join(digest.get(..length)?))
}


#[cfg(test)]
mod volume_tests {
    use super::*;

    #[test]
    fn overlay_volume_matches_the_shared_cases() {
        let data: Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/volume.json")).unwrap();
        let home = Path::new("/fixture");
        for row in data["cases"].as_array().unwrap() {
            let actual = observe_volume(
                row["platform"].as_str().unwrap(), home, row["setting"].as_str(),
                |path| row[if path == home { "homeDevice" } else { "mountDevice" }].as_u64(),
                |_| row["image"].as_bool().unwrap(),
                |_, _, _| row["markers"].as_bool().unwrap(),
            );
            let text = match actual {
                Volume::Disabled => "disabled",
                Volume::Ready(path) => {
                    assert_eq!(path, home.join(".lv"));
                    "ready"
                }
                Volume::Pending => "pending",
            };
            assert_eq!(text, row["result"].as_str().unwrap());
        }
    }
}
