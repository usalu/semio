//! 🖼️ A stored picture is its original file: header facts, content keys, data URIs and one granted decode to upright pixels, cached per process; twin of `🟦️.ts`.

use crate::{DrawingImageAsset, DrawingImageSource};
use semio_framework_deflate::checksum::{adler32_update, crc32_update};
use semio_framework_pixels::{encoded_orientation, CleanImage, MetadataRemovalJob, jpeg_decoding::{JpegDecodeError, JpegDecodeInput, JpegDecodeJob}, png_decoding::{PngDecodeError, PngDecodeInput, PngDecodeJob}, Orientation, PagedRaster, RasterImage};
use semio_framework_value::{retained_clone::{RetainedCloneGrant, RetainedCloneProgress}, RetainedAllocationEffect};
use std::sync::{Arc, Mutex, Weak};

/// 📏️ Most pixels one stored picture may have.
pub const PICTURE_PIXEL_LIMIT: u64 = 50_331_648;
/// 📐️ Longest side the decoders take.
pub const PICTURE_SIDE_LIMIT: u32 = 16_384;
/// ⚖️ Most bytes one stored picture file may have; its base64 stays inside the 64 MiB of one edit.
pub const PICTURE_FILE_LIMIT: usize = 26_214_400;
/// 🧠️ Decoded pixels the process keeps before the least recently used ones go.
const CACHE_BYTES: usize = 100_663_296;

/// 🚫️ Why a picture is not admitted or cannot be shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PictureFault {
    Unreadable,
    Variant,
    TooManyPixels,
    FileTooLarge,
    Memory,
}

impl PictureFault {
    /// 🏷️ The fault code a notice table translates.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Unreadable => "drawing.import.image-unreadable",
            Self::Variant => "drawing.import.image-variant",
            Self::TooManyPixels => "drawing.import.image-pixel-limit",
            Self::FileTooLarge => "drawing.import.image-file-limit",
            Self::Memory => "drawing.picture.memory",
        }
    }
}

/// 🔎️ What the header of a picture file states; `width` and `height` are upright.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PictureInfo {
    pub media_type: &'static str,
    pub width: u32,
    pub height: u32,
    pub orientation: Orientation,
}

fn transposed(orientation: Orientation) -> bool {
    matches!(orientation, Orientation::Rotate90 | Orientation::Rotate270 | Orientation::Rotate90FlipHorizontal | Orientation::Rotate270FlipHorizontal)
}

fn png_extent(bytes: &[u8]) -> Option<(u32, u32)> {
    let word = |at: usize| Some(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
    (bytes.get(12..16)? == b"IHDR").then_some(())?;
    Some((word(16)?, word(20)?))
}

fn jpeg_frame(bytes: &[u8]) -> Result<(u32, u32), PictureFault> {
    let mut at = 2;
    loop {
        while bytes.get(at) == Some(&0xff) && bytes.get(at + 1) == Some(&0xff) {
            at += 1;
        }
        let (Some(0xff), Some(&marker)) = (bytes.get(at), bytes.get(at + 1)) else { return Err(PictureFault::Unreadable) };
        if marker == 0x01 || (0xd0..=0xd8).contains(&marker) {
            at += 2;
            continue;
        }
        let pair = |from: usize| bytes.get(from..from + 2).map(|pair| u32::from(u16::from_be_bytes([pair[0], pair[1]]))).ok_or(PictureFault::Unreadable);
        if (0xc0..=0xcf).contains(&marker) && !matches!(marker, 0xc4 | 0xc8 | 0xcc) {
            if marker > 0xc2 || bytes.get(at + 4) != Some(&8) || !matches!(bytes.get(at + 9), Some(1 | 3)) {
                return Err(PictureFault::Variant);
            }
            return Ok((pair(at + 7)?, pair(at + 5)?));
        }
        if marker == 0xd9 || marker == 0xda {
            return Err(PictureFault::Unreadable);
        }
        at += 2 + pair(at + 2)? as usize;
    }
}

/// 🔎️ Reads type, extent and orientation from the header alone, and refuses what the pixel job could not decode.
pub fn probe(bytes: &[u8]) -> Result<PictureInfo, PictureFault> {
    if bytes.len() > PICTURE_FILE_LIMIT {
        return Err(PictureFault::FileTooLarge);
    }
    let (media_type, (width, height)) = if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        ("image/png", png_extent(bytes).ok_or(PictureFault::Unreadable)?)
    } else if bytes.starts_with(&[0xff, 0xd8]) {
        ("image/jpeg", jpeg_frame(bytes)?)
    } else {
        return Err(PictureFault::Unreadable);
    };
    let pixels = u64::from(width) * u64::from(height);
    if pixels == 0 {
        return Err(PictureFault::Unreadable);
    }
    if pixels > PICTURE_PIXEL_LIMIT || width.max(height) > PICTURE_SIDE_LIMIT {
        return Err(PictureFault::TooManyPixels);
    }
    let orientation = encoded_orientation(bytes);
    let (width, height) = if transposed(orientation) { (height, width) } else { (width, height) };
    Ok(PictureInfo { media_type, width, height, orientation })
}

