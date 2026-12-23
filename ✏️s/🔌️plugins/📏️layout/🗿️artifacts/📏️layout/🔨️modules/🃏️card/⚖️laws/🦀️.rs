//! ⚖️ The laws every card kind obeys. An extension calls [`check_entry`] and [`check_case`] from its own tests.

use crate::content::{admits, default_of};
use crate::descriptor::{CardEntry, CardFieldKind, CardLabel};
use crate::drawing::{apply, CardDrawing, CardPoint, CardRule, CardSegment, IDENTITY};
use crate::flatten::{flatten, CardPrimitive, PlacedClip};
use crate::job::{run, CardAsset, CardFidelity, CardInput, CardOutline, CardServices, CardTurn};
use crate::CardContent;

/// 🔤️ A host whose glyphs are boxes, so a law needs no font files.
pub struct BoxServices;

impl CardServices for BoxServices {
    fn outline(&self, text: &str, _family: &str, size: f64) -> Option<CardOutline> {
        let mut segments = Vec::new();
        for (index, character) in text.chars().enumerate() {
            if !character.is_whitespace() {
                segments.extend(crate::drawing::rectangle(index as f64 * size * 0.6 + size * 0.05, -size * 0.7, size * 0.5, size * 0.7));
            }
        }
        Some(CardOutline { segments, advance: text.chars().count() as f64 * size * 0.6, ascent: size * 0.8, descent: size * 0.2 })
    }
}

/// 📇️ The descriptor is complete: a lowercase kind, both languages, unique fields and defaults that fit their field.
pub fn check_entry(entry: &CardEntry) {
    let descriptor = entry.descriptor;
    let kind = descriptor.kind;
    assert!(!kind.is_empty() && kind.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-'), "kind {kind:?}");
    let named = |label: CardLabel, what: &str| assert!(!label.en.trim().is_empty() && !label.de.trim().is_empty(), "{kind}: {what} lacks a language");
    named(descriptor.label, "label");
    named(descriptor.description, "description");
    assert!(!descriptor.icon.is_empty(), "{kind}: icon");
    assert!(descriptor.default_size.iter().all(|side| side.is_finite() && *side > 0.0), "{kind}: default size");
    for (index, field) in descriptor.fields.iter().enumerate() {
        named(field.label, field.key);
        assert!(descriptor.fields[..index].iter().all(|other| other.key != field.key), "{kind}: field {} twice", field.key);
        let default = default_of(field).unwrap_or_else(|| panic!("{kind}: default of {} is not JSON", field.key));
        assert!(admits(field, &default), "{kind}: default of {} does not fit", field.key);
        if let CardFieldKind::Choice { options } = field.kind {
            options.iter().for_each(|option| named(option.label, option.value));
        }
    }
    for media in descriptor.media {
        assert!(media.mime.contains('/') && !media.extensions.is_empty(), "{kind}: media {}", media.mime);
    }
}

/// 🎨️ One content: the record is admitted, single-unit turns and one large turn agree, the drawing is finite and fills no
/// invalid channel, and the preview shows the same picture as the exact drawing within `tolerance` mean channel error.
pub fn check_case(entry: &CardEntry, size: [f64; 2], content: &str, asset: Option<&CardAsset>, services: &dyn CardServices, tolerance: f64) -> CardDrawing {
    let kind = entry.descriptor.kind;
    let content = CardContent::parse(content).unwrap_or_else(|error| panic!("{kind}: {error}"));
    content.validate(entry.descriptor).unwrap_or_else(|error| panic!("{kind}: {error}"));
    assert_eq!(CardContent::parse(&content.canonical()).as_ref(), Ok(&content), "{kind}: canonical content");
    let open = |fidelity| (entry.open)(CardInput { size, content: content.clone(), asset: asset.cloned(), fidelity });
    let ready = |turn: Option<CardTurn>| match turn {
        Some(CardTurn::Ready { drawing, .. }) => drawing,
        other => panic!("{kind}: not drawn: {other:?}"),
    };
    let exact = CardFidelity::Exact { pixels_per_unit: 2.0 };
    let whole = ready(run(open(exact), usize::MAX, services, |_, _| true));
    let mut done = 0;
    let steps = ready(run(open(exact), 1, services, |progress, _| {
        assert!(progress.done >= done, "{kind}: progress went back");
        done = progress.done;
        true
    }));
    assert_eq!(whole, steps, "{kind}: the drawing depends on the turn size");
    check_drawing(kind, size, &whole);
    let preview = ready(run(open(CardFidelity::Preview { pixels_per_unit: 1.0 }), usize::MAX, services, |_, _| true));
    check_drawing(kind, size, &preview);
    let error = difference(&whole, &preview, 96);
    assert!(error <= tolerance, "{kind}: preview differs from export by {error:.4}, allowed {tolerance:.4}");
    whole
}

/// 🚫️ Content that must be refused is refused with an issue in both languages, never a panic.
pub fn check_refused(entry: &CardEntry, size: [f64; 2], content: &str, asset: Option<&CardAsset>, services: &dyn CardServices) -> &'static str {
    let content = CardContent::parse(content).expect("flat JSON");
    match run((entry.open)(CardInput { size, content, asset: asset.cloned(), fidelity: CardFidelity::Exact { pixels_per_unit: 1.0 } }), 1, services, |_, _| true) {
        Some(CardTurn::Refused { issue }) => {
            assert!(!issue.en.is_empty() && !issue.de.is_empty(), "{}: issue lacks a language", entry.descriptor.kind);
            issue.code
        }
        other => panic!("{}: not refused: {other:?}", entry.descriptor.kind),
    }
}

