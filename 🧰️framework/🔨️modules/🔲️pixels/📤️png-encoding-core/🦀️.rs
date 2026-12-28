//! 📤️ PNG encoding core of the pixels codec: the RGBA and gray16 encoders, the IDAT packer, the PNG assembler and the whole-image decoder. See [`super`].

use super::*;

//#region PngCodec
/// 📕️ Encodes an 8-bit RGBA image as a minimal, spec-conformant PNG: IHDR (color type 6 / bit
/// depth 8 / interlace 0), one adaptively-filtered IDAT, IEND. No ancillary chunks — none of this
/// crate's callers need gAMA/cHRM/sRGB/pHYs/tIME/bKGD/text metadata round-tripped.
pub fn encode_png(image: &RasterImage) -> Result<Vec<u8>, RasterError> {
    encode_png_rgba8(image.width, image.height, &image.pixels)
}

/// 📕️ [`encode_png`] of row-major RGBA8 pixels the caller only lends.
pub fn encode_png_rgba8(width: u32, height: u32, pixels: &[u8]) -> Result<Vec<u8>, RasterError> {
    let expected_len = (width as usize).checked_mul(height as usize).and_then(|p| p.checked_mul(4)).ok_or_else(|| RasterError::Codec("dimensions overflow".into()))?;
    if pixels.len() != expected_len {
        return Err(RasterError::Codec("pixels length mismatch".into()));
    }
    let idat = pack_idat(width, height, 6, 8, pixels, 4);
    let compressed = deflate::zlib_compress(&idat);
    Ok(assemble_png(width, height, 6, 8, &compressed))
}

/// 🎨️ Encodes row-major big-endian 16-bit grayscale samples as a 16-bit grayscale PNG (color
/// type 0), for lossless heightfield/DSM-style export.
pub fn encode_png_gray16(width: u32, height: u32, samples: &[u16]) -> Result<Vec<u8>, RasterError> {
    let expected_len = (width as usize).checked_mul(height as usize).ok_or_else(|| RasterError::Codec("dimensions overflow".into()))?;
    if width == 0 || height == 0 || samples.len() != expected_len {
        return Err(RasterError::Codec("samples length mismatch".into()));
    }
    let mut packed = Vec::with_capacity(samples.len() * 2);
    for &sample in samples {
        packed.extend_from_slice(&sample.to_be_bytes());
    }
    let idat = pack_idat(width, height, 0, 16, &packed, 2);
    let compressed = deflate::zlib_compress(&idat);
    Ok(assemble_png(width, height, 0, 16, &compressed))
}

fn pack_idat(width: u32, height: u32, _color_type: u8, _bit_depth: u8, packed: &[u8], bpp: usize) -> Vec<u8> {
    let row_bytes = width as usize * bpp;
    let mut idat = Vec::with_capacity((row_bytes + 1) * height as usize);
    let mut prev: Option<Vec<u8>> = None;
    for y in 0..height as usize {
        let row = &packed[y * row_bytes..(y + 1) * row_bytes];
        let (ft, filtered) = choose_filter(row, prev.as_deref(), bpp);
        idat.push(ft);
        idat.extend_from_slice(&filtered);
        prev = Some(row.to_vec());
    }
    idat
}

fn assemble_png(width: u32, height: u32, color_type: u8, bit_depth: u8, compressed_idat: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&PNG_SIGNATURE);
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.extend_from_slice(&[bit_depth, color_type, 0, 0, 0]);
    write_chunk(&mut out, b"IHDR", &ihdr);
    write_chunk(&mut out, b"IDAT", compressed_idat);
    write_chunk(&mut out, b"IEND", &[]);
    out
}

/// 🏷️ Adds one Latin-1 `tEXt` entry right behind the header of an encoded PNG. <https://www.w3.org/TR/png-3/#11tEXt>
pub fn with_png_text(png: &[u8], keyword: &str, text: &str) -> Result<Vec<u8>, RasterError> {
    const HEADER_END: usize = 33;
    if png.len() < HEADER_END || !png.starts_with(&PNG_SIGNATURE) || !(1..=79).contains(&keyword.len()) || !keyword.is_ascii() || !text.is_ascii() || text.contains('\0') {
        return Err(RasterError::Codec("PNG text entry refused".into()));
    }
    let mut out = png[..HEADER_END].to_vec();
    write_chunk(&mut out, b"tEXt", &[keyword.as_bytes(), &[0], text.as_bytes()].concat());
    out.extend_from_slice(&png[HEADER_END..]);
    Ok(out)
}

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
/// 🌫️ Encodes row-major 8-bit grayscale samples as an 8-bit grayscale PNG (color type 0), the container of masks and
/// confidence maps.
pub fn encode_png_gray8(width: u32, height: u32, samples: &[u8]) -> Result<Vec<u8>, RasterError> {
    let expected_len = (width as usize).checked_mul(height as usize).ok_or_else(|| RasterError::Codec("dimensions overflow".into()))?;
    if width == 0 || height == 0 || samples.len() != expected_len {
        return Err(RasterError::Codec("samples length mismatch".into()));
    }
    let idat = pack_idat(width, height, 0, 8, samples, 1);
    let compressed = deflate::zlib_compress(&idat);
    Ok(assemble_png(width, height, 0, 8, &compressed))
}

