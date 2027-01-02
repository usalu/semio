//! 🧭️ EXIF orientation parsing and application.
use crate::RasterImage;

/// 🧭️ The eight EXIF orientations (tag 0x0112): the transform that turns the stored pixels upright for display.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, semio_framework_value::RetireOwned)]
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
    pub(crate) fn upright_extent(self,width:usize,height:usize)->(usize,usize){
        match self {
            Self::Rotate90|Self::Rotate270|Self::Rotate90FlipHorizontal|Self::Rotate270FlipHorizontal=>(height,width),
            _=>(width,height),
        }
    }

    pub(crate) fn source_pixel(self,x:usize,y:usize,width:usize,height:usize)->(usize,usize){
        match self {
            Self::NoTransforms=>(x,y),
            Self::FlipHorizontal=>(width-1-x,y),
            Self::Rotate180=>(width-1-x,height-1-y),
            Self::FlipVertical=>(x,height-1-y),
            Self::Rotate90=>(y,height-1-x),
            Self::Rotate270=>(width-1-y,x),
            Self::Rotate90FlipHorizontal=>(y,x),
            Self::Rotate270FlipHorizontal=>(width-1-y,height-1-x),
        }
    }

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

#[derive(Clone, Copy, Debug, semio_framework_value::RetireOwned)]
enum OrientationRead {
    Signature,
    JpegMarker(usize),
    JpegLength { offset: usize, marker: u8 },
    JpegExif { start: usize, end: usize },
    PngChunk(usize),
    TiffHeader { start: usize, end: usize },
    TiffCount { offset: usize, end: usize, little: bool },
    TiffEntry { offset: usize, end: usize, little: bool, remaining: u16 },
    Done(Option<Orientation>),
}

/// 📖️ Reads one fixed header or directory entry at a time from an encoded PNG or JPEG.
#[derive(Clone, Copy, Debug, semio_framework_value::RetireOwned)]
pub struct EncodedOrientationCursor {
    state: OrientationRead,
}

impl Default for EncodedOrientationCursor {
    fn default() -> Self { Self { state: OrientationRead::Signature } }
}

fn short(bytes: &[u8], little: bool) -> u16 {
    let value = [bytes[0], bytes[1]];
    if little { u16::from_le_bytes(value) } else { u16::from_be_bytes(value) }
}

fn long(bytes: &[u8], little: bool) -> u32 {
    let value = [bytes[0], bytes[1], bytes[2], bytes[3]];
    if little { u32::from_le_bytes(value) } else { u32::from_be_bytes(value) }
}

impl EncodedOrientationCursor {
    /// 🧱️ Size of the cursor's largest fixed metadata record.
    pub const MAXIMUM_READ_BYTES: usize = 12;

    /// 🧾️ Reads a TIFF block already located and bounded by an owning container.
    pub fn from_tiff_range(start:usize,end:usize)->Self{
        let state=if start.checked_add(8).is_some_and(|header_end|header_end<=end){
            OrientationRead::TiffHeader{start,end}
        }else{OrientationRead::Done(None)};
        Self{state}
    }


    /// 📏️ Bounds each read to at most one TIFF entry. Offsets can skip large image payloads.
    pub fn next_read(&self) -> Option<(usize, usize)> {
        Some(match self.state {
            OrientationRead::Signature => (0, 8),
            OrientationRead::JpegMarker(offset) => (offset, 2),
            OrientationRead::JpegLength { offset, .. } => (offset, 2),
            OrientationRead::JpegExif { start, .. } => (start, 6),
            OrientationRead::PngChunk(offset) => (offset, 8),
            OrientationRead::TiffHeader { start, .. } => (start, 8),
            OrientationRead::TiffCount { offset, .. } => (offset, 2),
            OrientationRead::TiffEntry { offset, .. } => (offset, Self::MAXIMUM_READ_BYTES),
            OrientationRead::Done(_) => return None,
        })
    }

    /// ✅️ Returns the orientation when the cursor has stopped.
    pub fn result(&self) -> Option<Orientation> {
        match self.state { OrientationRead::Done(value) => Some(value.unwrap_or_default()), _ => None }
    }