fn check_drawing(kind: &str, size: [f64; 2], drawing: &CardDrawing) {
    assert_eq!(drawing.size, size, "{kind}: drawing size");
    for primitive in flatten(drawing, &IDENTITY) {
        match primitive {
            CardPrimitive::Open { alpha } => assert!((0.0..1.0).contains(&alpha), "{kind}: group alpha"),
            CardPrimitive::Close => {}
            CardPrimitive::Path { path, map, .. } => {
                assert!(map.iter().all(|value| value.is_finite()), "{kind}: map");
                assert!(path.segments.first().is_none_or(|first| matches!(first, CardSegment::Move { .. })), "{kind}: a path starts with a move");
                assert!(path.segments.iter().flat_map(CardSegment::points).flatten().all(f64::is_finite), "{kind}: point");
                assert!(path.fill.iter().chain(path.stroke.iter().map(|stroke| &stroke.color)).flatten().all(|channel| (0.0..=1.0).contains(channel)), "{kind}: channel");
                if let Some(stroke) = &path.stroke {
                    assert!(stroke.width.is_finite() && stroke.width > 0.0, "{kind}: stroke width");
                    assert!(stroke.dash.iter().all(|dash| dash.is_finite() && *dash >= 0.0), "{kind}: dash");
                }
            }
            CardPrimitive::Image { image, .. } => {
                assert!(image.columns > 0 && image.rows > 0, "{kind}: empty image");
                assert_eq!(image.pixels.len(), image.columns as usize * image.rows as usize * 4, "{kind}: image bytes");
                assert!(image.at.iter().chain(&image.size).all(|value| value.is_finite()), "{kind}: image place");
            }
        }
    }
}

/// 🔍️ Mean absolute channel error of two drawings over white, sampled on a `columns`-wide reference raster.
pub fn difference(left: &CardDrawing, right: &CardDrawing, columns: usize) -> f64 {
    let (left, right) = (rasterize(left, columns), rasterize(right, columns));
    assert_eq!(left.len(), right.len());
    left.iter().zip(&right).map(|(a, b)| f64::from((a - b).abs())).sum::<f64>() / left.len().max(1) as f64
}

