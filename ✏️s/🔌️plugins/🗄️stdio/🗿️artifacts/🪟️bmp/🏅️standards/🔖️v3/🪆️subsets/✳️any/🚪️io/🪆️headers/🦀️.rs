//! 🪆️ Rewrites the BMP variants around v3 (OS/2 core header, 52/56-byte headers, BITMAPV4HEADER,
//! BITMAPV5HEADER, RLE4 and RLE8) into the 40-byte form the v3 layout reads, and names what that loses.
//! @see https://learn.microsoft.com/en-us/windows/win32/gdi/bitmap-header-types
//! @see https://learn.microsoft.com/en-us/windows/win32/gdi/bitmap-compression
use super::{BITMAPINFOHEADER_SIZE, BI_BITFIELDS, BI_RGB, BMP_MAGIC};
use semio_framework_diagnostic::notice::Notice;

const BI_RLE8: u32 = 1;
const BI_RLE4: u32 = 2;
const CORE_HEADER_SIZE: u32 = 12;
const MAXIMUM_PIXELS: usize = 1 << 27;

/// 🧾️ A v3 byte stream standing for a source variant; `alpha_mask` is what v3 layout cannot carry.
pub(super) struct Normalized {
    pub bytes: Vec<u8>,
    pub alpha_mask: u32,
    pub notices: Vec<Notice>,
}

fn take<'a>(bytes: &'a [u8], at: usize, len: usize, name: &str) -> Result<&'a [u8], String> {
    bytes.get(at..at.checked_add(len).ok_or("bmp: range overflow")?).ok_or_else(|| format!("bmp: truncated {name}"))
}
fn u16_at(bytes: &[u8], at: usize, name: &str) -> Result<u16, String> {
    take(bytes, at, 2, name).map(|v| u16::from_le_bytes([v[0], v[1]]))
}
fn u32_at(bytes: &[u8], at: usize, name: &str) -> Result<u32, String> {
    take(bytes, at, 4, name).map(|v| u32::from_le_bytes([v[0], v[1], v[2], v[3]]))
}

/// 🧵️ Expands an RLE4/RLE8 stream into bottom-up v3 rows; returns the rows and whether pixels stayed unset.
fn expand_rle(stream: &[u8], width: usize, height: usize, bits: u16) -> Result<(Vec<u8>, bool), String> {
    let stride = (width * usize::from(bits)).div_ceil(32) * 4;
    let mut indices = vec![0u8; width * height];
    let (mut x, mut y, mut at, mut written) = (0usize, 0usize, 0usize, 0usize);
    let nibble = |byte: u8, i: usize| if bits == 4 { if i % 2 == 0 { byte >> 4 } else { byte & 15 } } else { byte };
    loop {
        let [count, value] = *take(stream, at, 2, "RLE stream")? else { unreachable!() };
        at += 2;
        let mut set = |x: &mut usize, y: usize, index: u8| -> Result<(), String> {
            if *x >= width || y >= height {
                return Err("bmp: RLE run leaves the image".into());
            }
            indices[y * width + *x] = index;
            *x += 1;
            written += 1;
            Ok(())
        };
        if count != 0 {
            for i in 0..usize::from(count) {
                set(&mut x, y, nibble(value, i))?;
            }
            continue;
        }
        match value {
            0 => (x, y) = (0, y + 1),
            1 => break,
            2 => {
                let [dx, dy] = *take(stream, at, 2, "RLE delta")? else { unreachable!() };
                at += 2;
                x += usize::from(dx);
                y += usize::from(dy);
            }
            _ => {
                let pixels = usize::from(value);
                let length = if bits == 4 { pixels.div_ceil(2) } else { pixels };
                let literal = take(stream, at, length, "RLE absolute run")?;
                for i in 0..pixels {
                    set(&mut x, y, nibble(literal[if bits == 4 { i / 2 } else { i }], i))?;
                }
                at += length + length % 2;
            }
        }
    }
    let mut rows = vec![0u8; stride * height];
    for (y, row) in indices.chunks_exact(width).enumerate() {
        for (x, index) in row.iter().enumerate() {
            match bits {
                4 => rows[y * stride + x / 2] |= index << if x % 2 == 0 { 4 } else { 0 },
                _ => rows[y * stride + x] = *index,
            }
        }
    }
    Ok((rows, written < width * height))
}

