//! 🖼️ The image card: one linked PNG, JPEG, GIF (first frame) or still WebP picture fitted, cropped, flipped and clipped into its frame.
//!
//! Exact drawings hold the stored pixels of the visible part, never resampled; previews average whole pixel blocks down
//! to the screen resolution, and decode a JPEG at 1/2, 1/4 or 1/8 of its size when the screen needs no more.

use semio_framework_2d_retire::{BlockingTurns, EffectTurns};
use semio_framework_pixels_gif::{GifDecodeInput, GifDecodeJob};
use semio_framework_pixels_image::retire_funded;
use semio_framework_pixels_jpeg::{JpegDecodeInput, JpegDecodeJob, MAXIMUM_JPEG_PIXELS, MAXIMUM_JPEG_WORKING_BYTES};
use semio_framework_pixels_png::png_decoding::{PngDecodeInput, PngDecodeJob, MAXIMUM_PNG_PIXELS};
use semio_framework_pixels_decode_turn::{DecodeInput, ResumableDecode};
use semio_framework_pixels_raster::{encoded_orientation, tiff_orientation, Orientation, RasterImage};
use semio_framework_pixels_webp::{exif_orientation_block, WebpDecodeJob};
use semio_framework_value::retained_clone::RetainedCloneGrant;
use semio_s_artifact_layout_card::*;

const MAXIMUM_BYTES: usize = 64 << 20;
const MAXIMUM_GIF_PIXELS: usize = 16 << 20;
const MAXIMUM_WEBP_PIXELS: usize = 64 << 20;
const MINIMUM_PPI: f64 = 150.0;
const DECODE_ITEMS_PER_UNIT: usize = 4096;
const SAMPLE_PIXELS_PER_UNIT: usize = 65_536;

const fn label(en: &'static str, de: &'static str) -> CardLabel {
    CardLabel { en, de }
}

const fn fraction(key: &'static str, name: CardLabel, default: &'static str) -> CardField {
    CardField { key, label: name, kind: CardFieldKind::Number { minimum: 0.0, maximum: 1.0, step: 0.05 }, default }
}

const fn flag(key: &'static str, name: CardLabel) -> CardField {
    CardField { key, label: name, kind: CardFieldKind::Flag, default: "false" }
}

static FIELDS: &[CardField] = &[
    CardField {
        key: "fit",
        label: label("Fit", "Einpassung"),
        kind: CardFieldKind::Choice {
            options: &[
                CardChoice { value: "contain", label: label("Contain", "Einpassen") },
                CardChoice { value: "cover", label: label("Cover", "Ausfüllen") },
                CardChoice { value: "stretch", label: label("Stretch", "Strecken") },
            ],
        },
        default: "\"contain\"",
    },
    fraction("focusX", label("Horizontal focus", "Horizontaler Fokus"), "0.5"),
    fraction("focusY", label("Vertical focus", "Vertikaler Fokus"), "0.5"),
    CardField { key: "radius", label: label("Corner radius", "Eckenradius"), kind: CardFieldKind::Number { minimum: 0.0, maximum: 10_000.0, step: 1.0 }, default: "0" },
    fraction("opacity", label("Opacity", "Deckkraft"), "1"),
    flag("flipHorizontal", label("Flip horizontally", "Horizontal spiegeln")),
    flag("flipVertical", label("Flip vertically", "Vertikal spiegeln")),
    fraction("cropLeft", label("Crop left", "Links beschneiden"), "0"),
    fraction("cropTop", label("Crop top", "Oben beschneiden"), "0"),
    fraction("cropRight", label("Crop right", "Rechts beschneiden"), "0"),
    fraction("cropBottom", label("Crop bottom", "Unten beschneiden"), "0"),
    flag("grayscale", label("Grayscale", "Graustufen")),
];

/// 📇️ What the host shows for image cards.
pub static DESCRIPTOR: CardDescriptor = CardDescriptor {
    kind: "image",
    label: label("Image", "Bild"),
    description: label("A linked PNG, JPEG, GIF or WebP picture", "Ein verknüpftes PNG-, JPEG-, GIF- oder WebP-Bild"),
    icon: "image",
    default_size: [200.0, 150.0],
    fields: FIELDS,
    media: &[
        CardMedia { mime: "image/png", extensions: &["png"] },
        CardMedia { mime: "image/jpeg", extensions: &["jpg", "jpeg"] },
        CardMedia { mime: "image/gif", extensions: &["gif"] },
        CardMedia { mime: "image/webp", extensions: &["webp"] },
    ],
};