    /// 🪜️ Consumes the current read. An absent, truncated or malformed read ends the search.
    pub fn supply(&mut self, bytes: &[u8], source_len: usize) {
        use OrientationRead::{Done, JpegExif, JpegLength, JpegMarker, PngChunk, Signature, TiffCount, TiffEntry, TiffHeader};
        let absent = Done(None);
        let Some((offset, count)) = self.next_read() else { return; };
        if bytes.len() != count || offset.checked_add(count).is_none_or(|end| end > source_len) {
            self.state = absent;
            return;
        }
        self.state = match self.state {
            Signature if bytes.starts_with(&[0xff, 0xd8]) => JpegMarker(2),
            Signature if bytes == b"\x89PNG\r\n\x1a\n" => PngChunk(8),
            JpegMarker(at) if bytes == [0xff, 0xff] => JpegMarker(at + 1),
            JpegMarker(at) if bytes[0] == 0xff => match bytes[1] {
                0xd9 | 0xda => absent,
                0x01 | 0xd0..=0xd8 => JpegMarker(at + 2),
                marker => JpegLength { offset: at + 2, marker },
            },
            JpegLength { offset, marker } => {
                let length = short(bytes, false) as usize;
                match offset.checked_add(length).filter(|end| length >= 2 && *end <= source_len) {
                    Some(end) if marker == 0xe1 && length >= 8 => JpegExif { start: offset + 2, end },
                    Some(end) => JpegMarker(end),
                    None => absent,
                }
            }
            JpegExif { start, end } if bytes == b"Exif\0\0" => TiffHeader { start: start + 6, end },
            JpegExif { end, .. } => JpegMarker(end),
            PngChunk(_) if &bytes[4..] == b"IEND" => absent,
            PngChunk(at) => {
                let start = at + 8;
                let end = start.checked_add(long(bytes, false) as usize).filter(|end| *end <= source_len);
                match end {
                    Some(end) if &bytes[4..] == b"eXIf" => TiffHeader { start, end },
                    Some(end) => end.checked_add(4).map_or(absent, PngChunk),
                    None => absent,
                }
            }
            TiffHeader { start, end } if start.checked_add(8).is_some_and(|bound|bound<=end) => {
                let little = match &bytes[..4] {
                    b"II*\0" => true,
                    b"MM\0*" => false,
                    _ => { self.state = absent; return; }
                };
                match start.checked_add(long(&bytes[4..], little) as usize).filter(|offset| *offset <= end.saturating_sub(2)) {
                    Some(offset) => TiffCount { offset, end, little },
                    None => absent,
                }
            }
            TiffCount { offset, end, little } => {
                let remaining = short(bytes, little);
                if remaining > 0 { TiffEntry { offset: offset + 2, end, little, remaining } } else { absent }
            }
            TiffEntry { offset, end, little, remaining } if offset.checked_add(12).is_some_and(|bound|bound<=end) => {
                let orientation = if short(bytes, little) == 0x0112 && short(&bytes[2..], little) == 3 && long(&bytes[4..], little) == 1 {
                    Orientation::from_exif(short(&bytes[8..], little))
                } else { None };
                match orientation {
                    Some(value) => Done(Some(value)),
                    None if remaining > 1 => TiffEntry { offset: offset + 12, end, little, remaining: remaining - 1 },
                    None => absent,
                }
            }
            _ => absent,
        };
    }

    fn read_contiguous(mut self, bytes: &[u8]) -> Option<Orientation> {
        while let Some((offset, count)) = self.next_read() {
            let input = offset.checked_add(count).and_then(|end| bytes.get(offset..end)).unwrap_or_default();
            self.supply(input, bytes.len());
        }
        match self.state { OrientationRead::Done(value) => value, _ => None }
    }
}

/// 🔎️ Reads the orientation entry of IFD0 in a TIFF/EXIF block, or returns no value for an absent declaration.
pub fn tiff_orientation(block: &[u8]) -> Option<Orientation> {
    EncodedOrientationCursor { state: OrientationRead::TiffHeader { start: 0, end: block.len() } }.read_contiguous(block)
}

/// ⏮️ Reads the first JPEG EXIF or PNG eXIf orientation, defaulting to upright when absent.
pub fn encoded_orientation(bytes: &[u8]) -> Orientation {
    EncodedOrientationCursor::default().read_contiguous(bytes).unwrap_or_default()
}

/// 🔄️ Applies `orientation` to `image`, returning the upright pixels (width and height swap for the four quarter-turn cases).
pub fn apply_orientation(image: &RasterImage, orientation: Orientation) -> RasterImage {
    let (width, height) = (image.width as usize, image.height as usize);
    let (out_width,out_height)=orientation.upright_extent(width,height);
    let mut out=RasterImage::new(out_width as u32,out_height as u32);
    for y in 0..out_height{
        for x in 0..out_width{
            let (source_x,source_y)=orientation.source_pixel(x,y,width,height);
            out.pixels[(y * out_width + x) * 4..][..4].copy_from_slice(&image.pixels[(source_y * width + source_x) * 4..][..4]);
        }
    }
    out
}
