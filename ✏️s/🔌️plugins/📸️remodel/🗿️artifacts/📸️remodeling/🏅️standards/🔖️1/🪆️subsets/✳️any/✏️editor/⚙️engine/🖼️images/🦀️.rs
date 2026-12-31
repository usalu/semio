//! 🖼️ Image containers and classical image processing: grayscale pyramids, gradients, filtering, patch correlation, PNG codec behind an interface and per-pixel depth, confidence and mask readers.

// #region 🔖️Types
/// 🌫️ Row-major single-channel image with luma values in `[0, 1]`; pixel `(x, y)` lives at `data[y * width + x]`.
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub struct ImageGray {
    pub width: u32,
    pub height: u32,
    pub data: Vec<f32>,
}

impl ImageGray {
    /// 🌫️ Zero-filled grayscale image of the given size.
    #[inline]
    pub fn new(width: u32, height: u32) -> Self {
        Self { width, height, data: vec![0.0; (width as usize) * (height as usize)] }
    }

    /// 🔍️ Pixel value at integer coordinates `(x, y)`.
    #[inline]
    pub fn get(&self, x: u32, y: u32) -> f32 {
        self.data[(y * self.width + x) as usize]
    }

    /// ✏️ Writes the pixel value at integer coordinates `(x, y)`.
    #[inline]
    pub fn set(&mut self, x: u32, y: u32, value: f32) {
        self.data[(y * self.width + x) as usize] = value;
    }

    /// 🎚️ Grayscale conversion of an RGBA image via BT.601 luma weights `0.299 R + 0.587 G + 0.114 B`, normalized to `[0, 1]`.
    /// <https://en.wikipedia.org/wiki/Rec._601>
    #[inline]
    pub fn from_rgba8_luma(src: &ImageRgba8) -> Self {
        let mut out = Self::new(src.width, src.height);
        for (dst, px) in out.data.iter_mut().zip(src.data.as_chunks::<4>().0.iter()) {
            *dst = (0.299 * f32::from(px[0]) + 0.587 * f32::from(px[1]) + 0.114 * f32::from(px[2])) / 255.0;
        }
        out
    }

    /// 📐️ Bilinear sample at subpixel `(x, y)`; coordinates are clamped to the image border, and an empty image samples to `0`.
    #[inline]
    pub fn sample(&self, x: f32, y: f32) -> f32 {
        if self.width == 0 || self.height == 0 {
            return 0.0;
        }
        let xf = x.clamp(0.0, (self.width - 1) as f32);
        let yf = y.clamp(0.0, (self.height - 1) as f32);
        let x0 = xf as u32;
        let y0 = yf as u32;
        let fx = xf - x0 as f32;
        let fy = yf - y0 as f32;
        let width = self.width as usize;
        let at = y0 as usize * width + x0 as usize;
        let right = usize::from(x0 + 1 < self.width);
        let below = if y0 + 1 < self.height { width } else { 0 };
        let quad = &self.data[at..=at + below + right];
        let top = quad[0] * (1.0 - fx) + quad[right] * fx;
        let bottom = quad[below] * (1.0 - fx) + quad[below + right] * fx;
        top * (1.0 - fy) + bottom * fy
    }
}

/// 🎨️ Row-major 8-bit RGBA image with interleaved channels; pixel `(x, y)` occupies `data[(y * width + x) * 4 ..][..4]`.
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub struct ImageRgba8 {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
}

impl ImageRgba8 {
    /// 🎨️ Zero-filled (transparent black) RGBA image of the given size.
    #[inline]
    pub fn new(width: u32, height: u32) -> Self {
        Self { width, height, data: vec![0; (width as usize) * (height as usize) * 4] }
    }

    /// 🔍️ RGBA pixel at integer coordinates `(x, y)`.
    #[inline]
    pub fn get_rgba(&self, x: u32, y: u32) -> [u8; 4] {
        let idx = ((y * self.width + x) * 4) as usize;
        [self.data[idx], self.data[idx + 1], self.data[idx + 2], self.data[idx + 3]]
    }

    /// 📐️ Bilinear RGB sample at subpixel `(x, y)`, normalized to `[0, 1]` per channel; coordinates are clamped to the image border, and an empty image samples to black.
    pub fn sample_rgb(&self, x: f32, y: f32) -> [f32; 3] {
        if self.width == 0 || self.height == 0 {
            return [0.0; 3];
        }
        let xf = x.clamp(0.0, (self.width - 1) as f32);
        let yf = y.clamp(0.0, (self.height - 1) as f32);
        let x0 = xf.floor() as u32;
        let y0 = yf.floor() as u32;
        let x1 = (x0 + 1).min(self.width - 1);
        let y1 = (y0 + 1).min(self.height - 1);
        let fx = xf - x0 as f32;
        let fy = yf - y0 as f32;
        let p00 = self.get_rgba(x0, y0);
        let p10 = self.get_rgba(x1, y0);
        let p01 = self.get_rgba(x0, y1);
        let p11 = self.get_rgba(x1, y1);
        let mut out = [0.0f32; 3];
        for (channel, slot) in out.iter_mut().enumerate() {
            let top = f32::from(p00[channel]) * (1.0 - fx) + f32::from(p10[channel]) * fx;
            let bottom = f32::from(p01[channel]) * (1.0 - fx) + f32::from(p11[channel]) * fx;
            *slot = (top * (1.0 - fy) + bottom * fy) / 255.0;
        }
        out
    }
}
// #endregion 🔖️Types

// #region 🔖️Codec
/// ⚠️ Error type for image codec operations (PNG, JPEG); `Dimensions` signals a size/buffer mismatch before any encoding is attempted, and `UnsupportedJpeg` flags the extended/lossless/arithmetic JPEG variants stdio's shared `jpg` codec does not decode.
#[derive(Clone, Debug, PartialEq)]
pub enum ImageError {
    Decode(String),
    Encode(String),
    Dimensions,
    UnsupportedJpeg(String),
}

impl std::fmt::Display for ImageError {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Decode(msg) => write!(f, "image decode failed: {msg}"),
            Self::Encode(msg) => write!(f, "image encode failed: {msg}"),
            Self::Dimensions => write!(f, "image dimensions do not match the pixel buffer"),
            Self::UnsupportedJpeg(msg) => write!(f, "unsupported jpeg variant: {msg}"),
        }
    }
}

impl std::error::Error for ImageError {}

