//! 🖼️ An imported picture as a drawing names it: the original file by content and the upright extent. The producer side:
//! header probe, limits checked before any edit, and the blobs to store. The TypeScript twin is `🟦️.ts`.

use protocol::{blob_limit_refusal, BlobLimitRefusal, BlobLimits, BlobNotice, StoredReference, ByteTreeJob, BYTE_CHUNK_BYTES};
use semio_framework_pixels::picture_tiles::{picture_layout, PictureWholeReason, PICTURE_ROW_PIXELS, PICTURE_WHOLE_PIXELS};
use semio_framework_pixels::{encoded_orientation, tiff_orientation, Orientation};
use std::ops::Range;

/// 🗣️ The sentence for a file that is no readable PNG or JPEG picture.
pub const UNREADABLE_PICTURE: BlobNotice = BlobNotice { en: "This file is not a PNG or JPEG picture that can be read.", de: "Diese Datei ist kein lesbares PNG- oder JPEG-Bild." };
/// 🗣️ The sentence for a drawing that still stores pixels in its pictures.
pub const OLD_PICTURE_FORM: BlobNotice = BlobNotice {
    en: "This drawing stores pictures in an old form and cannot be opened. Import the pictures into a new drawing again.",
    de: "Diese Zeichnung speichert Bilder in einer alten Form und kann nicht geöffnet werden. Importieren Sie die Bilder erneut in eine neue Zeichnung.",
};

/// 🗣️ drawing.asset.progressive-too-large
const PROGRESSIVE_TOO_LARGE: BlobNotice = BlobNotice { en: "This progressive JPEG has more than 16.7 megapixels. A progressive picture has to be decoded as a whole; save it as a baseline JPEG or make it smaller.", de: "Dieses progressive JPEG hat mehr als 16,7 Megapixel. Ein progressives Bild muss als Ganzes dekodiert werden; speichern Sie es als Baseline-JPEG oder verkleinern Sie es." };
/// 🗣️ drawing.asset.multi-scan-too-large
const MULTI_SCAN_TOO_LARGE: BlobNotice = BlobNotice { en: "This JPEG has more than 16.7 megapixels and stores its colours in separate passes, so it has to be decoded as a whole. Save it again as an ordinary JPEG or make it smaller.", de: "Dieses JPEG hat mehr als 16,7 Megapixel und speichert seine Farben in getrennten Durchläufen, muss also als Ganzes dekodiert werden. Speichern Sie es neu als gewöhnliches JPEG oder verkleinern Sie es." };
/// 🗣️ drawing.asset.interlaced-too-large
const INTERLACED_TOO_LARGE: BlobNotice = BlobNotice { en: "This interlaced PNG has more than 16.7 megapixels. An interlaced picture has to be decoded as a whole; save it without interlacing or make it smaller.", de: "Dieses verschachtelte (Interlaced) PNG hat mehr als 16,7 Megapixel. Ein verschachteltes Bild muss als Ganzes dekodiert werden; speichern Sie es ohne Interlacing oder verkleinern Sie es." };
/// 🗣️ drawing.asset.too-large-to-decode
const TOO_LARGE_TO_DECODE: BlobNotice = BlobNotice { en: "This picture has more than 67 megapixels, which is more than can be shown. Make it smaller.", de: "Dieses Bild hat mehr als 67 Megapixel und ist damit zu groß zum Anzeigen. Verkleinern Sie es." };
/// 🗣️ drawing.asset.side-too-long
const SIDE_TOO_LONG: BlobNotice = BlobNotice { en: "This picture is wider or taller than 16384 pixels. Make it smaller.", de: "Dieses Bild ist breiter oder höher als 16384 Pixel. Verkleinern Sie es." };

/// 🏷️ The picture formats a drawing keeps as original files.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PictureMediaType {
    Png,
    Jpeg,
    Webp,
}

impl PictureMediaType {
    /// 🔤️ The persisted media type.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::Webp => "image/webp",
        }
    }
}

/// 🔎️ What the header of a picture file states; `width` and `height` are upright.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PictureHeader {
    pub media_type: PictureMediaType,
    pub stored_width: u32,
    pub stored_height: u32,
    pub width: u32,
    pub height: u32,
    pub orientation: Orientation,
}

/// 🚫️ Why a picture is not admitted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PictureRefusal {
    Unreadable,
    ProgressiveTooLarge,
    MultiScanTooLarge,
    InterlacedTooLarge,
    TooLargeToDecode,
    SideTooLong,
    Limit(BlobLimitRefusal),
}

