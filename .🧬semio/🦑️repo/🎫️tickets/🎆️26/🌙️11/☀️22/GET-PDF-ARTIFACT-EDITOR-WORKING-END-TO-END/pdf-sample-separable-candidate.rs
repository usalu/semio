fn sample_image_separable(
    image: &semio_framework_pixels::RasterImage,
    [image_width, image_height]: [f64; 2],
    opacity: f64,
    diagonal: bool,
    quarter: bool,
    source: impl Fn(f64, f64) -> Option<Point>,
) -> Option<[f64; 4]> {
    if !diagonal && !quarter {
        return sample_image(image, [image_width, image_height], opacity, source);
    }
    let swap = quarter && !diagonal;
    let samples = [0.125, 0.375, 0.625, 0.875];
    let between = |share: f64, count: u32| {
        let at = (share * f64::from(count) - 0.5).clamp(0.0, f64::from(count - 1));
        let low = at.floor() as usize;
        [(low, 1.0 - at.fract()), ((low + 1).min(count as usize - 1), at.fract())]
    };
    let mut horizontal = [[(0usize, 0.0f64); 2]; 4];
    let mut vertical = horizontal;
    for i in 0..4 {
        let (u, v) = if swap { source(samples[0], samples[i])? } else { source(samples[i], samples[0])? };
        if !u.is_finite() || !v.is_finite() {
            return sample_image(image, [image_width, image_height], opacity, source);
        }
        horizontal[i] = between(u / image_width, image.width);
    }
    for i in 0..4 {
        let (u, v) = if swap { source(samples[i], samples[0])? } else { source(samples[0], samples[i])? };
        if !u.is_finite() || !v.is_finite() {
            return sample_image(image, [image_width, image_height], opacity, source);
        }
        vertical[i] = between(v / image_height, image.height);
    }
    let mut sum = [0.0; 4];
    for y in 0..4 {
        for x in 0..4 {
            let rows = if swap { vertical[x] } else { vertical[y] };
            let columns = if swap { horizontal[y] } else { horizontal[x] };
            for (row, down) in rows {
                for (column, across) in columns {
                    let at = (row * image.width as usize + column) * 4;
                    let pixel = image.pixels.get(at..at + 4)?;
                    let alpha = f64::from(pixel[3]) / 255.0 * across * down;
                    for channel in 0..3 {
                        sum[channel] += f64::from(pixel[channel]) / 255.0 * alpha;
                    }
                    sum[3] += alpha;
                }
            }
        }
    }
    (sum[3] > 0.0).then(|| [sum[0] / sum[3], sum[1] / sum[3], sum[2] / sum[3], sum[3] / 16.0 * opacity])
}
