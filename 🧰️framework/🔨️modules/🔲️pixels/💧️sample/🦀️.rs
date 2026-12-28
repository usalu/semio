//! 💧️ The eyedropper window: the pixels around one pixel, clipped to the image, averaged by their opacity.

/// 📐️ The sample sizes the eyedropper offers: one pixel, 3 × 3 and 5 × 5.
pub const SIZES: [u32; 3] = [1, 3, 5];

fn window(pixels: &[u8], width: u32, height: u32, x: f64, y: f64, size: u32) -> Option<Vec<[u8; 4]>> {
    if !(x >= 0.0 && y >= 0.0 && x < f64::from(width) && y < f64::from(height)) || pixels.len() < width as usize * height as usize * 4 {
        return None;
    }
    let (x, y, reach) = (x as u32, y as u32, size / 2);
    let columns = x.saturating_sub(reach)..(x + reach + 1).min(width);
    Some((y.saturating_sub(reach)..(y + reach + 1).min(height)).flat_map(|row| columns.clone().map(move |column| (row as usize * width as usize + column as usize) * 4)).map(|at| [pixels[at], pixels[at + 1], pixels[at + 2], pixels[at + 3]]).collect())
}

/// 🎨️ The straight-alpha colour of the window of `size` around `x`, `y`; `None` outside the image. One pixel is returned
/// unchanged, a larger window weighs each colour by its opacity and states the mean opacity.
pub fn average(pixels: &[u8], width: u32, height: u32, x: f64, y: f64, size: u32) -> Option<[u8; 4]> {
    let samples = window(pixels, width, height, x, y, size)?;
    if size <= 1 {
        return samples.first().copied();
    }
    let alpha: u64 = samples.iter().map(|pixel| u64::from(pixel[3])).sum();
    if alpha == 0 {
        return Some([0; 4]);
    }
    let channel = |index: usize| ((samples.iter().map(|pixel| u64::from(pixel[index]) * u64::from(pixel[3])).sum::<u64>() + alpha / 2) / alpha) as u8;
    let count = samples.len() as u64;
    Some([channel(0), channel(1), channel(2), ((alpha + count / 2) / count) as u8])
}

/// 🌗️ The mean of `of` over the window of `size` around `x`, `y`; `None` outside the image.
pub fn coverage(pixels: &[u8], width: u32, height: u32, x: f64, y: f64, size: u32, of: impl Fn([u8; 4]) -> u8) -> Option<u8> {
    let samples = window(pixels, width, height, x, y, size)?;
    let count = samples.len() as u64;
    Some(((samples.into_iter().map(|pixel| u64::from(of(pixel))).sum::<u64>() + count / 2) / count) as u8)
}