/// 🧩️ The registry row.
pub const ENTRY: CardEntry = CardEntry { descriptor: &DESCRIPTOR, open: |input| Box::new(ImageJob { input, stage: Stage::Open, done: 0 }) };

fn issue(code: &'static str, severity: CardSeverity, en: impl Into<String>, de: impl Into<String>) -> CardIssue {
    CardIssue { code, severity, en: en.into(), de: de.into() }
}

fn broken() -> CardIssue {
    issue("image-broken", CardSeverity::Error, "The picture file is damaged or uses an unsupported variant.", "Die Bilddatei ist beschädigt oder nutzt eine nicht unterstützte Variante.")
}

fn too_large() -> CardIssue {
    issue("image-too-large", CardSeverity::Error, "The picture exceeds 64 megapixels (GIF: 16) or 64 MiB.", "Das Bild überschreitet 64 Megapixel (GIF: 16) oder 64 MiB.")
}

#[derive(Clone, Copy, PartialEq)]
enum Format {
    Png,
    Jpeg,
    Gif,
    WebP,
}

impl Format {
    fn maximum_pixels(self) -> usize {
        match self {
            Self::Png => MAXIMUM_PNG_PIXELS,
            Self::Jpeg => MAXIMUM_JPEG_PIXELS,
            Self::Gif => MAXIMUM_GIF_PIXELS,
            Self::WebP => MAXIMUM_WEBP_PIXELS,
        }
    }
}

fn probe(bytes: &[u8]) -> Result<(Format, [usize; 2]), CardIssue> {
    let big = |at: usize, count: usize| bytes.get(at..at + count).map(|part| part.iter().fold(0usize, |value, byte| value << 8 | usize::from(*byte)));
    let little = |at: usize| bytes.get(at..at + 2).map(|part| usize::from(u16::from_le_bytes([part[0], part[1]])));
    let found = if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        big(16, 4).zip(big(20, 4)).map(|(width, height)| (Format::Png, [width, height]))
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        little(6).zip(little(8)).map(|(width, height)| (Format::Gif, [width, height]))
    } else if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        let mut at = 2;
        loop {
            while bytes.get(at..at + 2) == Some(&[0xff, 0xff]) {
                at += 1;
            }
            let Some(&[0xff, marker]) = bytes.get(at..at + 2) else { break None };
            if (0xc0..=0xcf).contains(&marker) && ![0xc4, 0xc8, 0xcc].contains(&marker) {
                break big(at + 7, 2).zip(big(at + 5, 2)).map(|(width, height)| (Format::Jpeg, [width, height]));
            }
            match big(at + 2, 2) {
                _ if marker == 0x01 || (0xd0..=0xd8).contains(&marker) => at += 2,
                Some(length) if marker != 0xd9 && marker != 0xda => at += 2 + length,
                _ => break None,
            }
        }
    } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP".as_slice()) {
        let triple = |at: usize| bytes.get(at..at + 3).map(|part| usize::from(part[0]) | usize::from(part[1]) << 8 | usize::from(part[2]) << 16);
        match bytes.get(12..16) {
            Some(b"VP8X") => triple(24).zip(triple(27)).map(|(width, height)| (Format::WebP, [width + 1, height + 1])),
            Some(b"VP8 ") => little(26).zip(little(28)).map(|(width, height)| (Format::WebP, [width & 0x3fff, height & 0x3fff])),
            Some(b"VP8L") => bytes.get(21..25).map(|part| {
                let bits = u32::from_le_bytes([part[0], part[1], part[2], part[3]]) as usize;
                (Format::WebP, [(bits & 0x3fff) + 1, (bits >> 14 & 0x3fff) + 1])
            }),
            _ => None,
        }
    } else {
        return Err(issue("image-unsupported", CardSeverity::Error, "Only PNG, JPEG, GIF and WebP pictures can be shown.", "Nur PNG-, JPEG-, GIF- und WebP-Bilder können angezeigt werden."));
    };
    match found {
        Some((format, [width, height])) if width.saturating_mul(height) > format.maximum_pixels() => Err(too_large()),
        Some((format, size)) if size[0] > 0 && size[1] > 0 => Ok((format, size)),
        _ => Err(broken()),
    }
}

