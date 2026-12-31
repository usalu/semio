//! 📷️ Ordinary photos at import: the EXIF facts of a JPEG or PNG, the focal length they imply in pixels, the upright
//! orientation and an area-averaged resize. <https://www.cipa.jp/std/documents/e/DC-008-2012_E.pdf>

use super::*;

#[path = "🛰️capture-metadata/🦀️.rs"]
mod capture_metadata;
pub use capture_metadata::*;

/// 📐️ Diagonal of the 36 × 24 mm frame. `FocalLengthIn35mmFilm` is converted along the diagonals (CIPA DCG-001), not the
/// 36 mm width: on a 4:3 photo the two conventions differ by 4 %. <https://en.wikipedia.org/wiki/35_mm_equivalent_focal_length>
const FULL_FRAME_DIAGONAL_MM: f64 = 43.266_615_305_567_87;
/// 🧱️ Entries read per directory; real cameras write a few dozen.
const MAX_DIRECTORY_ENTRIES: usize = 512;
/// 🚧️ Focal ratios a file may state: below lies only a circular fisheye, above a lens no hand-held capture uses.
const PLAUSIBLE_FOCAL_RATIO: std::ops::RangeInclusive<f64> = 0.3..=12.0;
/// 🎚️ Focal lengths of equal rasters that differ by less than this share belong to one camera.
pub const SAME_LENS_TOLERANCE: f64 = 0.02;

/// 🏷️ EXIF facts of one photo; an absent or unreadable tag stays `None` and the orientation stays `1`.
#[derive(Clone, Debug, PartialEq)]
pub struct PhotoMetadata {
    pub orientation: u8,
    pub make: Option<String>,
    pub model: Option<String>,
    pub focal_length_mm: Option<f64>,
    pub focal_length_35mm: Option<f64>,
    pub focal_plane_pixels_per_mm: Option<f64>,
    pub capture_long_edge: Option<u32>,
    pub digital_zoom: Option<f64>,
}

impl Default for PhotoMetadata {
    #[inline]
    fn default() -> Self {
        Self { orientation: 1, make: None, model: None, focal_length_mm: None, focal_length_35mm: None, focal_plane_pixels_per_mm: None, capture_long_edge: None, digital_zoom: None }
    }
}

impl PhotoMetadata {
    /// 🔖️ Camera name as `make model`, without repeating a make the model already starts with.
    #[inline]
    pub fn camera_name(&self) -> Option<String> {
        match (&self.make, &self.model) {
            (Some(make), Some(model)) if model.starts_with(make.as_str()) => Some(model.clone()),
            (Some(make), Some(model)) => Some(format!("{make} {model}")),
            (make, model) => model.clone().or_else(|| make.clone()),
        }
    }

    /// 🔭️ Focal length in pixels of the stored raster: from the 35 mm equivalent, else from the focal length, the sensor
    /// resolution of the capture (`ExifImageWidth`/`Height`, else the `source` size) and the digital zoom, which the
    /// equivalent already includes. `None` when the file states neither or only implausible values.
    #[inline]
    pub fn focal_length_pixels(&self, source: (u32, u32), stored: (u32, u32)) -> Option<f64> {
        let diagonal = f64::from(stored.0).hypot(f64::from(stored.1));
        let long_edge = f64::from(stored.0.max(stored.1));
        let from_equivalent = self.focal_length_35mm.map(|millimetres| millimetres / FULL_FRAME_DIAGONAL_MM * diagonal);
        let capture = f64::from(self.capture_long_edge.unwrap_or_else(|| source.0.max(source.1)));
        let from_sensor = self.focal_length_mm.zip(self.focal_plane_pixels_per_mm).filter(|_| capture > 0.0).map(|(millimetres, per_millimetre)| millimetres * per_millimetre * self.digital_zoom.unwrap_or(1.0) * long_edge / capture);
        [from_equivalent, from_sensor].into_iter().flatten().find(|pixels| PLAUSIBLE_FOCAL_RATIO.contains(&(pixels / long_edge)))
    }
}