// #region 🔖️PngCodec
/// 📥️ Decodes a PNG byte stream into flat RGBA through the framework's bounded PNG decoder
/// (`semio_framework_pixels::decode_png`) — the photogrammetry pipeline needs a raster, never a
/// `s.stdio.png` document (whose snapshot keeps the encoded bytes).
/// <https://www.w3.org/TR/png-3/>
#[inline]
pub fn decode_png(bytes: &[u8]) -> Result<ImageRgba8, ImageError> {
    let image = semio_framework_pixels::decode_png(bytes).map_err(|error| ImageError::Decode(error.to_string()))?;
    Ok(ImageRgba8 { width: image.width, height: image.height, data: image.pixels })
}

/// 📤️ Encodes an RGBA image as an 8-bit RGBA PNG byte stream through `semio_framework_pixels::encode_png`.
#[inline]
pub fn encode_png(img: &ImageRgba8) -> Result<Vec<u8>, ImageError> {
    let expected_len = (img.width as usize) * (img.height as usize) * 4;
    if img.width == 0 || img.height == 0 || img.data.len() != expected_len {
        return Err(ImageError::Dimensions);
    }
    semio_framework_pixels::encode_png(&semio_framework_pixels::RasterImage { width: img.width, height: img.height, pixels: img.data.clone() }).map_err(|error| ImageError::Encode(error.to_string()))
}

/// 📤️ Encodes row-major 16-bit grayscale samples as a 16-bit grayscale PNG byte stream
/// (big-endian per the PNG spec), for lossless DSM/heightfield export.
///
/// 🕳️ **stdio gap** (reported in W5a's `stdio_gaps`): stdio's `png::engine::encode_png` always
/// canonicalizes the pixel payload to 8-bit RGBA / color type 6 regardless of the snapshot's own
/// `bit_depth`/`color_type` fields (see that function's own `EncodeScopeNote`) — it has no 16-bit
/// grayscale encode path. `semio-framework-pixels::encode_png_gray16` (framework tier, no
/// third-party dependency) fills that gap directly.
#[inline]
pub fn encode_png_gray16(data: &[u16], width: u32, height: u32) -> Result<Vec<u8>, ImageError> {
    if width == 0 || height == 0 || data.len() != (width as usize) * (height as usize) {
        return Err(ImageError::Dimensions);
    }
    semio_framework_pixels::encode_png_gray16(width, height, data).map_err(|e| ImageError::Encode(e.to_string()))
}
// #endregion 🔖️PngCodec

// #region 🔖️JpegViaStdio
/// 📥️ Decodes a JFIF/JPEG byte stream into RGBA by calling stdio's real
/// `jpg::engine::decode_jpg` in-process (same extraction rationale as `decode_png` above).
/// Baseline and Huffman progressive frames decode; extended/arithmetic/lossless SOFn variants surface as
/// `ImageError::UnsupportedJpeg`.
#[inline]
pub fn decode_jpeg(bytes: &[u8]) -> Result<ImageRgba8, ImageError> {
    let snapshot = semio_s_artifact_stdio_jpg::standards::v_jfif_1_01::subsets::document::io::decode_jpg(bytes).map_err(jpeg_refusal)?;
    Ok(ImageRgba8 { width: snapshot.image.width, height: snapshot.image.height, data: snapshot.image.pixels })
}

/// 📏️ Width and height of a JPEG's frame, read from its header.
#[inline]
pub fn jpeg_size(bytes: &[u8]) -> Result<(u32, u32), ImageError> {
    semio_s_artifact_stdio_jpg::standards::v_jfif_1_01::subsets::document::io::jpg_frame_size(&bytes).map_err(jpeg_refusal)
}

/// 🔬️ Decodes a `frame` sized JPEG at the strongest DCT-domain reduction whose raster still covers `keep`.
#[inline]
pub fn decode_jpeg_covering(bytes: &[u8], frame: (u32, u32), keep: (u32, u32)) -> Result<ImageRgba8, ImageError> {
    use semio_s_artifact_stdio_jpg::standards::v_jfif_1_01::subsets::document::io::{decode_jpg_reduced, jpg_reduction};
    let snapshot = decode_jpg_reduced(bytes, jpg_reduction(frame, keep)).map_err(jpeg_refusal)?;
    Ok(ImageRgba8 { width: snapshot.image.width, height: snapshot.image.height, data: snapshot.image.pixels })
}

fn jpeg_refusal(error: semio_s_artifact_stdio_jpg::standards::v_jfif_1_01::subsets::document::io::JpgError) -> ImageError {
    match error {
        semio_s_artifact_stdio_jpg::standards::v_jfif_1_01::subsets::document::io::JpgError::Unsupported(msg) => ImageError::UnsupportedJpeg(msg),
        semio_s_artifact_stdio_jpg::standards::v_jfif_1_01::subsets::document::io::JpgError::Malformed(msg) => ImageError::Decode(msg),
    }
}

//#region 🔖️BoundedDecode
const MAX_PNG_ROW_PIXELS: u32 = 4_096;
/// 🧱️ Largest JPEG file of one stored still, and of the bounded still decoder. Importers lower the quality first and make
/// the raster smaller only when that is not enough. The reconstruction run admits still inputs up to 1 114 112 bytes.
pub const MAX_JPEG_COMPRESSED_BYTES: usize = 1 << 20;
/// 🖼️ Largest still the bounded decoder admits and the importers reduce to: a 3200 by 2400 photo, whose RGBA raster
/// stays below the 64 MiB one worker turn may release.
pub const MAX_STILL_PIXELS: u64 = 7_680_000;
const COMPRESSED_ROPE_LEAF_BYTES: usize = 4_096;
/// ⏱️ MCUs (then RGBA output rows) one JPEG decoder microstep advances: a 4:2:0 MCU is six
/// Huffman-decoded, dequantized, inverse-transformed 8x8 blocks, which keeps one unit far below
/// the 8 ms worker ceiling even in an unoptimized build.
const JPEG_UNITS_PER_STEP: usize = 1;
/// ⏱️ Inflater advances (one compressed byte in / one filtered scanline byte out at most) one PNG
/// decoder microstep runs: a maximum-width RGBA row is 16 385 filtered bytes, so a row spans a few
/// steps instead of the whole zlib stream being inflated in one.
const PNG_INFLATE_UNITS_PER_STEP: usize = 4_096;

