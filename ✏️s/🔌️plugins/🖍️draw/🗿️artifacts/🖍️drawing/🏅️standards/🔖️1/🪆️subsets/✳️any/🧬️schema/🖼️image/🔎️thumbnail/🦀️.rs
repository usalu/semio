//! 🔎️ A small preview of an image asset at bounded cost: each preview pixel averages at most 4 × 4 samples of its source area; twin of `🟦️.ts`.

/// 📐️ The longest preview edge a picker asks for.
pub const THUMBNAIL_EDGE: u32 = 48;
/// 🚧️ The longest preview edge that is made.
pub const THUMBNAIL_EDGE_LIMIT: u32 = 256;
/// 🚧️ The most samples one preview pixel reads along each axis.
pub const THUMBNAIL_SAMPLES: u64 = 4;

/// 📐️ The preview size: the source when it already fits, else the longest edge becomes `edge`.
pub fn thumbnail_size(width: u32, height: u32, edge: u32) -> Option<(u32, u32)> {
    if width == 0 || height == 0 || edge == 0 || edge > THUMBNAIL_EDGE_LIMIT {
        return None;
    }
    let longest = u64::from(width.max(height));
    if longest <= u64::from(edge) {
        return Some((width, height));
    }
    let side = |length: u32| ((u64::from(length) * u64::from(edge) + longest / 2) / longest).max(1) as u32;
    Some((side(width), side(height)))
}

/// 🔎️ Straight-alpha RGBA rows of the preview, averaged in premultiplied space; `sample` reads source pixel `row * width + column`.
pub fn thumbnail(width: u32, height: u32, edge: u32, sample: impl Fn(usize) -> [u8; 4]) -> Option<(u32, u32, Vec<u8>)> {
    let (columns, rows) = thumbnail_size(width, height, edge)?;
    usize::try_from(u64::from(width) * u64::from(height)).ok()?;
    let span = |at: u32, length: u32, parts: u32| {
        let start = u64::from(at) * u64::from(length) / u64::from(parts);
        let size = u64::from(at + 1) * u64::from(length) / u64::from(parts) - start;
        let count = size.min(THUMBNAIL_SAMPLES);
        (0..count).map(move |index| start + (2 * index + 1) * size / (2 * count))
    };
    let mut column_samples = Vec::with_capacity(columns as usize);
    for column in 0..columns {
        let mut offsets = [0; THUMBNAIL_SAMPLES as usize];
        let mut count = 0;
        for x in span(column, width, columns) {
            offsets[count] = x;
            count += 1;
        }
        column_samples.push((offsets, count));
    }
    let mut pixels = Vec::with_capacity(columns as usize * rows as usize * 4);
    for row in 0..rows {
        let row_samples = span(row, height, rows);
        for (samples, columns) in &column_samples {
            let (mut sums, mut alpha, mut count) = ([0_u64; 3], 0_u64, 0_u64);
            for y in row_samples.clone() {
                for &x in &samples[..*columns] {
                    let pixel = sample((y * u64::from(width) + x) as usize);
                    let weight = u64::from(pixel[3]);
                    for channel in 0..3 {
                        sums[channel] += u64::from(pixel[channel]) * weight;
                    }
                    alpha += weight;
                    count += 1;
                }
            }
            for sum in sums {
                pixels.push((sum + alpha / 2).checked_div(alpha).unwrap_or(0) as u8);
            }
            pixels.push(((alpha + count / 2) / count) as u8);
        }
    }
    Some((columns, rows, pixels))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

/// 🪙️ Retained, incremental thumbnail generation.
#[path="🎟️funded/🦀️.rs"]pub mod funded;