struct Tiff<'a> {
    bytes: &'a [u8],
    little: bool,
}

impl<'a> Tiff<'a> {
    fn open(bytes: &'a [u8]) -> Option<Self> {
        let little = match bytes.get(..2) {
            Some(b"II") => true,
            Some(b"MM") => false,
            _ => return None,
        };
        Some(Self { bytes, little })
    }

    /// ➗️ The unsigned rational at `at`; zero is a value.
    fn ratio(&self, at: usize) -> Option<f64> {
        let denominator = self.u32(at.checked_add(4)?)?;
        (denominator != 0).then_some(())?;
        Some(f64::from(self.u32(at)?) / f64::from(denominator))
    }

    fn u16(&self, at: usize) -> Option<u16> {
        let pair: [u8; 2] = self.bytes.get(at..at.checked_add(2)?)?.try_into().ok()?;
        Some(if self.little { u16::from_le_bytes(pair) } else { u16::from_be_bytes(pair) })
    }

    fn u32(&self, at: usize) -> Option<u32> {
        let quad: [u8; 4] = self.bytes.get(at..at.checked_add(4)?)?.try_into().ok()?;
        Some(if self.little { u32::from_le_bytes(quad) } else { u32::from_be_bytes(quad) })
    }

    /// 🗂️ `(tag, type, count, value offset)` of every entry of the directory at `at`.
    fn directory(&self, at: usize) -> impl Iterator<Item = (u16, u16, usize, usize)> + '_ {
        let entries = usize::from(self.u16(at).unwrap_or(0)).min(MAX_DIRECTORY_ENTRIES);
        (0..entries).filter_map(move |index| {
            let entry = at.checked_add(2 + index * 12)?;
            let inline = entry.checked_add(8)?;
            let (tag, kind, count) = (self.u16(entry)?, self.u16(inline - 6)?, self.u32(inline - 4)? as usize);
            let size = count.checked_mul(match kind {
                3 => 2,
                4 => 4,
                5 | 10 => 8,
                _ => 1,
            })?;
            let value = if size <= 4 { inline } else { self.u32(inline)? as usize };
            Some((tag, kind, count, value))
        })
    }

    fn integer(&self, kind: u16, at: usize) -> Option<u32> {
        match kind {
            3 => self.u16(at).map(u32::from),
            4 => self.u32(at),
            _ => None,
        }
    }

    fn positive(&self, kind: u16, at: usize) -> Option<f64> {
        let value = match kind {
            5 => self.ratio(at)?,
            _ => f64::from(self.integer(kind, at)?),
        };
        (value > 0.0).then_some(value)
    }

    fn text(&self, count: usize, at: usize) -> Option<String> {
        let bytes = self.bytes.get(at..at.checked_add(count.min(128))?)?;
        let text = String::from_utf8_lossy(bytes.split(|&byte| byte == 0).next()?).trim().to_string();
        (!text.is_empty()).then_some(text)
    }
}

/// 🔎️ The TIFF structure inside the first `APP1` Exif segment before the image data.
fn exif_payload(jpeg: &[u8]) -> Option<&[u8]> {
    let mut at = 2usize;
    jpeg.starts_with(&[0xFF, 0xD8]).then_some(())?;
    loop {
        while jpeg.get(at) == Some(&0xFF) && jpeg.get(at + 1) == Some(&0xFF) {
            at += 1;
        }
        let (&0xFF, &marker) = (jpeg.get(at)?, jpeg.get(at + 1)?) else { return None };
        if marker == 0xDA || marker == 0xD9 {
            return None;
        }
        let length = usize::from(u16::from_be_bytes([*jpeg.get(at + 2)?, *jpeg.get(at + 3)?]));
        let segment = jpeg.get(at + 4..(at + 2).checked_add(length)?)?;
        if marker == 0xE1 && segment.starts_with(b"Exif\0\0") {
            return segment.get(6..);
        }
        at += 2 + length;
    }
}

