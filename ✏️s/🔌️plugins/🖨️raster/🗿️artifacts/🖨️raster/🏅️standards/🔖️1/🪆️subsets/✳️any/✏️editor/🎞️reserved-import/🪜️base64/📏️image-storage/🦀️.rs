//! 📏️ The one authority for how large a raster image a document can still take: every way an image enters asks here, so
//! tiled storage raises the limit in this file alone.
use semio_framework_diagnostic::{Fault, FaultOrigin};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_model::{RasterLayerNode, SemioImageSnapshot, find_layer, flatten_raster_layers};
use semio_s_artifact_raster_raster_mutations::RasterMutation;

/// 🗄️ Encoded pixel bytes the images of one document may take: three eighths of the folder archive, which carries every
/// image in the snapshot and again in the history.
pub const IMAGE_BYTES_BUDGET: usize = semio_os_spr::DOCUMENT_ARCHIVE_MAXIMUM_BYTES / 8 * 3;
/// ✍️ Encoded pixel bytes one edit may add: the edit maximum less its envelope and the store's reserve.
pub const IMAGE_EDIT_BYTES: usize = semio_os_spr::DOCUMENT_BACKBONE_BATCH_MAXIMUM_BYTES - 131_072;
/// 📐️ The most pixels one imported picture keeps, stated once: the command declares it, so the page offers exactly the size
/// [`fitted_extent`] gives and resamples once from the original; a picture only the program can decode is fitted to it here.
pub const PICTURE_MAXIMUM_PIXELS: u32 = IMPORT_FIT_PIXELS as u32;
/// 🧮️ Guest bytes the program needs per pixel of the picture it works on: one 4 MP import was measured at 332 MB of guest
/// memory, 79 bytes per pixel, and flatten and merge hold further copies. It bounds a 512 MiB phone at 2048 by 2048.
pub const PICTURE_PEAK_BYTES_PER_PIXEL: u32 = 128;
/// ✉️ Bytes of one synced operation kept for everything that is not pixels.
pub const SYNC_ENVELOPE_RESERVE: usize = 4096;
/// 📡️ Raw pixel bytes of one image that still travel in one synced operation.
pub const SYNCABLE_IMAGE_BYTES: usize = semio_os_spr::DOCUMENT_BACKBONE_OPERATION_MAXIMUM_PAYLOAD_BYTES - SYNC_ENVELOPE_RESERVE;

/// 📱️ The grant assumed for a guest that was told none: the smallest any device gets.
pub const UNKNOWN_GRANT_BYTES: usize = 536_870_912;
/// ⚖️ Guest memory needed for each byte of archive a document may load from.
pub const GRANT_BYTES_PER_ARCHIVE_BYTE: usize = 8;

/// 🗃️ Largest archive a document may reach on a device that grants `granted` bytes of guest memory.
pub fn loadable_archive_bytes_for(granted: Option<usize>) -> usize {
    semio_os_spr::DOCUMENT_ARCHIVE_MAXIMUM_BYTES.min(granted.unwrap_or(UNKNOWN_GRANT_BYTES) / GRANT_BYTES_PER_ARCHIVE_BYTE)
}

/// 🗃️ [`loadable_archive_bytes_for`] this guest.
pub fn loadable_archive_bytes() -> usize {
    loadable_archive_bytes_for(semio_framework_trace::guest_linear_memory_known_grant_bytes())
}

/// 🗄️ [`IMAGE_BYTES_BUDGET`] as this device allows it: three eighths of its loadable archive.
pub fn image_bytes_budget() -> usize {
    loadable_archive_bytes() / 8 * 3
}

/// 📱️ Whether this device allows less than the format does.
fn small_device() -> bool {
    loadable_archive_bytes() < semio_os_spr::DOCUMENT_ARCHIVE_MAXIMUM_BYTES
}