/// 🌐️ Writes a drawing as one SVG file, so an oracle can render it and a person can look at it.
pub fn svg(drawing: &CardDrawing) -> String {
    let [width, height] = drawing.size;
    let mut defs = String::new();
    let mut body = String::new();
    let mut clips = 0;
    for primitive in flatten(drawing, &IDENTITY) {
        let (map, clip) = match &primitive {
            CardPrimitive::Path { map, clip, .. } | CardPrimitive::Image { map, clip, .. } => (map, clip),
            CardPrimitive::Open { alpha } => {
                body.push_str(&format!("<g opacity=\"{alpha}\">"));
                continue;
            }
            CardPrimitive::Close => {
                body.push_str("</g>");
                continue;
            }
        };
        let mut open = 0;
        let mut next = clip.as_deref();
        while let Some(clip) = next {
            let rule = if clip.rule == CardRule::EvenOdd { "evenodd" } else { "nonzero" };
            defs.push_str(&format!("<clipPath id=\"c{clips}\"><path clip-rule=\"{rule}\" d=\"{}\"/></clipPath>", svg_path(&clip.segments)));
            body.push_str(&format!("<g clip-path=\"url(#c{clips})\">"));
            (clips, open, next) = (clips + 1, open + 1, clip.parent.as_deref());
        }
        let matrix = map.map(|value| value.to_string()).join(" ");
        match &primitive {
            CardPrimitive::Path { path, .. } => {
                let paint = |name: &str, color: &[f32; 4]| {
                    let [r, g, b] = [0, 1, 2].map(|channel| (color[channel] * 255.0).round() as u8);
                    format!(" {name}=\"#{r:02x}{g:02x}{b:02x}\" {name}-opacity=\"{}\"", color[3])
                };
                let fill = path.fill.as_ref().map_or_else(|| " fill=\"none\"".into(), |color| paint("fill", color));
                let rule = if path.rule == CardRule::EvenOdd { "evenodd" } else { "nonzero" };
                let stroke = path.stroke.as_ref().map_or_else(String::new, |stroke| {
                    let cap = ["butt", "round", "square"][stroke.cap as usize];
                    let join = ["miter", "round", "bevel"][stroke.join as usize];
                    let dash = stroke.dash.iter().map(f64::to_string).collect::<Vec<_>>().join(" ");
                    let dash = if dash.is_empty() { dash } else { format!(" stroke-dasharray=\"{dash}\" stroke-dashoffset=\"{}\"", stroke.dash_offset) };
                    format!("{} stroke-width=\"{}\" stroke-linecap=\"{cap}\" stroke-linejoin=\"{join}\" stroke-miterlimit=\"{}\"{dash}", paint("stroke", &stroke.color), stroke.width, stroke.miter_limit)
                });
                body.push_str(&format!("<path transform=\"matrix({matrix})\" fill-rule=\"{rule}\"{fill}{stroke} d=\"{}\"/>", svg_path(&path.segments)));
            }
            CardPrimitive::Image { image, .. } => body.push_str(&format!(
                "<image transform=\"matrix({matrix})\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" preserveAspectRatio=\"none\" href=\"data:image/png;base64,{}\"/>",
                image.at[0], image.at[1], image.size[0], image.size[1], base64(&png(image.columns, image.rows, &image.pixels))
            )),
            CardPrimitive::Open { .. } | CardPrimitive::Close => {}
        }
        body.push_str(&"</g>".repeat(open));
    }
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\"><defs>{defs}</defs>{body}</svg>")
}

fn svg_path(segments: &[CardSegment]) -> String {
    let pair = |point: CardPoint| format!("{} {}", point[0], point[1]);
    let step = |segment: &CardSegment| match *segment {
        CardSegment::Move { to } => format!("M{}", pair(to)),
        CardSegment::Line { to } => format!("L{}", pair(to)),
        CardSegment::Quad { ctrl, to } => format!("Q{} {}", pair(ctrl), pair(to)),
        CardSegment::Cubic { ctrl1, ctrl2, to } => format!("C{} {} {}", pair(ctrl1), pair(ctrl2), pair(to)),
        CardSegment::Close => "Z".into(),
    };
    segments.iter().map(step).collect()
}

fn png(columns: u32, rows: u32, pixels: &[u8]) -> Vec<u8> {
    let raw: Vec<u8> = pixels.chunks(columns as usize * 4).flat_map(|row| std::iter::once(0).chain(row.iter().copied())).collect();
    let mut data = vec![0x78, 0x01];
    let blocks = raw.chunks(65535).count();
    for (index, block) in raw.chunks(65535).enumerate() {
        let length = block.len() as u16;
        data.push(u8::from(index + 1 == blocks));
        data.extend(length.to_le_bytes().into_iter().chain((!length).to_le_bytes()).chain(block.iter().copied()));
    }
    let (a, b) = raw.iter().fold((1u32, 0u32), |(a, b), byte| { let a = (a + u32::from(*byte)) % 65521; (a, (b + a) % 65521) });
    data.extend((b << 16 | a).to_be_bytes());
    let header: Vec<u8> = columns.to_be_bytes().into_iter().chain(rows.to_be_bytes()).chain([8, 6, 0, 0, 0]).collect();
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    for (name, body) in [(b"IHDR", header), (b"IDAT", data), (b"IEND", Vec::new())] {
        out.extend((body.len() as u32).to_be_bytes());
        let start = out.len();
        out.extend(name.iter().chain(&body));
        let crc = !out[start..].iter().fold(u32::MAX, |crc, byte| (0..8).fold(crc ^ u32::from(*byte), |crc, _| if crc & 1 == 1 { crc >> 1 ^ 0xedb8_8320 } else { crc >> 1 }));
        out.extend(crc.to_be_bytes());
    }
    out
}

fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let word = chunk.iter().chain([0, 0].iter()).take(3).fold(0u32, |word, byte| word << 8 | u32::from(*byte));
        (0..4).for_each(|place| out.push(if place <= chunk.len() { ALPHABET[(word >> (18 - 6 * place) & 63) as usize] as char } else { '=' }));
    }
    out
}

struct Shape {
    lines: Vec<[CardPoint; 2]>,
    bounds: [f64; 4],
}

impl Shape {
    fn new(segments: &[CardSegment], map: impl Fn(CardPoint) -> CardPoint, close: bool) -> Self {
        let lines = polylines(segments, map, close);
        let mut bounds = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
        for point in lines.iter().flatten() {
            bounds = [bounds[0].min(point[0]), bounds[1].min(point[1]), bounds[2].max(point[0]), bounds[3].max(point[1])];
        }
        Self { lines, bounds }
    }

    fn near(&self, point: CardPoint, margin: f64) -> bool {
        point[0] >= self.bounds[0] - margin && point[1] >= self.bounds[1] - margin && point[0] <= self.bounds[2] + margin && point[1] <= self.bounds[3] + margin
    }

    fn contains(&self, point: CardPoint, rule: CardRule) -> bool {
        if !self.near(point, 0.0) {
            return false;
        }
        let winding: i32 = self.lines.iter().map(|[a, b]| {
            let side = (b[0] - a[0]) * (point[1] - a[1]) - (point[0] - a[0]) * (b[1] - a[1]);
            i32::from(a[1] <= point[1] && b[1] > point[1] && side > 0.0) - i32::from(b[1] <= point[1] && a[1] > point[1] && side < 0.0)
        }).sum();
        match rule {
            CardRule::NonZero => winding != 0,
            CardRule::EvenOdd => winding % 2 != 0,
        }
    }

    fn touches(&self, point: CardPoint, radius: f64) -> bool {
        self.near(point, radius) && self.lines.iter().any(|[a, b]| {
            let along = [b[0] - a[0], b[1] - a[1]];
            let square = along[0] * along[0] + along[1] * along[1];
            let at = if square > 0.0 { (((point[0] - a[0]) * along[0] + (point[1] - a[1]) * along[1]) / square).clamp(0.0, 1.0) } else { 0.0 };
            (point[0] - a[0] - at * along[0]).hypot(point[1] - a[1] - at * along[1]) <= radius
        })
    }
}

