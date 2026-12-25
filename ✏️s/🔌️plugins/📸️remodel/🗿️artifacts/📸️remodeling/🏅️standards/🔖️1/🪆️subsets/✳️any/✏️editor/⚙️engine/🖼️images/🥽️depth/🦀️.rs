//! 🥽️ Per-pixel depth, confidence and mask readers: 16-bit gray PNG, PFM and scanline OpenEXR depth, gray PNG confidence,
//! PNG masks and the file-name rules that pair such a companion file with its frame.
//! Float depth is taken as metres and quantised to `u16`; `0` marks an invalid depth everywhere.
//! <https://openexr.com/en/latest/OpenEXRFileLayout.html>
//! <https://www.pauldebevec.com/Research/HDR/PFM/>

use semio_framework_pixels::PngSamples;

/// 📏️ Longest side of any depth, confidence or mask raster.
pub const MAXIMUM_DEPTH_SIDE: u32 = 16_384;
/// 🧮️ Largest pixel count of any depth, confidence or mask raster.
pub const MAXIMUM_DEPTH_PIXELS: usize = 16_777_216;
/// 📦️ Largest PFM or OpenEXR file read.
pub const MAXIMUM_DEPTH_FILE_BYTES: usize = 268_435_456;
/// 📐️ Metres per unit of a depth PNG without a caller's factor, and the finest step float depth is quantised to.
pub const DEFAULT_METRES_PER_UNIT: f64 = 0.001;
const MAXIMUM_EXR_CHANNELS: usize = 64;

/// 🥽️ Row-major depth raster; the depth of pixel `(x, y)` is `units[y * width + x] * metres_per_unit` metres.
#[derive(Clone, Debug, PartialEq)]
pub struct DepthMap {
    pub width: u32,
    pub height: u32,
    /// 🪜️ Metres per unit, which is also the quantisation step of float input.
    pub metres_per_unit: f64,
    /// 🕳️ `0` is an invalid depth.
    pub units: Vec<u16>,
}

impl DepthMap {
    /// 📍️ Depth in metres at `(x, y)`, `None` outside the raster or where invalid.
    pub fn metres(&self, x: u32, y: u32) -> Option<f64> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let unit = *self.units.get(y as usize * self.width as usize + x as usize)?;
        (unit != 0).then(|| f64::from(unit) * self.metres_per_unit)
    }
}

/// 🎯️ Row-major 8-bit confidence raster, `0` lowest and `255` highest.
#[derive(Clone, Debug, PartialEq)]
pub struct ConfidenceMap {
    pub width: u32,
    pub height: u32,
    pub values: Vec<u8>,
}

/// 🎭️ Row-major binary mask, `0` = ignore the pixel, `255` = use it.
#[derive(Clone, Debug, PartialEq)]
pub struct GrayMask {
    pub width: u32,
    pub height: u32,
    pub values: Vec<u8>,
}

/// ⚠️ Why a depth, confidence or mask file was refused.
#[derive(Clone, Debug, PartialEq)]
pub enum DepthError {
    /// 💔️ The bytes are not a well-formed file of their format.
    Malformed(String),
    /// 🚧️ A well-formed file using the named feature, which is not read.
    Unsupported(String),
    /// 🐘️ The raster or file exceeds its bound.
    TooLarge,
    /// 📐️ The raster and its buffer or scale do not fit together.
    Dimensions,
}

impl std::fmt::Display for DepthError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Malformed(reason) => write!(f, "depth file is malformed: {reason}"),
            Self::Unsupported(feature) => write!(f, "depth file feature is not supported: {feature}"),
            Self::TooLarge => write!(f, "depth file exceeds its size bound"),
            Self::Dimensions => write!(f, "depth dimensions or scale are invalid"),
        }
    }
}

impl std::error::Error for DepthError {}

fn malformed(reason: impl Into<String>) -> DepthError {
    DepthError::Malformed(reason.into())
}