fn orientation(format: Format, bytes: &[u8]) -> Orientation {
    match format {
        Format::WebP => exif_orientation_block(bytes).and_then(tiff_orientation).unwrap_or(Orientation::NoTransforms),
        _ => encoded_orientation(bytes),
    }
}

enum Codec {
    Png(PngDecodeJob),
    Jpeg(JpegDecodeJob),
    Gif(Box<GifDecodeJob>),
    WebP(Box<WebpDecodeJob>),
}

/// 🧹️ Owns one framework decoder and releases it through its funded retirement, whether it finished, failed or was cancelled.
/// A stalled close answers an error only after releasing the memory, so the answer is ignored.
struct Decoder(Option<Codec>);

impl Drop for Decoder {
    fn drop(&mut self) {
        let mut turns = BlockingTurns::new(1 << 40);
        let _ = match self.0.take() {
            Some(Codec::Png(job)) => retire_funded(job, |grant| grant, &mut turns),
            Some(Codec::Jpeg(job)) => retire_funded(job, |grant| grant, &mut turns),
            Some(Codec::Gif(job)) => retire_funded(*job, |grant| grant, &mut turns),
            Some(Codec::WebP(job)) => retire_funded(*job, |grant| grant, &mut turns),
            None => Ok(()),
        };
    }
}

struct Decoded {
    pixels: usize,
    work: u64,
    done: bool,
}

impl Decoder {
    fn open(format: Format, data: Vec<u8>, reduction: usize) -> Option<Self> {
        let (max_pixels, max_bytes) = (format.maximum_pixels(), MAXIMUM_BYTES);
        match format {
            Format::Png => PngDecodeJob::new(PngDecodeInput { data, max_pixels, max_bytes, max_chunks: 65_536 }).ok().map(Codec::Png),
            Format::Jpeg => {
                let mut job = JpegDecodeJob::new(JpegDecodeInput { data, max_pixels, max_bytes, max_segments: 65_536, max_working_bytes: MAXIMUM_JPEG_WORKING_BYTES }).ok()?;
                job.reduce(reduction).ok().map(|()| Codec::Jpeg(job))
            }
            Format::Gif => GifDecodeJob::new(GifDecodeInput { data, max_pixels, max_bytes, max_chunks: 65_536 }).ok().map(|job| Codec::Gif(Box::new(job))),
            Format::WebP => WebpDecodeJob::new(DecodeInput { data, max_pixels, max_bytes }).ok().map(|job| Codec::WebP(Box::new(job))),
        }
        .map(|codec| Self(Some(codec)))
    }

    fn demand(&self) -> Option<(usize, usize, usize)> {
        match self.0.as_ref()? {
            Codec::Png(job) => Some((job.next_copy_byte_demand().ok()?, job.next_capacity_byte_demand().ok()?, job.next_depth_demand().ok()?)),
            Codec::Jpeg(job) => Some((job.next_copy_byte_demand(), job.next_capacity_byte_demand(), job.next_depth_demand())),
            Codec::Gif(job) => Some((job.next_copy_byte_demand(), job.next_capacity_byte_demand(), job.next_depth_demand())),
            Codec::WebP(job) => Some((job.next_copy_byte_demand(), job.next_capacity_byte_demand(), job.next_depth_demand())),
        }
    }

    fn turn(&mut self, items: usize) -> Option<Decoded> {
        let (copy, capacity, depth) = self.demand()?;
        let grant = RetainedCloneGrant { maximum_items: items, maximum_copy_bytes: copy.max(32).saturating_mul(items), maximum_capacity_bytes: capacity, maximum_release_bytes: 0, maximum_depth: depth };
        let mut turns = BlockingTurns::new(1 << 40);
        match self.0.as_mut()? {
            Codec::Png(job) => turns.turn(grant, |effect| job.advance(effect)).ok()?.ok().map(|(progress, _)| Decoded { pixels: progress.pixels, work: progress.work, done: progress.done }),
            Codec::Jpeg(job) => turns.turn(grant, |effect| job.advance(effect)).ok()?.ok().map(|(progress, _)| Decoded { pixels: progress.pixels, work: progress.work, done: progress.done }),
            Codec::Gif(job) => turns.turn(grant, |effect| job.advance(effect)).ok()?.ok().map(|(progress, _)| Decoded { pixels: progress.pixels, work: progress.work, done: progress.done }),
            Codec::WebP(job) => turns.turn(grant, |effect| job.advance(effect)).ok()?.ok().map(|(progress, _)| Decoded { pixels: progress.pixels, work: progress.work, done: progress.done }),
        }
    }