#[derive(Default, semio_framework_value::RetireOwned)]
struct CompressedRopeReadCounters {
    sequential_reads: std::sync::atomic::AtomicU64,
    sequential_bytes: std::sync::atomic::AtomicU64,
    largest_sequential_read: std::sync::atomic::AtomicU64,
    random_byte_reads: std::sync::atomic::AtomicU64,
}

#[cfg(test)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompressedRopeReadMetrics {
    pub sequential_reads: usize,
    pub sequential_bytes: usize,
    pub largest_sequential_read: usize,
    pub random_byte_reads: usize,
    pub largest_random_read: usize,
}

/// 🧩️ Persistent bounded compressed-input rope with independently shared leaves.
#[derive(semio_framework_value::RetireOwned)]
pub struct CompressedChunkRope {
    chunks: Vec<semio_framework_value::retirement::arc_custody::ArcLease<Vec<u8>>>,
    len: usize,
    reads: semio_framework_value::retirement::arc_custody::ArcLease<CompressedRopeReadCounters>,
}

impl Clone for CompressedChunkRope {
    #[inline]
    fn clone(&self) -> Self {
        Self { chunks: self.chunks.clone(), len: self.len, reads: semio_framework_value::retirement::arc_custody::ArcLease(self.reads.0.clone()) }
    }
}

impl Default for CompressedChunkRope {
    #[inline]
    fn default() -> Self {
        Self { chunks: Vec::new(), len: 0, reads: semio_framework_value::retirement::arc_custody::ArcLease::new(std::sync::Arc::new(CompressedRopeReadCounters::default())) }
    }
}

fn rope_leaf(lease: &semio_framework_value::retirement::arc_custody::ArcLease<Vec<u8>>) -> &[u8] {
    lease.0.as_deref().map_or(&[], Vec::as_slice)
}

impl CompressedChunkRope {
    fn counters(&self) -> &CompressedRopeReadCounters {
        self.reads.0.as_deref().expect("compressed rope counters lease is live")
    }

    #[inline]
    pub fn from_leaves(leaves: impl IntoIterator<Item = std::sync::Arc<Vec<u8>>>, max_bytes: usize) -> Result<Self, ImageError> {
        let mut rope = Self::default();
        for leaf in leaves {
            rope.push(leaf, max_bytes)?;
        }
        if rope.chunks.is_empty() {
            return Err(ImageError::Decode("compressed input has no leaves".into()));
        }
        Ok(rope)
    }

    pub fn push(&mut self, bytes: impl Into<std::sync::Arc<Vec<u8>>>, max_bytes: usize) -> Result<(), ImageError> {
        let bytes = bytes.into();
        if bytes.is_empty() || bytes.len() > COMPRESSED_ROPE_LEAF_BYTES {
            return Err(ImageError::Decode("compressed input leaf exceeds 4 KiB".into()));
        }
        let next = self.len.checked_add(bytes.len()).ok_or_else(|| ImageError::Decode("compressed input length overflow".into()))?;
        if next > max_bytes {
            return Err(ImageError::Decode("compressed input exceeds its bounded envelope".into()));
        }
        self.len = next;
        self.chunks.push(semio_framework_value::retirement::arc_custody::ArcLease::new(bytes));
        Ok(())
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.len
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    fn byte(&self, index: usize) -> Option<u8> {
        self.counters().random_byte_reads.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if index >= self.len {
            return None;
        }
        let mut remaining = index;
        for chunk in self.chunks.iter().map(rope_leaf) {
            if remaining < chunk.len() {
                return chunk.get(remaining).copied();
            }
            remaining = remaining.checked_sub(chunk.len())?;
        }
        None
    }

    #[cfg(test)]
    pub fn leaf_lengths(&self) -> Vec<usize> {
        self.chunks.iter().map(|chunk| rope_leaf(chunk).len()).collect()
    }

    #[cfg(test)]
    pub fn read_metrics(&self) -> CompressedRopeReadMetrics {
        let random_byte_reads = self.counters().random_byte_reads.load(std::sync::atomic::Ordering::Relaxed) as usize;
        CompressedRopeReadMetrics {
            sequential_reads: self.counters().sequential_reads.load(std::sync::atomic::Ordering::Relaxed) as usize,
            sequential_bytes: self.counters().sequential_bytes.load(std::sync::atomic::Ordering::Relaxed) as usize,
            largest_sequential_read: self.counters().largest_sequential_read.load(std::sync::atomic::Ordering::Relaxed) as usize,
            random_byte_reads,
            largest_random_read: usize::from(random_byte_reads != 0),
        }
    }
}

impl semio_s_artifact_stdio_jpg::standards::v_jfif_1_01::subsets::document::io::JpgByteSource for CompressedChunkRope {
    #[inline]
    fn len(&self) -> usize {
        self.len
    }

    #[inline]
    fn byte(&self, index: usize) -> Option<u8> {
        CompressedChunkRope::byte(self, index)
    }
}

#[derive(Clone, semio_framework_value::RetireOwned)]
struct ChunkRopeReader {
    rope: CompressedChunkRope,
    chunk: usize,
    offset: usize,
}

impl ChunkRopeReader {
    fn new(rope: CompressedChunkRope) -> Self {
        Self { rope, chunk: 0, offset: 0 }
    }
}

impl std::io::Read for ChunkRopeReader {
    fn read(&mut self, output: &mut [u8]) -> std::io::Result<usize> {
        let mut written = 0;
        let read_limit = output.len().min(COMPRESSED_ROPE_LEAF_BYTES);
        while written < read_limit {
            let Some(chunk) = self.rope.chunks.get(self.chunk).map(rope_leaf) else { break };
            if self.offset == chunk.len() {
                self.chunk = self.chunk.checked_add(1).ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidData, "compressed rope chunk cursor overflow"))?;
                self.offset = 0;
                continue;
            }
            let available = chunk.len().checked_sub(self.offset).ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidData, "compressed rope offset exceeds leaf"))?;
            let remaining = read_limit.checked_sub(written).ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidData, "compressed rope output cursor overflow"))?;
            let count = available.min(remaining);
            let output_end = written.checked_add(count).ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidData, "compressed rope output range overflow"))?;
            let input_end = self.offset.checked_add(count).ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidData, "compressed rope input range overflow"))?;
            output[written..output_end].copy_from_slice(&chunk[self.offset..input_end]);
            self.offset = input_end;
            written = output_end;
        }
        let counters = self.rope.counters();
        counters.sequential_reads.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        counters.sequential_bytes.fetch_add(written as u64, std::sync::atomic::Ordering::Relaxed);
        counters.largest_sequential_read.fetch_max(written as u64, std::sync::atomic::Ordering::Relaxed);
        Ok(written)
    }
}