/// 🔄️ `None` for a source the v3 layout reads itself.
pub(super) fn normalize(source: &[u8]) -> Result<Option<Normalized>, String> {
    if source.get(..2) != Some(&BMP_MAGIC[..]) {
        return Ok(None);
    }
    let Ok(header) = u32_at(source, 14, "DIB header size") else { return Ok(None) };
    let core = header == CORE_HEADER_SIZE;
    if !matches!(header, CORE_HEADER_SIZE | 40 | 52 | 56 | 108 | 124) {
        return Ok(None);
    }
    take(source, 14, header as usize, "DIB header")?;
    let data_offset = u32_at(source, 10, "pixel offset")? as usize;
    let (width, height, planes, bits, compression) = if core {
        (i32::from(u16_at(source, 18, "width")?), i32::from(u16_at(source, 20, "height")?), u16_at(source, 22, "planes")?, u16_at(source, 24, "bits per pixel")?, BI_RGB)
    } else {
        (u32_at(source, 18, "width")? as i32, u32_at(source, 22, "height")? as i32, u16_at(source, 26, "planes")?, u16_at(source, 28, "bits per pixel")?, u32_at(source, 30, "compression")?)
    };
    let compressed = matches!(compression, BI_RLE8 | BI_RLE4);
    if header == BITMAPINFOHEADER_SIZE && !compressed {
        return Ok(None);
    }
    if compressed && (bits != if compression == BI_RLE8 { 8 } else { 4 } || height <= 0 || width <= 0) {
        return Err("bmp: RLE needs a bottom-up image of matching bit depth".into());
    }
    if !compressed && !matches!(compression, BI_RGB | BI_BITFIELDS) {
        return Err(format!("bmp: compression {compression} (embedded JPEG/PNG or CMYK) is not supported"));
    }
    if core && !matches!(bits, 1 | 4 | 8 | 24) {
        return Err(format!("bmp: OS/2 core header cannot declare {bits} bits per pixel"));
    }
    let mut notices = Vec::new();
    let bitfields = compression == BI_BITFIELDS;
    let mut masks = [0u32; 4];
    if bitfields {
        for (i, mask) in masks.iter_mut().take(3).enumerate() {
            *mask = u32_at(source, 54 + i * 4, "channel mask")?;
        }
        if header >= 56 {
            masks[3] = u32_at(source, 66, "alpha mask")?;
        }
    }
    let palette_at = 14 + header as usize + if bitfields && header == BITMAPINFOHEADER_SIZE { 12 } else { 0 };
    let entry = if core { 3 } else { 4 };
    let capacity = if bits <= 8 { 1usize << bits } else { 0 };
    let declared = if core { 0 } else { u32_at(source, 46, "colors used")? as usize };
    if declared > capacity && capacity != 0 {
        return Err("bmp: palette declares more entries than its bit depth holds".into());
    }
    let available = data_offset.checked_sub(palette_at).ok_or("bmp: pixel offset overlaps the header")? / entry;
    let colors = if capacity == 0 { 0 } else if declared == 0 { capacity.min(available) } else { declared };
    let mut palette = Vec::with_capacity(colors * 4);
    for chunk in take(source, palette_at, colors * entry, "palette")?.chunks_exact(entry) {
        palette.extend_from_slice(&[chunk[0], chunk[1], chunk[2], if core { 0 } else { chunk[3] }]);
    }
    let pixels = if compressed {
        let (width, height) = (width as usize, height as usize);
        if width.checked_mul(height).is_none_or(|count| count > MAXIMUM_PIXELS) {
            return Err("bmp: RLE image exceeds the ownership limit".into());
        }
        let stream = source.get(data_offset..).ok_or("bmp: pixel offset past the file")?;
        let (rows, unset) = expand_rle(stream, width, height, bits)?;
        notices.push(Notice::new("bmp.compression.rle", &[], "Run-length compression was expanded; the image is written back uncompressed.", "Die Lauflängenkompression wurde aufgelöst; das Bild wird unkomprimiert zurückgeschrieben."));
        if unset {
            notices.push(Notice::new("bmp.compression.unsetPixels", &[], "Pixels the compressed data skips took the first palette color.", "Von den komprimierten Daten übersprungene Pixel erhielten die erste Palettenfarbe."));
        }
        rows
    } else {
        let stride = (width.unsigned_abs() as usize).checked_mul(usize::from(bits)).map(|row| row.div_ceil(32) * 4).ok_or("bmp: row overflow")?;
        let length = stride.checked_mul(height.unsigned_abs() as usize).ok_or("bmp: pixel storage overflow")?;
        take(source, data_offset, length, "pixel storage")?.to_vec()
    };
    if header != BITMAPINFOHEADER_SIZE {
        notices.push(Notice::new("bmp.header.variant", &[("bytes", header.to_string())], format!("The {header}-byte bitmap header was read; color space settings are not kept."), format!("Der {header}-Byte-Bitmapkopf wurde gelesen; Farbraumangaben werden nicht übernommen.")));
    }
    if header == 124 && matches!(u32_at(source, 70, "color space")?, 0x4D42_4544 | 0x4C49_4E4B) {
        notices.push(Notice::new("bmp.header.iccProfile", &[], "The embedded color profile was not imported.", "Das eingebettete Farbprofil wurde nicht importiert."));
    }
    let resolution = if core { [0u8; 8] } else { take(source, 38, 8, "resolution")?.try_into().map_err(|_| "bmp: resolution")? };
    let important = if core { 0 } else { u32_at(source, 50, "important colors")? };
    let masks_len = if bitfields { 12 } else { 0 };
    let offset = 54 + masks_len + palette.len();
    let total = u32::try_from(offset + pixels.len()).map_err(|_| "bmp: file exceeds 32 bits")?;
    let mut bytes = Vec::with_capacity(total as usize);
    bytes.extend_from_slice(&BMP_MAGIC);
    bytes.extend_from_slice(&total.to_le_bytes());
    bytes.extend_from_slice(&source[6..10]);
    for word in [offset as u32, BITMAPINFOHEADER_SIZE, width as u32, height as u32] {
        bytes.extend_from_slice(&word.to_le_bytes());
    }
    bytes.extend_from_slice(&planes.to_le_bytes());
    bytes.extend_from_slice(&bits.to_le_bytes());
    for word in [if bitfields { BI_BITFIELDS } else { BI_RGB }, pixels.len() as u32] {
        bytes.extend_from_slice(&word.to_le_bytes());
    }
    bytes.extend_from_slice(&resolution);
    bytes.extend_from_slice(&(if colors == capacity { 0 } else { colors as u32 }).to_le_bytes());
    bytes.extend_from_slice(&important.to_le_bytes());
    if bitfields {
        for mask in &masks[..3] {
            bytes.extend_from_slice(&mask.to_le_bytes());
        }
    }
    bytes.extend_from_slice(&palette);
    bytes.extend_from_slice(&pixels);
    Ok(Some(Normalized { bytes, alpha_mask: masks[3], notices }))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
