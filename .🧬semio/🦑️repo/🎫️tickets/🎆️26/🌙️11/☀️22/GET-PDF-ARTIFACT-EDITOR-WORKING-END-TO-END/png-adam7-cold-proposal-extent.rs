fn png_adam7_raw_extent(ihdr: &Ihdr) -> Result<usize, RasterError> {
    let overflow = || RasterError::Codec("PNG Adam7 raw extent overflow".into());
    let mut total = 0usize;
    for pass in 0..7 {
        let (width, height) = adam7_pass_dims(ihdr.width, ihdr.height, pass);
        if width == 0 || height == 0 { continue; }
        let bits = (width as usize).checked_mul(samples_per_pixel(ihdr.color_type)).and_then(|n| n.checked_mul(ihdr.bit_depth as usize)).ok_or_else(overflow)?;
        let row = bits.checked_add(7).ok_or_else(overflow)? / 8;
        let bytes = row.checked_add(1).and_then(|n| n.checked_mul(height as usize)).ok_or_else(overflow)?;
        total = total.checked_add(bytes).ok_or_else(overflow)?;
    }
    Ok(total)
}