fn unsupported(feature: impl Into<String>) -> DepthError {
    DepthError::Unsupported(feature.into())
}

fn extent(width: u64, height: u64) -> Result<usize, DepthError> {
    if width == 0 || height == 0 {
        return Err(DepthError::Dimensions);
    }
    let side = u64::from(MAXIMUM_DEPTH_SIDE);
    if width > side || height > side || width * height > MAXIMUM_DEPTH_PIXELS as u64 {
        return Err(DepthError::TooLarge);
    }
    Ok((width * height) as usize)
}

// #region 🔖️Png
fn png(bytes: &[u8]) -> Result<PngSamples, DepthError> {
    semio_framework_pixels::decode_png_samples(bytes, MAXIMUM_DEPTH_PIXELS).map_err(|error| malformed(error.to_string()))
}

/// 📥️ Reads a 16-bit grayscale depth PNG; `metres_per_unit` defaults to [`DEFAULT_METRES_PER_UNIT`].
pub fn read_depth_png(bytes: &[u8], metres_per_unit: Option<f64>) -> Result<DepthMap, DepthError> {
    let metres_per_unit = metres_per_unit.unwrap_or(DEFAULT_METRES_PER_UNIT);
    if !(metres_per_unit.is_finite() && metres_per_unit > 0.0) {
        return Err(DepthError::Dimensions);
    }
    let image = png(bytes)?;
    if (image.color_type, image.bit_depth) != (0, 16) {
        return Err(unsupported(format!("depth PNG of color type {} and bit depth {}, expected 16-bit grayscale", image.color_type, image.bit_depth)));
    }
    Ok(DepthMap { width: image.width, height: image.height, metres_per_unit, units: image.samples })
}

/// 📤️ Stores the units of `depth` as a 16-bit grayscale PNG; the caller keeps `metres_per_unit`.
pub fn encode_depth_png(depth: &DepthMap) -> Result<Vec<u8>, DepthError> {
    if extent(depth.width.into(), depth.height.into())? != depth.units.len() {
        return Err(DepthError::Dimensions);
    }
    semio_framework_pixels::encode_png_gray16(depth.width, depth.height, &depth.units).map_err(|error| malformed(error.to_string()))
}

/// 📥️ Reads an 8-bit grayscale confidence PNG, or a 16-bit one scaled to 8 bits with rounding.
pub fn read_confidence_png(bytes: &[u8]) -> Result<ConfidenceMap, DepthError> {
    let image = png(bytes)?;
    let values = match (image.color_type, image.bit_depth) {
        (0, 8) => image.samples.iter().map(|&sample| sample as u8).collect(),
        (0, 16) => image.samples.iter().map(|&sample| ((u32::from(sample) * 255 + 32_767) / 65_535) as u8).collect(),
        (color_type, bit_depth) => return Err(unsupported(format!("confidence PNG of color type {color_type} and bit depth {bit_depth}, expected 8 or 16-bit grayscale"))),
    };
    Ok(ConfidenceMap { width: image.width, height: image.height, values })
}

/// 📤️ Stores a confidence map as an 8-bit grayscale PNG.
pub fn encode_confidence_png(confidence: &ConfidenceMap) -> Result<Vec<u8>, DepthError> {
    encode_gray8(confidence.width, confidence.height, &confidence.values)
}

fn encode_gray8(width: u32, height: u32, values: &[u8]) -> Result<Vec<u8>, DepthError> {
    if extent(width.into(), height.into())? != values.len() {
        return Err(DepthError::Dimensions);
    }
    semio_framework_pixels::encode_png_gray8(width, height, values).map_err(|error| malformed(error.to_string()))
}
// #endregion 🔖️Png