/// ⏱️ Outcome of one owned still-image decoder microstep.
pub enum BoundedDecodeProgress {
    Working,
    Complete(ImageRgba8),
    Failed(ImageError),
}

/// 🧳️ Foreign decoder state owned until its job closes: it retires by one drop whose frame is charged, because its crate owns no retirement cursor.
struct OpaqueOwner<T>(T);

impl<T> std::ops::Deref for OpaqueOwner<T> {
    type Target = T;
    #[inline]
    fn deref(&self) -> &T { &self.0 }
}

impl<T> std::ops::DerefMut for OpaqueOwner<T> {
    #[inline]
    fn deref_mut(&mut self) -> &mut T { &mut self.0 }
}

impl<T: Send + 'static> semio_framework_value::retirement::RetireOwned for OpaqueOwner<T> {
    type RetirementCursor = OpaqueOwnerRetirement<T>;
    #[inline]
    fn retirement_seed(self) -> Self::RetirementCursor { OpaqueOwnerRetirement(Some(self.0)) }
    #[inline]
    fn retirement_birth_bytes(&self) -> Option<usize> { Some(size_of::<OpaqueOwnerRetirement<T>>()) }
    #[inline]
    fn controlled_retirement_supported() -> bool { true }
}

#[doc(hidden)]
pub struct OpaqueOwnerRetirement<T>(Option<T>);

impl<T: Send + 'static> OpaqueOwnerRetirement<T> {
    fn close_step(&mut self, _body: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::retirement::RetirementStep {
        use semio_framework_value::retirement::{record_retirement_work, RetirementCursor, RetirementStep};
        let grant = effect.grant();
        if self.0.is_none() {
            return RetirementStep::Complete(0);
        }
        let demand = self.next_demand(0).expect("opaque owner header demand");
        if effect.maximum_work_units() == 0 || grant.maximum_items == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) {
            return RetirementStep::BudgetExhausted;
        }
        let work = match record_retirement_work(effect, 1) {
            Ok(work) => work,
            Err((error, work)) => return RetirementStep::Failure(error.into(), work),
        };
        self.0 = None;
        RetirementStep::Progress(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }, work)
    }
}

impl<T: Send + 'static> semio_framework_value::retirement::RetirementCursor for OpaqueOwnerRetirement<T> {
    semio_framework_value::native_retirement_reply!();
    #[inline]
    fn next_computational_work(&self, _: usize) -> Result<u64, semio_framework_value::ValueError> { Ok(u64::from(self.0.is_some())) }
    #[inline]
    fn next_demand(&self, _: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        Ok(semio_framework_value::RetirementDemand { copy_bytes: if self.0.is_some() { size_of::<Option<T>>() } else { 0 }, depth: usize::from(self.0.is_some()), ..Default::default() })
    }
    #[inline]
    fn terminal_is_empty(&self) -> bool { self.0.is_none() }
    #[inline]
    fn next_work_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(self.next_demand(0)?.copy_bytes) }
    #[inline]
    fn next_close_byte_demand(&self) -> Option<usize> { Some(0) }
    #[inline]
    fn next_birth_bytes(&self, _: usize) -> Option<usize> { Some(0) }
    #[inline]
    fn terminal_release_bytes(&self) -> Option<usize> { Some(size_of::<Self>()) }
}

#[derive(semio_framework_value::RetireOwned)]
enum BoundedDecodeState {
    Probe { mime: String, rope: CompressedChunkRope },
    PngRead { reader: ChunkRopeReader, buffer: Vec<u8> },
    PngDecode { buffer: Vec<u8> },
    PngRows { decoder: OpaqueOwner<semio_framework_pixels::PngScanlineDecoder>, width: u32, height: u32, pixels: Vec<u8> },
    Jpeg { rope: CompressedChunkRope, decoder: Option<OpaqueOwner<Box<semio_s_artifact_stdio_jpg::standards::v_jfif_1_01::subsets::document::io::JpgStepDecoder>>> },
    Finished,
}

/// 🧩️ Repository-owned decoder state over a persistent 4-KiB-leaf rope. PNG reads one leaf per
/// call, then inflates at most `PNG_INFLATE_UNITS_PER_STEP` bytes per call (yielding each scanline
/// as it completes). The shared baseline JPEG decoder reads the rope directly: one call parses
/// the marker segments, every later call decodes one MCU and then converts one output row.
#[derive(semio_framework_value::RetireOwned)]
pub struct BoundedStillDecoder {
    state: BoundedDecodeState,
}

impl BoundedStillDecoder {
    #[inline]
    pub fn new(mime: &str, rope: CompressedChunkRope) -> Self {
        Self { state: BoundedDecodeState::Probe { mime: mime.into(), rope } }
    }

