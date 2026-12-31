//! 🖼️ Schema and bounded durable-content reads for frame thumbnails.

use super::{remodeling_durable_chunk, RemodelingContentDigest, RemodelingContentKind, RemodelingDurableArtifactStore, RemodelingSnapshot};
use semio_framework_value_derive::{FromValue, ToValue};
use serde::{Deserialize, Serialize};

/// 📦️ The stored encoded thumbnail and its bounded shape.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct ThumbnailBlob {
    pub content_id: String,
    pub mime: String,
    pub width: u32,
    pub height: u32,
    pub byte_length: u32,
    pub leaf_count: u32,
}

/// 🖼️ The result of deriving one versioned thumbnail from one source content identity.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct ThumbnailBinding {
    pub source_content_id: String,
    pub recipe: String,
    #[dsl(block)]
    pub blob: Option<ThumbnailBlob>,
    pub failure: Option<String>,
}

/// 🖼️ The shared prepared RGBA box-filtered PNG recipe.
pub const THUMBNAIL_RECIPE: &str = "rgba-box-png-v1";

/// 📏️ The thumbnail's maximum encoded size and leaf count.
pub const THUMBNAIL_BYTES_MAX: usize = 65_536;
pub const THUMBNAIL_LEAVES_MAX: usize = 16;
pub const THUMBNAIL_EDGE_MAX: u32 = 256;

fn identifier(value: &str, limit: usize) -> bool {
    !value.is_empty() && value.len() <= limit && value.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b':'))
}

impl ThumbnailBlob {
    /// ✅️ Whether the manifest fits the thumbnail envelope; byte validation is separate.
    pub fn within_limits(&self) -> bool {
        identifier(&self.content_id, 160) && matches!(self.mime.as_str(), "image/png" | "image/jpeg") && (1..=THUMBNAIL_EDGE_MAX).contains(&self.width) && (1..=THUMBNAIL_EDGE_MAX).contains(&self.height) && (1..=THUMBNAIL_BYTES_MAX as u32).contains(&self.byte_length) && (1..=THUMBNAIL_LEAVES_MAX as u32).contains(&self.leaf_count) && self.byte_length >= self.leaf_count && self.byte_length <= self.leaf_count * 4096
    }
}

impl ThumbnailBinding {
    /// ✅️ Whether exactly one result is described and all metadata is bounded.
    pub fn within_limits(&self) -> bool {
        identifier(&self.source_content_id, 160) && identifier(&self.recipe, 80) && match (&self.blob, &self.failure) {
            (Some(blob), None) => blob.within_limits(),
            (None, Some(code)) => identifier(code, 80),
            _ => false,
        }
    }
}

/// 🗂️ The indexed bindings; the owning snapshot and its mutation must persist this store.
pub type ThumbnailBindingStore = semio_framework_value::retained_clone::ordered_map::RetainedOrderedMap<String, ThumbnailBinding>;

/// 🔑️ An unambiguous bounded key for a source content identity and recipe.
pub fn thumbnail_binding_key(source_content_id: &str, recipe: &str) -> Option<String> {
    (identifier(source_content_id, 160) && identifier(recipe, 80)).then(|| format!("{}:{}{}", source_content_id.len(), source_content_id, recipe))
}

/// 🔎️ Looks up a matching binding without reading the original image.
pub fn find_thumbnail_binding<'a>(store: &'a ThumbnailBindingStore, source_content_id: &str, recipe: &str) -> Option<&'a ThumbnailBinding> {
    let key = thumbnail_binding_key(source_content_id, recipe)?;
    store.get(&key).filter(|binding| binding.within_limits() && binding.source_content_id == source_content_id && binding.recipe == recipe)
}

/// 🖼️ Finds the binding for the asset's current source content without opening the original.
pub fn find_asset_thumbnail_binding<'a>(scene: &RemodelingSnapshot, store: &'a ThumbnailBindingStore, asset_id: &str, recipe: &str) -> Option<&'a ThumbnailBinding> {
    let source = &scene.assets.get(asset_id)?.child_id;
    find_thumbnail_binding(store, source, recipe)
}

/// 🧭️ Identity and ordering decision for a proposed binding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThumbnailBindingPlan { Insert, Unchanged, Conflict, Stale, Invalid }

/// 🔒️ Plans a source-checked, first-committed binding. A successful insert still requires image validation and a durable mutation.
pub fn plan_thumbnail_binding_identity(current_source: Option<&str>, existing: Option<&ThumbnailBinding>, proposed: &ThumbnailBinding) -> ThumbnailBindingPlan {
    if !proposed.within_limits() { return ThumbnailBindingPlan::Invalid; }
    if current_source != Some(proposed.source_content_id.as_str()) { return ThumbnailBindingPlan::Stale; }
    match existing {
        None => ThumbnailBindingPlan::Insert,
        Some(existing) if existing.source_content_id != proposed.source_content_id || existing.recipe != proposed.recipe => ThumbnailBindingPlan::Invalid,
        Some(existing) if existing == proposed => ThumbnailBindingPlan::Unchanged,
        Some(_) => ThumbnailBindingPlan::Conflict,
    }
}

/// 📖️ Reads only a bounded thumbnail's durable leaves and verifies their exact content identity.
/// The caller must separately validate image encoding and source binding before publishing it.
pub fn read_thumbnail_blob(store: &RemodelingDurableArtifactStore, blob: &ThumbnailBlob) -> Option<Vec<u8>> {
    if !blob.within_limits() { return None; }
    let artifact = store.get(&blob.content_id).filter(|artifact| artifact.kind == "image" && artifact.mime.as_deref() == Some(blob.mime.as_str()) && artifact.width == blob.width && artifact.height == blob.height && artifact.chunks.len() == blob.leaf_count as usize)?;
    let mut bytes = Vec::with_capacity(blob.byte_length as usize);
    let mut digest = RemodelingContentDigest::default();
    for leaf in &artifact.chunks {
        let chunk = remodeling_durable_chunk(leaf).filter(|chunk| !chunk.is_empty())?;
        if bytes.len().checked_add(chunk.len())? > blob.byte_length as usize { return None; }
        digest.record(chunk);
        bytes.extend_from_slice(chunk);
    }
    (bytes.len() == blob.byte_length as usize && digest.content_id(RemodelingContentKind::Image) == blob.content_id).then_some(bytes)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