// #region 🔖️Mask
fn rgba(image: &PngSamples) -> Vec<[u8; 4]> {
    let narrow = |sample: u16| match image.bit_depth {
        16 => (sample >> 8) as u8,
        8 => sample as u8,
        bits => (u32::from(sample) * 255 / ((1u32 << bits) - 1)) as u8,
    };
    let opacity = |key: [u16; 3]| if image.transparent == Some(key) { 0 } else { 255 };
    let samples = &image.samples;
    match image.color_type {
        0 => samples.iter().map(|&g| [narrow(g), narrow(g), narrow(g), opacity([g; 3])]).collect(),
        2 => samples.chunks_exact(3).map(|p| [narrow(p[0]), narrow(p[1]), narrow(p[2]), opacity([p[0], p[1], p[2]])]).collect(),
        3 => samples.iter().map(|&index| image.palette.get(usize::from(index)).copied().unwrap_or_default()).collect(),
        4 => samples.chunks_exact(2).map(|p| [narrow(p[0]), narrow(p[0]), narrow(p[0]), narrow(p[1])]).collect(),
        _ => samples.chunks_exact(4).map(|p| [narrow(p[0]), narrow(p[1]), narrow(p[2]), narrow(p[3])]).collect(),
    }
}

fn threshold(value: u8) -> u8 {
    if value >= 128 {
        255
    } else {
        0
    }
}

fn alpha_of(image: &PngSamples, pixels: &[[u8; 4]]) -> Option<GrayMask> {
    pixels.iter().any(|pixel| pixel[3] != 255).then(|| GrayMask { width: image.width, height: image.height, values: pixels.iter().map(|pixel| threshold(pixel[3])).collect() })
}

/// 🎭️ Reads a PNG mask: where the image has any non-opaque alpha, alpha `>= 128` is used, otherwise BT.601 luminance
/// `>= 128` is.
pub fn read_mask_png(bytes: &[u8]) -> Result<GrayMask, DepthError> {
    let image = png(bytes)?;
    let pixels = rgba(&image);
    Ok(alpha_of(&image, &pixels).unwrap_or_else(|| GrayMask {
        width: image.width,
        height: image.height,
        values: pixels.iter().map(|&[r, g, b, _]| threshold(((299 * u32::from(r) + 587 * u32::from(g) + 114 * u32::from(b)) / 1000) as u8)).collect(),
    }))
}

/// 🫥️ The mask a PNG photo's alpha channel (or `tRNS`) spells, `None` when it is fully opaque or not a readable PNG.
pub fn alpha_mask(png_bytes: &[u8]) -> Option<GrayMask> {
    let image = png(png_bytes).ok()?;
    alpha_of(&image, &rgba(&image))
}

/// 📤️ Stores a mask as an 8-bit grayscale PNG.
pub fn encode_mask_png(mask: &GrayMask) -> Result<Vec<u8>, DepthError> {
    encode_gray8(mask.width, mask.height, &mask.values)
}
// #endregion 🔖️Mask

// #region 🔖️Float
fn quantise(width: u32, height: u32, values: &[f32], scale: f64) -> DepthMap {
    let metres = |value: f32| {
        let metres = f64::from(value) * scale;
        (metres.is_finite() && metres > 0.0).then_some(metres)
    };
    let maximum = values.iter().filter_map(|&value| metres(value)).fold(0.0, f64::max);
    let metres_per_unit = (maximum / f64::from(u16::MAX)).max(DEFAULT_METRES_PER_UNIT);
    let units = values.iter().map(|&value| metres(value).map_or(0, |metres| (metres / metres_per_unit).round().clamp(1.0, f64::from(u16::MAX)) as u16)).collect();
    DepthMap { width, height, metres_per_unit, units }
}

