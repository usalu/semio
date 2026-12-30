#[cfg(test)]
mod rgba8_row_tests {
    use super::*;

    #[test]
    fn rgba8_scanlines_preserve_all_filter_modes_and_transparency() {
        let (width, height) = (19usize, 7usize);
        let pixels: Vec<u8> = (0..width * height * 4).map(|i| (i.wrapping_mul(37).wrapping_add(i / 11)) as u8).collect();
        let stride = width * 4;
        for filter in 0..=4 {
            let mut raw = Vec::new();
            for y in 0..height {
                raw.push(filter);
                for x in 0..stride {
                    let at = y * stride + x;
                    let left = if x >= 4 { pixels[at - 4] } else { 0 };
                    let up = if y > 0 { pixels[at - stride] } else { 0 };
                    let upper_left = if y > 0 && x >= 4 { pixels[at - stride - 4] } else { 0 };
                    let prediction = match filter {
                        0 => 0,
                        1 => left,
                        2 => up,
                        3 => ((u16::from(left) + u16::from(up)) / 2) as u8,
                        4 => paeth(left, up, upper_left),
                        _ => unreachable!(),
                    };
                    raw.push(pixels[at].wrapping_sub(prediction));
                }
            }
            let png = assemble_png(width as u32, height as u32, 6, 8, &raw).unwrap();
            for budget in [1, 37, 4096] {
                let mut decoder = PngScanlineDecoder::new(&png).unwrap();
                let mut actual = Vec::new();
                loop {
                    match decoder.step(budget).unwrap() {
                        PngScanlineStep::Pending => {},
                        PngScanlineStep::Row(row) => actual.extend_from_slice(&row),
                        PngScanlineStep::Done => break,
                    }
                }
                assert_eq!(actual, pixels, "filter {filter}, budget {budget}");
            }
        }
    }
}