/// 🔍️ Reads the source header directly from an admitted image without copying its file.
pub fn probe_asset(asset: &DrawingImageAsset) -> Result<PictureInfo, PictureFault> {
    probe(data(asset))
}

fn data(asset: &DrawingImageAsset) -> &[u8] {
    let DrawingImageSource::Inline { data, .. } = &asset.source;
    data
}

/// 🌐️ The original file as a data URI, without re-encoding.
pub fn data_uri(asset: &DrawingImageAsset) -> String {
    format!("data:{};base64,{}", asset.media_type.to_string_owner(), base64_codec::base64_standard_encode(data(asset)))
}

/// 🖼️ Encodes a bounded preview from borrowed straight RGBA samples.
pub fn pattern_preview_png_from_samples(width: u32, height: u32, sample: impl Fn(usize) -> [u8; 4]) -> Option<Vec<u8>> {
    let (width, height, pixels) = crate::thumbnail::thumbnail(width, height, crate::thumbnail::THUMBNAIL_EDGE, sample)?;
    semio_framework_pixels::encode_png(&RasterImage { width, height, pixels }).ok()
}

/// 🧾️ The stored hash of a picture file, computed once when it is admitted.
pub fn content_hash(bytes: &[u8]) -> String {
    let mut hash = semio_framework_hash::Sha256::new();
    hash.update(bytes);
    hash.finalize().iter().map(|byte| format!("{byte:02x}")).collect()
}

/// 🔎️ Checks one immutable original in bounded turns before using its claimed content key.
#[derive(Default)]
pub struct AssetIntegrityCursor {
    source: Option<(usize, usize, usize)>,
    hash: semio_framework_hash::Sha256,
    read: usize,
    result: Option<bool>,
    digest: [u8; 32],
}

/// 🪪️ A content identity verified against the actual immutable asset bytes.
pub struct VerifiedPicture<'a> {
    asset: &'a DrawingImageAsset,
    digest: [u8; 32],
}

impl<'a> VerifiedPicture<'a> {
    /// 📄️ The exact original whose identity was checked.
    pub fn asset(&self) -> &'a DrawingImageAsset { self.asset }

    /// 🔑️ The content key computed from the verified original.
    pub fn digest(&self) -> [u8; 32] { self.digest }
}

impl AssetIntegrityCursor {
    /// 📏️ The maximum number of source bytes inspected by one step.
    pub const STEP_BYTES: usize = 256;

    fn source(asset: &DrawingImageAsset) -> (usize, usize, usize) {
        let bytes = asset.bytes();
        (asset as *const DrawingImageAsset as usize, bytes.as_ptr() as usize, bytes.len())
    }

    /// 🪪️ Borrows the verified original from the same captured source.
    pub fn verified<'a>(&self, asset: &'a DrawingImageAsset) -> Option<VerifiedPicture<'a>> {
        (self.result == Some(true) && self.source == Some(Self::source(asset)))
            .then_some(VerifiedPicture { asset, digest: self.digest })
    }

    /// 📄️ Reads the asset-owned bytes from the same immutable owner until a verdict is ready.
    pub fn step(&mut self, asset: &DrawingImageAsset) -> Option<bool> {
        let bytes = asset.bytes();
        let source = Self::source(asset);
        if *self.source.get_or_insert(source) != source {
            self.result = Some(false);
        }
        if self.result.is_some() {
            return self.result;
        }
        if bytes.is_empty() || asset.hash().len() != 64 {
            self.result = Some(false);
            return self.result;
        }
        let end = (self.read + Self::STEP_BYTES).min(bytes.len());
        self.hash.update(&bytes[self.read..end]);
        self.read = end;
        if end == bytes.len() {
            self.digest = std::mem::take(&mut self.hash).finalize();
            let mut hex = [0; 64];
            let digits = b"0123456789abcdef";
            for (at, byte) in self.digest.into_iter().enumerate() {
                hex[at * 2] = digits[(byte >> 4) as usize];
                hex[at * 2 + 1] = digits[(byte & 15) as usize];
            }
            self.result = Some(asset.hash().eq_str(std::str::from_utf8(&hex).expect("hexadecimal ASCII")));
        }
        self.result
    }
}