/// 🔎️ The TIFF structure inside the first `eXIf` chunk of a PNG.
fn png_exif_payload(png: &[u8]) -> Option<&[u8]> {
    let mut at = 8usize;
    png.starts_with(b"\x89PNG\r\n\x1a\n").then_some(())?;
    loop {
        let header = png.get(at..at.checked_add(8)?)?;
        let length = u32::from_be_bytes([header[0], header[1], header[2], header[3]]) as usize;
        let end = (at + 8).checked_add(length)?;
        match &header[4..] {
            b"eXIf" => return png.get(at + 8..end),
            b"IEND" => return None,
            _ => at = end.checked_add(4)?,
        }
    }
}

/// 📥️ Reads orientation, camera and focal tags of a JPEG or PNG; any other or damaged input yields the default.
pub fn read_photo_metadata(photo: &[u8]) -> PhotoMetadata {
    let mut metadata = PhotoMetadata::default();
    let Some(bytes) = exif_payload(photo).or_else(|| png_exif_payload(photo)) else { return metadata };
    let Some(tiff) = Tiff::open(bytes) else { return metadata };
    let Some(first) = tiff.u32(4) else { return metadata };
    let mut exif_directory = None;
    for (tag, kind, count, value) in tiff.directory(first as usize) {
        match tag {
            0x010F => metadata.make = tiff.text(count, value),
            0x0110 => metadata.model = tiff.text(count, value),
            0x0112 => metadata.orientation = tiff.integer(kind, value).filter(|orientation| (1..=8).contains(orientation)).map_or(1, |orientation| orientation as u8),
            0x8769 => exif_directory = tiff.integer(kind, value),
            _ => {}
        }
    }
    let Some(exif_directory) = exif_directory else { return metadata };
    let (mut resolution, mut vertical_resolution, mut unit, mut width, mut height) = (None, None, 2, None, None);
    for (tag, kind, _, value) in tiff.directory(exif_directory as usize) {
        match tag {
            0x920A => metadata.focal_length_mm = tiff.positive(kind, value),
            0xA405 => metadata.focal_length_35mm = tiff.positive(kind, value),
            0xA20E => resolution = tiff.positive(kind, value),
            0xA20F => vertical_resolution = tiff.positive(kind, value),
            0xA404 => metadata.digital_zoom = tiff.positive(kind, value),
            0xA210 => unit = tiff.integer(kind, value).unwrap_or(2),
            0xA002 => width = tiff.integer(kind, value),
            0xA003 => height = tiff.integer(kind, value),
            _ => {}
        }
    }
    let millimetres_per_unit = match unit {
        3 => 10.0,
        4 => 1.0,
        5 => 0.001,
        _ => 25.4,
    };
    metadata.focal_plane_pixels_per_mm = resolution.or(vertical_resolution).map(|pixels| pixels / millimetres_per_unit);
    metadata.capture_long_edge = width.max(height).filter(|edge| *edge > 0);
    metadata
}

/// 🔃️ The upright raster of an image stored with the EXIF `orientation` (`1..=8`; anything else is kept).
pub fn apply_orientation(image: ImageRgba8, orientation: u8) -> ImageRgba8 {
    if !(2..=8).contains(&orientation) {
        return image;
    }
    let (width, height) = (image.width as usize, image.height as usize);
    let (out_width, out_height) = if orientation >= 5 { (height, width) } else { (width, height) };
    let mut data = vec![0u8; image.data.len()];
    for y in 0..out_height {
        for x in 0..out_width {
            let (sx, sy) = match orientation {
                2 => (width - 1 - x, y),
                3 => (width - 1 - x, height - 1 - y),
                4 => (x, height - 1 - y),
                5 => (y, x),
                6 => (y, height - 1 - x),
                7 => (width - 1 - y, height - 1 - x),
                _ => (width - 1 - y, x),
            };
            data[(y * out_width + x) * 4..][..4].copy_from_slice(&image.data[(sy * width + sx) * 4..][..4]);
        }
    }
    ImageRgba8 { width: out_width as u32, height: out_height as u32, data }
}

/// 🎥️ One raster and the focal length in its pixels, as a stream's camera or a picked photo states them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub width: u32,
    pub height: u32,
    pub focal_pixels: Option<f64>,
}

