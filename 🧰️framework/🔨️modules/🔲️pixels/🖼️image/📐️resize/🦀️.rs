//! 📐️ Bilinear and triangle RGBA8 resampling.
use crate::RasterImage;

/// 📐️ Bilinear-resamples an RGBA8 image to `(dst_width, dst_height)`; degenerates to a copy when
/// the target size matches the source, and to transparent black when either target dimension is
/// zero.
pub fn resize_bilinear(image: &RasterImage, dst_width: u32, dst_height: u32) -> RasterImage {
    if dst_width == image.width && dst_height == image.height {
        return image.clone();
    }
    if dst_width == 0 || dst_height == 0 || image.width == 0 || image.height == 0 {
        return RasterImage::new(dst_width, dst_height);
    }
    let mut out = RasterImage::new(dst_width, dst_height);
    let scale_x = image.width as f64 / dst_width as f64;
    let scale_y = image.height as f64 / dst_height as f64;
    let get = |x: u32, y: u32, channel: usize| -> f64 {
        let idx = ((y * image.width + x) * 4) as usize + channel;
        image.pixels[idx] as f64
    };
    for dy in 0..dst_height {
        let sy = ((dy as f64 + 0.5) * scale_y - 0.5).max(0.0);
        let y0 = sy.floor() as u32;
        let y1 = (y0 + 1).min(image.height - 1);
        let fy = sy - y0 as f64;
        for dx in 0..dst_width {
            let sx = ((dx as f64 + 0.5) * scale_x - 0.5).max(0.0);
            let x0 = sx.floor() as u32;
            let x1 = (x0 + 1).min(image.width - 1);
            let fx = sx - x0 as f64;
            let out_idx = ((dy * dst_width + dx) * 4) as usize;
            for channel in 0..4 {
                let top = get(x0, y0, channel) * (1.0 - fx) + get(x1, y0, channel) * fx;
                let bottom = get(x0, y1, channel) * (1.0 - fx) + get(x1, y1, channel) * fx;
                let value = top * (1.0 - fy) + bottom * fy;
                out.pixels[out_idx + channel] = value.round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    out
}

/// 📉️ Resamples an RGBA8 image to `(dst_width, dst_height)` with the separable triangle filter whose support widens with the
/// reduction ratio, so a large downscale averages every covered source pixel instead of aliasing; vertical pass first into
/// unrounded `f32` rows, horizontal pass second, one rounding at the end. Degenerates exactly like [`resize_bilinear`].
pub fn resize_triangle(image: &RasterImage, dst_width: u32, dst_height: u32) -> RasterImage {
    if dst_width == image.width && dst_height == image.height {
        return image.clone();
    }
    if dst_width == 0 || dst_height == 0 || image.width == 0 || image.height == 0 {
        return RasterImage::new(dst_width, dst_height);
    }
    let width = image.width as usize;
    let height = image.height as usize;
    let weights = |source: usize, target: u32| -> Vec<(usize, Vec<f32>)> {
        let ratio = source as f32 / target as f32;
        let scale = ratio.max(1.0);
        (0..target)
            .map(|out| {
                let center = (out as f32 + 0.5) * ratio;
                let left = ((center - scale).floor() as i64).clamp(0, source as i64 - 1) as usize;
                let right = ((center + scale).ceil() as i64).clamp(left as i64 + 1, source as i64) as usize;
                let center = center - 0.5;
                let mut values: Vec<f32> = (left..right)
                    .map(|index| {
                        let distance = ((index as f32 - center) / scale).abs();
                        if distance < 1.0 { 1.0 - distance } else { 0.0 }
                    })
                    .collect();
                let sum: f32 = values.iter().sum();
                values.iter_mut().for_each(|value| *value /= sum);
                (left, values)
            })
            .collect()
    };
    let vertical = weights(height, dst_height);
    let horizontal = weights(width, dst_width);
    let target_height = dst_height as usize;
    let mut middle = vec![0f32; width * target_height * 4];
    for (row, (top, rows)) in vertical.iter().enumerate() {
        for column in 0..width {
            let mut sum = [0f32; 4];
            for (offset, weight) in rows.iter().enumerate() {
                let at = ((top + offset) * width + column) * 4;
                for channel in 0..4 {
                    sum[channel] += image.pixels[at + channel] as f32 * weight;
                }
            }
            middle[(row * width + column) * 4..][..4].copy_from_slice(&sum);
        }
    }
    let mut out = RasterImage::new(dst_width, dst_height);
    for row in 0..target_height {
        for (column, (left, columns)) in horizontal.iter().enumerate() {
            let mut sum = [0f32; 4];
            for (offset, weight) in columns.iter().enumerate() {
                let at = (row * width + left + offset) * 4;
                for channel in 0..4 {
                    sum[channel] += middle[at + channel] * weight;
                }
            }
            let at = (row * dst_width as usize + column) * 4;
            for channel in 0..4 {
                out.pixels[at + channel] = sum[channel].clamp(0.0, 255.0).round() as u8;
            }
        }
    }
    out
}
