//! 🖼️ Bounded, metadata-aware raster admission for worksheet previews.

const MAX_BYTES: usize = 64 * 1024;
const MAX_DIMENSION: u32 = 4096;
const MAX_PIXELS: u64 = 2_097_152;

fn admitted_size(width: u32, height: u32) -> bool {
    width > 0 && height > 0 && width <= MAX_DIMENSION && height <= MAX_DIMENSION && u64::from(width) * u64::from(height) <= MAX_PIXELS
}

/// 📸️ Reads bounded baseline or progressive JPEG dimensions while declining orientation and color profiles.
pub(super) fn jpeg_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 4 || bytes.len() > MAX_BYTES || !bytes.starts_with(&[0xff, 0xd8]) || !bytes.ends_with(&[0xff, 0xd9]) || bytes.windows(6).any(|window| window == b"Exif\0\0") || bytes.windows(12).any(|window| window == b"ICC_PROFILE\0") { return None; }
    let mut at = 2;
    let mut frame = None;
    while at < bytes.len() {
        if *bytes.get(at)? != 0xff { return None; }
        while *bytes.get(at)? == 0xff { at += 1; }
        let marker = *bytes.get(at)?;
        at += 1;
        if !matches!(marker, 0xc0 | 0xc2 | 0xc4 | 0xda | 0xdb | 0xdd | 0xe0..=0xef | 0xfe) { return None; }
        let length = usize::from(u16::from_be_bytes([*bytes.get(at)?, *bytes.get(at + 1)?]));
        if length < 2 { return None; }
        let end = at.checked_add(length)?;
        let segment = bytes.get(at + 2..end)?;
        if matches!(marker, 0xc0 | 0xc2) {
            if frame.is_some() || segment.len() < 6 || segment[0] != 8 { return None; }
            let height = u32::from(u16::from_be_bytes([segment[1], segment[2]]));
            let width = u32::from(u16::from_be_bytes([segment[3], segment[4]]));
            let components = usize::from(segment[5]);
            if !matches!(components, 1 | 3) || segment.len() != 6 + components * 3 || !admitted_size(width, height) { return None; }
            let mut ids = [0; 3];
            let mut sampling = [(0, 0); 3];
            let (mut hmax, mut vmax) = (0, 0);
            for (index, component) in segment[6..].chunks_exact(3).enumerate() {
                let (h, v) = (component[1] >> 4, component[1] & 15);
                if !(1..=4).contains(&h) || !(1..=4).contains(&v) || component[2] > 3 || ids[..index].contains(&component[0]) { return None; }
                ids[index] = component[0];sampling[index] = (h, v);hmax = hmax.max(h);vmax = vmax.max(v);
            }
            if sampling[..components].iter().any(|(h, v)| hmax % h != 0 || vmax % v != 0) { return None; }
            frame = Some(((width, height), ids, components, marker == 0xc2));
        }
        if marker == 0xda {
            let (size, frame_ids, frame_components, progressive) = frame?;
            let components = usize::from(*segment.first()?);
            if !(1..=frame_components).contains(&components) || segment.len() != 1 + components * 2 + 3 || end >= bytes.len() - 2 { return None; }
            let mut scanned = [0; 3];
            for (index, selector) in segment[1..1 + components * 2].chunks_exact(2).enumerate() {
                let id = selector[0];
                if !frame_ids[..frame_components].contains(&id) || scanned[..index].contains(&id) || selector[1] >> 4 > 3 || selector[1] & 15 > 3 { return None; }
                scanned[index] = id;
            }
            let scan = &segment[1 + components * 2..];
            let valid = if progressive { scan[0] == 0 && scan[1] == 0 && scan[2] <= 13 }
                else { components == frame_components && scan == [0, 63, 0] };
            return valid.then_some(size);
        }
        at = end;
    }
    None
}


fn png_envelope(bytes: &[u8]) -> Option<()> {
    if bytes.len() < 33 || bytes.len() > MAX_BYTES || &bytes[..16] != b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR" { return None; }
    let width = u32::from_be_bytes(bytes[16..20].try_into().ok()?);
    let height = u32::from_be_bytes(bytes[20..24].try_into().ok()?);
    let (depth, color) = (bytes[24], bytes[25]);
    if !admitted_size(width, height) || bytes[26..28] != [0, 0] || bytes[28] > 1 { return None; }
    match (color, depth) {
        (0, 1 | 2 | 4 | 8 | 16) | (2 | 4 | 6, 8 | 16) | (3, 1 | 2 | 4 | 8) => {}
        _ => return None,
    }
    let mut at = 33;
    let mut palette = false;
    let mut image_bytes = 0;
    let mut data_started = false;
    let mut data_closed = false;
    loop {
        let length = usize::try_from(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?)).ok()?;
        let kind = bytes.get(at + 4..at + 8)?;
        let crc = at.checked_add(8)?.checked_add(length)?;
        let end = crc.checked_add(4)?;
        let checksum = bytes.get(crc..end)?;
        match kind {
            b"PLTE" if !data_started && !palette && matches!(color, 2 | 3 | 6) => {
                let maximum = if color == 3 { 1 << depth } else { 256 };
                if length == 0 || length % 3 != 0 || length / 3 > maximum { return None; }
                palette = true;
            }
            b"IDAT" if !data_closed && (color != 3 || palette) => {
                data_started = true;
                image_bytes += length;
            }
            b"IEND" if checksum == [0xae, 0x42, 0x60, 0x82] && length == 0 => {
                return (end == bytes.len() && image_bytes > 0).then_some(());
            }
            _ if kind.iter().all(u8::is_ascii_alphabetic) && kind[0].is_ascii_lowercase() && kind[2].is_ascii_uppercase() => {
                data_closed |= data_started;
            }
            _ => return None,
        }
        at = end;
    }
}

/// 🛂️ Admits MIME-matched, dimension-bounded PNG and supported JPEG data.
pub(super) fn media_type(mime: &str, bytes: &[u8]) -> Option<&'static str> {
    if mime.eq_ignore_ascii_case("image/jpeg") { return jpeg_dimensions(bytes).map(|_| "image/jpeg"); }
    if mime.eq_ignore_ascii_case("image/png") { return png_envelope(bytes).map(|()| "image/png"); }
    None
}
