//! 🧼️ Lossless removal of private metadata from an encoded picture, the twin of `🟦️.ts`: position, serial numbers, owner,
//! thumbnails, XMP, IPTC and comments go; compressed picture data stays byte for byte; what changes the look (orientation,
//! colour profile and gamma, density, transparency, animation) stays. JPEG, PNG, WebP and GIF; other bytes are unchanged.
//! A broken part is dropped, never reported.

use crate::{encoded_orientation, tiff_orientation, Orientation};
use semio_framework_value::ByteReadSource;

/// 📏️ The most runs a cleaned file is made of; a file that would need more is cut there.
pub const METADATA_PART_LIMIT: usize = 65_536;

const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
const PNG_KEPT: [&[u8]; 14] = [b"tRNS", b"cHRM", b"gAMA", b"iCCP", b"sBIT", b"sRGB", b"cICP", b"mDCv", b"cLLi", b"bKGD", b"pHYs", b"acTL", b"fcTL", b"fdAT"];
const WEBP_KEPT: [&[u8]; 7] = [b"VP8 ", b"VP8L", b"VP8X", b"ALPH", b"ANIM", b"ANMF", b"ICCP"];
const WEBP_FRAME_KEPT: [&[u8]; 3] = [b"VP8 ", b"VP8L", b"ALPH"];
const GIF_APPLICATIONS: [&[u8]; 3] = [b"NETSCAPE2.0", b"ANIMEXTS1.0", b"ICCRGBG1012"];

/// 🧩️ One run of the cleaned file: a kept range of the source, or bytes written anew.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImagePart {
    Kept { start: usize, end: usize },
    Written(Vec<u8>),
}

impl ImagePart {
    fn len(&self) -> usize {
        match self {
            Self::Kept { start, end } => end - start,
            Self::Written(bytes) => bytes.len(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Format {
    Jpeg,
    Png,
    Webp,
    Gif,
    Other,
}

#[derive(Clone, Copy)]
struct Density {
    x: [u32; 2],
    y: [u32; 2],
    unit: u16,
}

fn word16(bytes: &[u8], at: usize) -> usize {
    usize::from(u16::from_be_bytes([bytes[at], bytes[at + 1]]))
}

fn word32(bytes: &[u8], at: usize) -> usize {
    u32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]) as usize
}

fn little32(bytes: &[u8], at: usize) -> usize {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]) as usize
}

fn starts(bytes: &[u8], at: usize, prefix: &[u8]) -> bool {
    bytes.get(at..).is_some_and(|rest| rest.starts_with(prefix))
}

fn crc32(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(u32::MAX, |value, byte| (0..8).fold(value ^ u32::from(*byte), |value, _| if value & 1 == 1 { (value >> 1) ^ 0xedb8_8320 } else { value >> 1 }))
}

/// 🏷️ A little-endian TIFF block holding only the orientation (when it turns the picture) and the density (when given).
fn minimal_exif(orientation: Orientation, density: Option<Density>) -> Vec<u8> {
    let mut entries: Vec<(u16, u16, u32)> = Vec::new();
    if orientation != Orientation::NoTransforms {
        entries.push((0x0112, 3, exif_value(orientation)));
    }
    let data = (8 + 2 + 12 * (entries.len() + if density.is_some() { 3 } else { 0 }) + 4) as u32;
    if let Some(density) = density {
        entries.extend([(0x011a, 5, data), (0x011b, 5, data + 8), (0x0128, 3, u32::from(density.unit))]);
    }
    let mut block = b"II*\0".to_vec();
    block.extend(8u32.to_le_bytes());
    block.extend((entries.len() as u16).to_le_bytes());
    for (tag, format, value) in entries {
        block.extend(tag.to_le_bytes());
        block.extend(format.to_le_bytes());
        block.extend(1u32.to_le_bytes());
        block.extend(value.to_le_bytes());
    }
    block.extend(0u32.to_le_bytes());
    for value in density.iter().flat_map(|density| density.x.into_iter().chain(density.y)) {
        block.extend(value.to_le_bytes());
    }
    block
}

