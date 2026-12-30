/// 📥️ Reconstructs cold synchronous callers through the existing scanline codec.
/// Caller-scheduled image preparation uses [png_decoding::PngDecodeJob] with explicit grants.
pub fn decode_png(data: &[u8]) -> Result<RasterImage, RasterError> {
    if data.len() > 67108864 { return Err(RasterError::Codec("PNG byte limit exceeded".into())); }
    let mut source = PngScanlineDecoder::new(data)?;
    let (width,height) = (source.width(),source.height());
    let extent = (width as usize).checked_mul(height as usize).filter(|pixels| *pixels <= 16777216).and_then(|pixels|pixels.checked_mul(4)).ok_or_else(||RasterError::Codec("PNG pixel limit exceeded".into()))?;
    let mut image = RasterImage {width,height,pixels:Vec::with_capacity(extent)};
    while let Some(row) = source.next_row()? { image.pixels.extend_from_slice(&row); }
    if image.pixels.len() != extent { return Err(RasterError::Codec("PNG decoded extent mismatch".into())); }
    Ok(image)
}