/// 🔑️ The content key of one stored picture, parsed from the stored hash; nothing is hashed.
pub fn key(asset: &DrawingImageAsset) -> [u8; 32] {
    let DrawingImageSource::Inline { hash, .. } = &asset.source;
    let text = hash.to_string_owner();
    std::array::from_fn(|at| text.get(at * 2..at * 2 + 2).and_then(|pair| u8::from_str_radix(pair, 16).ok()).unwrap_or(0))
}

static ORIGINALS: Mutex<Vec<([u8; 32], Weak<Vec<u8>>)>> = Mutex::new(Vec::new());

/// 📄️ The original file as one shared copy per content in this process: whoever holds it shares the handle, never the bytes.
pub fn original(picture: &VerifiedPicture<'_>) -> Arc<Vec<u8>> {
    let asset = picture.asset();
    let key = picture.digest;
    let Ok(mut held) = ORIGINALS.lock() else { return Arc::new(data(asset).to_vec()) };
    held.retain(|(_, bytes)| bytes.strong_count() > 0);
    if let Some(bytes) = held.iter().find(|(known, _)| *known == key).and_then(|(_, bytes)| bytes.upgrade()) {
        return bytes;
    }
    let bytes = Arc::new(data(asset).to_vec());
    held.push((key, Arc::downgrade(&bytes)));
    bytes
}

/// 🧱️ One decoded picture in the form its reader took it: flat pixels, or the pages a scene plan shares.
enum Decoded { Flat(Arc<RasterImage>), Pages(Arc<PagedRaster>) }
impl Decoded {
    fn bytes(&self) -> usize {
        match self { Self::Flat(image) => image.pixels.len(), Self::Pages(raster) => raster.samples.len().saturating_mul(4) }
    }
}
type Cached = ([u8; 32], Option<u32>, Decoded);
static CACHE: Mutex<Vec<Cached>> = Mutex::new(Vec::new());

/// 🗃️ The pixels already decoded for this content and longest side, now the most recently used.
pub fn cached(key: &[u8; 32], longest_side: Option<u32>) -> Option<Arc<RasterImage>> {
    let mut entries = CACHE.lock().ok()?;
    let at = entries.iter().position(|(held, side, entry)| held == key && *side == longest_side && matches!(entry, Decoded::Flat(_)))?;
    let entry = entries.remove(at);
    let image = match &entry.2 { Decoded::Flat(image) => Some(Arc::clone(image)), Decoded::Pages(_) => None };
    entries.push(entry);
    image
}

/// 🗂️ The pages a scene already holds for this content and longest side, now the most recently used.
pub fn cached_pages(picture: &VerifiedPicture<'_>, longest_side: Option<u32>) -> Option<Arc<PagedRaster>> {
    let mut entries = CACHE.lock().ok()?;
    let at = entries.iter().position(|(held, side, entry)| *held == picture.digest && *side == longest_side && matches!(entry, Decoded::Pages(_)))?;
    let entry = entries.remove(at);
    let raster = match &entry.2 { Decoded::Pages(raster) => Some(Arc::clone(raster)), Decoded::Flat(_) => None };
    entries.push(entry);
    raster
}

fn keep(key: [u8; 32], longest_side: Option<u32>, image: RasterImage) -> Arc<RasterImage> {
    let image = Arc::new(image);
    place(key, longest_side, Decoded::Flat(Arc::clone(&image)));
    image
}

/// 📥️ Keeps the pages a scene built in place of the flat pixels of the same content and longest side.
pub fn keep_pages(picture: &VerifiedPicture<'_>, longest_side: Option<u32>, raster: &Arc<PagedRaster>) {
    place(picture.digest, longest_side, Decoded::Pages(Arc::clone(raster)));
}

fn place(key: [u8; 32], longest_side: Option<u32>, decoded: Decoded) {
    let Ok(mut entries) = CACHE.lock() else { return };
    place_in(&mut entries, key, longest_side, decoded, CACHE_BYTES);
}

fn place_in(entries: &mut Vec<Cached>, key: [u8; 32], longest_side: Option<u32>, decoded: Decoded, limit: usize) {
    if decoded.bytes() > limit { return; }
    entries.retain(|(held, side, _)| *held != key || *side != longest_side);
    entries.push((key, longest_side, decoded));
    while entries.iter().fold(0_usize, |total, entry| total.saturating_add(entry.2.bytes())) > limit {
        entries.remove(0);
    }
}