fn exif_value(orientation: Orientation) -> u32 {
    (1..=8u16).find(|value| Orientation::from_exif(*value) == Some(orientation)).map_or(1, u32::from)
}

/// 📏️ The pixel density a TIFF block declares in IFD0, `None` unless both rationals are whole.
fn tiff_density(block: &[u8]) -> Option<Density> {
    let little = match block.get(..4)? {
        b"II*\0" => true,
        b"MM\0*" => false,
        _ => return None,
    };
    let short = |at: usize| -> Option<u16> {
        let bytes: [u8; 2] = block.get(at..at.checked_add(2)?)?.try_into().ok()?;
        Some(if little { u16::from_le_bytes(bytes) } else { u16::from_be_bytes(bytes) })
    };
    let long = |at: usize| -> Option<u32> {
        let bytes: [u8; 4] = block.get(at..at.checked_add(4)?)?.try_into().ok()?;
        Some(if little { u32::from_le_bytes(bytes) } else { u32::from_be_bytes(bytes) })
    };
    let directory = long(4)? as usize;
    let (mut x, mut y, mut unit) = (None, None, 2);
    for entry in 0..usize::from(short(directory)?) {
        let Some(at) = directory.checked_add(2 + entry * 12) else { break };
        let Some(tag) = short(at) else { break };
        if long(at + 4) != Some(1) {
            continue;
        }
        if (tag == 0x011a || tag == 0x011b) && short(at + 2) == Some(5) {
            let Some(offset) = long(at + 8).map(|offset| offset as usize) else { continue };
            let (Some(top), Some(bottom)) = (long(offset), offset.checked_add(4).and_then(long)) else { continue };
            if top == 0 || bottom == 0 {
                continue;
            }
            *(if tag == 0x011a { &mut x } else { &mut y }) = Some([top, bottom]);
        } else if tag == 0x0128 && short(at + 2) == Some(3) {
            unit = short(at + 8).unwrap_or(2);
        }
    }
    (1..=3).contains(&unit).then_some(Density { x: x?, y: y?, unit })
}

/// 🔎️ The density of the first `Exif` segment of a JPEG, unless its leading JFIF segment already states one.
fn jpeg_density(source: &[u8]) -> Option<Density> {
    if starts(source, 2, &[0xff, 0xe0]) && starts(source, 6, b"JFIF\0") && source.get(13).is_some_and(|unit| *unit != 0) {
        return None;
    }
    let mut at = 2;
    while at + 4 <= source.len() && source[at] == 0xff {
        let marker = source[at + 1];
        let end = at + 2 + word16(source, at + 2);
        if marker == 0xda || marker == 0xd9 || end < at + 4 || end > source.len() {
            return None;
        }
        if marker == 0xe1 && starts(source, at + 4, b"Exif\0\0") {
            return source.get(at + 10..end).and_then(tiff_density);
        }
        at = end;
    }
    None
}

/// 🧼️ The cleaned file as runs over its source.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CleanImage {
    parts: Vec<ImagePart>,
    ends: Vec<usize>,
}

impl CleanImage {
    fn push(&mut self, part: ImagePart) {
        let end = self.len() + part.len();
        self.parts.push(part);
        self.ends.push(end);
    }

    fn keep(&mut self, start: usize, end: usize) {
        if end <= start {
            return;
        }
        match self.parts.last_mut() {
            Some(ImagePart::Kept { end: last, .. }) if *last == start => {
                *last = end;
                *self.ends.last_mut().expect("kept image part has an end") += end - start;
            }
            _ => self.push(ImagePart::Kept { start, end }),
        }
    }

