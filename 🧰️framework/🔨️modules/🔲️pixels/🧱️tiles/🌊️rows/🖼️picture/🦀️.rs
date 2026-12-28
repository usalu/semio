//! 🖼️ Decodes a PNG or JPEG file into the tile tree of its upright picture: row by row where the format allows it, so a
//! large photo never exists decoded as a whole, and as one raster otherwise. The TypeScript twin is `🟦️.ts`.

use semio_framework_pixels_codecs::{encoded_orientation, JpegDecodeInput, JpegDecodeJob, Orientation, PngScanlineDecoder, PngScanlineStep};
use semio_framework_pixels_tiles::{RowEncodeJob, RowPreview, TileBlobs, TiledImageRef};
use semio_framework_value::RetainedAllocationEffect;

/// ⚖️ The most pixels of a picture decoded by rows.
pub const PICTURE_ROW_PIXELS: u64 = 67_108_864;
/// ⚖️ The most pixels of a picture that has to be decoded as a whole.
pub const PICTURE_WHOLE_PIXELS: u64 = 16_777_216;

/// 🐘️ Why a picture cannot be decoded by rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PictureWholeReason {
    ProgressiveJpeg,
    MultiScanJpeg,
    InterlacedPng,
}

impl PictureWholeReason {
    /// 🏷️ The name the fixtures use.
    pub const fn name(self) -> &'static str {
        match self {
            Self::ProgressiveJpeg => "progressive-jpeg",
            Self::MultiScanJpeg => "multi-scan-jpeg",
            Self::InterlacedPng => "interlaced-png",
        }
    }
}

/// 🔎️ What the header of a picture file states, as stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PictureLayout {
    pub media_type: &'static str,
    pub width: u32,
    pub height: u32,
    pub whole: Option<PictureWholeReason>,
}

fn word16(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from(u16::from_be_bytes(bytes.get(at..at + 2)?.try_into().ok()?)))
}

/// 🔎️ Reads type, stored extent and decoding form up to the first scan, without decoding; `None` for anything else.
pub fn picture_layout(bytes: &[u8]) -> Option<PictureLayout> {
    if bytes.len() >= 29 && bytes.starts_with(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR") {
        let word = |at: usize| Some(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
        let (width, height) = (word(16)?, word(20)?);
        let whole = (bytes[28] != 0).then_some(PictureWholeReason::InterlacedPng);
        return (width > 0 && height > 0).then_some(PictureLayout { media_type: "image/png", width, height, whole });
    }
    if !bytes.starts_with(&[0xff, 0xd8]) {
        return None;
    }
    let mut frame: Option<(u32, u32, u8, bool)> = None;
    let mut at = 2usize;
    while at + 4 <= bytes.len() && bytes[at] == 0xff {
        match bytes[at + 1] {
            0xff => at += 1,
            0x01 | 0xd0..=0xd8 => at += 2,
            0xd9 => return None,
            0xda => {
                let (width, height, components, progressive) = frame?;
                let scanned = *bytes.get(at + 4)?;
                let whole = if progressive { Some(PictureWholeReason::ProgressiveJpeg) } else { (scanned != components).then_some(PictureWholeReason::MultiScanJpeg) };
                return (width > 0 && height > 0).then_some(PictureLayout { media_type: "image/jpeg", width, height, whole });
            }
            marker => {
                if matches!(marker, 0xc0..=0xc3 | 0xc5..=0xc7 | 0xc9..=0xcb | 0xcd..=0xcf) {
                    frame = Some((word16(bytes, at + 7)?, word16(bytes, at + 5)?, *bytes.get(at + 9)?, marker & 3 == 2));
                }
                at += 2 + word16(bytes, at + 2)? as usize;
            }
        }
    }
    None
}

/// 🚫️ Why a decoding into tiles stops.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PictureTilesError {
    Unreadable,
    TooLarge,
    Unfunded,
    Decode(String),
}

fn refused(error: impl std::fmt::Debug) -> PictureTilesError {
    PictureTilesError::Decode(format!("{error:?}"))
}

/// 📊️ Decoded pixels and filed tiles so far.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PictureTilesProgress {
    pub pixels: u64,
    pub total_pixels: u64,
    pub tiles: usize,
    pub total_tiles: usize,
    pub done: bool,
}

enum Decoder {
    Png { job: Box<PngScanlineDecoder>, row: Option<Vec<u8>> },
    Jpeg(Box<JpegDecodeJob>),
}

/// 🌊️ A resumable decoding into tiles; cancel it by dropping it. [`Self::result`] appears only after the whole file was read.
pub struct PictureTilesJob {
    layout: PictureLayout,
    decoder: Decoder,
    tiles: RowEncodeJob,
    taken: usize,
    rows: u32,
    decoded: bool,
}

