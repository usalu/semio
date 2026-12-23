//! 📏️ The one authority for how large a raster image a document can still take: every way an image enters asks here, so
//! tiled storage raises the limit in this file alone.
use semio_framework_diagnostic::{Fault, FaultOrigin};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_model::{RasterLayerNode, SemioImageSnapshot, find_layer, flatten_raster_layers};
use semio_s_artifact_raster_raster_mutations::RasterMutation;

/// 🗄️ Encoded pixel bytes one document may hold: the folder archive carries snapshot and history together, and a quarter
/// of it stays free for the history, whose size the editor cannot see.
pub const IMAGE_BYTES_BUDGET: usize = semio_os_spr::DOCUMENT_ARCHIVE_MAXIMUM_BYTES / 4 * 3;
/// ✉️ Bytes of one synced operation kept for everything that is not pixels.
pub const SYNC_ENVELOPE_RESERVE: usize = 4096;
/// 📡️ Raw pixel bytes of one image that still travel in one synced operation.
pub const SYNCABLE_IMAGE_BYTES: usize = semio_os_spr::DOCUMENT_BACKBONE_OPERATION_MAXIMUM_PAYLOAD_BYTES - SYNC_ENVELOPE_RESERVE;

/// 🚫️ The code of every refusal of an image a document cannot take.
pub const IMAGE_TOO_LARGE_CODE: &str = "raster.image.too-large";

/// 🧮️ The bytes `raw` pixel bytes take as base64, the larger of the two forms a document stores them in.
pub const fn stored_bytes(raw: usize) -> usize {
    raw.div_ceil(3).saturating_mul(4)
}

/// 🧊️ The stored bytes of one decoded image.
fn image_bytes(image: &SemioImageSnapshot) -> usize {
    stored_bytes(image.frames.iter().map(|frame| frame.rgba8.len()).sum())
}

/// 🗃️ The stored bytes of every image the document currently holds. Removed and undone images still occupy its history,
/// which no editor view exposes.
pub fn held_bytes(snapshot: &RasterSnapshot) -> usize {
    snapshot.assets.iter().filter_map(|(_, child)| child.local_owner::<SemioImageSnapshot>()).map(|image| image_bytes(&image)).fold(0, usize::saturating_add)
}

/// 🚪️ Judges `raw` pixel bytes entering a document that holds `held` stored bytes and lets go of `released` of them. It
/// refuses only a document that would end up both over the budget and larger than before. The editor is not told whether
/// the document is shared, so an image too large to sync is admitted and the person is told so by the returned notice.
pub fn admit_exchange(held: usize, released: usize, raw: usize, width: u32, height: u32, locale: &str) -> Result<Option<String>, Fault> {
    let german = locale.starts_with("de");
    let stored = stored_bytes(raw);
    let kept = held.saturating_sub(released);
    let after = kept.saturating_add(stored);
    if after > IMAGE_BYTES_BUDGET && after > held {
        let free = IMAGE_BYTES_BUDGET.saturating_sub(kept);
        let pixels = free / 4 * 3 / 4;
        let message = if german {
            format!("Bild mit {width} × {height} Pixeln abgelehnt: {stored} Bytes, frei sind {free} von {IMAGE_BYTES_BUDGET}. Auf höchstens {pixels} Pixel verkleinern.")
        } else {
            format!("Image of {width} × {height} pixels refused: {stored} bytes, {free} of {IMAGE_BYTES_BUDGET} are free. Scale it down to at most {pixels} pixels.")
        };
        return Err(Fault::new(FaultOrigin::App, IMAGE_TOO_LARGE_CODE, message));
    }
    Ok((raw > SYNCABLE_IMAGE_BYTES).then(|| {
        let pixels = SYNCABLE_IMAGE_BYTES / 4;
        if german {
            format!("Das Bild mit {width} × {height} Pixeln bleibt auf diesem Gerät und wird nicht synchronisiert: Es hat {raw} Bytes, eine synchronisierte Änderung fasst höchstens {SYNCABLE_IMAGE_BYTES}. Damit andere es sehen, füge es mit höchstens {pixels} Pixeln erneut ein.")
        } else {
            format!("The image of {width} × {height} pixels stays on this device and will not sync: it has {raw} bytes and one synced change carries at most {SYNCABLE_IMAGE_BYTES}. For others to see it, add it again with at most {pixels} pixels.")
        }
    }))
}

