//! 📁️ Observes partition backing and publication facts without admitting stores for use.

use super::entry;
use semio_framework_repo_doctor::{Json, Q};
use std::{path::{Path, PathBuf}, sync::LazyLock, time::SystemTime};

mod identity;

static DIRECTORY: LazyLock<Json> = LazyLock::new(|| {
    Json::parse(include_str!("../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🧬️schema/🔣️.json"))
        .expect("authored directory storage schema")
});
static BACKENDS: LazyLock<Json> = LazyLock::new(|| {
    Json::parse(include_str!("../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/🧬️schema/🔣️.json"))
        .expect("authored storage backends")
});

fn protocol() -> &'static Json { DIRECTORY.g("definitions").g("Protocol").g("const") }

/// 📂️ Finds the physical root of a declared directory partition for read-only observations.
pub(super) fn root(directory: &Path) -> Option<PathBuf> {
    identity::root(directory, protocol().g("anchor").s(), protocol().g("root").s())
}

fn publication(directory: &Path) -> Option<(&'static str, std::fs::Metadata)> {
    entry(directory).filter(std::fs::Metadata::is_dir)?;
    let file = |path: &Path| entry(path).filter(std::fs::Metadata::is_file);
    if let Some(intent) = file(&directory.join(protocol().g("swap").g("intent").s())) {
        return Some(("intent", intent));
    }
    let publication = directory.join(".publication");
    entry(&publication).filter(std::fs::Metadata::is_dir)?;
    ["intent", "receipt"].into_iter().find_map(|name| file(&publication.join(format!("{name}.json"))).map(|facts| (name, facts)))
}

fn mounted_backing_name() -> &'static str {
    BACKENDS.g("definitions").g("Protocol").g("const").g("backends").as_array().iter()
        .find(|row| row.g("id").s() == "mounted-image")
        .and_then(|row| row.g("backingFilename").as_str())
        .expect("authored mounted image backing name")
}

fn published_without_directory_anchor(directory: &Path) -> bool {
    matches!(std::fs::symlink_metadata(directory.join(protocol().g("anchor").s())), Err(error) if error.kind() == std::io::ErrorKind::NotFound)
        && entry(directory).is_some_and(|outer| outer.is_dir())
        && entry(&directory.join(protocol().g("receipt").s())).is_some_and(|receipt| receipt.is_file())
}

/// ⛔️ Detects a published store whose backing is absent, whose owner is not publishing a replacement and whose data root a mount of another volume still holds; without such a mount the receipt is an unowned leftover of a retirement that stopped half way, which the opening reborn on its own (the verdict `rebirth` of the fixed partition).
pub(super) fn blocks_opening(directory: &Path) -> bool {
    let backed = entry(&directory.join(mounted_backing_name())).is_some_and(|facts| facts.is_file());
    published_without_directory_anchor(directory) && !backed && publication(directory).is_none() && identity::root_on_other_volume(directory, protocol().g("root").s())
}

/// 🧾️ Reports the partition backing observation and age of any pending publication.
pub(super) fn row(id: &str, directory: &Path, observed_at: SystemTime) -> Json {
    let state = if root(directory).is_some() {
        "directory"
    } else if published_without_directory_anchor(directory) {
        let backing = mounted_backing_name();
        match std::fs::symlink_metadata(directory.join(backing)) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => "published-backing-missing",
            Ok(facts) if facts.is_file() && identity::matches_image_receipt(directory, backing, protocol().g("receipt").s()) => "image-backed",
            _ => "published-backing-unverified",
        }
    } else {
        "absent"
    };
    let (kind, age) = publication(directory).map_or(("none", None), |(kind, marker)| {
        let age = marker.modified().ok().map(|time| observed_at.duration_since(time).unwrap_or_default().as_secs());
        (kind, age.and_then(|seconds| i64::try_from(seconds).ok()))
    });
    Json::obj().with("id", Json::str(id)).with("state", Json::str(state))
        .with("publication", Json::str(kind)).with("publicationAgeSeconds", age.map_or(Json::Null, Json::Int))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
