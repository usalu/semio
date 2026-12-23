//! 📏️ The pixel size an image edit carries, read from the file header alone; twin of `🟦️.ts`. Orientation is the rule of
//! `encoded_orientation`: JPEG `APP1` and PNG `eXIf` values 5 to 8 swap the sides, WebP is never turned.

use super::{ContentFault, ContentMediaType};
use semio_framework_pixels_raster::{encoded_orientation, Orientation};

/// 🖼️ Largest stored original, the pixel ceiling of the PNG and JPEG decoders and of tiled images.
pub const CONTENT_IMAGE_MAXIMUM_PIXELS: u64 = 67_108_864;
pub const CONTENT_IMAGE_MAXIMUM_SIDE: u32 = 16_384;
/// 🪟️ An interlaced PNG cannot be decoded by rows, so it has to fit one decoded buffer.
pub const CONTENT_INTERLACED_MAXIMUM_PIXELS: u64 = 16_777_216;

/// 📐️ Media type and upright pixel size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContentImageSize {
    pub media_type: ContentMediaType,
    pub width: u32,
    pub height: u32,
}

fn big16(bytes: &[u8], at: usize) -> Option<u32> {
    bytes.get(at..at + 2).map(|pair| u32::from(u16::from_be_bytes([pair[0], pair[1]])))
}

fn big32(bytes: &[u8], at: usize) -> Option<u32> {
    bytes.get(at..at + 4).map(|word| u32::from_be_bytes([word[0], word[1], word[2], word[3]]))
}

fn little32(bytes: &[u8], at: usize) -> Option<u32> {
    bytes.get(at..at + 4).map(|word| u32::from_le_bytes([word[0], word[1], word[2], word[3]]))
}

fn png(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 33 || &bytes[12..16] != b"IHDR" {
        return None;
    }
    Some((big32(bytes, 16)?, big32(bytes, 20)?))
}

fn jpeg(bytes: &[u8]) -> Option<(u32, u32)> {
    let mut at = 2;
    while at + 4 <= bytes.len() && bytes[at] == 0xff {
        match bytes[at + 1] {
            0xff => at += 1,
            0x01 | 0xd0..=0xd8 => at += 2,
            0xd9 | 0xda => return None,
            0xc0..=0xc3 | 0xc5..=0xc7 | 0xc9..=0xcb | 0xcd..=0xcf => return Some((big16(bytes, at + 7)?, big16(bytes, at + 5)?)),
            _ => at += 2 + big16(bytes, at + 2)? as usize,
        }
    }
    None
}

fn webp(bytes: &[u8]) -> Result<Option<(u32, u32)>, ContentFault> {
    let mut at = 12;
    while at + 8 <= bytes.len() {
        let length = little32(bytes, at + 4).unwrap_or(0) as usize;
        match &bytes[at..at + 4] {
            b"ANIM" => return Err(ContentFault::Unsupported),
            b"VP8 " => {
                if bytes.get(at + 11..at + 14) != Some(&[0x9d, 0x01, 0x2a]) {
                    return Ok(None);
                }
                return Ok(bytes.get(at + 14..at + 18).map(|size| (u32::from(u16::from_le_bytes([size[0], size[1]]) & 0x3fff), u32::from(u16::from_le_bytes([size[2], size[3]]) & 0x3fff))));
            }
            b"VP8L" => {
                if bytes.get(at + 8) != Some(&0x2f) {
                    return Ok(None);
                }
                return Ok(little32(bytes, at + 9).map(|packed| ((packed & 0x3fff) + 1, ((packed >> 14) & 0x3fff) + 1)));
            }
            _ => at = at.saturating_add(8 + length + (length & 1)),
        }
    }
    Ok(None)
}

/// 🔎️ The content decides the type, never the file name.
pub fn probe_content_image(bytes: &[u8]) -> Result<ContentImageSize, ContentFault> {
    let (media_type, size) = if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        (ContentMediaType::Png, png(bytes))
    } else if bytes.starts_with(&[0xff, 0xd8]) {
        (ContentMediaType::Jpeg, jpeg(bytes))
    } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        (ContentMediaType::Webp, webp(bytes)?)
    } else {
        return Err(ContentFault::Unsupported);
    };
    let (mut width, mut height) = size.filter(|(width, height)| *width > 0 && *height > 0).ok_or(ContentFault::Damaged)?;
    if matches!(encoded_orientation(bytes), Orientation::Rotate90 | Orientation::Rotate270 | Orientation::Rotate90FlipHorizontal | Orientation::Rotate270FlipHorizontal) {
        std::mem::swap(&mut width, &mut height);
    }
    let maximum = if media_type == ContentMediaType::Png && bytes.get(28) == Some(&1) { CONTENT_INTERLACED_MAXIMUM_PIXELS } else { CONTENT_IMAGE_MAXIMUM_PIXELS };
    if width > CONTENT_IMAGE_MAXIMUM_SIDE || height > CONTENT_IMAGE_MAXIMUM_SIDE || u64::from(width) * u64::from(height) > maximum {
        return Err(ContentFault::TooLarge);
    }
    Ok(ContentImageSize { media_type, width, height })
}