/// 📱️ The refusal code of a JSON document whose images do not fit this device.
pub fn import_too_large_code() -> &'static str {
    if small_device() { "raster.import.image-too-large-small-device" } else { "raster.import.image-too-large" }
}

/// 🚫️ The code of every refusal of an image a document cannot take.
pub const IMAGE_TOO_LARGE_CODE: &str = "raster.image.too-large";
/// 📱️ The same refusal where the device allows less, so that its notice states that device's numbers.
pub const IMAGE_TOO_LARGE_SMALL_DEVICE_CODE: &str = "raster.image.too-large-small-device";

/// 🈵️ The code of the refusal of a new image in a document that could no longer be loaded with it.
pub const DOCUMENT_FULL_CODE: &str = "raster.document.full";
/// ⚖️ Archive bytes one byte of new pixels costs, in tenths: the image in the snapshot and again in the history.
pub const ARCHIVE_TENTHS_PER_RAW_BYTE: usize = 26;

/// 🈵️ Refuses `raw` new pixel bytes when an archive of `extent` bytes would reach the loadable maximum with them.
pub fn admit_archive(extent: usize, raw: usize, locale: &str) -> Result<(), Fault> {
    let growth = raw.saturating_mul(ARCHIVE_TENTHS_PER_RAW_BYTE) / 10;
    if raw == 0 || extent.saturating_add(growth) < loadable_archive_bytes() {
        return Ok(());
    }
    let message = if locale.starts_with("de") { "Dieses Dokument ist voll. Exportieren oder ein neues Dokument beginnen." } else { "This document is full. Export it or start a new one." };
    Err(Fault::new(FaultOrigin::App, DOCUMENT_FULL_CODE, message.to_string()))
}

/// 🔁️ Raw pixel bytes an edit writes into the history: the new image, and the replaced ones its inverse keeps (`released`
/// counts their stored bytes).
pub const fn rewritten_pixels(raw: usize, released: usize) -> usize {
    if raw == 0 {
        0
    } else {
        raw.saturating_add(released / 4 * 3)
    }
}