    pub fn advance(&mut self) -> BoundedDecodeProgress {
        let state = std::mem::replace(&mut self.state, BoundedDecodeState::Finished);
        match state {
            BoundedDecodeState::Probe { mime, rope } if mime == "image/png" => {
                if rope.len() < 24 || (0..8).any(|index| rope.byte(index) != Some(b"\x89PNG\r\n\x1a\n"[index])) {
                    return BoundedDecodeProgress::Failed(ImageError::Decode("invalid PNG header".into()));
                }
                let width = u32::from_be_bytes(std::array::from_fn(|offset| rope.byte(16 + offset).expect("probed PNG width")));
                let height = u32::from_be_bytes(std::array::from_fn(|offset| rope.byte(20 + offset).expect("probed PNG height")));
                let Some(pixels) = u64::from(width).checked_mul(u64::from(height)) else { return BoundedDecodeProgress::Failed(ImageError::Decode("PNG pixel count overflow".into())) };
                if width == 0 || height == 0 || width > MAX_PNG_ROW_PIXELS || pixels > MAX_STILL_PIXELS {
                    return BoundedDecodeProgress::Failed(ImageError::Decode(format!("PNG exceeds the bounded {MAX_PNG_ROW_PIXELS}-pixel row / {MAX_STILL_PIXELS}-pixel image envelope")));
                }
                self.state = BoundedDecodeState::PngRead { reader: ChunkRopeReader::new(rope), buffer: Vec::new() };
                BoundedDecodeProgress::Working
            }
            BoundedDecodeState::Probe { mime, rope } if mime == "image/jpeg" => {
                if rope.len() > MAX_JPEG_COMPRESSED_BYTES {
                    return BoundedDecodeProgress::Failed(ImageError::Decode(format!("JPEG exceeds the bounded {MAX_JPEG_COMPRESSED_BYTES}-byte decoder envelope")));
                }
                self.state = BoundedDecodeState::Jpeg { rope, decoder: None };
                BoundedDecodeProgress::Working
            }
            BoundedDecodeState::Probe { mime, .. } => BoundedDecodeProgress::Failed(ImageError::Decode(format!("unsupported image mime {mime}"))),
            BoundedDecodeState::PngRead { mut reader, mut buffer } => {
                let mut leaf = [0u8; COMPRESSED_ROPE_LEAF_BYTES];
                match std::io::Read::read(&mut reader, &mut leaf) {
                    Ok(0) => {
                        self.state = BoundedDecodeState::PngDecode { buffer };
                        BoundedDecodeProgress::Working
                    }
                    Ok(read) => {
                        buffer.extend_from_slice(&leaf[..read]);
                        self.state = BoundedDecodeState::PngRead { reader, buffer };
                        BoundedDecodeProgress::Working
                    }
                    Err(error) => BoundedDecodeProgress::Failed(ImageError::Decode(error.to_string())),
                }
            }
            BoundedDecodeState::PngDecode { buffer } => match semio_framework_pixels::PngScanlineDecoder::from_vec(buffer) {
                Ok(decoder) => {
                    let width = decoder.width();
                    let height = decoder.height();
                    self.state = BoundedDecodeState::PngRows { decoder: OpaqueOwner(decoder), width, height, pixels: Vec::with_capacity((width as usize) * (height as usize) * 4) };
                    BoundedDecodeProgress::Working
                }
                Err(error) => BoundedDecodeProgress::Failed(ImageError::Decode(error.to_string())),
            },
            BoundedDecodeState::PngRows { mut decoder, width, height, mut pixels } => match decoder.step(PNG_INFLATE_UNITS_PER_STEP) {
                Ok(semio_framework_pixels::PngScanlineStep::Pending) => {
                    self.state = BoundedDecodeState::PngRows { decoder, width, height, pixels };
                    BoundedDecodeProgress::Working
                }
                Ok(semio_framework_pixels::PngScanlineStep::Row(mut row)) => {
                    pixels.append(&mut row);
                    self.state = BoundedDecodeState::PngRows { decoder, width, height, pixels };
                    BoundedDecodeProgress::Working
                }
                Ok(semio_framework_pixels::PngScanlineStep::Done) => BoundedDecodeProgress::Complete(ImageRgba8 { width, height, data: pixels }),
                Err(error) => BoundedDecodeProgress::Failed(ImageError::Decode(error.to_string())),
            },
            BoundedDecodeState::Jpeg { rope, decoder } => {
                let outcome = match decoder {
                    None => semio_s_artifact_stdio_jpg::standards::v_jfif_1_01::subsets::document::io::JpgStepDecoder::with_pixel_limit(&rope, MAX_STILL_PIXELS).map(|decoder| Err(Box::new(decoder))),
                    Some(OpaqueOwner(mut decoder)) => match decoder.step(&rope, JPEG_UNITS_PER_STEP) {
                        Ok(Some(snapshot)) => Ok(Ok(snapshot)),
                        Ok(None) => Ok(Err(decoder)),
                        Err(error) => Err(error),
                    },
                };
                match outcome {
                    Ok(Ok(snapshot)) => BoundedDecodeProgress::Complete(ImageRgba8 { width: snapshot.image.width, height: snapshot.image.height, data: snapshot.image.pixels }),
                    Ok(Err(decoder)) => {
                        self.state = BoundedDecodeState::Jpeg { rope, decoder: Some(OpaqueOwner(decoder)) };
                        BoundedDecodeProgress::Working
                    }
                    Err(semio_s_artifact_stdio_jpg::standards::v_jfif_1_01::subsets::document::io::JpgError::Unsupported(message)) => BoundedDecodeProgress::Failed(ImageError::UnsupportedJpeg(message)),
                    Err(semio_s_artifact_stdio_jpg::standards::v_jfif_1_01::subsets::document::io::JpgError::Malformed(message)) => BoundedDecodeProgress::Failed(ImageError::Decode(message)),
                }
            }
            BoundedDecodeState::Finished => BoundedDecodeProgress::Failed(ImageError::Decode("decoder polled after completion".into())),
        }
    }
}

//#endregion 🔖️BoundedDecode

/// 📤️ Encodes an RGBA image as baseline sequential JPEG via stdio's real
/// `jpg::engine::encode_jpg`, at the given IJG-convention quality (`1..=100`). JPEG has no alpha
/// channel, so alpha is dropped and the stored colors are written as they are. Infallible for any
/// `ImageRgba8` (its own invariants already guarantee `data.len() == width * height * 4`).
#[inline]
pub fn encode_jpeg(image: &ImageRgba8, quality: u8) -> Vec<u8> {
    let mut encoding = BoundedJpegEncoding::new(image.width, image.height, quality);
    while !encoding.advance(image, usize::MAX) {}
    encoding.finish()
}
/// 🧵️ [`encode_jpeg`] in bounded steps: every [`Self::advance`] appends a few minimum coded units.
#[derive(semio_framework_value::RetireOwned)]
pub struct BoundedJpegEncoding(semio_s_artifact_stdio_jpg::standards::v_jfif_1_01::subsets::document::io::JpgBoundedEncoder);

impl BoundedJpegEncoding {
    /// 🌱️ Writes the headers of a `width` by `height` image at the given quality; the image must not be empty.
    #[inline]
    pub fn new(width: u32, height: u32, quality: u8) -> Self {
        let snapshot = semio_s_artifact_stdio_jpg::JpgSnapshot { image: semio_s_artifact_stdio_jpg::JpgImage { width, height, ..Default::default() }, ..Default::default() };
        Self(semio_s_artifact_stdio_jpg::standards::v_jfif_1_01::subsets::document::io::JpgBoundedEncoder::new(&snapshot, &semio_s_artifact_stdio_jpg::standards::v_jfif_1_01::subsets::document::io::JpgEncodeOptions { quality, ..Default::default() }).expect("a non-empty image of JPEG size"))
    }