    /// 🧩️ The runs in file order.
    pub fn parts(&self) -> &[ImagePart] {
        &self.parts
    }
    /// 📏️ Length of the cleaned file.
    pub fn len(&self) -> usize {
        self.ends.last().copied().unwrap_or(0)
    }
    /// 🫙️ Whether the source was empty.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// 📖️ Copies from offset `at` into `output` and answers how many bytes were written.
    pub fn read_at(&self, source: &[u8], at: usize, output: &mut [u8]) -> usize {
        if output.is_empty() || at >= self.len() {
            return 0;
        }
        let first = self.ends.partition_point(|end| *end <= at);
        let mut skip = at - if first == 0 { 0 } else { self.ends[first - 1] };
        let mut written = 0;
        for part in &self.parts[first..] {
            let bytes = match part {
                ImagePart::Kept { start, end } => &source[*start..*end],
                ImagePart::Written(bytes) => bytes,
            };
            let count = (bytes.len() - skip).min(output.len() - written);
            output[written..written + count].copy_from_slice(&bytes[skip..skip + count]);
            written += count;
            if written == output.len() {
                break;
            }
            skip = 0;
        }
        written
    }
    /// 📦️ The whole cleaned file.
    pub fn to_vec(&self, source: &[u8]) -> Vec<u8> {
        let mut output = vec![0; self.len()];
        self.read_at(source, 0, &mut output);
        output
    }
    /// 🪟️ The cleaned file as a byte source, so hashing and storing read it without a second copy.
    pub fn view<'a>(&'a self, source: &'a [u8]) -> CleanImageBytes<'a> {
        CleanImageBytes { image: self, source }
    }
}

/// 🪟️ A cleaned file borrowed together with its source.
#[derive(Clone, Copy)]
pub struct CleanImageBytes<'a> {
    image: &'a CleanImage,
    source: &'a [u8],
}

impl ByteReadSource for CleanImageBytes<'_> {
    fn byte_len(&self) -> usize {
        self.image.len()
    }
    fn byte_at(&self, index: usize) -> Option<u8> {
        let mut byte = [0];
        (self.image.read_at(self.source, index, &mut byte) == 1).then_some(byte[0])
    }
    fn read_bytes(&self, offset: usize, output: &mut [u8]) -> usize {
        self.image.read_at(self.source, offset, output)
    }
}

struct WebpFrame {
    start: usize,
    body: usize,
    end: usize,
    header: Option<usize>,
    kept_chunks: usize,
    kept_bytes: usize,
}

/// 🧽️ Finds the runs to keep, a bounded stretch of source per call, so the caller shows progress and cancels by dropping it.
/// Every call takes the same source.
pub struct MetadataRemovalJob {
    format: Format,
    orientation: Orientation,
    density: Option<Density>,
    cleaned: CleanImage,
    frame: Option<WebpFrame>,
    at: usize,
    end: usize,
    length: usize,
    done: bool,
    scanning: bool,
    image: bool,
    exif_pending: bool,
    turned: Orientation,
    extended: Option<usize>,
    control: Option<(usize, usize)>,
}

impl MetadataRemovalJob {
    /// 🌱️ Recognises the format of `source` and reads what has to be written anew.
    pub fn new(source: &[u8]) -> Self {
        let format = if source.starts_with(&[0xff, 0xd8]) {
            Format::Jpeg
        } else if source.starts_with(PNG_SIGNATURE) {
            Format::Png
        } else if source.starts_with(b"RIFF") && starts(source, 8, b"WEBP") {
            Format::Webp
        } else if (source.starts_with(b"GIF87a") || source.starts_with(b"GIF89a")) && source.len() >= 13 {
            Format::Gif
        } else {
            Format::Other
        };
        let orientation = encoded_orientation(source);
        let density = if format == Format::Jpeg { jpeg_density(source) } else { None };
        let mut job = Self { format, orientation, density, cleaned: CleanImage::default(), frame: None, at: 0, end: source.len(), length: source.len(), done: false, scanning: false, image: false, exif_pending: false, turned: Orientation::NoTransforms, extended: None, control: None };
        match format {
            Format::Jpeg => {
                job.keep(0, 2);
                job.at = 2;
                job.exif_pending = orientation != Orientation::NoTransforms || density.is_some();
            }
            Format::Png => {
                job.keep(0, 8);
                job.at = 8;
            }
            Format::Webp => {
                job.write(b"RIFF\0\0\0\0WEBP".to_vec());
                job.at = 12;
                job.end = source.len().min(little32(source, 4).saturating_add(8));
            }
            Format::Gif => {
                let flags = source[10];
                job.at = source.len().min(13 + if flags & 0x80 != 0 { 3usize << ((flags & 7) + 1) } else { 0 });
                job.keep(0, job.at);
            }
            Format::Other => {
                job.keep(0, source.len());
                job.at = source.len();
                job.done = true;
            }
        }
        job
    }