/// 📊️ Upright pixels produced so far.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PixelsProgress {
    pub completed: usize,
    pub total: usize,
    pub done: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Target {
    width: u32,
    height: u32,
}

/// 📐️ The upright extent whose longest side is at most `longest_side`; a smaller picture keeps its own.
fn target(width: u32, height: u32, longest_side: Option<u32>) -> Target {
    let longest = width.max(height);
    let Some(limit) = longest_side.filter(|limit| *limit < longest) else { return Target { width, height } };
    let side = |length: u32| (u64::from(length) * u64::from(limit) / u64::from(longest)).max(1) as u32;
    Target { width: side(width), height: side(height) }
}

/// 📍️ The stored pixel shown at the upright pixel `(x, y)` of a stored `width` by `height` picture.
fn stored(orientation: Orientation, width: usize, height: usize, x: usize, y: usize) -> usize {
    let (mirrored, flipped) = match orientation {
        Orientation::NoTransforms | Orientation::Rotate90FlipHorizontal => (false, false),
        Orientation::FlipHorizontal | Orientation::Rotate270 => (true, false),
        Orientation::Rotate180 | Orientation::Rotate270FlipHorizontal => (true, true),
        Orientation::FlipVertical | Orientation::Rotate90 => (false, true),
    };
    let (mut column, mut row) = if transposed(orientation) { (y, x) } else { (x, y) };
    if mirrored {
        column = width - 1 - column;
    }
    if flipped {
        row = height - 1 - row;
    }
    row * width + column
}

#[derive(semio_framework_value::RetireOwned)]
enum Decoder {
    Jpeg(JpegDecodeJob),
    Png(PngDecodeJob),
}

/// 🧵️ Decodes one stored picture to upright straight RGBA, one decoder unit or output pixel at a time, and caches it.
/// A JPEG asked for a smaller side is reduced while it is decoded.
#[derive(semio_framework_value::RetireOwned)]
pub struct AssetPixelsJob {
    key: [u8; 32],
    longest_side: Option<u32>,
    decoder: Decoder,
    exif: u16,
    image: Option<RasterImage>,
    output: Option<RasterImage>,
    result: Option<semio_framework_pixels::retirement::RasterLease>,
    at: usize,
    phase: u8,
    cancelled: bool,
}

fn unreadable<E>(_: E) -> PictureFault {
    PictureFault::Unreadable
}

fn png_fault(error: PngDecodeError) -> PictureFault {
    match error {
        PngDecodeError::AllocationFailed => PictureFault::Memory,
        _ => PictureFault::Unreadable,
    }
}

fn jpeg_fault(error: JpegDecodeError) -> PictureFault {
    match error {
        JpegDecodeError::Unsupported(_) => PictureFault::Variant,
        _ => PictureFault::Unreadable,
    }
}

impl AssetPixelsJob {
    pub fn new(asset: &DrawingImageAsset, longest_side: Option<u32>) -> Result<Self, PictureFault> {
        let bytes = data(asset);
        let info = probe(bytes)?;
        let decoder = if info.media_type == "image/jpeg" {
            let mut job = JpegDecodeJob::new(JpegDecodeInput { data: bytes.to_vec(), max_pixels: PICTURE_PIXEL_LIMIT as usize, max_bytes: PICTURE_FILE_LIMIT, max_segments: 65_536, max_working_bytes: 536_870_912 }).map_err(|(error, _)| jpeg_fault(error))?;
            let longest = info.width.max(info.height);
            let denominator = longest_side.map_or(1, |side| [8, 4, 2].into_iter().find(|denominator| longest / denominator >= side).unwrap_or(1));
            job.reduce(denominator as usize).map_err(jpeg_fault)?;
            Decoder::Jpeg(job)
        } else {
            Decoder::Png(PngDecodeJob::new(PngDecodeInput { data: bytes.to_vec(), max_pixels: PICTURE_PIXEL_LIMIT as usize, max_bytes: PICTURE_FILE_LIMIT, max_chunks: 65_536 }).map_err(unreadable)?)
        };
        let exif = 1 + [Orientation::NoTransforms, Orientation::FlipHorizontal, Orientation::Rotate180, Orientation::FlipVertical, Orientation::Rotate90FlipHorizontal, Orientation::Rotate90, Orientation::Rotate270FlipHorizontal, Orientation::Rotate270].iter().position(|known| *known == info.orientation).unwrap_or(0) as u16;
        Ok(Self { key: key(asset), longest_side, decoder, exif, image: None, output: None, result: None, at: 0, phase: 0, cancelled: false })
    }