    /// ⏭️ Appends up to `units` coded units of `image`; `true` once all are written.
    #[inline]
    pub fn advance(&mut self, image: &ImageRgba8, units: usize) -> bool {
        self.0.advance(&image.data, units).expect("an RGBA image of the announced size")
    }

    #[inline]
    pub fn finish(self) -> Vec<u8> {
        self.0.finish()
    }
}
// #endregion 🔖️JpegViaStdio
// #endregion 🔖️Codec

#[path = "📷️photo/🦀️.rs"]
mod photo;
pub use photo::*;

#[path = "🥽️depth/🦀️.rs"]
mod depth;
pub use depth::*;

// #region 🔖️Filter
fn mirror_index(i: i64, n: i64) -> i64 {
    let mut i = i;
    loop {
        if i < 0 {
            i = -1 - i;
        } else if i >= n {
            i = 2 * n - 1 - i;
        } else {
            return i;
        }
    }
}

/// 🌀️ Separable Gaussian blur with kernel radius `ceil(3 sigma)` and half-sample mirror padding (which preserves the image mean exactly for symmetric kernels); `sigma <= 0` returns the input unchanged.
/// <https://en.wikipedia.org/wiki/Gaussian_blur>
pub fn gaussian_blur(img: &ImageGray, sigma: f32) -> ImageGray {
    if sigma <= 0.0 || img.width == 0 || img.height == 0 {
        return img.clone();
    }
    let radius = (3.0 * sigma).ceil() as i64;
    let mut kernel = Vec::with_capacity((2 * radius + 1) as usize);
    let inv_two_sigma_sq = -0.5 / (sigma * sigma);
    for k in -radius..=radius {
        kernel.push(((k * k) as f32 * inv_two_sigma_sq).exp());
    }
    let total: f32 = kernel.iter().sum();
    for weight in kernel.iter_mut() {
        *weight /= total;
    }
    let (w, h) = (img.width as i64, img.height as i64);
    let mut horizontal = ImageGray::new(img.width, img.height);
    for y in 0..h {
        for x in 0..w {
            let mut acc = 0.0;
            for (k, weight) in kernel.iter().enumerate() {
                let sx = mirror_index(x + k as i64 - radius, w);
                acc += weight * img.data[(y * w + sx) as usize];
            }
            horizontal.data[(y * w + x) as usize] = acc;
        }
    }
    let mut out = ImageGray::new(img.width, img.height);
    for y in 0..h {
        for x in 0..w {
            let mut acc = 0.0;
            for (k, weight) in kernel.iter().enumerate() {
                let sy = mirror_index(y + k as i64 - radius, h);
                acc += weight * horizontal.data[(sy * w + x) as usize];
            }
            out.data[(y * w + x) as usize] = acc;
        }
    }
    out
}

/// 📦️ Box blur over a `(2 radius + 1)²` window via an integral image; the window is clamped at the borders and the average divides by the number of covered pixels.
pub fn box_blur_integral(img: &ImageGray, radius: u32) -> ImageGray {
    if img.width == 0 || img.height == 0 {
        return img.clone();
    }
    let integral = IntegralImage::build(img);
    let mut out = ImageGray::new(img.width, img.height);
    for y in 0..img.height {
        let y0 = y.saturating_sub(radius);
        let y1 = (y + radius + 1).min(img.height);
        for x in 0..img.width {
            let x0 = x.saturating_sub(radius);
            let x1 = (x + radius + 1).min(img.width);
            let count = f64::from((x1 - x0) * (y1 - y0));
            out.set(x, y, (integral.rect_sum(x0, y0, x1, y1) / count) as f32);
        }
    }
    out
}

/// ➕️ Summed-area table over pixel values and squared values, with a zero top row and left column: `sum`/`sq_sum` have `(width + 1) * (height + 1)` entries and entry `(x, y)` holds the sum over pixels `[0, x) × [0, y)`.
/// <https://en.wikipedia.org/wiki/Summed-area_table>
#[derive(Clone, Debug, PartialEq)]
pub struct IntegralImage {
    pub width: u32,
    pub height: u32,
    pub sum: Vec<f64>,
    pub sq_sum: Vec<f64>,
}

impl IntegralImage {
    /// ➕️ Builds the summed-area tables in one row-prefix pass.
    pub fn build(img: &ImageGray) -> Self {
        let w = img.width as usize;
        let h = img.height as usize;
        let stride = w + 1;
        let mut sum = vec![0.0f64; stride * (h + 1)];
        let mut sq_sum = vec![0.0f64; stride * (h + 1)];
        for y in 0..h {
            let mut row = 0.0f64;
            let mut row_sq = 0.0f64;
            for x in 0..w {
                let v = f64::from(img.data[y * w + x]);
                row += v;
                row_sq += v * v;
                sum[(y + 1) * stride + x + 1] = sum[y * stride + x + 1] + row;
                sq_sum[(y + 1) * stride + x + 1] = sq_sum[y * stride + x + 1] + row_sq;
            }
        }
        Self { width: img.width, height: img.height, sum, sq_sum }
    }

    /// ➕️ Sum of pixel values over the inclusive-exclusive rectangle `x in [x0, x1), y in [y0, y1)`.
    #[inline]
    pub fn rect_sum(&self, x0: u32, y0: u32, x1: u32, y1: u32) -> f64 {
        let stride = self.width as usize + 1;
        let (x0, y0, x1, y1) = (x0 as usize, y0 as usize, x1 as usize, y1 as usize);
        self.sum[y1 * stride + x1] - self.sum[y0 * stride + x1] - self.sum[y1 * stride + x0] + self.sum[y0 * stride + x0]
    }

    /// ➕️ Sum of squared pixel values over the inclusive-exclusive rectangle `x in [x0, x1), y in [y0, y1)`.
    #[inline]
    pub fn rect_sq_sum(&self, x0: u32, y0: u32, x1: u32, y1: u32) -> f64 {
        let stride = self.width as usize + 1;
        let (x0, y0, x1, y1) = (x0 as usize, y0 as usize, x1 as usize, y1 as usize);
        self.sq_sum[y1 * stride + x1] - self.sq_sum[y0 * stride + x1] - self.sq_sum[y1 * stride + x0] + self.sq_sum[y0 * stride + x0]
    }
}

