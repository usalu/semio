//! 🧭️ EXIF orientation parsing and application.
use crate::RasterImage;

/// 🧭️ The eight EXIF orientations (tag 0x0112): the transform that turns the stored pixels upright for display.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Orientation {
    #[default]
    NoTransforms,
    FlipHorizontal,
    Rotate180,
    FlipVertical,
    Rotate90FlipHorizontal,
    Rotate90,
    Rotate270FlipHorizontal,
    Rotate270,
}

impl Orientation {
    /// 🔢️ Maps the EXIF value `1..=8`; any other value names no orientation.
    pub fn from_exif(value: u16) -> Option<Self> {
        Some(match value {
            1 => Self::NoTransforms,
            2 => Self::FlipHorizontal,
            3 => Self::Rotate180,
            4 => Self::FlipVertical,
            5 => Self::Rotate90FlipHorizontal,
            6 => Self::Rotate90,
            7 => Self::Rotate270FlipHorizontal,
            8 => Self::Rotate270,
            _ => return None,
        })
    }

    /// 📐️ The matrix `[a, b, c, d, e, f]` that shows the stored picture upright inside the unit square, y down.
    pub fn unit_square(self) -> [f64; 6] {
        match self {
            Self::NoTransforms => [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
            Self::FlipHorizontal => [-1.0, 0.0, 0.0, 1.0, 1.0, 0.0],
            Self::Rotate180 => [-1.0, 0.0, 0.0, -1.0, 1.0, 1.0],
            Self::FlipVertical => [1.0, 0.0, 0.0, -1.0, 0.0, 1.0],
            Self::Rotate90FlipHorizontal => [0.0, 1.0, 1.0, 0.0, 0.0, 0.0],
            Self::Rotate90 => [0.0, 1.0, -1.0, 0.0, 1.0, 0.0],
            Self::Rotate270FlipHorizontal => [0.0, -1.0, -1.0, 0.0, 1.0, 1.0],
            Self::Rotate270 => [0.0, -1.0, 1.0, 0.0, 0.0, 1.0],
        }
    }
}

/// 🔎️ Reads the orientation entry of IFD0 in a raw TIFF/EXIF block (`II*\0` or `MM\0*` header); `None` when the block is
/// malformed or carries no orientation entry of format SHORT with count 1 and a value in `1..=8`.
pub fn tiff_orientation(block: &[u8]) -> Option<Orientation> {
    let little = match block.get(..4)? {
        [0x49, 0x49, 42, 0] => true,
        [0x4d, 0x4d, 0, 42] => false,
        _ => return None,
    };
    let short = |at: usize| -> Option<u16> {
        let bytes: [u8; 2] = block.get(at..at + 2)?.try_into().ok()?;
        Some(if little { u16::from_le_bytes(bytes) } else { u16::from_be_bytes(bytes) })
    };
    let long = |at: usize| -> Option<u32> {
        let bytes: [u8; 4] = block.get(at..at + 4)?.try_into().ok()?;
        Some(if little { u32::from_le_bytes(bytes) } else { u32::from_be_bytes(bytes) })
    };
    let directory = long(4)? as usize;
    let entries = short(directory)? as usize;
    (0..entries).find_map(|entry| {
        let at = directory.checked_add(2)?.checked_add(entry.checked_mul(12)?)?;
        (short(at)? == 0x0112 && short(at + 2)? == 3 && long(at + 4)? == 1).then(|| Orientation::from_exif(short(at + 8)?.min(255)))?
    })
}

/// ⏮️ The orientation an encoded JPEG (first `Exif` APP1 segment) or PNG (`eXIf` chunk) declares; `NoTransforms` for every
/// other format and for a missing, truncated or invalid declaration.
pub fn encoded_orientation(bytes: &[u8]) -> Orientation {
    let found = if bytes.starts_with(&[0xff, 0xd8]) {
        let mut at = 2usize;
        loop {
            while bytes.get(at) == Some(&0xff) && bytes.get(at + 1) == Some(&0xff) {
                at += 1;
            }
            let (Some(0xff), Some(&marker)) = (bytes.get(at), bytes.get(at + 1)) else { break None };
            if marker == 0xd9 || marker == 0xda {
                break None;
            }
            if marker == 0x01 || (0xd0..=0xd8).contains(&marker) {
                at += 2;
                continue;
            }
            let Some(length) = bytes.get(at + 2..at + 4).map(|pair| u16::from_be_bytes([pair[0], pair[1]]) as usize) else { break None };
            let Some(segment) = bytes.get(at + 4..at + 2 + length) else { break None };
            if marker == 0xe1 && segment.starts_with(b"Exif\0\0") {
                break tiff_orientation(&segment[6..]);
            }
            at += 2 + length;
        }
    } else if bytes.starts_with(&[0x89, b'P', b'N', b'G', 13, 10, 26, 10]) {
        let mut at = 8usize;
        loop {
            let Some(header) = bytes.get(at..at + 8) else { break None };
            let length = u32::from_be_bytes([header[0], header[1], header[2], header[3]]) as usize;
            let Some(end) = at.checked_add(8).and_then(|start| start.checked_add(length)) else { break None };
            if &header[4..8] == b"eXIf" {
                break bytes.get(at + 8..end).and_then(tiff_orientation);
            }
            if &header[4..8] == b"IEND" {
                break None;
            }
            at = end.saturating_add(4);
        }
    } else {
        None
    };
    found.unwrap_or_default()
}

/// 🔄️ Applies `orientation` to `image`, returning the upright pixels (width and height swap for the four quarter-turn cases).
pub fn apply_orientation(image: &RasterImage, orientation: Orientation) -> RasterImage {
    let (width, height) = (image.width as usize, image.height as usize);
    let (out_width, out_height) = match orientation {
        Orientation::Rotate90 | Orientation::Rotate270 | Orientation::Rotate90FlipHorizontal | Orientation::Rotate270FlipHorizontal => (height, width),
        _ => (width, height),
    };
    let mut out = RasterImage::new(out_width as u32, out_height as u32);
    for y in 0..out_height {
        for x in 0..out_width {
            let (source_x, source_y) = match orientation {
                Orientation::NoTransforms => (x, y),
                Orientation::FlipHorizontal => (width - 1 - x, y),
                Orientation::Rotate180 => (width - 1 - x, height - 1 - y),
                Orientation::FlipVertical => (x, height - 1 - y),
                Orientation::Rotate90 => (y, height - 1 - x),
                Orientation::Rotate270 => (width - 1 - y, x),
                Orientation::Rotate90FlipHorizontal => (y, x),
                Orientation::Rotate270FlipHorizontal => (width - 1 - y, out_width - 1 - x),
            };
            out.pixels[(y * out_width + x) * 4..][..4].copy_from_slice(&image.pixels[(source_y * width + source_x) * 4..][..4]);
        }
    }
    out
}