    fn take(&mut self) -> Option<RasterImage> {
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: size_of::<RasterImage>(), maximum_depth: 1, ..Default::default() };
        let mut turns = BlockingTurns::new(1 << 40);
        let taken = match self.0.as_mut()? {
            Codec::Png(job) => job.take_result(grant).ok()?,
            Codec::Jpeg(job) => turns.turn(grant, |effect| job.take_result(effect)).ok()?.ok()?,
            Codec::Gif(job) => turns.turn(grant, |effect| job.take_result(effect)).ok()?.ok()?,
            Codec::WebP(job) => turns.turn(grant, |effect| job.take_result(effect)).ok()?.ok()?,
        };
        taken.map(|(image, _)| image)
    }
}

/// 📐️ Where the picture lands and which stored pixels it needs, decided from the header alone.
struct Plan {
    size: [f64; 2],
    stored: [usize; 2],
    upright: [usize; 2],
    reduction: usize,
    orientation: Orientation,
    origin: [usize; 2],
    block: [usize; 2],
    out: [usize; 2],
    at: [f64; 2],
    extent: [f64; 2],
    window: [f64; 4],
    mirror: CardAffine,
    outline: Vec<CardSegment>,
    opacity: f64,
    grayscale: bool,
    ppi: f64,
}

impl Plan {
    /// 🧮️ `reducible` lets a preview take its pixels from a decode at 1/`reduction` of the stored size. Crop, fit and
    /// placement stay in stored pixels; only the sample grid is the reduced one.
    fn new(input: &CardInput, full: [usize; 2], orientation: Orientation, reducible: bool) -> Result<Option<Self>, CardIssue> {
        let (content, size) = (&input.content, input.size);
        let number = |key: &str| content.number(&DESCRIPTOR, key);
        let quarter = matches!(orientation, Orientation::Rotate90 | Orientation::Rotate270 | Orientation::Rotate90FlipHorizontal | Orientation::Rotate270FlipHorizontal);
        let turned = |size: [usize; 2]| if quarter { [size[1], size[0]] } else { size };
        let upright = turned(full);
        let low = [number("cropLeft") * upright[0] as f64, number("cropTop") * upright[1] as f64];
        let high = [(1.0 - number("cropRight")) * upright[0] as f64, (1.0 - number("cropBottom")) * upright[1] as f64];
        let kept = [high[0] - low[0], high[1] - low[1]];
        if kept.iter().any(|side| *side <= 1e-9) {
            return Err(issue("image-crop", CardSeverity::Error, "The crop leaves nothing of the picture.", "Der Beschnitt lässt nichts vom Bild übrig."));
        }
        if size.iter().any(|side| *side <= 0.0) {
            return Ok(None);
        }
        let stretch = [size[0] / kept[0], size[1] / kept[1]];
        let scale = match content.text(&DESCRIPTOR, "fit").as_str() {
            "cover" => [stretch[0].max(stretch[1]); 2],
            "stretch" => stretch,
            _ => [stretch[0].min(stretch[1]); 2],
        };
        let drawn = [kept[0] * scale[0], kept[1] * scale[1]];
        let offset = [(size[0] - drawn[0]) * number("focusX"), (size[1] - drawn[1]) * number("focusY")];
        let shown: [[f64; 2]; 2] = std::array::from_fn(|axis| [offset[axis].max(0.0), (offset[axis] + drawn[axis]).min(size[axis])]);
        if shown.iter().any(|[from, to]| to <= from) {
            return Ok(None);
        }
        let flipped = [content.flag(&DESCRIPTOR, "flipHorizontal"), content.flag(&DESCRIPTOR, "flipVertical")];
        let mut wanted = [1usize; 2];
        if let CardFidelity::Preview { pixels_per_unit } = input.fidelity {
            wanted = std::array::from_fn(|axis| ((1.0 / (scale[axis] * pixels_per_unit)).floor().max(1.0) as usize).min(upright[axis]));
        }
        let fits = |reduction: &usize| reducible && *reduction <= wanted[0].min(wanted[1]);
        let reduction = [8, 4, 2].into_iter().find(fits).unwrap_or(1);
        let stored = full.map(|side| side.div_ceil(reduction));
        let grid = turned(stored);
        let mirrored = match orientation {
            Orientation::NoTransforms | Orientation::Rotate90FlipHorizontal => [false, false],
            Orientation::FlipHorizontal | Orientation::Rotate90 => [true, false],
            Orientation::FlipVertical | Orientation::Rotate270 => [false, true],
            Orientation::Rotate180 | Orientation::Rotate270FlipHorizontal => [true, true],
        };
        let (mut origin, mut block, mut out, mut at, mut extent) = ([0; 2], [1; 2], [0; 2], [0.0; 2], [0.0; 2]);
        let mut mirror = IDENTITY;
        let mut window = [0.0, 0.0, 1.0, 1.0];
        for axis in 0..2 {
            let local = shown[axis].map(|edge| (edge - offset[axis]) / scale[axis]);
            let [from, to] = if flipped[axis] { [high[axis] - local[1], high[axis] - local[0]] } else { [low[axis] + local[0], low[axis] + local[1]] };
            let shift = if mirrored[axis] { grid[axis] * reduction - upright[axis] } else { 0 };
            let first = ((from + 1e-6).floor().max(0.0) as usize).min(upright[axis] - 1);
            let end = ((to - 1e-6).ceil().max(0.0) as usize).clamp(first + 1, upright[axis]);
            origin[axis] = (first + shift) / reduction;
            block[axis] = (wanted[axis] / reduction).max(1);
            out[axis] = ((end + shift).div_ceil(reduction) - origin[axis]).div_ceil(block[axis]);
            at[axis] = offset[axis] + ((origin[axis] * reduction) as f64 - shift as f64 - low[axis]) * scale[axis];
            extent[axis] = (out[axis] * block[axis] * reduction) as f64 * scale[axis];
            window[axis] = ((origin[axis] * reduction) as f64 - shift as f64) / upright[axis] as f64;
            window[axis + 2] = (out[axis] * block[axis] * reduction) as f64 / upright[axis] as f64;
            if flipped[axis] {
                mirror[axis * 3] = -1.0;
                mirror[4 + axis] = 2.0 * offset[axis] + drawn[axis];
            }
        }
        let [width, height] = [shown[0][1] - shown[0][0], shown[1][1] - shown[1][0]];
        let radius = number("radius").min(width * 0.5).min(height * 0.5);
        Ok(Some(Self {
            size,
            stored,
            upright: grid,
            reduction,
            orientation,
            origin,
            block,
            out,
            at,
            extent,
            window,
            mirror,
            outline: rounded([shown[0][0], shown[1][0]], [width, height], radius),
            opacity: number("opacity"),
            grayscale: content.flag(&DESCRIPTOR, "grayscale"),
            ppi: 72.0 / scale[0].max(scale[1]),
        }))
    }