/// 🔻️ Half-resolution downsample by 2×2 averaging; odd dimensions round up (`div_ceil`) and edge blocks clamp to the last row/column.
pub fn downsample_half(img: &ImageGray) -> ImageGray {
    if img.width == 0 || img.height == 0 {
        return img.clone();
    }
    let out_w = img.width.div_ceil(2);
    let out_h = img.height.div_ceil(2);
    let mut out = ImageGray::new(out_w, out_h);
    for y in 0..out_h {
        let y0 = 2 * y;
        let y1 = (2 * y + 1).min(img.height - 1);
        for x in 0..out_w {
            let x0 = 2 * x;
            let x1 = (2 * x + 1).min(img.width - 1);
            let avg = 0.25 * (img.get(x0, y0) + img.get(x1, y0) + img.get(x0, y1) + img.get(x1, y1));
            out.set(x, y, avg);
        }
    }
    out
}
// #endregion 🔖️Filter

// #region 🔖️Gradient
/// 🧭️ Per-pixel image gradients, row-major with `gx`/`gy` of length `width * height`.
#[derive(Clone, Debug, PartialEq)]
pub struct GradientField {
    pub gx: Vec<f32>,
    pub gy: Vec<f32>,
    pub width: u32,
    pub height: u32,
}

/// 🧭️ 3×3 Scharr gradients with mirror padding, normalized by 1/32 so a unit-slope ramp yields a gradient of exactly 1 per pixel.
/// <https://en.wikipedia.org/wiki/Sobel_operator#Alternative_operators>
pub fn scharr_gradients(img: &ImageGray) -> GradientField {
    let (w, h) = (img.width as i64, img.height as i64);
    let mut gx = vec![0.0f32; (w * h) as usize];
    let mut gy = vec![0.0f32; (w * h) as usize];
    for y in 0..h {
        for x in 0..w {
            let p = |dx: i64, dy: i64| img.data[(mirror_index(y + dy, h) * w + mirror_index(x + dx, w)) as usize];
            let idx = (y * w + x) as usize;
            gx[idx] = (3.0 * (p(1, -1) - p(-1, -1)) + 10.0 * (p(1, 0) - p(-1, 0)) + 3.0 * (p(1, 1) - p(-1, 1))) / 32.0;
            gy[idx] = (3.0 * (p(-1, 1) - p(-1, -1)) + 10.0 * (p(0, 1) - p(0, -1)) + 3.0 * (p(1, 1) - p(1, -1))) / 32.0;
        }
    }
    GradientField { gx, gy, width: img.width, height: img.height }
}

/// 🧭️ Per-pixel gradient magnitude `√(gx² + gy²)` and orientation `atan2(gy, gx)` in radians, both row-major.
#[inline]
pub fn gradient_magnitude_orientation(g: &GradientField) -> (Vec<f32>, Vec<f32>) {
    let mut magnitude = Vec::with_capacity(g.gx.len());
    let mut orientation = Vec::with_capacity(g.gx.len());
    for (&gx, &gy) in g.gx.iter().zip(g.gy.iter()) {
        magnitude.push(gx.hypot(gy));
        orientation.push(gy.atan2(gx));
    }
    (magnitude, orientation)
}
// #endregion 🔖️Gradient

// #region 🔖️Pyramid
/// 🗻️ Coarse-to-fine image pyramid; `levels[0]` is the original and each next level halves the resolution (`scale = 0.5`).
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub struct Pyramid {
    pub levels: Vec<ImageGray>,
    pub scale: f32,
}

/// 🗻️ Builds up to `n_levels` pyramid levels: each level is the previous one Gaussian-blurred with `sigma = 1` then 2×2-downsampled; stops early once a level reaches 1×1.
/// <https://en.wikipedia.org/wiki/Pyramid_(image_processing)>
pub fn build_pyramid(img: &ImageGray, n_levels: usize) -> Pyramid {
    let mut levels = Vec::with_capacity(n_levels);
    if n_levels == 0 {
        return Pyramid { levels, scale: 0.5 };
    }
    levels.push(img.clone());
    while levels.len() < n_levels {
        let prev = levels.last().expect("levels is non-empty after the initial push");
        if prev.width <= 1 && prev.height <= 1 {
            break;
        }
        let next = downsample_half(&gaussian_blur(prev, 1.0));
        levels.push(next);
    }
    Pyramid { levels, scale: 0.5 }
}
// #endregion 🔖️Pyramid

// #region 🔖️Patch
/// 🧩️ Square intensity patch of side `2 radius + 1`, row-major in `data`.
#[derive(Clone, Debug, PartialEq)]
pub struct Patch {
    pub radius: u32,
    pub data: Vec<f32>,
}

/// 🎡️ Sine and cosine that steer a patch sampling grid by `rotation` radians, evaluated in `f64` and rounded once so every host samples the same positions.
#[inline]
pub fn patch_steering(rotation: f32) -> (f32, f32) {
    let (sin, cos) = f64::from(rotation).sin_cos();
    (sin as f32, cos as f32)
}

/// 🧩️ Bilinearly samples a square patch centered at `(cx, cy)`, with the sampling grid rotated by `rotation` radians (counter-clockwise offset `(dx, dy)` maps to `(cx + dx cos − dy sin, cy + dx sin + dy cos)`).
pub fn extract_patch(img: &ImageGray, cx: f32, cy: f32, radius: u32, rotation: f32) -> Patch {
    let side = (2 * radius + 1) as usize;
    let (sin, cos) = patch_steering(rotation);
    let r = radius as i64;
    let mut data = Vec::with_capacity(side * side);
    for dy in -r..=r {
        for dx in -r..=r {
            let fx = dx as f32;
            let fy = dy as f32;
            data.push(img.sample(cx + fx * cos - fy * sin, cy + fx * sin + fy * cos));
        }
    }
    Patch { radius, data }
}