impl PictureRefusal {
    /// 🏷️ The stable code.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Unreadable => "drawing.asset.unreadable-picture",
            Self::ProgressiveTooLarge => "drawing.asset.progressive-too-large",
            Self::MultiScanTooLarge => "drawing.asset.multi-scan-too-large",
            Self::InterlacedTooLarge => "drawing.asset.interlaced-too-large",
            Self::TooLargeToDecode => "drawing.asset.too-large-to-decode",
            Self::SideTooLong => "drawing.asset.side-too-long",
            Self::Limit(refusal) => refusal.code(),
        }
    }

    /// 🗣️ The sentence a person reads.
    pub const fn notice(self) -> BlobNotice {
        match self {
            Self::Unreadable => UNREADABLE_PICTURE,
            Self::ProgressiveTooLarge => PROGRESSIVE_TOO_LARGE,
            Self::MultiScanTooLarge => MULTI_SCAN_TOO_LARGE,
            Self::InterlacedTooLarge => INTERLACED_TOO_LARGE,
            Self::TooLargeToDecode => TOO_LARGE_TO_DECODE,
            Self::SideTooLong => SIDE_TOO_LONG,
            Self::Limit(refusal) => refusal.notice(),
        }
    }
}

/// ✅️ An admitted picture: the record fields, then every blob to store, chunks before the root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdmittedPicture {
    pub width: u32,
    pub height: u32,
    pub root: String,
    pub byte_size: u64,
    pub media_type: PictureMediaType,
    pub chunks: Vec<([u8; 32], Range<usize>)>,
    pub root_address: [u8; 32],
    pub root_bytes: Vec<u8>,
}

fn webp_header(bytes: &[u8]) -> Option<(u32, u32, Orientation)> {
    if bytes.get(..4)? != b"RIFF" || bytes.get(8..12)? != b"WEBP" { return None; }
    let end = (u32::from_le_bytes(bytes.get(4..8)?.try_into().ok()?) as usize).checked_add(8)?;
    if end > bytes.len() || end < 20 { return None; }
    let (mut width, mut height, mut orientation, mut at) = (0, 0, Orientation::NoTransforms, 12usize);
    for _ in 0..4096 {
        if at == end { break; }
        let kind = bytes.get(at..at.checked_add(4)?)?;
        let size = u32::from_le_bytes(bytes.get(at+4..at+8)?.try_into().ok()?) as usize;
        let start = at.checked_add(8)?;
        let stop = start.checked_add(size)?;
        let next = stop.checked_add(size % 2)?;
        if next > end { return None; }
        let data = bytes.get(start..stop)?;
        if kind == b"ANIM" || kind == b"ANMF" || (kind == b"VP8X" && (size < 10 || data[0] & 2 != 0)) { return None; }
        if kind == b"VP8L" && size >= 5 && data[0] == 47 { let n = u32::from_le_bytes(data[1..5].try_into().ok()?); width = (n & 0x3fff) + 1; height = ((n >> 14) & 0x3fff) + 1; }
        if kind == b"VP8 " && size >= 10 && data[3..6] == [0x9d,1,0x2a] { width = u16::from_le_bytes(data[6..8].try_into().ok()?) as u32 & 0x3fff; height = u16::from_le_bytes(data[8..10].try_into().ok()?) as u32 & 0x3fff; }
        if kind == b"EXIF" { orientation = tiff_orientation(data.strip_prefix(b"Exif\0\0").unwrap_or(data)).unwrap_or_default(); }
        at = next;
    }
    (at == end && width > 0 && height > 0).then_some((width, height, orientation))
}

/// 🔎️ Reads type and extent from the header alone, without decoding; `None` for anything else.
pub fn probe_picture(bytes: &[u8]) -> Option<PictureHeader> {
    if let Some((stored_width, stored_height, orientation)) = webp_header(bytes) {
        let (width, height) = match orientation { Orientation::Rotate90 | Orientation::Rotate270 | Orientation::Rotate90FlipHorizontal | Orientation::Rotate270FlipHorizontal => (stored_height, stored_width), _ => (stored_width, stored_height) };
        return Some(PictureHeader { media_type: PictureMediaType::Webp, stored_width, stored_height, width, height, orientation });
    }
    let layout = picture_layout(bytes)?;
    let media_type = if layout.media_type == PictureMediaType::Png.name() { PictureMediaType::Png } else { PictureMediaType::Jpeg };
    let (stored_width, stored_height) = (layout.width, layout.height);
    let orientation = encoded_orientation(bytes);
    let (width, height) = match orientation {
        Orientation::Rotate90 | Orientation::Rotate270 | Orientation::Rotate90FlipHorizontal | Orientation::Rotate270FlipHorizontal => (stored_height, stored_width),
        _ => (stored_width, stored_height),
    };
    Some(PictureHeader { media_type, stored_width, stored_height, width, height, orientation })
}