    fn stored_index(&self, x: usize, y: usize) -> usize {
        let [width, height] = self.stored;
        let (x, y) = match self.orientation {
            Orientation::NoTransforms => (x, y),
            Orientation::FlipHorizontal => (width - 1 - x, y),
            Orientation::Rotate180 => (width - 1 - x, height - 1 - y),
            Orientation::FlipVertical => (x, height - 1 - y),
            Orientation::Rotate90 => (y, height - 1 - x),
            Orientation::Rotate270 => (width - 1 - y, x),
            Orientation::Rotate90FlipHorizontal => (y, x),
            Orientation::Rotate270FlipHorizontal => (width - 1 - y, self.upright[0] - 1 - x),
        };
        y * width + x
    }

    fn sample_row(&self, image: &[u8], row: usize, out: &mut Vec<u8>) {
        for column in 0..self.out[0] {
            let from = [self.origin[0] + column * self.block[0], self.origin[1] + row * self.block[1]];
            let to: [usize; 2] = std::array::from_fn(|axis| (from[axis] + self.block[axis]).min(self.upright[axis]));
            let mut pixel = [0u8; 4];
            if self.block == [1, 1] {
                pixel.copy_from_slice(&image[self.stored_index(from[0], from[1]) * 4..][..4]);
            } else {
                let (mut color, mut alpha) = ([0u64; 3], 0u64);
                for y in from[1]..to[1] {
                    for x in from[0]..to[0] {
                        let texel = &image[self.stored_index(x, y) * 4..][..4];
                        let weight = u64::from(texel[3]);
                        color.iter_mut().zip(texel).for_each(|(sum, channel)| *sum += u64::from(*channel) * weight);
                        alpha += weight;
                    }
                }
                let count = ((to[0] - from[0]) * (to[1] - from[1])) as u64;
                if alpha > 0 {
                    pixel = [0, 1, 2, 3].map(|channel| if channel < 3 { ((color[channel] + alpha / 2) / alpha) as u8 } else { ((alpha + count / 2) / count) as u8 });
                }
            }
            if self.grayscale {
                let luma = (2126 * u32::from(pixel[0]) + 7152 * u32::from(pixel[1]) + 722 * u32::from(pixel[2]) + 5000) / 10_000;
                pixel[..3].fill(luma as u8);
            }
            pixel[3] = (f64::from(pixel[3]) * self.opacity).round() as u8;
            out.extend_from_slice(&pixel);
        }
    }

