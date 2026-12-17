//! 🍎️ Checks the original parent mount and its descendants in a macOS kernel image inventory.

use crate::StoreIdentityError;
use semio_framework_schema_validator::{parse_bounded_buffer, JsonBufferBounds};
use std::cell::Cell;
use std::collections::BTreeMap;
use std::sync::LazyLock;

struct Limits { bytes: usize, #[cfg(target_os = "macos")] lines: usize, #[cfg(target_os = "macos")] inventory_ms: u64, images: usize, entities: usize }

static LIMITS: LazyLock<Limits> = LazyLock::new(|| {
    let source = include_str!("../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🧬️schema/🔣️.json");
    let schema = parse_bounded_buffer(source, JsonBufferBounds::for_bytes(source.len()), &|| false).expect("image command schema");
    let bounds = &schema["definitions"]["Protocol"]["const"];
    let limit = |name: &str| bounds[name].as_u64().unwrap() as usize;
    Limits { bytes: limit("maximumOutputBytes"), #[cfg(target_os = "macos")] lines: limit("maximumOutputLines"), #[cfg(target_os = "macos")] inventory_ms: bounds["maximumInventoryMilliseconds"].as_u64().expect("inventory time bound"), images: limit("maximumObservedImages"), entities: limit("maximumObservedEntities") }
});

#[cfg(any(test,target_os = "macos"))]
fn inventory_window(now:std::time::Instant,lifetime:Option<std::time::Instant>,milliseconds:u64)->Option<std::time::Instant>{
    let end=now.checked_add(std::time::Duration::from_millis(milliseconds))?;
    let end=lifetime.map_or(end,|limit|limit.min(end));(end>now).then_some(end)
}

/// ⏱️ Issues a fresh bounded inventory observation, capped by any actual command deadline.
#[cfg(target_os = "macos")]
pub fn inventory_deadline(lifetime:Option<std::time::Instant>)->Option<std::time::Instant>{
    inventory_window(std::time::Instant::now(),lifetime,LIMITS.inventory_ms)
}

fn canonical_absolute(path: &str) -> bool {
    path.starts_with('/') && !path.contains('\0') && path.encode_utf16().count() <= 256 &&
        path[1..].split('/').all(|part| !matches!(part, "" | "." | ".."))
}

fn disk_device(value: &str) -> bool {
    value.strip_prefix("/dev/disk").is_some_and(|suffix| suffix.split('s').all(|part|
        !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit())))
}

/// 💽️ An exact kernel parent mount and the nested mounts visible in the same complete observation.
#[derive(Debug, Eq, PartialEq)]
pub struct MountedGraphRoster {
    parent_device: String,
    descendants: BTreeMap<String, (String, String)>,
}

impl MountedGraphRoster {
    /// 📥️ Validates the bounded images array extracted from the system image inventory.
    pub fn read(images: &str, root: &str, backing: &str, device: &str, cancelled: &dyn Fn() -> bool) -> Result<Self, StoreIdentityError> {
        use StoreIdentityError::{Cancelled, Unavailable};
        if cancelled() { return Err(Cancelled); }
        if images.len() > LIMITS.bytes || !canonical_absolute(root) || !canonical_absolute(backing) || !disk_device(device) {
            return Err(Unavailable);
        }
        let interrupted = Cell::new(false);
        let value = parse_bounded_buffer(images, JsonBufferBounds::for_bytes(LIMITS.bytes), &|| {
            interrupted.set(interrupted.get() || cancelled());
            interrupted.get()
        });
        if interrupted.get() { return Err(Cancelled); }
        let value = value.map_err(|_| Unavailable)?;
        let rows = value.as_array().filter(|rows| rows.len() <= LIMITS.images).ok_or(Unavailable)?;
        if rows.iter().filter(|image| image["image-path"].as_str() == Some(backing)).count() != 1 {
            return Err(Unavailable);
        }
        let mut found = false;
        let mut descendants = BTreeMap::new();
        let prefix = format!("{root}/");
        for image in rows {
            if cancelled() { return Err(Cancelled); }
            let entities = image["system-entities"].as_array().filter(|entities| entities.len() <= LIMITS.entities).ok_or(Unavailable)?;
            for entity in entities {
                if cancelled() { return Err(Cancelled); }
                if entity.as_object().is_none() { return Err(Unavailable); }
                let Some(path) = entity["mount-point"].as_str() else { continue; };
                if path != root && !path.starts_with(&prefix) { continue; }
                let file = image["image-path"].as_str().filter(|name| canonical_absolute(name)).ok_or(Unavailable)?;
                let disk = entity["dev-entry"].as_str().filter(|name| disk_device(name)).ok_or(Unavailable)?;
                if !canonical_absolute(path) { return Err(Unavailable); }
                if path == root {
                    if found || file != backing || disk != device { return Err(Unavailable); }
                    found = true;
                } else if descendants.insert(path.into(), (file.into(), disk.into())).is_some() ||
                    descendants.len() > crate::reservation::maximum_mapping_descendants() {
                    return Err(Unavailable);
                }
            }
        }
        if !found { return Err(Unavailable); }
        Ok(Self { parent_device: device.into(), descendants })
    }

    /// 🌳️ Reports the number of descendant mounts requiring their own funding and mapping verification.
    pub fn descendants(&self) -> usize { self.descendants.len() }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

#[cfg(target_os = "macos")]
#[path = "kernel.rs"]
mod kernel;

#[path = "📜️receipt/🦀️.rs"]
mod receipt;

#[cfg(target_os = "macos")]
#[path = "witness.rs"]
mod witness;
#[cfg(target_os = "macos")]
#[path = "attachment.rs"]
mod attachment;
#[cfg(target_os = "macos")]
pub use attachment::MountedGraphAttachment;