/// 🖨️ The slow reference raster: four samples per pixel, over white; strokes are round and undashed.
pub fn rasterize(drawing: &CardDrawing, columns: usize) -> Vec<f32> {
    let step = drawing.size[0] / columns.max(1) as f64;
    let rows = (drawing.size[1] / step).round().max(1.0) as usize;
    let mut samples = vec![1.0f32; columns * rows * 12];
    let mut below: Vec<(f32, Vec<f32>)> = Vec::new();
    for primitive in flatten(drawing, &IDENTITY) {
        let (map, clip) = match &primitive {
            CardPrimitive::Path { map, clip, .. } | CardPrimitive::Image { map, clip, .. } => (*map, clip.clone()),
            CardPrimitive::Open { alpha } => {
                below.push((*alpha, samples.clone()));
                continue;
            }
            CardPrimitive::Close => {
                let (alpha, under) = below.pop().expect("a close follows its open");
                samples.iter_mut().zip(under).for_each(|(sample, under)| *sample = under + (*sample - under) * alpha);
                continue;
            }
        };
        let clips = clip_shapes(clip.as_deref());
        let scale = (map[0] * map[3] - map[1] * map[2]).abs().sqrt();
        let shape = match &primitive {
            CardPrimitive::Path { path, .. } => Some(Shape::new(&path.segments, |point| apply(&map, point), path.stroke.is_none())),
            _ => None,
        };
        let filled = match &primitive {
            CardPrimitive::Path { path, .. } if path.stroke.is_some() && path.fill.is_some() => Some(Shape::new(&path.segments, |point| apply(&map, point), true)),
            _ => None,
        };
        for row in 0..rows {
            for column in 0..columns {
                for sample in 0..4usize {
                    let point = [(column as f64 + 0.25 + 0.5 * (sample % 2) as f64) * step, (row as f64 + 0.25 + 0.5 * (sample / 2) as f64) * step];
                    if !clips.iter().all(|(shape, rule)| shape.contains(point, *rule)) {
                        continue;
                    }
                    let mut paint = |color: [f32; 4]| {
                        let pixel = &mut samples[((row * columns + column) * 4 + sample) * 3..][..3];
                        pixel.iter_mut().zip(color).for_each(|(target, channel)| *target += (channel - *target) * color[3]);
                    };
                    match &primitive {
                        CardPrimitive::Path { path, .. } => {
                            let shape = shape.as_ref().expect("a path has a shape");
                            if let Some(color) = path.fill.filter(|_| filled.as_ref().unwrap_or(shape).contains(point, path.rule)) {
                                paint(color);
                            }
                            if let Some(stroke) = path.stroke.as_ref().filter(|stroke| shape.touches(point, stroke.width * 0.5 * scale)) {
                                paint(stroke.color);
                            }
                        }
                        CardPrimitive::Image { image, .. } => {
                            let determinant = map[0] * map[3] - map[1] * map[2];
                            let offset = [point[0] - map[4], point[1] - map[5]];
                            let local = [(map[3] * offset[0] - map[2] * offset[1]) / determinant, (map[0] * offset[1] - map[1] * offset[0]) / determinant];
                            let at = [(local[0] - image.at[0]) / image.size[0], (local[1] - image.at[1]) / image.size[1]];
                            if at.iter().all(|value| (0.0..1.0).contains(value)) {
                                let index = (at[1] * f64::from(image.rows)) as usize * image.columns as usize + (at[0] * f64::from(image.columns)) as usize;
                                let texel = &image.pixels[index * 4..][..4];
                                paint(std::array::from_fn(|channel| f32::from(texel[channel]) / 255.0));
                            }
                        }
                        CardPrimitive::Open { .. } | CardPrimitive::Close => {}
                    }
                }
            }
        }
    }
    samples.chunks(12).flat_map(|pixel| (0..3).map(|channel| pixel.iter().skip(channel).step_by(3).sum::<f32>() / 4.0)).collect()
}

fn clip_shapes(clip: Option<&PlacedClip>) -> Vec<(Shape, CardRule)> {
    let mut shapes = Vec::new();
    let mut next = clip;
    while let Some(clip) = next {
        shapes.push((Shape::new(&clip.segments, |point| point, true), clip.rule));
        next = clip.parent.as_deref();
    }
    shapes
}

fn polylines(segments: &[CardSegment], map: impl Fn(CardPoint) -> CardPoint, close: bool) -> Vec<[CardPoint; 2]> {
    const PIECES: u32 = 16;
    let mut lines = Vec::new();
    let (mut at, mut first) = ([0.0; 2], [0.0; 2]);
    let mut open = false;
    for segment in segments {
        match segment.map(&map) {
            CardSegment::Move { to } => {
                if open && close {
                    lines.push([at, first]);
                }
                (at, first, open) = (to, to, false);
            }
            CardSegment::Line { to } => {
                lines.push([at, to]);
                (at, open) = (to, true);
            }
            CardSegment::Quad { ctrl, to } => {
                let start = at;
                for piece in 1..=PIECES {
                    let t = f64::from(piece) / f64::from(PIECES);
                    let next = std::array::from_fn(|axis| (1.0 - t).powi(2) * start[axis] + 2.0 * (1.0 - t) * t * ctrl[axis] + t * t * to[axis]);
                    lines.push([at, next]);
                    at = next;
                }
                open = true;
            }
            CardSegment::Cubic { ctrl1, ctrl2, to } => {
                let start = at;
                for piece in 1..=PIECES {
                    let t = f64::from(piece) / f64::from(PIECES);
                    let next = std::array::from_fn(|axis| (1.0 - t).powi(3) * start[axis] + 3.0 * (1.0 - t).powi(2) * t * ctrl1[axis] + 3.0 * (1.0 - t) * t * t * ctrl2[axis] + t.powi(3) * to[axis]);
                    lines.push([at, next]);
                    at = next;
                }
                open = true;
            }
            CardSegment::Close => {
                lines.push([at, first]);
                (at, open) = (first, false);
            }
        }
    }
    if open && close {
        lines.push([at, first]);
    }
    lines
}
