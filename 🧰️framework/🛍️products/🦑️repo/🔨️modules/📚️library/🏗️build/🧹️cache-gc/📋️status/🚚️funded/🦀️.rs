//! 🚚️ Resolves the image that holds a nested cache area: the funded compiler lane on the platforms a ledger area is funded on, else its own partition. The Rust twin of `cacheAreaImageDirectoryV1`.

use super::{short_base, Area, PartitionBudget};
use semio_framework_filesystem_workspace::Workspace;
use semio_framework_hash::sha256_hex;
use semio_framework_native_storage_sibling as sibling;
use semio_framework_repo_preflight::physical::platform;
use serde_json::Value;
use std::{collections::BTreeMap, path::{Component, Path, PathBuf}, sync::LazyLock};

static SUBSTRATE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(include_str!("../../../../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🧬️schema/🔣️.json")).expect("authored compiler substrate schema")["definitions"]["Protocol"]["const"].clone());
static STATE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(include_str!("../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🧬️schema/🔣️.json")).expect("authored machine state schema")["definitions"]["Protocol"]["const"].clone());

/// 🔑️ The key of the funded compiler child of one parent image directory (the first `childKeyCharacters` hex characters of the SHA-256 of the substrate domain, a NUL and the parent directory).
pub(super) fn child_key(parent: &Path) -> Option<String> {
    let domain = SUBSTRATE["childKeyDomain"].as_str()?;
    let length = usize::try_from(SUBSTRATE["childKeyCharacters"].as_u64()?).ok()?;
    let mut bytes = domain.as_bytes().to_vec();
    bytes.push(0);
    bytes.extend_from_slice(parent.to_str()?.as_bytes());
    sha256_hex(&bytes).get(..length).map(str::to_owned)
}

fn plain(path: &Path) -> bool {
    path.is_absolute() && path.components().all(|part| !matches!(part, Component::ParentDir | Component::CurDir)) && path.components().collect::<PathBuf>() == path
}

/// 🏠️ The machine-local short root of the checkout: inside a snapshot lane the live root it was cut from, else the workspace itself.
pub(super) fn short_root(workspace: &Path, home: &Path, env: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let live = STATE["shared"]["liveRootEnvironment"].as_str().and_then(env).map(PathBuf::from).filter(|live| plain(live));
    let chosen = env(short_base::override_name()).filter(|value| !value.is_empty()).map(PathBuf::from);
    let device = |path: &Path| path.ancestors().find_map(|ancestor| Workspace::new(ancestor).ok()?.root_identity().ok().map(|(device, _)| device));
    short_base::select_parent(live.as_deref().unwrap_or(workspace), Some(home), chosen.as_deref(), device)
}

/// 🖼️ The directory of the image that holds a nested area: the funded child image of the declared parent partition on a platform the area is funded on, else the directory of its own partition.
pub(super) fn image_directory(workspace: &Path, home: &Path, platform_name: &str, area: &Area, partitions: &BTreeMap<String, PartitionBudget>, env: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    if let Some(funded) = area.funded.as_ref().filter(|funded| funded.platforms.iter().any(|name| name == platform_name)) {
        let row = partitions.get(&funded.parent)?;
        let parent = short_root(workspace, home, env)?.join(&row.directory);
        return sibling::directory(&parent, &child_key(&parent)?).ok();
    }
    Some(workspace.join(&partitions.get(area.partition.as_ref()?)?.directory))
}

/// 🖼️ [`image_directory`] on the running platform and environment.
pub(super) fn running_image_directory(workspace: &Path, home: &Path, area: &Area, partitions: &BTreeMap<String, PartitionBudget>) -> Option<PathBuf> {
    image_directory(workspace, home, platform(), area, partitions, &|name| std::env::var(name).ok())
}