/// 📥️ Reads a single-channel PFM (`Pf`) of either endianness, rows stored bottom to top, samples multiplied by the
/// absolute header scale and then quantised.
pub fn read_depth_pfm(bytes: &[u8]) -> Result<DepthMap, DepthError> {
    if bytes.len() > MAXIMUM_DEPTH_FILE_BYTES {
        return Err(DepthError::TooLarge);
    }
    let mut at = 0;
    let mut token = || {
        while bytes.get(at).is_some_and(u8::is_ascii_whitespace) {
            at += 1;
        }
        let start = at;
        while at - start < 32 && bytes.get(at).is_some_and(|byte| !byte.is_ascii_whitespace()) {
            at += 1;
        }
        std::str::from_utf8(&bytes[start..at]).ok().filter(|token| !token.is_empty()).ok_or_else(|| malformed("PFM header is incomplete"))
    };
    match token()? {
        "Pf" => {}
        "PF" => return Err(unsupported("PFM colour (PF)")),
        _ => return Err(malformed("not a PFM file")),
    }
    let width: u64 = token()?.parse().map_err(|_| malformed("PFM width"))?;
    let height: u64 = token()?.parse().map_err(|_| malformed("PFM height"))?;
    let scale: f64 = token()?.parse().map_err(|_| malformed("PFM scale"))?;
    if !(scale.is_finite() && scale != 0.0) {
        return Err(malformed("PFM scale"));
    }
    let pixels = extent(width, height)?;
    if !bytes.get(at).is_some_and(u8::is_ascii_whitespace) {
        return Err(malformed("PFM header is incomplete"));
    }
    let crlf = bytes[at..].starts_with(b"\r\n") && bytes.len() - at == pixels * 4 + 2;
    let body = &bytes[at + if crlf { 2 } else { 1 }..];
    if body.len() != pixels * 4 {
        return Err(malformed("PFM raster length does not match its dimensions"));
    }
    let little = scale < 0.0;
    let values: Vec<f32> = body
        .chunks_exact(width as usize * 4)
        .rev()
        .flat_map(|row| row.chunks_exact(4))
        .map(|sample| {
            let sample = [sample[0], sample[1], sample[2], sample[3]];
            if little {
                f32::from_le_bytes(sample)
            } else {
                f32::from_be_bytes(sample)
            }
        })
        .collect();
    Ok(quantise(width as u32, height as u32, &values, scale.abs()))
}
// #endregion 🔖️Float

// #region 🔖️Exr
struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, count: usize) -> Result<&'a [u8], DepthError> {
        let end = self.at.checked_add(count).filter(|&end| end <= self.bytes.len()).ok_or_else(|| malformed("OpenEXR file is truncated"))?;
        let taken = &self.bytes[self.at..end];
        self.at = end;
        Ok(taken)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], DepthError> {
        let mut out = [0; N];
        out.copy_from_slice(self.take(N)?);
        Ok(out)
    }

    fn int(&mut self) -> Result<i32, DepthError> {
        self.array().map(i32::from_le_bytes)
    }

    fn name(&mut self) -> Result<&'a [u8], DepthError> {
        let rest = &self.bytes[self.at..];
        let length = rest.iter().take(256).position(|&byte| byte == 0).ok_or_else(|| malformed("OpenEXR name is unterminated"))?;
        self.at += length + 1;
        Ok(&rest[..length])
    }
}

struct Channel<'a> {
    name: &'a [u8],
    pixel_type: i32,
}

#[derive(Clone, Copy, PartialEq)]
enum Compression {
    None,
    Rle,
    Zips,
    Zip,
}

struct ExrHeader<'a> {
    channels: Vec<Channel<'a>>,
    compression: Compression,
    width: u32,
    height: u32,
    first_line: i64,
}

fn channel_list(value: &[u8]) -> Result<Vec<Channel<'_>>, DepthError> {
    let mut reader = Reader { bytes: value, at: 0 };
    let mut channels = Vec::new();
    loop {
        let name = reader.name()?;
        if name.is_empty() {
            return Ok(channels);
        }
        if channels.len() == MAXIMUM_EXR_CHANNELS {
            return Err(unsupported("more than 64 channels"));
        }
        let pixel_type = reader.int()?;
        reader.take(4)?;
        let sampling = (reader.int()?, reader.int()?);
        if !(0..=2).contains(&pixel_type) {
            return Err(malformed("OpenEXR channel pixel type"));
        }
        if sampling != (1, 1) {
            return Err(unsupported("subsampled channels"));
        }
        channels.push(Channel { name, pixel_type });
    }
}