/// 🔓️ Inflates one RFC 1950 zlib stream into at most `max_len` bytes and verifies its Adler-32, so a hostile stream
/// cannot force a larger allocation than the caller's own extent.
/// <https://www.rfc-editor.org/rfc/rfc1950>
pub fn inflate_zlib(data: &[u8], max_len: usize) -> Result<Vec<u8>, RasterError> {
    let refused = |reason: &str| RasterError::Codec(format!("zlib: {reason}"));
    let [cmf, flg, body @ .., a, b, c, d] = data else { return Err(refused("stream too short")) };
    if cmf & 0x0F != 8 || !(u16::from(*cmf) * 256 + u16::from(*flg)).is_multiple_of(31) || flg & 0x20 != 0 {
        return Err(refused("unsupported header"));
    }
    let out = semio_framework_deflate::inflate(body, max_len).map_err(|error| refused(&format!("{error:?}")))?;
    if semio_framework_deflate::checksum::adler32_update(1, &out) != u32::from_be_bytes([*a, *b, *c, *d]) {
        return Err(refused("adler32 mismatch"));
    }
    Ok(out)
}

/// 🔬️ A PNG's samples at their stored precision, which [`decode_png`] narrows to 8 bits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PngSamples {
    pub width: u32,
    pub height: u32,
    pub color_type: u8,
    pub bit_depth: u8,
    /// 🔢️ Row-major, interleaved, unscaled samples of the color type; palette images hold indices.
    pub samples: Vec<u16>,
    /// 🎨️ RGBA palette entries of color type 3, alpha taken from `tRNS`.
    pub palette: Vec<[u8; 4]>,
    /// 👻️ The `tRNS` color key of color types 0 (repeated thrice) and 2.
    pub transparent: Option<[u16; 3]>,
}

/// 🔬️ Decodes a PNG of at most `max_pixels` pixels to its stored samples, checking the extent before any
/// pixel-sized allocation.
/// <https://www.w3.org/TR/png-3/>
pub fn decode_png_samples(data: &[u8], max_pixels: usize) -> Result<PngSamples, RasterError> {
    if data.len() > 67108864 {
        return Err(RasterError::Codec("PNG byte limit exceeded".into()));
    }
    let chunks = read_chunks(data).map_err(RasterError::Codec)?;
    let header = chunks.first().filter(|(ty, _)| ty == b"IHDR").ok_or_else(|| RasterError::Codec("png: missing IHDR".into()))?;
    let ihdr = parse_ihdr(header.1).map_err(RasterError::Codec)?;
    let (width, height) = (ihdr.width, ihdr.height);
    if width > MAXIMUM_ROW_ENCODE_SIDE || height > MAXIMUM_ROW_ENCODE_SIDE || (width as usize) * (height as usize) > max_pixels {
        return Err(RasterError::Codec("PNG pixel limit exceeded".into()));
    }
    let mut idat = Vec::new();
    let mut palette: Vec<[u8; 4]> = Vec::new();
    let mut transparent = None;
    for &(ty, chunk) in &chunks {
        match &ty {
            b"IDAT" => idat.extend_from_slice(chunk),
            b"PLTE" => {
                if chunk.len() > 768 || !chunk.len().is_multiple_of(3) {
                    return Err(RasterError::Codec("png: invalid PLTE".into()));
                }
                palette = chunk.as_chunks::<3>().0.iter().map(|&[r, g, b]| [r, g, b, 255]).collect();
            }
            b"tRNS" => match (ihdr.color_type, chunk) {
                (0, &[h, l]) => transparent = Some([u16::from_be_bytes([h, l]); 3]),
                (2, &[rh, rl, gh, gl, bh, bl]) => transparent = Some([u16::from_be_bytes([rh, rl]), u16::from_be_bytes([gh, gl]), u16::from_be_bytes([bh, bl])]),
                (3, alpha) => palette.iter_mut().zip(alpha).for_each(|(entry, &alpha)| entry[3] = alpha),
                _ => {}
            },
            _ => {}
        }
    }
    let passes: Vec<(u32, u32, u32, u32, u32, u32)> = if ihdr.interlace == 0 {
        vec![(0, 0, 1, 1, width, height)]
    } else {
        ADAM7.iter().enumerate().map(|(pass, &(x, y, dx, dy))| (x, y, dx, dy, adam7_pass_dims(width, height, pass).0, adam7_pass_dims(width, height, pass).1)).filter(|pass| pass.4 != 0 && pass.5 != 0).collect()
    };
    let expected: usize = passes.iter().map(|pass| (1 + packed_row_bytes(pass.4, ihdr.color_type, ihdr.bit_depth)) * pass.5 as usize).sum();
    let raw = inflate_zlib(&idat, expected)?;
    let spp = samples_per_pixel(ihdr.color_type);
    let mut samples = vec![0u16; width as usize * height as usize * spp];
    let mut pos = 0;
    for (x, y, dx, dy, pass_width, pass_height) in passes {
        let (rows, next) = defilter_pass(&raw, pos, pass_height, packed_row_bytes(pass_width, ihdr.color_type, ihdr.bit_depth), bpp_bytes(&ihdr)).map_err(RasterError::Codec)?;
        pos = next;
        for (row_index, row) in rows.iter().enumerate() {
            let line = (y as usize + row_index * dy as usize) * width as usize;
            for (column, pixel) in unpack_samples(row, pass_width as usize, spp, ihdr.bit_depth).chunks_exact(spp).enumerate() {
                let at = (line + x as usize + column * dx as usize) * spp;
                for (slot, &sample) in samples[at..at + spp].iter_mut().zip(pixel) {
                    *slot = sample as u16;
                }
            }
        }
    }
    if ihdr.color_type == 3 && samples.iter().any(|&index| usize::from(index) >= palette.len()) {
        return Err(RasterError::Codec("png: palette sample is out of range".into()));
    }
    Ok(PngSamples { width, height, color_type: ihdr.color_type, bit_depth: ihdr.bit_depth, samples, palette, transparent })
}
//#endregion PngCodec