/// 🧲️ Which of `streams` takes `photo`: with a stated focal length the first of the same raster whose camera agrees with
/// it, without one the first of the same raster, else the first without a camera. `None` asks for a stream of its own.
pub fn matching_shot(streams: &[Shot], photo: Shot) -> Option<usize> {
    let same_raster = |stream: &Shot| (stream.width, stream.height) == (photo.width, photo.height);
    match photo.focal_pixels {
        Some(focal) => streams.iter().position(|stream| same_raster(stream) && stream.focal_pixels.is_some_and(|other| (focal - other).abs() <= other * SAME_LENS_TOLERANCE)),
        None => streams.iter().position(same_raster).or_else(|| streams.iter().position(|stream| stream.focal_pixels.is_none())),
    }
}

/// 📏️ The largest size of the same aspect within `long_edge` and `pixels`; never larger than the source.
#[inline]
pub fn fitted_size(width: u32, height: u32, long_edge: u32, pixels: usize) -> (u32, u32) {
    let by_edge = f64::from(long_edge.max(1)) / f64::from(width.max(height).max(1));
    let by_area = (pixels as f64 / (f64::from(width) * f64::from(height)).max(1.0)).sqrt();
    let scale = by_edge.min(by_area).min(1.0);
    if scale >= 1.0 {
        return (width, height);
    }
    (((f64::from(width) * scale).floor() as u32).max(1), ((f64::from(height) * scale).floor() as u32).max(1))
}