fn exr_header<'a>(reader: &mut Reader<'a>) -> Result<ExrHeader<'a>, DepthError> {
    if reader.take(4)? != [0x76, 0x2f, 0x31, 0x01] {
        return Err(malformed("not an OpenEXR file"));
    }
    let version = u32::from_le_bytes(reader.array()?);
    if version & 0xff != 2 {
        return Err(unsupported(format!("OpenEXR version {}", version & 0xff)));
    }
    for (flag, feature) in [(0x200, "tiled images"), (0x800, "deep data"), (0x1000, "multi-part files")] {
        if version & flag != 0 {
            return Err(unsupported(feature));
        }
    }
    if version & !0x1eff != 0 {
        return Err(unsupported("unknown version flags"));
    }
    let (mut channels, mut compression, mut window) = (None, None, None);
    loop {
        let name = reader.name()?;
        if name.is_empty() {
            break;
        }
        reader.name()?;
        let size = usize::try_from(reader.int()?).map_err(|_| malformed("OpenEXR attribute size"))?;
        let value = reader.take(size)?;
        match name {
            b"channels" => channels = Some(channel_list(value)?),
            b"compression" => {
                compression = Some(match value {
                    [0] => Compression::None,
                    [1] => Compression::Rle,
                    [2] => Compression::Zips,
                    [3] => Compression::Zip,
                    [4] => return Err(unsupported("PIZ compression")),
                    [5] => return Err(unsupported("PXR24 compression")),
                    [6 | 7] => return Err(unsupported("B44 compression")),
                    [8 | 9] => return Err(unsupported("DWA compression")),
                    _ => return Err(unsupported("unknown compression")),
                });
            }
            b"dataWindow" => {
                let mut bounds = Reader { bytes: value, at: 0 };
                window = Some([bounds.int()?, bounds.int()?, bounds.int()?, bounds.int()?].map(i64::from));
            }
            _ => {}
        }
    }
    let (Some(channels), Some(compression), Some([left, top, right, bottom])) = (channels, compression, window) else {
        return Err(malformed("OpenEXR header lacks channels, compression or dataWindow"));
    };
    let (width, height) = (right - left + 1, bottom - top + 1);
    if width <= 0 || height <= 0 {
        return Err(malformed("OpenEXR dataWindow is empty"));
    }
    extent(width as u64, height as u64)?;
    Ok(ExrHeader { channels, compression, width: width as u32, height: height as u32, first_line: top })
}

fn run_length_decode(packed: &[u8], length: usize) -> Result<Vec<u8>, DepthError> {
    let mut reader = Reader { bytes: packed, at: 0 };
    let mut out = Vec::with_capacity(length);
    while reader.at < packed.len() {
        let [count] = reader.array::<1>()?;
        let count = i8::from_le_bytes([count]);
        let run = if count < 0 { usize::from(count.unsigned_abs()) } else { count as usize + 1 };
        if run > length - out.len() {
            return Err(malformed("OpenEXR run exceeds its block"));
        }
        if count < 0 {
            out.extend_from_slice(reader.take(run)?);
        } else {
            let [value] = reader.array::<1>()?;
            out.resize(out.len() + run, value);
        }
    }
    Ok(out)
}

fn unpredict(mut bytes: Vec<u8>) -> Vec<u8> {
    for index in 1..bytes.len() {
        bytes[index] = bytes[index - 1].wrapping_add(bytes[index]).wrapping_sub(128);
    }
    let (first, second) = bytes.split_at(bytes.len().div_ceil(2));
    (0..bytes.len()).map(|index| if index % 2 == 0 { first[index / 2] } else { second[index / 2] }).collect()
}