    fn drawing(&self, pixels: Vec<u8>) -> CardDrawing {
        let image = CardNode::Image(CardImage { at: self.at, size: self.extent, columns: self.out[0] as u32, rows: self.out[1] as u32, pixels, window: self.window });
        let placed = if self.mirror == IDENTITY { image } else { CardNode::Group { transform: self.mirror, clip: None, alpha: 1.0, children: vec![image] } };
        let clip = CardClip { segments: self.outline.clone(), rule: CardRule::NonZero };
        CardDrawing { size: self.size, nodes: vec![CardNode::Group { transform: IDENTITY, clip: Some(clip), alpha: 1.0, children: vec![placed] }] }
    }

    fn placeholder(&self) -> CardDrawing {
        let path = CardPath { segments: self.outline.clone(), fill: Some([0.85, 0.85, 0.85, self.opacity as f32]), ..CardPath::default() };
        CardDrawing { size: self.size, nodes: vec![CardNode::Path(path)] }
    }

    fn issues(&self) -> Vec<CardIssue> {
        if self.ppi >= MINIMUM_PPI - 1e-6 {
            return Vec::new();
        }
        let ppi = self.ppi.round();
        vec![issue(
            "image-low-resolution",
            CardSeverity::Warning,
            format!("The picture prints at {ppi} ppi; at least {MINIMUM_PPI} ppi is recommended."),
            format!("Das Bild wird mit {ppi} ppi gedruckt; empfohlen sind mindestens {MINIMUM_PPI} ppi."),
        )]
    }
}

fn rounded([left, top]: [f64; 2], [width, height]: [f64; 2], radius: f64) -> Vec<CardSegment> {
    const KAPPA: f64 = 0.552_284_749_830_793_4;
    if radius <= 0.0 {
        return drawing::rectangle(left, top, width, height);
    }
    let (right, bottom, pull) = (left + width, top + height, radius * (1.0 - KAPPA));
    vec![
        CardSegment::Move { to: [left + radius, top] },
        CardSegment::Line { to: [right - radius, top] },
        CardSegment::Cubic { ctrl1: [right - pull, top], ctrl2: [right, top + pull], to: [right, top + radius] },
        CardSegment::Line { to: [right, bottom - radius] },
        CardSegment::Cubic { ctrl1: [right, bottom - pull], ctrl2: [right - pull, bottom], to: [right - radius, bottom] },
        CardSegment::Line { to: [left + radius, bottom] },
        CardSegment::Cubic { ctrl1: [left + pull, bottom], ctrl2: [left, bottom - pull], to: [left, bottom - radius] },
        CardSegment::Line { to: [left, top + radius] },
        CardSegment::Cubic { ctrl1: [left, top + pull], ctrl2: [left + pull, top], to: [left + radius, top] },
        CardSegment::Close,
    ]
}