    /// 📈️ Source bytes visited so far, out of the source length.
    pub fn consumed(&self) -> usize {
        if self.done { self.length } else { self.at }
    }

    /// ⏭️ Works on until about `maximum_bytes` more are visited; `true` once the whole file is planned.
    pub fn advance(&mut self, source: &[u8], maximum_bytes: usize) -> bool {
        assert_eq!(source.len(), self.length, "metadata removal source changed");
        let stop = self.at.saturating_add(maximum_bytes.max(1));
        while !self.done && self.at < stop {
            if self.frame.is_none() && self.cleaned.parts.len() >= METADATA_PART_LIMIT {
                self.finish();
            } else {
                match self.format {
                    Format::Jpeg => self.jpeg_step(source, stop),
                    Format::Png => self.png_step(source),
                    Format::Webp => self.webp_step(source),
                    Format::Gif | Format::Other => self.gif_step(source, stop),
                }
            }
        }
        self.done
    }

    /// 🏁️ The cleaned file, `None` until `advance` has answered `true`.
    pub fn finish_image(self) -> Option<CleanImage> {
        self.done.then_some(self.cleaned)
    }

    fn keep(&mut self, start: usize, end: usize) {
        self.cleaned.keep(start, end);
    }

    fn write(&mut self, bytes: Vec<u8>) {
        self.cleaned.push(ImagePart::Written(bytes));
    }

    fn finish(&mut self) {
        if self.done {
            return;
        }
        self.done = true;
        if self.format != Format::Webp {
            return;
        }
        if let Some(index) = self.extended {
            let turned = self.turned != Orientation::NoTransforms;
            if turned {
                let block = minimal_exif(self.turned, None);
                let mut chunk = b"EXIF".to_vec();
                chunk.extend((block.len() as u32).to_le_bytes());
                chunk.extend(block);
                self.write(chunk);
            }
            if let ImagePart::Written(header) = &mut self.cleaned.parts[index] {
                header[8] = (header[8] & !0x0c) | if turned { 0x08 } else { 0 };
            }
        }
        let size = (self.cleaned.len() - 8) as u32;
        if let ImagePart::Written(header) = &mut self.cleaned.parts[0] {
            header[4..8].copy_from_slice(&size.to_le_bytes());
        }
    }

    fn write_jpeg_exif(&mut self) {
        if !std::mem::take(&mut self.exif_pending) {
            return;
        }
        let block = minimal_exif(self.orientation, self.density);
        let mut segment = vec![0xff, 0xe1];
        segment.extend((block.len() as u16 + 8).to_be_bytes());
        segment.extend(b"Exif\0\0");
        segment.extend(block);
        self.write(segment);
    }