fn half(bits: u16) -> f32 {
    let sign = if bits & 0x8000 == 0 { 1.0 } else { -1.0 };
    let mantissa = f32::from(bits & 0x3ff);
    match (bits >> 10) & 0x1f {
        0 => sign * mantissa * 2f32.powi(-24),
        31 if mantissa == 0.0 => sign * f32::INFINITY,
        31 => f32::NAN,
        exponent => sign * (1024.0 + mantissa) * 2f32.powi(i32::from(exponent) - 25),
    }
}

/// 📥️ Reads the `Z`, `depth.Z`, `Y` or `R` channel (in that preference) of a single-part scanline OpenEXR with FLOAT or
/// HALF samples and NONE, RLE, ZIPS or ZIP compression, then quantises it.
pub fn read_depth_exr(bytes: &[u8]) -> Result<DepthMap, DepthError> {
    if bytes.len() > MAXIMUM_DEPTH_FILE_BYTES {
        return Err(DepthError::TooLarge);
    }
    let mut reader = Reader { bytes, at: 0 };
    let header = exr_header(&mut reader)?;
    let selected = [&b"Z"[..], b"depth.Z", b"Y", b"R"]
        .iter()
        .find_map(|wanted| header.channels.iter().position(|channel| channel.name == *wanted))
        .ok_or_else(|| unsupported("no Z, depth.Z, Y or R channel"))?;
    let pixel_type = header.channels[selected].pixel_type;
    if pixel_type == 0 {
        return Err(unsupported("UINT depth channel"));
    }
    let size = |pixel_type: i32| if pixel_type == 1 { 2 } else { 4 };
    let (width, height) = (header.width as usize, header.height as usize);
    let before: usize = header.channels[..selected].iter().map(|channel| size(channel.pixel_type) * width).sum();
    let line: usize = header.channels.iter().map(|channel| size(channel.pixel_type) * width).sum();
    let block_lines = if header.compression == Compression::Zip { 16 } else { 1 };
    let blocks = height.div_ceil(block_lines);
    let table = reader.take(blocks * 8)?;
    let mut seen = vec![false; blocks];
    let mut values = vec![0.0f32; width * height];
    for entry in table.chunks_exact(8) {
        let mut offset = [0; 8];
        offset.copy_from_slice(entry);
        let at = usize::try_from(u64::from_le_bytes(offset)).ok().filter(|&at| at <= bytes.len()).ok_or_else(|| malformed("OpenEXR block offset"))?;
        let mut block = Reader { bytes, at };
        let first = i64::from(block.int()?) - header.first_line;
        let first = usize::try_from(first).ok().filter(|&first| first < height && first % block_lines == 0).ok_or_else(|| malformed("OpenEXR block line"))?;
        if std::mem::replace(&mut seen[first / block_lines], true) {
            return Err(malformed("OpenEXR block is repeated"));
        }
        let lines = block_lines.min(height - first);
        let length = line * lines;
        let stored = usize::try_from(block.int()?).map_err(|_| malformed("OpenEXR block size"))?;
        let stored = block.take(stored)?;
        let raw = match header.compression {
            _ if stored.len() == length => stored.to_vec(),
            _ if stored.len() > length => return Err(malformed("OpenEXR block is longer than its lines")),
            Compression::None => return Err(malformed("OpenEXR block is shorter than its lines")),
            Compression::Rle => unpredict(run_length_decode(stored, length)?),
            Compression::Zips | Compression::Zip => unpredict(semio_framework_pixels::inflate_zlib(stored, length).map_err(|error| malformed(error.to_string()))?),
        };
        if raw.len() != length {
            return Err(malformed("OpenEXR block inflates to the wrong length"));
        }
        for (row, samples) in raw.chunks_exact(line).zip(values[first * width..(first + lines) * width].chunks_exact_mut(width)) {
            let stored = &row[before..before + size(pixel_type) * width];
            for (value, sample) in samples.iter_mut().zip(stored.chunks_exact(size(pixel_type))) {
                *value = match *sample {
                    [low, high] => half(u16::from_le_bytes([low, high])),
                    [a, b, c, d] => f32::from_le_bytes([a, b, c, d]),
                    _ => 0.0,
                };
            }
        }
    }
    Ok(quantise(header.width, header.height, &values, 1.0))
}
// #endregion 🔖️Exr