enum Stage {
    Open,
    Decode { decoder: Decoder, plan: Plan, work: u64 },
    Sample { image: Vec<u8>, plan: Plan, row: usize, out: Vec<u8> },
    Finished(CardTurn),
}

struct ImageJob {
    input: CardInput,
    stage: Stage,
    done: usize,
}

impl ImageJob {
    fn open(&mut self) -> Result<Stage, CardIssue> {
        let asset = self.input.asset.take().ok_or_else(|| issue("image-missing", CardSeverity::Error, "No picture is linked.", "Es ist kein Bild verknüpft."))?;
        if asset.bytes.len() > MAXIMUM_BYTES {
            return Err(too_large());
        }
        let (format, stored) = probe(&asset.bytes)?;
        let Some(plan) = Plan::new(&self.input, stored, orientation(format, &asset.bytes), format == Format::Jpeg)? else {
            return Ok(Stage::Finished(CardTurn::Ready { drawing: CardDrawing { size: self.input.size, nodes: Vec::new() }, issues: Vec::new() }));
        };
        let decoder = Decoder::open(format, asset.bytes, plan.reduction).ok_or_else(broken)?;
        Ok(Stage::Decode { decoder, plan, work: 0 })
    }

    fn advance(&mut self, units: usize) -> Result<(), CardIssue> {
        match &mut self.stage {
            Stage::Open => self.stage = self.open()?,
            Stage::Decode { decoder, plan, work } => {
                let turn = decoder.turn(units.saturating_mul(DECODE_ITEMS_PER_UNIT).min(1 << 30)).ok_or_else(broken)?;
                self.done = self.done.max(turn.pixels.min(plan.stored[0] * plan.stored[1]));
                if turn.done {
                    let image = decoder.take().filter(|image| [image.width as usize, image.height as usize] == plan.stored).ok_or_else(broken)?;
                    self.done = plan.stored[0] * plan.stored[1];
                    let Stage::Decode { plan, .. } = std::mem::replace(&mut self.stage, Stage::Open) else { unreachable!("the stage is decoding") };
                    let out = Vec::with_capacity(plan.out[0] * plan.out[1] * 4);
                    self.stage = Stage::Sample { image: image.pixels, plan, row: 0, out };
                } else if turn.work == *work {
                    return Err(broken());
                } else {
                    *work = turn.work;
                }
            }
            Stage::Sample { image, plan, row, out } => {
                let cost = plan.out[0] * plan.block[0] * plan.block[1];
                let rows = (units.saturating_mul(SAMPLE_PIXELS_PER_UNIT) / cost).clamp(1, plan.out[1] - *row);
                (*row..*row + rows).for_each(|row| plan.sample_row(image, row, out));
                *row += rows;
                self.done += rows * plan.out[0];
                if *row == plan.out[1] {
                    let drawing = plan.drawing(std::mem::take(out));
                    self.stage = Stage::Finished(CardTurn::Ready { drawing, issues: plan.issues() });
                }
            }
            Stage::Finished(_) => {}
        }
        Ok(())
    }
}

impl CardJob for ImageJob {
    fn bytes(&self) -> usize {
        match &self.stage {
            Stage::Decode { plan, .. } => plan.stored[0] * plan.stored[1] * 4 + plan.out[0] * plan.out[1] * 4,
            Stage::Sample { image, out, .. } => image.len() + out.capacity(),
            Stage::Open | Stage::Finished(_) => 0,
        }
    }

    fn step(&mut self, budget: CardBudget, _: &dyn CardServices) -> CardTurn {
        if let Err(issue) = self.advance(budget.units.max(1)) {
            self.stage = Stage::Finished(CardTurn::Refused { issue });
        }
        match &self.stage {
            Stage::Finished(turn) => turn.clone(),
            Stage::Decode { plan, .. } | Stage::Sample { plan, .. } => CardTurn::Pending {
                progress: CardProgress { done: self.done, total: plan.stored[0] * plan.stored[1] + plan.out[0] * plan.out[1] },
                partial: Some(plan.placeholder()),
            },
            Stage::Open => CardTurn::Pending { progress: CardProgress::default(), partial: None },
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