    fn orientation(&self) -> Orientation {
        Orientation::from_exif(self.exif).unwrap_or_default()
    }

    fn extent(&self) -> Option<Target> {
        let image = self.image.as_ref()?;
        let (width, height) = if transposed(self.orientation()) { (image.height, image.width) } else { (image.width, image.height) };
        Some(target(width, height, self.longest_side))
    }

    pub fn next_copy_byte_demand(&self) -> Result<usize, PictureFault> {
        match (self.phase, &self.decoder) {
            (0, Decoder::Jpeg(job)) => Ok(job.next_copy_byte_demand()),
            (0, Decoder::Png(job)) => job.next_copy_byte_demand().map_err(png_fault),
            (1 | 2, _) => Ok(2 * size_of::<RasterImage>()),
            (3, _) => Ok(4 + 2 * size_of::<usize>()),
            _ => Ok(0),
        }
    }

    pub fn next_capacity_byte_demand(&self) -> Result<usize, PictureFault> {
        match (self.phase, &self.decoder) {
            (0, Decoder::Jpeg(job)) => Ok(job.next_capacity_byte_demand()),
            (0, Decoder::Png(job)) => job.next_capacity_byte_demand().map_err(png_fault),
            (2, _) => Ok(self.extent().map_or(0, |target| target.width as usize * target.height as usize * 4)),
            _ => Ok(0),
        }
    }

    pub fn next_depth_demand(&self) -> Result<usize, PictureFault> {
        match (self.phase, &self.decoder) {
            (0, Decoder::Jpeg(job)) => Ok(job.next_depth_demand()),
            (0, Decoder::Png(job)) => job.next_depth_demand().map_err(png_fault),
            _ => Ok(1),
        }
    }

    fn step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, PictureFault> {
        let grant = effect.grant();
        let one = RetainedCloneProgress { copied_items: 1, copied_bytes: 4 + 2 * size_of::<usize>(), ..Default::default() };
        match self.phase {
            0 => {
                let (done, receipt) = match &mut self.decoder {
                    Decoder::Jpeg(job) => job.advance(effect).map(|(progress, receipt)| (progress.done, receipt)).map_err(jpeg_fault)?,
                    Decoder::Png(job) => job.advance(effect).map(|(progress, receipt)| (progress.done, receipt)).map_err(png_fault)?,
                };
                if done {
                    self.phase = 1;
                }
                Ok(receipt)
            }
            1 => {
                let taken = match &mut self.decoder {
                    Decoder::Jpeg(job) => job.take_result(effect).map_err(jpeg_fault)?,
                    Decoder::Png(job) => job.take_result(grant).map_err(png_fault)?,
                };
                let Some((image, receipt)) = taken else { return Ok(Default::default()) };
                self.image = Some(image);
                self.phase = 2;
                Ok(receipt)
            }
            2 => {
                let target = self.extent().ok_or(PictureFault::Unreadable)?;
                let length = target.width as usize * target.height as usize * 4;
                let mut pixels = Vec::new();
                pixels.try_reserve_exact(length).map_err(|_| PictureFault::Memory)?;
                pixels.resize(length, 0);
                let output = RasterImage { width: target.width, height: target.height, pixels };
                let retained_capacity_bytes = output.pixels.capacity();
                self.output = Some(output);
                self.phase = 3;
                Ok(RetainedCloneProgress { retained_capacity_bytes, ..one })
            }
            3 => {
                let orientation = self.orientation();
                let (image, output) = (self.image.as_ref().ok_or(PictureFault::Unreadable)?, self.output.as_mut().ok_or(PictureFault::Unreadable)?);
                let (width, height) = (image.width as usize, image.height as usize);
                let (upright_width, upright_height) = if transposed(orientation) { (height, width) } else { (width, height) };
                let (out_width, out_height) = (output.width as usize, output.height as usize);
                let (column, row) = (self.at % out_width, self.at / out_width);
                let (mut sum, mut count) = ([0_u64; 4], 0_u64);
                for y in row * upright_height / out_height..(row + 1) * upright_height / out_height {
                    for x in column * upright_width / out_width..(column + 1) * upright_width / out_width {
                        let pixel = &image.pixels[stored(orientation, width, height, x, y) * 4..][..4];
                        let alpha = u64::from(pixel[3]);
                        for channel in 0..3 {
                            sum[channel] += u64::from(pixel[channel]) * alpha;
                        }
                        sum[3] += alpha;
                        count += 1;
                    }
                }
                let mean: [u8; 4] = if count == 1 {
                    image.pixels[stored(orientation, width, height, column * upright_width / out_width, row * upright_height / out_height) * 4..][..4].try_into().map_err(|_| PictureFault::Unreadable)?
                } else {
                    let colour = |channel: usize| if sum[3] == 0 { 0 } else { ((sum[channel] + sum[3] / 2) / sum[3]) as u8 };
                    [colour(0), colour(1), colour(2), ((sum[3] + count / 2) / count) as u8]
                };
                output.pixels[self.at * 4..][..4].copy_from_slice(&mean);
                self.at += 1;
                if self.at == out_width * out_height {
                    self.result = Some(semio_framework_pixels::retirement::RasterLease(keep(self.key, self.longest_side, self.output.take().ok_or(PictureFault::Unreadable)?)));
                    self.phase = 4;
                }
                Ok(one)
            }
            _ => Ok(Default::default()),
        }
    }