/// ⚖️ The bytes a stored picture file takes: the file and its root blob.
pub const fn picture_charge(byte_size: u64) -> u64 {
    byte_size + 13 + 32 * byte_size.div_ceil(BYTE_CHUNK_BYTES as u64)
}

/// 📦️ Admits one picture file, whose private metadata is already removed, one chunk per step. Nothing is written before
/// [`PictureAdmissionJob::finish`] accepts it, so a refusal or a dropped job leaves neither blobs nor an edit.
pub struct PictureAdmissionJob<'a> {
    bytes: &'a [u8],
    limits: BlobLimits,
    header: PictureHeader,
    tree: ByteTreeJob,
    chunks: Vec<([u8; 32], Range<usize>)>,
    at: usize,
}

impl<'a> PictureAdmissionJob<'a> {
    /// 🆕️ Refuses from size and header alone, before any hashing.
    pub fn new(bytes: &'a [u8], limits: BlobLimits) -> Result<Self, PictureRefusal> {
        if bytes.len() as u64 > limits.blob_bytes {
            return Err(PictureRefusal::Limit(BlobLimitRefusal::BlobTooLarge));
        }
        let header = probe_picture(bytes).filter(|header| header.media_type != PictureMediaType::Webp).ok_or(PictureRefusal::Unreadable)?;
        let pixels = u64::from(header.width) * u64::from(header.height);
        if pixels > limits.picture_pixels {
            return Err(PictureRefusal::Limit(BlobLimitRefusal::PictureTooLarge));
        }
        if let Some(whole) = picture_layout(bytes).and_then(|layout| layout.whole).filter(|_| pixels > PICTURE_WHOLE_PIXELS) {
            return Err(match whole {
                PictureWholeReason::ProgressiveJpeg => PictureRefusal::ProgressiveTooLarge,
                PictureWholeReason::MultiScanJpeg => PictureRefusal::MultiScanTooLarge,
                PictureWholeReason::InterlacedPng => PictureRefusal::InterlacedTooLarge,
            });
        }
        if pixels > PICTURE_ROW_PIXELS {
            return Err(PictureRefusal::TooLargeToDecode);
        }
        if header.width.max(header.height) > 16_384 {
            return Err(PictureRefusal::SideTooLong);
        }
        let tree = ByteTreeJob::new(bytes.len() as u64).map_err(|_| PictureRefusal::Limit(BlobLimitRefusal::BlobTooLarge))?;
        Ok(Self { bytes, limits, header, tree, chunks: Vec::new(), at: 0 })
    }

    /// 📊️ Bytes addressed so far, of all.
    pub fn progress(&self) -> (usize, usize) {
        (self.at, self.bytes.len())
    }

    /// ➕️ Addresses the next chunk; answers whether more remain.
    pub fn advance(&mut self) -> bool {
        let Some(length) = self.tree.next_length() else { return false };
        let range = self.at..self.at + length;
        let Ok(address) = self.tree.push(&self.bytes[range.clone()]) else { return false };
        self.at = range.end;
        self.chunks.push((address, range));
        self.tree.next_length().is_some()
    }

    /// 🏁️ Checks the document and upload limits against what is already held, then answers what to store and name.
    pub fn finish(mut self, held: &[(StoredReference, u64)], unconfirmed_bytes: u64) -> Result<AdmittedPicture, PictureRefusal> {
        while self.advance() {}
        let (reference, root_bytes) = self.tree.finish().map_err(|_| PictureRefusal::Unreadable)?;
        if let Some(refusal) = blob_limit_refusal(self.limits, held, unconfirmed_bytes, &[(StoredReference::Bytes(reference), picture_charge(reference.byte_size))]) {
            return Err(PictureRefusal::Limit(refusal));
        }
        let PictureHeader { media_type, width, height, .. } = self.header;
        Ok(AdmittedPicture { width, height, root: reference.root_hex(), byte_size: reference.byte_size, media_type, chunks: self.chunks, root_address: reference.root, root_bytes })
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