// #region 🔖️Names
/// 🏷️ What a companion file of a frame holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompanionKind {
    Mask,
    Depth,
    Confidence,
}

/// 🤝️ A companion file's kind and the frame stem it names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Companion {
    pub kind: CompanionKind,
    pub stem: String,
}

static SUFFIXES: [(&str, CompanionKind); 10] = [
    (".mask", CompanionKind::Mask),
    ("_mask", CompanionKind::Mask),
    (".depth", CompanionKind::Depth),
    ("_depth", CompanionKind::Depth),
    (".conf", CompanionKind::Confidence),
    ("_conf", CompanionKind::Confidence),
    (".confidence", CompanionKind::Confidence),
    ("_confidence", CompanionKind::Confidence),
    (".confidences", CompanionKind::Confidence),
    ("_confidences", CompanionKind::Confidence),
];

static FOLDERS: [(&str, CompanionKind); 7] = [
    ("masks", CompanionKind::Mask),
    ("depth", CompanionKind::Depth),
    ("depths", CompanionKind::Depth),
    ("conf", CompanionKind::Confidence),
    ("confs", CompanionKind::Confidence),
    ("confidence", CompanionKind::Confidence),
    ("confidences", CompanionKind::Confidence),
];

/// 🔎️ Decides from a path alone whether it is a mask, depth or confidence file and of which frame stem. A name suffix
/// beats a folder, an inner folder beats an outer one, and `.pfm` and `.exr` are depth unless named otherwise. Masks and
/// confidences are PNG only.
pub fn classify_companion(path: &str) -> Option<Companion> {
    let mut parts = path.rsplit(['/', '\\']);
    let (stem, extension) = parts.next()?.rsplit_once('.')?;
    let extension = extension.to_ascii_lowercase();
    let float = matches!(extension.as_str(), "pfm" | "exr");
    let png = extension == "png";
    if !png && !float {
        return None;
    }
    let readable = |kind: CompanionKind| png || kind == CompanionKind::Depth;
    let lower = stem.to_ascii_lowercase();
    let named = SUFFIXES.iter().find(|(suffix, kind)| readable(*kind) && lower.ends_with(suffix)).map(|&(suffix, kind)| (kind, &stem[..stem.len() - suffix.len()]));
    let (kind, stem) = named
        .or_else(|| parts.find_map(|folder| FOLDERS.iter().find(|(name, kind)| readable(*kind) && folder.eq_ignore_ascii_case(name))).map(|&(_, kind)| (kind, stem)))
        .or_else(|| float.then_some((CompanionKind::Depth, stem)))?;
    (!stem.is_empty()).then(|| Companion { kind, stem: stem.to_string() })
}

fn only_match(names: &[String], matches: impl Fn(&str) -> bool) -> Option<Option<usize>> {
    let mut found = names.iter().enumerate().filter(|(_, name)| matches(name)).map(|(index, _)| index);
    let first = found.next()?;
    Some(found.next().is_none().then_some(first))
}

/// 🧷️ Index of the one frame a companion stem names, compared case-insensitively against the frame file names, first
/// with their extension and then without; `None` when no frame or more than one does.
pub fn match_companion_stem(stem: &str, frame_names: &[&str]) -> Option<usize> {
    let wanted = stem.to_lowercase();
    let names: Vec<String> = frame_names.iter().map(|path| path.rsplit(['/', '\\']).next().unwrap_or(path).to_lowercase()).collect();
    only_match(&names, |name| name == wanted)
        .or_else(|| only_match(&names, |name| name.rsplit_once('.').is_some_and(|(bare, _)| bare == wanted)))
        .flatten()
}
// #endregion 🔖️Names

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