    fn progress(&self) -> PixelsProgress {
        let total = self.extent().map_or(0, |target| target.width as usize * target.height as usize);
        PixelsProgress { completed: self.at, total, done: self.phase == 4 }
    }

    /// 👣️ Runs as many units as the grant of this effect admits.
    pub fn advance(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<(PixelsProgress, RetainedCloneProgress), PictureFault> {
        let grant = effect.grant();
        if self.cancelled {
            return Err(PictureFault::Unreadable);
        }
        let mut receipt = RetainedCloneProgress::default();
        for _ in 0..grant.maximum_items {
            if self.phase == 4 {
                break;
            }
            let (copy, capacity) = (self.next_copy_byte_demand()?, self.next_capacity_byte_demand()?);
            if self.next_depth_demand()? > grant.maximum_depth || copy > grant.maximum_copy_bytes.saturating_sub(receipt.copied_bytes) || capacity > grant.maximum_capacity_bytes.saturating_sub(receipt.retained_capacity_bytes) {
                break;
            }
            let child = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: copy, maximum_capacity_bytes: grant.maximum_capacity_bytes - receipt.retained_capacity_bytes, maximum_release_bytes: grant.maximum_release_bytes.saturating_sub(receipt.released_bytes), maximum_depth: grant.maximum_depth };
            let step = self.step(&mut effect.nested(child))?;
            if step.copied_items == 0 {
                break;
            }
            receipt.copied_items += step.copied_items;
            receipt.copied_bytes += step.copied_bytes;
            receipt.retained_capacity_bytes += step.retained_capacity_bytes;
            receipt.released_bytes += step.released_bytes;
            if effect.actual().is_some() {
                break;
            }
        }
        Ok((self.progress(), receipt))
    }

    /// 🖼️ The upright pixels once the job is done.
    pub fn result(&self) -> Option<Arc<RasterImage>> {
        (self.phase == 4).then(|| self.result.as_ref().map(|image| Arc::clone(&image.0))).flatten()
    }

    pub fn cancel(&mut self) {
        self.cancelled = true;
    }
}

/// 🔡️ Fixtures spell the bytes of a picture as base64 text.
#[cfg(any(test, feature = "testkit"))]
pub mod base64_text {
    pub fn serialize<S: serde::Serializer>(data: &[u8], serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&base64_codec::base64_standard_encode(data))
    }

    pub fn deserialize<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Vec<u8>, D::Error> {
        let text = <String as serde::Deserialize>::deserialize(deserializer)?;
        base64_codec::base64_standard_decode(text.as_bytes()).map_err(serde::de::Error::custom)
    }
}

/// 🧮️ Bytes one admission turn cleans or copies.
pub const ADMISSION_STEP_BYTES: usize = 65_536;

/// 🚪️ The one way a picture file becomes a stored asset: header check, private metadata removed, content hashed, a bounded run at a time.
pub struct AdmissionJob {
    source: Vec<u8>,
    cleaning: Option<MetadataRemovalJob>,
    clean: Option<CleanImage>,
    data: Vec<u8>,
    hash: semio_framework_hash::Sha256,
    info: PictureInfo,
}

impl AdmissionJob {
    /// 🆕️ Refuses from size and header alone, before anything is copied.
    pub fn new(source: Vec<u8>) -> Result<Self, PictureFault> {
        let info = probe(&source)?;
        let cleaning = Some(MetadataRemovalJob::new(&source));
        Ok(Self { source, cleaning, clean: None, data: Vec::new(), hash: semio_framework_hash::Sha256::new(), info })
    }

    /// 📊️ Bytes of work done, of all.
    pub fn progress(&self) -> (usize, usize) {
        let cleaned = self.cleaning.as_ref().map_or(self.source.len(), MetadataRemovalJob::consumed);
        (cleaned + self.data.len(), self.source.len() + self.clean.as_ref().map_or(self.source.len(), CleanImage::len))
    }

