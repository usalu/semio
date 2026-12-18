//! 🧾️ Binds a published image receipt to the current mounted filesystem and backing namespace.

use crate::reservation::storage_definitions;
use crate::StoreIdentityError;
use semio_framework_schema_validator::{parse_bounded_buffer, JsonBufferBounds, OwnedJsonSchemaValidator};
use std::cell::Cell;
use std::sync::LazyLock;

pub(super) const MAX_RECEIPT_BYTES: usize = 4096;

static SCHEMA: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
    let source = include_str!("../../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/📂️mount/🧬️schema/🔣️.json");
    let mut mount = parse_bounded_buffer(source,JsonBufferBounds::for_bytes(source.len()),&|| false).expect("mount directory schema");
    let document = mount.as_object_mut().unwrap();
    for field in ["$schema","$id","definitions"] { document.remove(field); }
    let definitions = storage_definitions();
    let mut receipt = definitions["ImageReceipt"].clone();
    let properties = receipt.as_object_mut().unwrap().get_mut("properties").unwrap().as_object_mut().unwrap();
    properties.insert("mountDirectory",mount);
    properties.insert("bootSession",definitions["BootSession"].clone());
    properties.insert("ancestry",definitions["Ancestry"].clone());
    properties.insert("fundedStageReceipt",definitions["PublishedFundedStageReceipt"].clone());
    OwnedJsonSchemaValidator::compile_value(&receipt).expect("mounted image receipt schema")
});

pub(super) struct PhysicalBinding {
    pub folder: Option<u64>,
    pub backing: Option<(u64,u64,u64)>,
    pub mounted: Option<(u64,u64)>,
    pub ancestors: Vec<u64>,
    pub receipt_bytes: u64,
    pub receipt_stable: bool,
}

impl PhysicalBinding {
    pub(super) fn validate(&self,text: &str, filesystem_bytes: u64, maximum_physical_bytes: u64,
        cancelled: &dyn Fn() -> bool) -> Result<u64, StoreIdentityError> {
        use StoreIdentityError::{Cancelled,Unavailable};
        if cancelled() { return Err(Cancelled); }
        if !self.receipt_stable || self.receipt_bytes == 0 || self.receipt_bytes > MAX_RECEIPT_BYTES as u64 { return Err(Unavailable); }
        let interrupted = Cell::new(false);
        let poll = || { interrupted.set(interrupted.get() || cancelled()); interrupted.get() };
        let row = parse_bounded_buffer(text,JsonBufferBounds::for_bytes(MAX_RECEIPT_BYTES),&poll);
        if interrupted.get() { return Err(Cancelled); }
        let row = row.map_err(|_|Unavailable)?;
        let result = SCHEMA.validate_value_observing(&row,&Default::default(),&poll);
        if interrupted.get() { return Err(Cancelled); }
        result.map_err(|_|Unavailable)?;
        let (device,inode,size) = self.backing.ok_or(Unavailable)?;
        let (mounted_device,geometry) = self.mounted.ok_or(Unavailable)?;
        let ceiling = row["maximumPhysicalBytes"].as_u64().ok_or(Unavailable)?;
        let published_device = row["dev"].as_u64().ok_or(Unavailable)?.to_string();
        let ancestors = row["ancestry"].as_array().ok_or(Unavailable)?;
        if self.folder != Some(device) || device == mounted_device || row["ino"].as_u64() != Some(inode) ||
            row["size"].as_u64() != Some(size) || size > ceiling || ceiling > maximum_physical_bytes ||
            row["filesystemBytes"].as_u64() != Some(filesystem_bytes) || geometry > filesystem_bytes ||
            row["mountDirectory"]["dev"].as_str() != Some(published_device.as_str()) || ancestors.len() != self.ancestors.len() ||
            !ancestors.iter().zip(&self.ancestors).all(|(value,inode)| value.as_str().and_then(|s| s.parse::<u64>().ok()) == Some(*inode)) {
            return Err(Unavailable);
        }
        Ok(ceiling)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
