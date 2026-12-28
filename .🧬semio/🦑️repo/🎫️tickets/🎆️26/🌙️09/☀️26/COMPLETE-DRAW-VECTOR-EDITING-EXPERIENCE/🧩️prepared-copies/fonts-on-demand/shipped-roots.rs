//! 🫙️ Stored content that comes with the app, natively: the twin of the browser's `🫧️shipped-roots`. A guest's demand for a
//! blob of a shipped file is answered from the file found above the app or its repository, checked against the declared root.
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

use semio_framework_replication::{address_text, ByteTreeWriter};

struct ShippedRoot {
    root: &'static str,
    byte_size: u64,
    file: &'static str,
}

const SHIPPED_ROOTS: &[ShippedRoot] = &[ShippedRoot {
    root: "3a089cf268824a3c307fbaa60d6e50d2d4d8a99e3e9baed559941a4c777ef0bb",
    byte_size: 16_437_364,
    file: "🧰️framework/🛍️products/📓️print/🖼️assets/🔤️font/🌏️noto-sans-cjk-sc/🌏️NotoSansCJKsc-Regular.otf",
}];

static HELD: Mutex<BTreeMap<String, Vec<u8>>> = Mutex::new(BTreeMap::new());

/// 🧭️ Where shipped files are looked for: the runtime asset root, the executable, the plugin modules and the working folder.
pub(super) fn anchors() -> Vec<PathBuf> {
    let named = |name: &str| std::env::var_os(name).map(PathBuf::from);
    [named("SEMIO_RUNTIME_ASSETS"), std::env::current_exe().ok(), named("SEMIO_PLUGIN_MODULES"), std::env::current_dir().ok()].into_iter().flatten().collect()
}

fn tree(entry: &ShippedRoot, bytes: &[u8]) -> Option<BTreeMap<String, Vec<u8>>> {
    if bytes.len() as u64 != entry.byte_size {
        return None;
    }
    let mut blobs = BTreeMap::new();
    let mut keep = |hash: [u8; 32], blob: Vec<u8>| drop(blobs.insert(address_text(&hash), blob));
    let mut writer = ByteTreeWriter::default();
    writer.push(bytes, &mut keep).ok()?;
    let file = writer.finish(&mut keep).ok()?;
    (address_text(&file.root) == entry.root).then_some(blobs)
}

/// 📦️ The blob `hash` of a shipped file; the file is read once, on the first demand for its root.
pub(super) fn shipped_blob(hash: &str, anchors: &[PathBuf]) -> Option<Vec<u8>> {
    let mut held = HELD.lock().unwrap_or_else(PoisonError::into_inner);
    if !held.contains_key(hash) {
        let entry = SHIPPED_ROOTS.iter().find(|entry| entry.root == hash)?;
        let file = anchors.iter().flat_map(|anchor| anchor.ancestors()).map(|folder| folder.join(entry.file)).find(|path| path.is_file())?;
        held.extend(tree(entry, &std::fs::read(file).ok()?)?);
    }
    held.get(hash).cloned()
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
