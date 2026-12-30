//! 🖼️ Inspector thumbnails: small pictures as they are, large PNGs scaled down here. Large JPEG and WebP pictures are left to the host, which draws them from the image records of the scene.

use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::data_uri::{strip_base64_marker, strip_scheme};
use std::sync::{Arc, Mutex};

/// 📏️ The largest picture passed on unscaled, in bytes.
const PASSED_BYTES: usize = 48 * 1024;
/// 📐️ The longest side of a scaled thumbnail.
pub const SIDE: u32 = 128;
const KEPT: usize = 64;

static SCALED: Mutex<Vec<(u64, Arc<str>)>> = Mutex::new(Vec::new());

fn data_uri(mime: &str, bytes: &[u8]) -> String {
    format!("data:{mime};base64,{}", semio_framework_io_base64::base64_standard_encode(bytes))
}

/// 🔬️ Box-filtered RGBA8 pixels whose longest side is at most [`SIDE`].
pub fn reduce(width: u32, height: u32, pixels: &[u8]) -> (u32, u32, Vec<u8>) {
    let step = width.max(height).div_ceil(SIDE).max(1);
    let (small_width, small_height) = (width.div_ceil(step), height.div_ceil(step));
    let mut small = Vec::with_capacity((small_width * small_height * 4) as usize);
    for row in 0..small_height {
        for column in 0..small_width {
            let (mut sum, mut count) = ([0_u64; 4], 0_u64);
            for y in row * step..((row + 1) * step).min(height) {
                for x in column * step..((column + 1) * step).min(width) {
                    let at = (y as usize * width as usize + x as usize) * 4;
                    (0..4).for_each(|channel| sum[channel] += u64::from(pixels[at + channel]));
                    count += 1;
                }
            }
            small.extend(sum.map(|channel| ((channel + count / 2) / count.max(1)) as u8));
        }
    }
    (small_width, small_height, small)
}

fn scaled(bytes: &[u8]) -> Option<Arc<str>> {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    bytes.hash(&mut hasher);
    let key = hasher.finish();
    {
        let kept = SCALED.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some((_, source)) = kept.iter().find(|(at, _)| *at == key) {
            return Some(source.clone());
        }
    }
    let image = semio_framework_pixels_png::decode_png(bytes).ok()?;
    let (width, height, pixels) = reduce(image.width, image.height, &image.pixels);
    let png = semio_framework_pixels_png::encode_png_rgba8(width, height, &pixels).ok()?;
    let source: Arc<str> = data_uri("image/png", &png).into();
    let mut kept = SCALED.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some((_, existing)) = kept.iter().find(|(at, _)| *at == key) { return Some(existing.clone()); }
    if kept.len() == KEPT {
        kept.remove(0);
    }
    kept.push((key, source.clone()));
    Some(source)
}

/// 🖼️ The thumbnail source of encoded picture bytes.
pub fn of_bytes(bytes: &[u8], mime: &str) -> Option<String> {
    if bytes.starts_with(b"\xabKTX 20") {
        let png = semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::ktx2_preview_png(bytes).ok()?;
        return of_bytes(&png, "image/png");
    }
    if bytes.len() <= PASSED_BYTES {
        return Some(data_uri(mime, bytes));
    }
    bytes.starts_with(&[0x89, b'P', b'N', b'G']).then(|| scaled(bytes)).flatten().map(|source| source.to_string())
}

/// 🗜️ A valid suffix for either signature would exceed the pass-through limit.
fn oversized_known_image(data: &str) -> bool {
    let encoded = data.as_bytes();
    if encoded.len() < 16 || encoded.len() % 4 != 0 {
        return false;
    }
    let padding = usize::from(encoded.ends_with(b"=")) + usize::from(encoded.ends_with(b"=="));
    if encoded.len() / 4 * 3 - padding <= PASSED_BYTES {
        return false;
    }
    let mut prefix = [0; 12];
    for (index, (encoded, output)) in encoded[..16].as_chunks::<4>().0.iter().zip(prefix.chunks_exact_mut(3)).enumerate() {
        let Ok((bytes, _)) = semio_framework_io_base64::decode_standard_quad(*encoded, index * 4, false) else { return false };
        output.copy_from_slice(&bytes);
    }
    prefix.starts_with(&[0xff, 0xd8, 0xff]) || (prefix.starts_with(b"RIFF") && prefix.get(8..12) == Some(b"WEBP"))
}

/// 🖼️ The thumbnail source of a picture given as a data URI.
pub fn of_data_uri(uri: &str) -> Option<String> {
    let (header, data) = strip_scheme(uri)?.split_once(',')?;
    let header = strip_base64_marker(header)?;
    if oversized_known_image(data) { return None; }
    of_bytes(&semio_framework_io_base64::base64_standard_decode(data).ok()?, header)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