    fn jpeg_step(&mut self, source: &[u8], stop: usize) {
        let at = self.at;
        if self.scanning {
            let limit = source.len().min(stop);
            let next = (at..limit).find(|&next| source[next] == 0xff && source.get(next + 1).is_some_and(|&byte| byte != 0 && byte != 0xff && !(0xd0..=0xd7).contains(&byte))).unwrap_or(limit);
            self.keep(at, next);
            self.at = next;
            if next < limit || next == source.len() {
                self.scanning = false;
            }
            if next == source.len() {
                self.finish();
            }
            return;
        }
        let Some(&marker) = source.get(at + 1) else { return self.finish() };
        if source[at] != 0xff || marker == 0xff {
            self.at = at + 1;
            return;
        }
        if marker == 0xd9 {
            self.write_jpeg_exif();
            self.keep(at, at + 2);
            return self.finish();
        }
        if marker <= 0x01 || (0xd0..=0xd8).contains(&marker) {
            self.at = at + 2;
            return;
        }
        if at + 4 > source.len() {
            return self.finish();
        }
        let length = word16(source, at + 2);
        let end = at + 2 + length;
        if length < 2 || end > source.len() {
            return self.finish();
        }
        self.at = end;
        let jfif = marker == 0xe0 && length >= 16 && starts(source, at + 4, b"JFIF\0");
        if !jfif {
            self.write_jpeg_exif();
        }
        if jfif {
            if length == 16 && source[at + 16] == 0 && source[at + 17] == 0 {
                self.keep(at, end);
            } else {
                let mut segment = vec![0xff, 0xe0, 0, 16];
                segment.extend_from_slice(&source[at + 4..at + 16]);
                segment.extend([0, 0]);
                self.write(segment);
            }
            self.write_jpeg_exif();
        } else if marker == 0xe2 {
            if starts(source, at + 4, b"ICC_PROFILE\0") {
                self.keep(at, end);
            }
        } else if marker == 0xee {
            if length >= 14 && starts(source, at + 4, b"Adobe") {
                if length == 14 {
                    self.keep(at, end);
                } else {
                    let mut segment = vec![0xff, 0xee, 0, 14];
                    segment.extend_from_slice(&source[at + 4..at + 16]);
                    self.write(segment);
                }
            }
        } else if (0xc0..=0xdf).contains(&marker) && marker != 0xc8 {
            self.keep(at, end);
            if marker == 0xda {
                self.scanning = true;
            }
        }
    }

    fn png_step(&mut self, source: &[u8]) {
        let at = self.at;
        if at + 12 > source.len() {
            return self.finish();
        }
        let end = at.saturating_add(12).saturating_add(word32(source, at));
        let kind = &source[at + 4..at + 8];
        if end > source.len() || !kind.iter().all(u8::is_ascii_alphabetic) {
            return self.finish();
        }
        self.at = end;
        if kind[0] & 32 == 0 || PNG_KEPT.contains(&kind) {
            self.keep(at, end);
        }
        if kind == b"IHDR" && self.orientation != Orientation::NoTransforms {
            let mut body = b"eXIf".to_vec();
            body.extend(minimal_exif(self.orientation, None));
            let mut chunk = (body.len() as u32 - 4).to_be_bytes().to_vec();
            let check = crc32(&body);
            chunk.extend(body);
            chunk.extend(check.to_be_bytes());
            self.write(chunk);
        }
        if kind == b"IEND" {
            self.finish();
        }
    }

    fn webp_step(&mut self, source: &[u8]) {
        if let Some(frame) = self.frame.take() {
            return self.webp_frame_step(source, frame);
        }
        let at = self.at;
        if at + 8 > self.end {
            return self.finish();
        }
        let length = little32(source, at + 4);
        let kind = &source[at..at + 4];
        let body = (at + 8).saturating_add(length);
        if body > self.end {
            return self.finish();
        }
        let end = self.end.min(body + (length & 1));
        self.at = end;
        if kind == b"EXIF" {
            let block = &source[at + 8..body];
            self.turned = tiff_orientation(block.strip_prefix(b"Exif\0\0").unwrap_or(block)).unwrap_or(self.turned);
            return;
        }
        if !WEBP_KEPT.contains(&kind) {
            return;
        }
        if kind == b"VP8X" && length == 10 && self.extended.is_none() {
            self.extended = Some(self.cleaned.parts.len());
            self.write(source[at..end].to_vec());
            return;
        }
        if kind == b"ANMF" && length >= 16 {
            self.frame = Some(WebpFrame { start: at, body, end, header: None, kept_chunks: 0, kept_bytes: 0 });
            self.at = at + 24;
            return;
        }
        self.keep(at, end);
        if end == body && length & 1 == 1 {
            self.write(vec![0]);
        }
    }