/// 🔽️ Area-averaged resize: every output pixel is the mean of the source area it covers.
pub fn resize_area(image: &ImageRgba8, width: u32, height: u32) -> ImageRgba8 {
    let spans = |source: u32, target: u32| -> Vec<(usize, Vec<f64>)> {
        let step = f64::from(source) / f64::from(target.max(1));
        (0..target)
            .map(|index| {
                let (from, to) = (f64::from(index) * step, (f64::from(index + 1) * step).min(f64::from(source)));
                let first = from.floor() as usize;
                let weights = (first..(to.ceil() as usize).min(source as usize)).map(|at| ((at + 1) as f64).min(to) - (at as f64).max(from)).collect();
                (first, weights)
            })
            .collect()
    };
    let (columns, rows) = (spans(image.width, width), spans(image.height, height));
    let mut out = ImageRgba8::new(width, height);
    for (y, (top, row_weights)) in rows.iter().enumerate() {
        for (x, (left, column_weights)) in columns.iter().enumerate() {
            let (mut sum, mut area) = ([0f64; 4], 0f64);
            for (dy, row_weight) in row_weights.iter().enumerate() {
                for (dx, column_weight) in column_weights.iter().enumerate() {
                    let weight = row_weight * column_weight;
                    let at = ((top + dy) * image.width as usize + left + dx) * 4;
                    for (channel, total) in sum.iter_mut().enumerate() {
                        *total += weight * f64::from(image.data[at + channel]);
                    }
                    area += weight;
                }
            }
            for (channel, total) in sum.iter().enumerate() {
                out.data[(y * width as usize + x) * 4 + channel] = (total / area).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    out
}

/// 🗜️ The JPEG of `image` at the highest of the given qualities that fits `max_bytes`, shrinking further when none does.
pub fn encode_jpeg_within(image: ImageRgba8, max_bytes: usize) -> (Vec<u8>, u32, u32) {
    let (bytes, image) = encode_jpeg_within_raster(image, max_bytes);
    (bytes, image.width, image.height)
}

/// 🖼️ Encodes a bounded JPEG and returns the exact raster used for its final encoding.
pub fn encode_jpeg_within_raster(image: ImageRgba8, max_bytes: usize) -> (Vec<u8>, ImageRgba8) {
    let mut image = image;
    loop {
        for quality in [92, 88, 85, 80, 75, 68, 60] {
            let bytes = encode_jpeg(&image, quality);
            if bytes.len() <= max_bytes || (image.width <= 8 && image.height <= 8) {
                return (bytes, image);
            }
        }
        let (width, height) = ((image.width * 9 / 10).max(1), (image.height * 9 / 10).max(1));
        image = resize_area(&image, width, height);
    }
}

/// 🧾️ A picked still made ready for the engine: upright, within the raster limits, with the camera facts of the file.
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub struct PreparedPhoto {
    pub bytes: Vec<u8>,
    pub mime: String,
    pub width: u32,
    pub height: u32,
    pub camera_name: Option<String>,
    pub focal_pixels: Option<f64>,
    /// 📉️ The upright size of the picked file when the stored raster is smaller.
    pub reduced_from: Option<(u32, u32)>,
}

/// 📥️ Decodes a JPEG or PNG still, turns it upright and shrinks it to `long_edge` and `pixels`; a JPEG is decoded at the
/// strongest DCT-domain reduction that still covers that size. The file is kept byte for
/// byte when it already is upright, small enough and within [`MAX_JPEG_COMPRESSED_BYTES`]; a still of either format that
/// would be stored above that bound is stored as a JPEG, so a still longer than a JPEG can be (65535 px) is refused.
pub fn prepare_photo(bytes: Vec<u8>, mime: &str, long_edge: u32, pixels: usize) -> Result<PreparedPhoto, ImageError> {
    prepare_photo_with_raster(bytes, mime, long_edge, pixels).map(|(photo, _)| photo)
}

/// 📷️ Prepares a photo and returns its already-decoded, upright stored raster for incremental thumbnail work.
pub fn prepare_photo_with_raster(bytes: Vec<u8>, _mime: &str, long_edge: u32, pixels: usize) -> Result<(PreparedPhoto, ImageRgba8), ImageError> {
    let jpeg = bytes.starts_with(&[0xff, 0xd8]);
    let mime = if jpeg { "image/jpeg" } else { "image/png" };
    let metadata = read_photo_metadata(&bytes);
    let png_image = if jpeg { None } else { Some(decode_png(&bytes)?) };
    let source = match &png_image {
        Some(image) => (image.width, image.height),
        None => jpeg_size(&bytes)?,
    };
    if source.0 == 0 || source.1 == 0 || source.0.max(source.1) > u32::from(u16::MAX) {
        return Err(ImageError::Dimensions);
    }
    let edge = if long_edge == 0 { u32::MAX } else { long_edge };
    let target = fitted_size(source.0, source.1, edge, pixels);
    let image = match png_image {
        Some(image) => image,
        None => decode_jpeg_covering(&bytes, source, target)?,
    };
    let camera_name = metadata.camera_name();
    let upright_source = if metadata.orientation >= 5 { (source.1, source.0) } else { source };
    if metadata.orientation == 1 && target == source && bytes.len() <= MAX_JPEG_COMPRESSED_BYTES {
        let focal_pixels = metadata.focal_length_pixels(source, source);
        return Ok((PreparedPhoto { bytes, mime: mime.to_string(), width: source.0, height: source.1, camera_name, focal_pixels, reduced_from: None }, image));
    }
    let resized = if target == (image.width, image.height) { image } else { resize_area(&image, target.0, target.1) };
    let upright = apply_orientation(resized, metadata.orientation);
    let png = if jpeg { None } else { Some(encode_png(&upright)?).filter(|encoded| encoded.len() <= MAX_JPEG_COMPRESSED_BYTES) };
    let (bytes, mime, upright) = match png {
        Some(bytes) => (bytes, "image/png", upright),
        None => {
            let (bytes, image) = encode_jpeg_within_raster(upright, MAX_JPEG_COMPRESSED_BYTES);
            (bytes, "image/jpeg", image)
        }
    };
    let (width, height) = (upright.width, upright.height);
    let focal_pixels = metadata.focal_length_pixels(source, (width, height));
    let reduced_from = ((width, height) != upright_source).then_some(upright_source);
    Ok((PreparedPhoto { bytes, mime: mime.to_string(), width, height, camera_name, focal_pixels, reduced_from }, upright))
}