/// 📈️ Counts an admitted image until the next saved length arrives, so edits between two saves add up.
pub fn note_new_pixels(raw: usize) {
    semio_os_spr::grow_document_archive_extent(raw.saturating_mul(ARCHIVE_TENTHS_PER_RAW_BYTE) / 10);
}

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
/// refuses a new image above [`IMPORT_FIT_PIXELS`] and a document that would end up both over the budget and larger than before. The editor is not told whether
/// the document is shared, so an image too large to sync is admitted and the person is told so by the returned notice.
pub fn admit_exchange(held: usize, released: usize, raw: usize, width: u32, height: u32, locale: &str) -> Result<Option<String>, Fault> {
    admit_archive(semio_os_spr::document_archive_extent(), rewritten_pixels(raw, released), locale)?;
    let german = locale.starts_with("de");
    let stored = stored_bytes(raw);
    let kept = held.saturating_sub(released);
    let after = kept.saturating_add(stored);
    let budget = image_bytes_budget();
    if after > budget && after > held || stored > IMAGE_EDIT_BYTES || u64::from(width) * u64::from(height) > IMPORT_FIT_PIXELS {
        let free = budget.saturating_sub(kept);
        let pixels = (free.min(IMAGE_EDIT_BYTES) / 4 * 3 / 4).min(IMPORT_FIT_PIXELS as usize);
        let message = if german {
            format!("Bild mit {width} × {height} Pixeln abgelehnt: Alle Bilder im Dokument zusammen: {budget} Bytes, frei {free}. Auf höchstens {pixels} Pixel verkleinern oder ein neues Dokument nehmen.")
        } else {
            format!("Image of {width} × {height} pixels refused: all images in this document together may take {budget} bytes, {free} are free. Scale to at most {pixels} pixels or use a new document.")
        };
        return Err(Fault::new(FaultOrigin::App, if small_device() { IMAGE_TOO_LARGE_SMALL_DEVICE_CODE } else { IMAGE_TOO_LARGE_CODE }, message));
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
    let raw = (width as usize).saturating_mul(height as usize).saturating_mul(4);
    admit_exchange(held_bytes(snapshot), 0, raw, width, height, locale).inspect(|_| note_new_pixels(raw))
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
    admit_exchange(held_bytes(snapshot), released, raw, largest.0, largest.1, locale).inspect(|_| note_new_pixels(rewritten_pixels(raw, released)))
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
    admit_exchange(held_bytes(snapshot), replaced, raw, width, height, locale).map(|_| note_new_pixels(rewritten_pixels(raw, replaced)))
}

/// 📚️ Judges a whole document that replaces the open one. Its refusal names only the numbers, as no locale reaches here.
pub fn admit_document(snapshot: &RasterSnapshot) -> Result<(), Fault> {
    let held = held_bytes(snapshot);
    if held <= IMAGE_BYTES_BUDGET {
        return Ok(());
    }
    Err(Fault::new(FaultOrigin::App, IMAGE_TOO_LARGE_CODE, format!("{held} / {IMAGE_BYTES_BUDGET} bytes")))
}

/// 🔍️ The `width × height` a PNG, JPEG, GIF, BMP, WebP or classic TIFF states in its header; `None` when the header does
/// not say, so the decoder judges the file.
pub fn header_extent(bytes: &[u8]) -> Option<(u32, u32)> {
    let part = |at: usize, length: usize| bytes.get(at..at.checked_add(length)?);
    let number = |at: usize, length: usize, big: bool| {
        let fold = |value: u32, byte: &u8| (value << 8) | u32::from(*byte);
        part(at, length).map(|bytes| if big { bytes.iter().fold(0, fold) } else { bytes.iter().rev().fold(0, fold) })
    };
    if bytes.starts_with(b"8BPS") { return Some((number(18, 4, true)?, number(14, 4, true)?)); }
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return if part(12, 4)? == b"IHDR" { Some((number(16, 4, true)?, number(20, 4, true)?)) } else { None };
    }
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return Some((number(6, 2, false)?, number(8, 2, false)?));
    }
    if bytes.starts_with(b"BM") {
        return match number(14, 4, false)? {
            12 => Some((number(18, 2, false)?, number(20, 2, false)?)),
            40.. => Some(((number(18, 4, false)? as i32).unsigned_abs(), (number(22, 4, false)? as i32).unsigned_abs())),
            _ => None,
        };
    }
    if bytes.starts_with(b"RIFF") && part(8, 4)? == b"WEBP" {
        return match part(12, 4)? {
            b"VP8X" => Some((number(24, 3, false)? + 1, number(27, 3, false)? + 1)),
            b"VP8 " if part(23, 3)? == [0x9d, 0x01, 0x2a] => Some((number(26, 2, false)? & 0x3fff, number(28, 2, false)? & 0x3fff)),
            b"VP8L" if part(20, 1)? == [0x2f] => number(21, 4, false).map(|bits| ((bits & 0x3fff) + 1, ((bits >> 14) & 0x3fff) + 1)),
            _ => None,
        };
    }
    if bytes.starts_with(b"II*\0") || bytes.starts_with(b"MM\0*") {
        let big = bytes[0] == b'M';
        let directory = number(4, 4, big)? as usize;
        let (mut width, mut height) = (None, None);
        for index in 0..number(directory, 2, big)? as usize {
            let entry = directory.checked_add(2 + 12 * index)?;
            let value = match number(entry.checked_add(2)?, 2, big)? {
                3 => number(entry.checked_add(8)?, 2, big),
                4 => number(entry.checked_add(8)?, 4, big),
                _ => None,
            };
            match number(entry, 2, big)? {
                256 => width = value,
                257 => height = value,
                _ => {}
            }
        }
        return width.zip(height);
    }
    if bytes.starts_with(&[0xff, 0xd8]) {
        let mut at = 2;
        while part(at, 1)? == [0xff] {
            match number(at + 1, 1, true)? {
                0xff => at += 1,
                0x01 | 0xd0..=0xd9 => at += 2,
                0xda => return None,
                0xc0..=0xc3 | 0xc5..=0xc7 | 0xc9..=0xcb | 0xcd..=0xcf => return Some((number(at + 7, 2, true)?, number(at + 5, 2, true)?)),
                _ => at += 2 + number(at + 2, 2, true)? as usize,
            }
        }
    }
    None
}

