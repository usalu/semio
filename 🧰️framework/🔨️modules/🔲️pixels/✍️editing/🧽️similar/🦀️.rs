//! 🧽️ The magic eraser's kernel: the pixels similar to a clicked one and their erasure. Similar means every RGBA channel lies
//! within the tolerance of the seed's; `contiguous` keeps only the 4-connected region around the seed (the bucket's
//! [`flood_selection`]), otherwise every similar pixel of the image. Byte-equal to the TypeScript twin `🟦️.ts`.

use super::{flood_selection, validate_image, PixelEditError};
use crate::RasterImage;

/// 🔍️ Per-pixel coverage of the similar pixels: 255, or the `selection`'s coverage; an unselected pixel is never taken and,
/// contiguous, blocks the region behind it.
pub fn similar_selection(image: &RasterImage, x: u32, y: u32, tolerance: u8, contiguous: bool, selection: Option<&[u8]>) -> Result<Vec<u8>, PixelEditError> {
    if contiguous {
        return flood_selection(image, x, y, tolerance, selection);
    }
    validate_image(image)?;
    let count = image.pixels.len() / 4;
    if selection.is_some_and(|mask| mask.len() != count) {
        return Err(PixelEditError::Invalid("Selection extent does not match image"));
    }
    if x >= image.width || y >= image.height {
        return Err(PixelEditError::Invalid("Invalid flood selection seed or tolerance"));
    }
    let seed = (y as usize * image.width as usize + x as usize) * 4;
    let target = &image.pixels[seed..seed + 4];
    Ok(image.pixels.chunks_exact(4).enumerate().map(|(index, pixel)| {
        if pixel.iter().zip(target).any(|(channel, seed)| channel.abs_diff(*seed) > tolerance) { 0 } else { selection.map_or(255, |mask| mask[index]) }
    }).collect())
}

/// 🧽️ The alpha left after erasing by `coverage`, rounded to the nearest byte.
pub fn erased_alpha(alpha: u8, coverage: u8) -> u8 {
    ((u32::from(alpha) * u32::from(255 - coverage) + 127) / 255) as u8
}

/// 🧽️ Erases `image` under `coverage`: a layer pixel loses alpha and becomes transparent black once none is left, a mask
/// (`mask`) loses coverage only. Answers whether a pixel changed.
pub fn erase_in_place(image: &mut RasterImage, coverage: &[u8], mask: bool) -> Result<bool, PixelEditError> {
    validate_image(image)?;
    if coverage.len() != image.pixels.len() / 4 {
        return Err(PixelEditError::Invalid("Selection extent does not match image"));
    }
    let mut changed = false;
    for (pixel, amount) in image.pixels.chunks_exact_mut(4).zip(coverage).filter(|(_, amount)| **amount > 0) {
        let alpha = erased_alpha(pixel[3], *amount);
        if alpha == pixel[3] {
            continue;
        }
        if alpha == 0 && !mask {
            pixel.copy_from_slice(&[0; 4]);
        } else {
            pixel[3] = alpha;
        }
        changed = true;
    }
    Ok(changed)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
