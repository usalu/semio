/// 🧱️ The maximum compressed input size for blocking PNG decoding.
pub const MAXIMUM_BLOCKING_PNG_INPUT_BYTES: usize = 64 * 1024 * 1024;

/// 📥️ Reconstructs cold synchronous callers through the existing scanline codec.
/// Caller-scheduled image preparation uses [png_decoding::PngDecodeJob] with explicit grants.
pub fn decode_png(data: &[u8]) -> Result<RasterImage, RasterError> {
    decode_png_input(data.len(), || PngScanlineDecoder::new(data))
}

/// 📦️ Moves owned compressed bytes into cold PNG decoding without duplicating them.
pub fn decode_png_owned(data: Vec<u8>) -> Result<RasterImage, RasterError> {
    decode_png_input(data.len(), || PngScanlineDecoder::from_vec(data))
}

fn decode_png_input(length: usize, open: impl FnOnce() -> Result<PngScanlineDecoder, RasterError>) -> Result<RasterImage, RasterError> {
    if length > MAXIMUM_BLOCKING_PNG_INPUT_BYTES { return Err(RasterError::Codec("PNG byte limit exceeded".into())); }
    let mut source = open()?;
    let (width, height) = (source.width(), source.height());
    let extent = (width as usize).checked_mul(height as usize).filter(|pixels| *pixels <= 16_777_216).and_then(|pixels| pixels.checked_mul(4))
        .ok_or_else(|| RasterError::Codec("PNG pixel limit exceeded".into()))?;
    let mut pixels = Vec::new();
    pixels.try_reserve_exact(extent).map_err(|_| RasterError::Codec("PNG output buffer could not be allocated".into()))?;
    while let Some(row) = source.next_row()? { pixels.extend_from_slice(&row); }
    if pixels.len() != extent { return Err(RasterError::Codec("PNG decoded extent mismatch".into())); }
    Ok(RasterImage { width, height, pixels })
}
