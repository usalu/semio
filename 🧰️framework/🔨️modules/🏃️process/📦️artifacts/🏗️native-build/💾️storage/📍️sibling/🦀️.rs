//! 📍️ The sibling placement protocol of a funded child image: it is the host-level directory `<parent directory>-<hash>` next to the parent directory, served by one image layer from the host volume; nothing funded lives below the parent directory or its mounted root. Pure and language-agnostic; the protocol constants are read from the schema.
//! @see 🧬️schema/🔣️.json
//! @see 🧪️tests/🔣️.json (the corpus shared with the TypeScript implementation and the Python oracle)

use serde_json::Value;
use std::path::{Component, Path, PathBuf};
use std::sync::LazyLock;

static PROTOCOL: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(include_str!("🧬️schema/🔣️.json")).expect("sibling schema")["definitions"]["Protocol"]["const"].clone());

fn limit(key: &str) -> usize { PROTOCOL[key].as_u64().unwrap_or_default() as usize }

/// 🔣️ The separator between a parent directory name and the hash of its child.
pub fn separator() -> &'static str { PROTOCOL["separator"].as_str().unwrap_or("-") }

/// 📂️ The name of the directory a mounted image root is called.
pub fn mount_directory() -> &'static str { PROTOCOL["mountDirectory"].as_str().unwrap_or("m") }

/// 🧬️ Whether text is a valid child hash: lowercase hexadecimal digits within the declared minimum and maximum length, the `hashPattern` of the schema.
pub fn valid_hash(hash: &str) -> bool { (limit("hashMinimumCharacters")..=limit("hashMaximumCharacters")).contains(&hash.len()) && hash.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) }

fn resolve(path: &Path) -> PathBuf {
    let mut parts = PathBuf::new();
    for component in path.components() {
        match component {
            Component::ParentDir => { if !parts.pop() { parts.push(".."); } }
            Component::CurDir => {}
            other => parts.push(other.as_os_str()),
        }
    }
    parts
}

fn name(path: &Path) -> Option<String> { path.file_name().map(|part| part.to_string_lossy().into_owned()) }

/// 📍️ The host-level sibling directory `<parent directory>-<hash>` of a funded child, the single resolver of where a child lives.
pub fn directory(parent: &Path, hash: &str) -> Result<PathBuf, String> {
    if !valid_hash(hash) { return Err(format!("Native storage sibling hash must match {}", PROTOCOL["hashPattern"].as_str().unwrap_or_default())); }
    let parent = resolve(parent);
    let (Some(name), Some(head)) = (name(&parent), parent.parent()) else { return Err("Native storage sibling requires a named parent directory".to_owned()) };
    Ok(head.join(format!("{name}{}{hash}", separator())))
}

/// 🔎️ The hash of a sibling directory of the parent; `None` for anything else: below the parent, the parent itself, a foreign or malformed name.
pub fn hash_of(parent: &Path, child: &Path) -> Option<String> {
    let (parent, child) = (resolve(parent), resolve(child));
    let prefix = format!("{}{}", name(&parent)?, separator());
    if child.parent() != parent.parent() { return None; }
    let hash = name(&child)?.strip_prefix(&prefix)?.to_owned();
    valid_hash(&hash).then_some(hash)
}

/// 🚧️ Refuses every child directory that is not the sibling of its parent and returns the hash.
pub fn require(parent: &Path, child: &Path) -> Result<String, String> {
    hash_of(parent, child).ok_or_else(|| format!("Native storage child must be the sibling {}{}<hash> of its parent directory", name(&resolve(parent)).unwrap_or_default(), separator()))
}

/// 📂️ The parent directory of a mounted parent root `<parent directory>/m`; any other root is refused.
pub fn parent_directory(parent_root: &Path) -> Result<PathBuf, String> {
    let root = resolve(parent_root);
    if name(&root).as_deref() != Some(mount_directory()) { return Err("Native storage sibling parent root must be the mount directory of its image".to_owned()); }
    root.parent().map(Path::to_path_buf).ok_or_else(|| "Native storage sibling parent root must be the mount directory of its image".to_owned())
}

/// 🔗️ Whether a mount point is the mounted root `<sibling>/m` of a funded child of the parent root.
pub fn mount_of(parent_root: &Path, mount_point: &Path) -> bool {
    let (root, mount) = (resolve(parent_root), resolve(mount_point));
    if name(&root).as_deref() != Some(mount_directory()) || name(&mount).as_deref() != Some(mount_directory()) { return false; }
    matches!((root.parent(), mount.parent()), (Some(parent), Some(child)) if hash_of(parent, child).is_some())
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