/// 🖼️ Judges a new `width × height` RGBA image entering `snapshot`.
pub fn admit_new_image(snapshot: &RasterSnapshot, width: u32, height: u32, locale: &str) -> Result<Option<String>, Fault> {
    admit_exchange(held_bytes(snapshot), 0, (width as usize).saturating_mul(height as usize).saturating_mul(4), width, height, locale)
}

/// 🔀️ Judges an emission by what the document holds after it: the assets it adds against the ones it removes.
pub fn admit_mutations(snapshot: &RasterSnapshot, mutations: &[RasterMutation], locale: &str) -> Result<Option<String>, Fault> {
    let (mut released, mut raw, mut largest) = (0usize, 0usize, (0u32, 0u32));
    for mutation in mutations {
        match mutation {
            RasterMutation::AddLayerAsset(added) => {
                let image = added.asset.image();
                raw = raw.saturating_add(image.frames.iter().map(|frame| frame.rgba8.len()).sum());
                if u64::from(image.width) * u64::from(image.height) >= u64::from(largest.0) * u64::from(largest.1) {
                    largest = (image.width, image.height);
                }
            }
            RasterMutation::RemoveLayerAsset(removed) => {
                released = released.saturating_add(snapshot.assets.get(&removed.asset_id).and_then(|child| child.local_owner::<SemioImageSnapshot>()).map_or(0, |image| image_bytes(&image)));
            }
            _ => {}
        }
    }
    admit_exchange(held_bytes(snapshot), released, raw, largest.0, largest.1, locale)
}

/// 👥️ Whether more than one layer or mask shows the image `key`, so replacing one use leaves it held.
fn shown_again(snapshot: &RasterSnapshot, key: &str) -> bool {
    flatten_raster_layers(&snapshot.layers).iter().flat_map(|layer| match layer {
        RasterLayerNode::Pixel { image_key, mask, .. } => [image_key.as_deref(), mask.as_ref().and_then(|mask| mask.image_key.as_deref())],
        RasterLayerNode::Group { mask, .. } => [None, mask.as_ref().and_then(|mask| mask.image_key.as_deref())],
        _ => [None, None],
    }).filter(|shown| *shown == Some(key)).count() > 1
}

/// ↔️ Judges resizing `layer_id` to `width × height`, only where that enlarges it.
pub fn admit_resize(snapshot: &RasterSnapshot, layer_id: &str, width: u32, height: u32, locale: &str) -> Result<(), Fault> {
    let area = |width: u32, height: u32| u64::from(width) * u64::from(height);
    let mut replaced = 0;
    if let Some(RasterLayerNode::Pixel { width: Some(old_width), height: Some(old_height), image_key, .. }) = find_layer(&snapshot.layers, layer_id) {
        if area(width, height) <= area(*old_width, *old_height) {
            return Ok(());
        }
        replaced = image_key.as_deref().filter(|key| !shown_again(snapshot, key)).and_then(|key| snapshot.assets.get(key)).and_then(|child| child.local_owner::<SemioImageSnapshot>()).map_or(0, |image| image_bytes(&image));
    }
    let raw = (width as usize).saturating_mul(height as usize).saturating_mul(4);
    admit_exchange(held_bytes(snapshot), replaced, raw, width, height, locale).map(|_| ())
}

/// 📚️ Judges a whole document that replaces the open one. Its refusal names only the numbers, as no locale reaches here.
pub fn admit_document(snapshot: &RasterSnapshot) -> Result<(), Fault> {
    let held = held_bytes(snapshot);
    if held <= IMAGE_BYTES_BUDGET {
        return Ok(());
    }
    Err(Fault::new(FaultOrigin::App, IMAGE_TOO_LARGE_CODE, format!("{held} / {IMAGE_BYTES_BUDGET} bytes")))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