/// 🎯️ Zero-mean normalized cross correlation in `[-1, 1]`; returns `0` for mismatched sizes or degenerate (near-zero) variance.
/// <https://en.wikipedia.org/wiki/Cross-correlation#Zero-normalized_cross-correlation_(ZNCC)>
pub fn zncc(a: &Patch, b: &Patch) -> f32 {
    if a.data.len() != b.data.len() || a.data.is_empty() {
        return 0.0;
    }
    let n = a.data.len() as f32;
    let mean_a = a.data.iter().sum::<f32>() / n;
    let mean_b = b.data.iter().sum::<f32>() / n;
    let mut numerator = 0.0f32;
    let mut var_a = 0.0f32;
    let mut var_b = 0.0f32;
    for (&pa, &pb) in a.data.iter().zip(b.data.iter()) {
        let da = pa - mean_a;
        let db = pb - mean_b;
        numerator += da * db;
        var_a += da * da;
        var_b += db * db;
    }
    const MIN_PIXEL_VARIANCE: f32 = 1e-6;
    if var_a < MIN_PIXEL_VARIANCE * n || var_b < MIN_PIXEL_VARIANCE * n {
        return 0.0;
    }
    numerator / (var_a * var_b).sqrt()
}

/// 📏️ Sum of squared differences between two patches (mismatched sizes compare only the overlapping prefix).
#[inline]
pub fn ssd(a: &Patch, b: &Patch) -> f32 {
    a.data.iter().zip(b.data.iter()).map(|(&pa, &pb)| (pa - pb) * (pa - pb)).sum()
}

/// 🧮️ Census transform per pixel: bit `(dy + r)(2r + 1) + (dx + r)` is set when the neighbor at offset `(dx, dy)` is strictly darker than the center. `radius` is clamped to 3 (7×7 window, 49 bits) to fit `u64`; pixels whose window leaves the image get code `0`.
/// <https://en.wikipedia.org/wiki/Census_transform>
pub fn census_transform(img: &ImageGray, radius: u32) -> Vec<u64> {
    let r = radius.min(3) as i64;
    let (w, h) = (img.width as i64, img.height as i64);
    let side = 2 * r + 1;
    let mut out = vec![0u64; (w * h) as usize];
    for y in r..(h - r) {
        for x in r..(w - r) {
            let center = img.data[(y * w + x) as usize];
            let mut code = 0u64;
            for dy in -r..=r {
                for dx in -r..=r {
                    if dx == 0 && dy == 0 {
                        continue;
                    }
                    if img.data[((y + dy) * w + x + dx) as usize] < center {
                        code |= 1 << ((dy + r) * side + (dx + r));
                    }
                }
            }
            out[(y * w + x) as usize] = code;
        }
    }
    out
}

/// 🧮️ Hamming distance between two census codes.
#[inline]
pub fn hamming_cost_census(a: u64, b: u64) -> u32 {
    (a ^ b).count_ones()
}
// #endregion 🔖️Patch

// #region 🔖️Warp
/// 🔀️ Affine warp by inverse mapping: `m` maps OUTPUT pixel coordinates to SOURCE coordinates (`sx = m[0]·[x, y, 1]`, `sy = m[1]·[x, y, 1]`), sampled bilinearly with clamped borders.
pub fn warp_affine(img: &ImageGray, m: &[[f32; 3]; 2], out_w: u32, out_h: u32) -> ImageGray {
    let mut out = ImageGray::new(out_w, out_h);
    for y in 0..out_h {
        for x in 0..out_w {
            let fx = x as f32;
            let fy = y as f32;
            let sx = m[0][0] * fx + m[0][1] * fy + m[0][2];
            let sy = m[1][0] * fx + m[1][1] * fy + m[1][2];
            out.set(x, y, img.sample(sx, sy));
        }
    }
    out
}

/// 🔀️ Homography warp by inverse mapping with perspective divide: `h` maps OUTPUT pixel coordinates to SOURCE coordinates in homogeneous form; outputs with a near-zero denominator are set to `0`.
/// <https://en.wikipedia.org/wiki/Homography_(computer_vision)>
pub fn warp_homography(img: &ImageGray, h: &[[f64; 3]; 3], out_w: u32, out_h: u32) -> ImageGray {
    let mut out = ImageGray::new(out_w, out_h);
    for y in 0..out_h {
        for x in 0..out_w {
            let fx = f64::from(x);
            let fy = f64::from(y);
            let denom = h[2][0] * fx + h[2][1] * fy + h[2][2];
            if denom.abs() < 1e-12 {
                continue;
            }
            let sx = (h[0][0] * fx + h[0][1] * fy + h[0][2]) / denom;
            let sy = (h[1][0] * fx + h[1][1] * fy + h[1][2]) / denom;
            out.set(x, y, img.sample(sx as f32, sy as f32));
        }
    }
    out
}

/// 🔀️ Generic remap: output pixel `i` (row-major over `out_w × out_h`) samples the source bilinearly at `(map_x[i], map_y[i])`.
#[inline]
pub fn remap(img: &ImageGray, map_x: &[f32], map_y: &[f32], out_w: u32, out_h: u32) -> ImageGray {
    let mut out = ImageGray::new(out_w, out_h);
    for ((dst, &mx), &my) in out.data.iter_mut().zip(map_x.iter()).zip(map_y.iter()) {
        *dst = img.sample(mx, my);
    }
    out
}
// #endregion 🔖️Warp

// #region 🔖️Nms
/// 📌️ Strict local maxima of a row-major score map: keeps pixels strictly greater than every other score in their `(2 radius + 1)²` window (clamped at borders) and strictly above `threshold`, returned as `(x, y, score)` sorted by descending score, then row-major position, for determinism.
pub fn non_max_suppression(scores: &[f32], width: u32, height: u32, radius: u32, threshold: f32) -> Vec<(u32, u32, f32)> {
    use std::cmp::Ordering;
    let (w, h) = (width as i64, height as i64);
    let r = radius as i64;
    let mut peaks = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let score = scores[(y * w + x) as usize];
            if score.partial_cmp(&threshold) != Some(Ordering::Greater) {
                continue;
            }
            let mut is_max = true;
            'window: for ny in (y - r).max(0)..=(y + r).min(h - 1) {
                for nx in (x - r).max(0)..=(x + r).min(w - 1) {
                    if nx == x && ny == y {
                        continue;
                    }
                    if scores[(ny * w + nx) as usize] >= score {
                        is_max = false;
                        break 'window;
                    }
                }
            }
            if is_max {
                peaks.push((x as u32, y as u32, score));
            }
        }
    }
    peaks.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(Ordering::Equal).then_with(|| (a.1, a.0).cmp(&(b.1, b.0))));
    peaks
}
// #endregion 🔖️Nms

#[path = "🖼️thumbnail/🦀️.rs"]
pub mod thumbnail;

// #region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
// #endregion 🔖️Tests