    /// 👣️ One turn; the asset once the file is cleaned and hashed.
    pub fn advance(&mut self) -> Result<Option<DrawingImageAsset>, PictureFault> {
        if let Some(cleaning) = self.cleaning.as_mut() {
            if cleaning.advance(&self.source, ADMISSION_STEP_BYTES) {
                let clean = self.cleaning.take().and_then(MetadataRemovalJob::finish_image).ok_or(PictureFault::Unreadable)?;
                self.data.try_reserve_exact(clean.len()).map_err(|_| PictureFault::FileTooLarge)?;
                self.clean = Some(clean);
            }
            return Ok(None);
        }
        let clean = self.clean.as_ref().ok_or(PictureFault::Unreadable)?;
        let at = self.data.len();
        self.data.resize(at + ADMISSION_STEP_BYTES.min(clean.len() - at), 0);
        let read = clean.read_at(&self.source, at, &mut self.data[at..]);
        self.data.truncate(at + read);
        self.hash.update(&self.data[at..]);
        if self.data.len() < clean.len() {
            return if read == 0 { Err(PictureFault::Unreadable) } else { Ok(None) };
        }
        let ends: &[u8] = if self.info.media_type == "image/png" { b"\0\0\0\0IEND\xae\x42\x60\x82" } else { &[0xff, 0xd9] };
        if !self.data.ends_with(ends) {
            return Err(PictureFault::Unreadable);
        }
        let hash = std::mem::replace(&mut self.hash, semio_framework_hash::Sha256::new()).finalize().iter().map(|byte| format!("{byte:02x}")).collect::<String>();
        Ok(Some(DrawingImageAsset { width: self.info.width, height: self.info.height, media_type: self.info.media_type.into(), source: DrawingImageSource::Inline { hash: hash.into(), data: std::mem::take(&mut self.data) } }))
    }
}

/// 🧱️ Bytes of filtered rows one encoding turn takes.
pub const ENCODE_STEP_BYTES: usize = 32_768;
const LENGTHS: [(usize, u32); 29] = [(3, 0), (4, 0), (5, 0), (6, 0), (7, 0), (8, 0), (9, 0), (10, 0), (11, 1), (13, 1), (15, 1), (17, 1), (19, 2), (23, 2), (27, 2), (31, 2), (35, 3), (43, 3), (51, 3), (59, 3), (67, 4), (83, 4), (99, 4), (115, 4), (131, 5), (163, 5), (195, 5), (227, 5), (258, 0)];

#[derive(Clone)]
struct Bits {
    out: Vec<u8>,
    held: u32,
    count: u32,
}

impl Bits {
    fn put(&mut self, value: u32, count: u32) {
        self.held |= value << self.count;
        self.count += count;
        while self.count >= 8 {
            self.out.push(self.held as u8);
            self.held >>= 8;
            self.count -= 8;
        }
    }

    fn code(&mut self, code: u32, length: u32) {
        self.put(code.reverse_bits() >> (32 - length), length);
    }

    fn align(&mut self) {
        if self.count > 0 {
            self.put(0, 8 - self.count);
        }
    }

    fn fixed(&mut self, block: &[u8], distance: usize, last: bool) {
        self.put(u32::from(last) | 2, 3);
        let mut at = 0;
        while at < block.len() {
            let run = if at < distance { 0 } else { (at..block.len().min(at + 258)).take_while(|&next| block[next] == block[next - distance]).count() };
            if run >= 3 {
                let index = LENGTHS.iter().rposition(|(base, _)| *base <= run).unwrap_or(0);
                let symbol = 257 + index as u32;
                if symbol < 280 {
                    self.code(symbol - 256, 7);
                } else {
                    self.code(0xc0 + symbol - 280, 8);
                }
                self.put((run - LENGTHS[index].0) as u32, LENGTHS[index].1);
                self.code(distance as u32 - 1, 5);
                at += run;
            } else {
                let byte = u32::from(block[at]);
                if byte < 144 {
                    self.code(0x30 + byte, 8);
                } else {
                    self.code(0x190 + byte - 144, 9);
                }
                at += 1;
            }
        }
        self.code(0, 7);
    }

    fn stored(&mut self, block: &[u8], last: bool) {
        self.put(u32::from(last), 3);
        self.align();
        let length = block.len() as u16;
        self.out.extend_from_slice(&length.to_le_bytes());
        self.out.extend_from_slice(&(!length).to_le_bytes());
        self.out.extend_from_slice(block);
    }
}

