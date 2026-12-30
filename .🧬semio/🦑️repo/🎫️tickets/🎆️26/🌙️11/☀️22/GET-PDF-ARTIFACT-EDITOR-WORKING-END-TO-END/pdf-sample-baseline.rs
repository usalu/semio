fn sample_image(image: &semio_framework_pixels::RasterImage, [image_width, image_height]: [f64; 2], opacity: f64, source: impl Fn(f64, f64) -> Option<Point>) -> Option<[f64; 4]> {
    let mut sum = [0.0; 4];
    let samples = [0.125, 0.375, 0.625, 0.875];
    for (offset_x, offset_y) in samples.iter().flat_map(|y| samples.iter().map(move |x| (x, y))) {
        let (u, v) = source(*offset_x, *offset_y)?;
        let between = |share: f64, count: u32| {
            let at = (share * f64::from(count) - 0.5).clamp(0.0, f64::from(count - 1));
            let low = at.floor() as usize;
            [(low, 1.0 - at.fract()), ((low + 1).min(count as usize - 1), at.fract())]
        };
        for (row, down) in between(v / image_height, image.height) {
            for (column, across) in between(u / image_width, image.width) {
                let at = (row * image.width as usize + column) * 4;
                let pixel = image.pixels.get(at..at + 4)?;
                let alpha = f64::from(pixel[3]) / 255.0 * across * down;
                for channel in 0..3 { sum[channel] += f64::from(pixel[channel]) / 255.0 * alpha; }
                sum[3] += alpha;
            }
        }
    }
    (sum[3] > 0.0).then(|| [sum[0] / sum[3], sum[1] / sum[3], sum[2] / sum[3], sum[3] / 16.0 * opacity])
}
