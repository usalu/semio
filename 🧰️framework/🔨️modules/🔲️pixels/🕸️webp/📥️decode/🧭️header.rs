//! 🧭️ Bounded header checks for an encoded still WebP.
use super::{ANIMATED, DecodeError, INVALID, MAXIMUM_CHUNKS, TRUNCATED, chunk, riff_extent, valid_source};
use semio_framework_pixels_raster::{Orientation, tiff_orientation};

/// 🖼️ Stored pixel dimensions and the transform that makes them upright.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StillWebpHeader {
    pub width: u32,
    pub height: u32,
    pub orientation: Orientation,
}

fn canvas_side(bytes: &[u8]) -> u32 {
    u32::from_le_bytes([bytes[0], bytes[1], bytes[2], 0]) + 1
}

/// 🔍️ Checks the container and still frame header within the declared RIFF size.
pub fn probe_still_webp(bytes: &[u8]) -> Result<StillWebpHeader, DecodeError> {
    if !valid_source(bytes, bytes.len()) {
        return Err(INVALID);
    }
    let limit = riff_extent(bytes).ok_or(TRUNCATED)?;
    let (mut at, mut canvas, mut frame, mut alpha, mut exif) = (12, None, None, false, None);
    for _ in 0..MAXIMUM_CHUNKS {
        if at == limit {
            break;
        }
        let (kind, start, end) = chunk(bytes, at, limit).ok_or(TRUNCATED)?;
        let payload = &bytes[start..end];
        let padding = payload.len() % 2;
        if padding != 0 && bytes[end] != 0 {
            return Err(INVALID);
        }
        match &kind {
            b"ANIM" | b"ANMF" => return Err(ANIMATED),
            b"VP8X" => {
                if payload.len() != 10 || canvas.is_some() || frame.is_some() || alpha {
                    return Err(INVALID);
                }
                if payload[0] & 2 != 0 {
                    return Err(ANIMATED);
                }
                canvas = Some((canvas_side(&payload[4..7]), canvas_side(&payload[7..10])));
            }
            b"ALPH" => {
                if payload.is_empty() || alpha || frame.is_some() {
                    return Err(INVALID);
                }
                alpha = true;
            }
            b"VP8L" => {
                if payload.len() < 5 || frame.is_some() || alpha || payload[0] != 47 || payload[4] & 224 != 0 {
                    return Err(INVALID);
                }
                let bits = u32::from_le_bytes([payload[1], payload[2], payload[3], payload[4]]);
                frame = Some(((bits & 0x3fff) + 1, ((bits >> 14) & 0x3fff) + 1));
            }
            b"VP8 " => {
                if payload.len() < 10 || frame.is_some() || payload[0] & 1 != 0 || payload[3..6] != [0x9d, 1, 0x2a] {
                    return Err(INVALID);
                }
                let width = u32::from(u16::from_le_bytes([payload[6], payload[7]]) & 0x3fff);
                let height = u32::from(u16::from_le_bytes([payload[8], payload[9]]) & 0x3fff);
                frame = Some((width, height));
            }
            b"EXIF" => {
                if exif.is_some() || canvas.is_none() {
                    return Err(INVALID);
                }
                exif = Some(tiff_orientation(payload.strip_prefix(b"Exif\0\0").unwrap_or(payload)).unwrap_or_default());
            }
            _ => {}
        }
        at = end + padding;
    }
    let (width, height) = frame.ok_or(TRUNCATED)?;
    if at != limit || width == 0 || height == 0 || canvas.is_some_and(|extent| extent != (width, height)) {
        return Err(INVALID);
    }
    Ok(StillWebpHeader { width, height, orientation: exif.unwrap_or_default() })
}