/// 🔬️ Most pixels an imported image keeps; a larger one is scaled down on import and the person is told.
pub const IMPORT_FIT_PIXELS: u64 = 4_194_304;

/// 📐️ The extent an imported `width × height` image keeps: itself, or the same shape within [`IMPORT_FIT_PIXELS`].
pub fn fitted_extent(width: u32, height: u32) -> (u32, u32) {
    let area = u64::from(width) * u64::from(height);
    if area <= IMPORT_FIT_PIXELS {
        return (width, height);
    }
    let scale = (IMPORT_FIT_PIXELS as f64 / area as f64).sqrt();
    let side = |value: u32| ((f64::from(value) * scale) as u32).max(1);
    let (width, height) = (side(width), side(height));
    let longest_allowed = |shorter: u32| (IMPORT_FIT_PIXELS / u64::from(shorter)) as u32;
    if width >= height {
        (width.min(longest_allowed(height)), height)
    } else {
        (width, height.min(longest_allowed(width)))
    }
}

/// 📣️ Says that an image was scaled down on import, followed by any other notice about it.
pub fn fit_notice(from: (u32, u32), to: (u32, u32), other: Option<String>, locale: &str) -> String {
    let notice = if locale.starts_with("de") {
        format!("Das Bild wurde beim Import von {} × {} auf {} × {} Pixel verkleinert.", from.0, from.1, to.0, to.1)
    } else {
        format!("The image was scaled down from {} × {} to {} × {} pixels on import.", from.0, from.1, to.0, to.1)
    };
    match other {
        Some(other) => format!("{notice} {other}"),
        None => notice,
    }
}

/// 🚦️ Judges an encoded image by its header against the pixel limit and the document's budget, before any pixel is decoded.
pub fn admit_header(snapshot: &RasterSnapshot, bytes: &[u8], locale: &str) -> Result<(), Fault> {
    let Some((width, height)) = header_extent(bytes) else { return Ok(()) };
    admit_encoded_extent(snapshot, width, height, locale)
}

/// ⏱️ Base64 characters read ahead of decoding a file, enough for the header of every format that states its size first.
pub const HEADER_PREFIX_CHARACTERS: usize = 87_376;

/// ⏱️ The extent stated at the start of a base64 file, read before the file is decoded; `None` when the start does not say.
pub fn prefix_extent(text: &str) -> Option<(u32, u32)> {
    let length = text.len().min(HEADER_PREFIX_CHARACTERS) / 4 * 4;
    header_extent(&semio_framework_io_base64::base64_standard_decode(text.as_bytes().get(..length)?).ok()?)
}

/// 🚦️ Judges an encoded `width × height` image by the extent it keeps after import.
pub fn admit_encoded_extent(snapshot: &RasterSnapshot, width: u32, height: u32, locale: &str) -> Result<(), Fault> {
    if u64::from(width) * u64::from(height) > semio_framework_pixels::editing::MAX_IMAGE_PIXELS as u64 {
        return Err(Fault::new(FaultOrigin::App, IMAGE_TOO_LARGE_CODE, super::PIXEL_LIMIT_REFUSAL));
    }
    let (width, height) = fitted_extent(width, height);
    admit_exchange(held_bytes(snapshot), 0, (width as usize).saturating_mul(height as usize).saturating_mul(4), width, height, locale).map(|_| ())
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