    fn rewrite_webp_frame(&mut self, frame: &mut WebpFrame) {
        if frame.header.is_some() {
            return;
        }
        frame.header = Some(self.cleaned.parts.len());
        frame.kept_bytes = self.at - (frame.start + 8);
        self.write(b"ANMF\0\0\0\0".to_vec());
        self.keep(frame.start + 8, self.at);
    }

    fn webp_frame_step(&mut self, source: &[u8], mut frame: WebpFrame) {
        let at = self.at;
        if frame.body - at >= 8 {
            let length = little32(source, at + 4);
            let end = (at + 8).saturating_add(length).saturating_add(length & 1);
            if end <= frame.body {
                if WEBP_FRAME_KEPT.contains(&&source[at..at + 4]) && frame.kept_chunks < METADATA_PART_LIMIT {
                    frame.kept_chunks += 1;
                    if frame.header.is_some() {
                        self.keep(at, end);
                        frame.kept_bytes += end - at;
                    }
                } else {
                    self.rewrite_webp_frame(&mut frame);
                }
                self.at = end;
                self.frame = Some(frame);
                return;
            }
        }
        if at != frame.body {
            self.rewrite_webp_frame(&mut frame);
        }
        if let Some(index) = frame.header {
            let ImagePart::Written(header) = &mut self.cleaned.parts[index] else { unreachable!("WebP frame owns its generated header") };
            header[4..8].copy_from_slice(&(frame.kept_bytes as u32).to_le_bytes());
        } else {
            self.keep(frame.start, frame.end);
        }
        if frame.end == frame.body && frame.body & 1 == 1 {
            self.write(vec![0]);
        }
        self.at = frame.end;
    }

    fn gif_step(&mut self, source: &[u8], stop: usize) {
        let at = self.at;
        if self.image {
            let mut next = at;
            while next < source.len() && source[next] != 0 && next < stop {
                next += usize::from(source[next]) + 1;
            }
            if next >= source.len() {
                self.keep(at, source.len());
                return self.finish();
            }
            if source[next] == 0 {
                next += 1;
                self.image = false;
            }
            self.keep(at, next);
            self.at = next;
            return;
        }
        let block = source.get(at).copied();
        if block == Some(0x2c) && at + 11 <= source.len() {
            let flags = source[at + 9];
            let data = at + 11 + if flags & 0x80 != 0 { 3usize << ((flags & 7) + 1) } else { 0 };
            if data <= source.len() {
                self.flush_control();
                self.keep(at, data);
                self.at = data;
                self.image = true;
                return;
            }
        } else if block == Some(0x21) && at + 2 < source.len() {
            let mut next = at + 2;
            while next < source.len() && source[next] != 0 {
                next += usize::from(source[next]) + 1;
            }
            if next < source.len() {
                let label = source[at + 1];
                self.at = next + 1;
                if label == 0xf9 {
                    self.control = Some((at, next + 1));
                } else if label == 0x01 {
                    self.control = None;
                } else if label == 0xff && source[at + 2] == 11 && source.get(at + 3..at + 14).is_some_and(|name| GIF_APPLICATIONS.contains(&name)) {
                    self.flush_control();
                    self.keep(at, next + 1);
                }
                return;
            }
        }
        if block == Some(0x3b) {
            self.keep(at, at + 1);
        } else {
            self.write(vec![0x3b]);
        }
        self.finish();
    }

    fn flush_control(&mut self) {
        if let Some((start, end)) = self.control.take() {
            self.keep(start, end);
        }
    }
}

/// 🧼️ The picture without private metadata, in one call for callers that already hold it whole.
pub fn remove_image_metadata(source: &[u8]) -> Vec<u8> {
    let mut job = MetadataRemovalJob::new(source);
    job.advance(source, usize::MAX);
    job.finish_image().map_or_else(Vec::new, |image| image.to_vec(source))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
