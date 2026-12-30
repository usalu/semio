#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PngColdBoundError {
    PixelLimit,
    RawLimit,
    ExtentOverflow,
}

fn png_cold_raw_extent(ihdr: &Ihdr, maximum_pixels: usize, maximum_raw_bytes: usize) -> Result<usize, PngColdBoundError> {
    let pixels = (ihdr.width as usize).checked_mul(ihdr.height as usize).ok_or(PngColdBoundError::ExtentOverflow)?;
    if pixels > maximum_pixels {
        return Err(PngColdBoundError::PixelLimit);
    }
    let passes = if ihdr.interlace == 0 { 1 } else { 7 };
    let mut total = 0usize;
    for pass in 0..passes {
        let (width, height) = if ihdr.interlace == 0 {
            (ihdr.width, ihdr.height)
        } else {
            adam7_pass_dims(ihdr.width, ihdr.height, pass)
        };
        if width == 0 || height == 0 {
            continue;
        }
        let bits = (width as usize)
            .checked_mul(samples_per_pixel(ihdr.color_type))
            .and_then(|n| n.checked_mul(ihdr.bit_depth as usize))
            .ok_or(PngColdBoundError::ExtentOverflow)?;
        let row = bits.checked_add(7).ok_or(PngColdBoundError::ExtentOverflow)? / 8;
        let bytes = row.checked_add(1)
            .and_then(|n| n.checked_mul(height as usize))
            .ok_or(PngColdBoundError::ExtentOverflow)?;
        total = total.checked_add(bytes).ok_or(PngColdBoundError::ExtentOverflow)?;
        if total > maximum_raw_bytes {
            return Err(PngColdBoundError::RawLimit);
        }
    }
    Ok(total)
}