fn png_chunk(file: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    file.extend_from_slice(&(data.len() as u32).to_be_bytes());
    file.extend_from_slice(kind);
    file.extend_from_slice(data);
    file.extend_from_slice(&crc32_update(crc32_update(0, kind), data).to_be_bytes());
}

/// 🧵️ Writes converted pixels as one PNG that every platform spells alike: RGB when opaque and RGBA otherwise, every row filtered by its left neighbour,
/// each run as the shorter of a stored block and a fixed-Huffman block that repeats only the pixel before.
pub struct EncodeJob {
    width: usize,
    pixels: Vec<[u8; 4]>,
    channels: usize,
    total: usize,
    at: usize,
    file: Vec<u8>,
    held: u32,
    count: u32,
    adler: u32,
}

impl EncodeJob {
    pub fn new(width: u32, height: u32, pixels: Vec<[u8; 4]>) -> Result<Self, PictureFault> {
        if width == 0 || height == 0 || pixels.len() as u64 != u64::from(width) * u64::from(height) {
            return Err(PictureFault::Unreadable);
        }
        let channels = if pixels.iter().all(|pixel| pixel[3] == 255) { 3 } else { 4 };
        let mut header = [0; 13];
        header[..4].copy_from_slice(&width.to_be_bytes());
        header[4..8].copy_from_slice(&height.to_be_bytes());
        header[8] = 8;
        header[9] = if channels == 3 { 2 } else { 6 };
        let mut file = b"\x89PNG\r\n\x1a\n".to_vec();
        png_chunk(&mut file, b"IHDR", &header);
        let total = (width as usize * channels + 1) * height as usize;
        Ok(Self { width: width as usize, pixels, channels, total, at: 0, file, held: 0, count: 0, adler: 1 })
    }

    /// 📊️ Filtered bytes written, of all.
    pub fn progress(&self) -> (usize, usize) {
        (self.at, self.total)
    }

    fn byte(&self, at: usize) -> u8 {
        let stride = self.width * self.channels + 1;
        let column = at % stride;
        if column == 0 {
            return 1;
        }
        let (pixel, channel) = (at / stride * self.width + (column - 1) / self.channels, (column - 1) % self.channels);
        let left = if column > self.channels { self.pixels[pixel - 1][channel] } else { 0 };
        self.pixels[pixel][channel].wrapping_sub(left)
    }

    /// 👣️ One run of rows; the file once the last one is written.
    pub fn advance(&mut self) -> Result<Option<Vec<u8>>, PictureFault> {
        let end = self.total.min(self.at + ENCODE_STEP_BYTES);
        let block: Vec<u8> = (self.at..end).map(|at| self.byte(at)).collect();
        let last = end == self.total;
        let head = if self.at == 0 { vec![0x78, 0x01] } else { Vec::new() };
        let mut fixed = Bits { out: head, held: self.held, count: self.count };
        let mut stored = fixed.clone();
        fixed.fixed(&block, self.channels, last);
        stored.stored(&block, last);
        let mut bits = if fixed.out.len() * 8 + fixed.count as usize <= stored.out.len() * 8 + stored.count as usize { fixed } else { stored };
        self.adler = adler32_update(self.adler, &block);
        if last {
            bits.align();
            bits.out.extend_from_slice(&self.adler.to_be_bytes());
        }
        (self.held, self.count, self.at) = (bits.held, bits.count, end);
        png_chunk(&mut self.file, b"IDAT", &bits.out);
        if self.file.len() + 12 > PICTURE_FILE_LIMIT {
            return Err(PictureFault::FileTooLarge);
        }
        if !last {
            return Ok(None);
        }
        png_chunk(&mut self.file, b"IEND", &[]);
        Ok(Some(std::mem::take(&mut self.file)))
    }
}

/// 🖼️ The stored asset of straight RGBA pixels in one go, for callers that already run bounded work around it.
pub fn picture_of(width: u32, height: u32, pixels: Vec<[u8; 4]>) -> Result<DrawingImageAsset, PictureFault> {
    let mut encoding = EncodeJob::new(width, height, pixels)?;
    let file = loop {
        if let Some(file) = encoding.advance()? {
            break file;
        }
    };
    let mut admission = AdmissionJob::new(file)?;
    loop {
        if let Some(asset) = admission.advance()? {
            return Ok(asset);
        }
    }
}

/// 🏷️ The content name of a stored picture: its stored hash.
pub fn asset_name(asset: &DrawingImageAsset) -> String {
    let DrawingImageSource::Inline { hash, .. } = &asset.source;
    format!("image-asset-{}", hash.to_string_owner())
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