const fn exif_number(orientation: Orientation) -> u8 {
    match orientation {
        Orientation::NoTransforms => 1,
        Orientation::FlipHorizontal => 2,
        Orientation::Rotate180 => 3,
        Orientation::FlipVertical => 4,
        Orientation::Rotate90FlipHorizontal => 5,
        Orientation::Rotate90 => 6,
        Orientation::Rotate270FlipHorizontal => 7,
        Orientation::Rotate270 => 8,
    }
}

impl PictureTilesJob {
    /// 🆕️ Refuses from the header alone when the picture is over the limit of its decoding form.
    pub fn new(bytes: Vec<u8>, preview_side: u32) -> Result<Self, PictureTilesError> {
        let layout = picture_layout(&bytes).ok_or(PictureTilesError::Unreadable)?;
        let limit = if layout.whole.is_some() { PICTURE_WHOLE_PIXELS } else { PICTURE_ROW_PIXELS };
        if u64::from(layout.width) * u64::from(layout.height) > limit {
            return Err(PictureTilesError::TooLarge);
        }
        let tiles = RowEncodeJob::new(layout.width, layout.height, exif_number(encoded_orientation(&bytes)), preview_side).map_err(refused)?;
        let decoder = if layout.media_type == "image/png" {
            Decoder::Png { job: Box::new(PngScanlineDecoder::from_vec(bytes).map_err(refused)?), row: None }
        } else {
            let input = JpegDecodeInput { data: bytes, max_pixels: limit as usize, max_bytes: 67_108_864, max_segments: 65_536, max_working_bytes: 536_870_912 };
            let mut job = JpegDecodeJob::new(input).map_err(|(error, _)| refused(error))?;
            if layout.whole.is_none() {
                job.banded().map_err(refused)?;
            }
            Decoder::Jpeg(Box::new(job))
        };
        Ok(Self { layout, decoder, tiles, taken: 0, rows: 0, decoded: false })
    }

    pub fn layout(&self) -> PictureLayout {
        self.layout
    }

    /// 🏁️ The reference once the file was read and every tile is filed.
    pub fn result(&self) -> Option<TiledImageRef> {
        self.tiles.result().filter(|_| self.decoded)
    }

    pub fn progress(&self) -> PictureTilesProgress {
        let tiles = self.tiles.progress();
        PictureTilesProgress {
            pixels: u64::from(self.rows) * u64::from(self.layout.width),
            total_pixels: u64::from(self.layout.width) * u64::from(self.layout.height),
            tiles: tiles.completed,
            total_tiles: tiles.total,
            done: self.result().is_some(),
        }
    }

    /// 🔎️ The average of the rows filed so far.
    pub fn preview(&self) -> RowPreview {
        self.tiles.preview()
    }

    /// 👣️ Takes at most `units` steps: one decoder turn, one row or one tile each. The JPEG decoder is paid from `effect`.
    pub fn step(&mut self, effect: &mut RetainedAllocationEffect<'_>, blobs: &mut impl TileBlobs, units: usize) -> Result<PictureTilesProgress, PictureTilesError> {
        let stride = self.layout.width as usize * 4;
        for _ in 0..units {
            if self.result().is_some() {
                break;
            }
            let wants = self.tiles.wants_row();
            match &mut self.decoder {
                Decoder::Png { job, row } => {
                    if let Some(waiting) = row.as_ref().filter(|_| wants) {
                        self.tiles.accept(waiting).map_err(refused)?;
                        self.rows += 1;
                        *row = None;
                    } else if row.is_none() && !self.decoded {
                        match job.step(1024).map_err(refused)? {
                            PngScanlineStep::Pending => {}
                            PngScanlineStep::Row(next) => *row = Some(next),
                            PngScanlineStep::Done => self.decoded = true,
                        }
                    } else {
                        self.tiles.step(blobs, 1);
                    }
                }
                Decoder::Jpeg(job) => {
                    let whole = self.layout.whole.is_some();
                    let waiting: Option<&[u8]> = if !whole {
                        job.band().map(|(_, pixels)| pixels)
                    } else if self.decoded && self.rows < self.layout.height {
                        Some(job.result().map_err(refused)?.pixels.as_slice())
                    } else {
                        None
                    };
                    if let Some(pixels) = waiting {
                        if wants {
                            self.tiles.accept(&pixels[self.taken * stride..(self.taken + 1) * stride]).map_err(refused)?;
                            self.rows += 1;
                            self.taken += 1;
                            if !whole && self.taken * stride == pixels.len() {
                                self.taken = 0;
                                job.resume().map_err(refused)?;
                            }
                        } else {
                            self.tiles.step(blobs, 1);
                        }
                    } else if !self.decoded {
                        let (progress, receipt) = job.advance(effect).map_err(refused)?;
                        self.decoded = progress.done;
                        if !progress.done && receipt.copied_items == 0 && job.band().is_none() {
                            return Err(PictureTilesError::Unfunded);
                        }
                    } else {
                        self.tiles.step(blobs, 1);
                    }
                }
            }
        }
        Ok(self.progress())
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
