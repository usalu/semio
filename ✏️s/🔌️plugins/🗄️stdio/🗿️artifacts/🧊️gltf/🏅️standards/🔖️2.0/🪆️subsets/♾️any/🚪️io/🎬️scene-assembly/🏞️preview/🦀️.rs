//! 🏞️ The PNG preview of a KTX2 texture: one mip level of at most [`PREVIEW_SIDE`] pixels a side is decoded, and each
//! distinct file is decoded once while its preview is kept.

use semio_s_artifact_stdio_gltf_ktx2::{decode_level, info, Ktx2Refusal};
use std::hash::{Hash, Hasher};
use std::sync::{Arc, Mutex};

/// 📐️ The longest side of the mip level shown, when the file has one that small.
pub const PREVIEW_SIDE: u32 = 1024;
/// 📏️ The most decoded bytes of one level.
const DECODED_BYTES: usize = 4096 * 4096 * 4;
/// 🗃️ The most preview bytes kept together.
const KEPT_BYTES: usize = 64 << 20;

type Preview = Result<Arc<[u8]>, Ktx2Refusal>;

static KEPT: Mutex<Vec<((u64, usize), Preview)>> = Mutex::new(Vec::new());

fn decoded(bytes: &[u8]) -> Preview {
    let level = info(bytes)?.level_within(PREVIEW_SIDE);
    let image = decode_level(bytes, level, DECODED_BYTES)?;
    semio_framework_pixels_png::encode_png_rgba8(image.width, image.height, &image.pixels).map(Arc::from).map_err(|_| Ktx2Refusal::TooLarge)
}

/// 🖼️ The PNG of the preview level of the KTX2 file `bytes`.
pub fn png(bytes: &[u8]) -> Preview {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    bytes.hash(&mut hasher);
    let key = (hasher.finish(), bytes.len());
    if let Some((_, preview)) = KEPT.lock().unwrap_or_else(std::sync::PoisonError::into_inner).iter().find(|(at, _)| *at == key) {
        return preview.clone();
    }
    let preview = decoded(bytes);
    let mut kept = KEPT.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if kept.iter().all(|(at, _)| *at != key) {
        kept.push((key, preview.clone()));
        let size = |entry: &((u64, usize), Preview)| entry.1.as_ref().map_or(0, |png| png.len());
        let mut total: usize = kept.iter().map(size).sum();
        while total > KEPT_BYTES && kept.len() > 1 {
            total -= size(&kept.remove(0));
        }
    }
    preview
}
