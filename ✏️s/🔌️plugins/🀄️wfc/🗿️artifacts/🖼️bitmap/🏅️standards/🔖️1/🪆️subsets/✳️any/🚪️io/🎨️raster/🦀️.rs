//! 🎨️ Between a decoded picture and the palette-indexed bitmap: the sample is quantised from a picture, the solved output is
//! painted back into one or into a drawing, and everything a format or the sample cannot hold is named as a [`Loss`].

use crate::schema::snapshot::{BitmapColor, BitmapInput, BitmapOutputSpec, BitmapSnapshot, BITMAP_MAX_EDGE, BITMAP_MAX_PALETTE};
use crate::standards::v1::subsets::any::io::exchange::{self, refusal, refusal_data};
use semio_framework_diagnostic::notice::Notice;
use semio_framework::io_schema::{IoError, IoOutcome, IoPayload, IoResult};
use semio_framework_diagnostic::{Diagnostic, FaultScope, Severity, TextSpan};
use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint2, SemioRgba, SemioTransform};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawCanvas, DrawLayer, DrawNode, DrawStyle, PathSegment, SemioDrawingSnapshot, STDIO_SEMIODRAWING_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_image::schema::snapshot::{SemioColorspace, SemioImageFrame, SemioImageSnapshot, STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA};
use semio_ui_locale::Locale;
use std::collections::BTreeMap;

/// 📏️ The most cells a sample may hold, the solver's own input bound.
pub const BITMAP_SAMPLE_MAXIMUM_CELLS: usize = 65_536;
/// 🔍️ The edge of one output pixel in a drawing, in drawing units.
pub const BITMAP_DRAWING_CELL: f64 = 8.0;

/// 🩹️ One thing that did not survive a conversion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Loss {
    Frames { dropped: usize },
    Resampled { from_width: u32, from_height: u32, width: u32, height: u32 },
    Colors { from: usize, to: usize },
    Depth { bits: u8 },
    Constraints { pins: usize, restrictions: usize },
    Ground,
    Flattened,
    PartialAlpha,
    BlackShifted,
    Compression,
    Open { pixels: usize },
}

impl Loss {
    /// 🗣️ The sentence naming this loss.
    pub fn text(&self, locale: Locale) -> String {
        let (en, de) = match self {
            Self::Frames { dropped } => (format!("{dropped} further frame(s) were ignored."), format!("{dropped} weitere(s) Einzelbild(er) wurden ignoriert.")),
            Self::Resampled { from_width, from_height, width, height } => (format!("The {from_width}×{from_height} picture was sampled down to {width}×{height}."), format!("Das Bild mit {from_width}×{from_height} wurde auf {width}×{height} verkleinert abgetastet.")),
            Self::Colors { from, to } => (format!("{from} colours were reduced to {to}."), format!("{from} Farben wurden auf {to} reduziert.")),
            Self::Depth { bits } => (format!("The {bits}-bit channels were reduced to 8 bits."), format!("Die Kanäle mit {bits} Bit wurden auf 8 Bit reduziert.")),
            Self::Constraints { pins, restrictions } => (format!("{pins} pin(s) and {restrictions} restriction(s) of the old sample were removed."), format!("{pins} Anheftung(en) und {restrictions} Einschränkung(en) des alten Musters wurden entfernt.")),
            Self::Ground => ("The ground colour is not in the new palette and was switched off.".to_string(), "Die Bodenfarbe ist nicht in der neuen Palette und wurde abgeschaltet.".to_string()),
            Self::Flattened => ("This format has no transparency: transparent pixels were put on white.".to_string(), "Dieses Format kennt keine Transparenz: transparente Pixel wurden auf Weiß gelegt.".to_string()),
            Self::PartialAlpha => ("GIF has no partial transparency: translucent pixels became opaque.".to_string(), "GIF kennt keine Teiltransparenz: durchscheinende Pixel wurden deckend.".to_string()),
            Self::BlackShifted => ("GIF shares black with transparency: opaque black was written as the nearest dark blue.".to_string(), "GIF teilt Schwarz mit der Transparenz: deckendes Schwarz wurde als nächstes Dunkelblau geschrieben.".to_string()),
            Self::Compression => ("JPEG is lossy: colours are not exactly those of the palette.".to_string(), "JPEG ist verlustbehaftet: Die Farben entsprechen nicht genau der Palette.".to_string()),
            Self::Open { pixels } => (format!("{pixels} pixel(s) are still open and were written transparent."), format!("{pixels} Pixel sind noch offen und wurden transparent geschrieben.")),
        };
        semio_plugin::surface_name(locale, &en, &de).to_string()
    }

    /// 🏷️ This loss as data: its code, what it concerns, the file when it has one, and both sentences.
    pub fn notice(&self, file: Option<&str>) -> Notice {
        let (kind, mut params) = match self {
            Self::Frames { dropped } => ("frames", vec![("dropped", dropped.to_string())]),
            Self::Resampled { from_width, from_height, width, height } => ("resampled", vec![("from", format!("{from_width}x{from_height}")), ("to", format!("{width}x{height}"))]),
            Self::Colors { from, to } => ("colors", vec![("from", from.to_string()), ("to", to.to_string())]),
            Self::Depth { bits } => ("depth", vec![("bits", bits.to_string())]),
            Self::Constraints { pins, restrictions } => ("constraints", vec![("pins", pins.to_string()), ("restrictions", restrictions.to_string())]),
            Self::Ground => ("ground", Vec::new()),
            Self::Flattened => ("flattened", Vec::new()),
            Self::PartialAlpha => ("partial-alpha", Vec::new()),
            Self::BlackShifted => ("black-shifted", Vec::new()),
            Self::Compression => ("compression", Vec::new()),
            Self::Open { pixels } => ("open", vec![("pixels", pixels.to_string())]),
        };
        params.extend(file.map(|file| ("file", file.to_string())));
        Notice::new(&format!("wfc.bitmap.loss.{kind}"), &params, self.text(Locale::En), self.text(Locale::De))
    }
}

/// 📢️ The losses as warnings of an io route, each with its code and both texts as data.
pub fn diagnostics(losses: &[Loss]) -> Vec<Diagnostic> {
    losses.iter().map(|loss| loss.notice(None)).map(|notice| Diagnostic { code: notice.code.clone(), severity: Severity::Warning, span: TextSpan::at(1, 1), message: refusal_data(&notice), expected: None, scope: FaultScope::default() }).collect()
}

/// ✂️ Splits the counted colours into at most `limit` boxes at the weighted median of their widest channel; answers each colour's box colour.
fn median_cut(colors: &[([u8; 4], usize)], limit: usize) -> BTreeMap<[u8; 4], [u8; 4]> {
    let widest = |members: &[([u8; 4], usize)]| (0..4).map(|channel| (members.iter().map(|(color, _)| color[channel]).max().unwrap_or(0) - members.iter().map(|(color, _)| color[channel]).min().unwrap_or(0), channel)).max().unwrap_or((0, 0));
    let mut boxes: Vec<Vec<([u8; 4], usize)>> = vec![colors.to_vec()];
    while boxes.len() < limit {
        let Some((at, (_, channel))) = boxes.iter().enumerate().filter(|(_, members)| members.len() > 1).map(|(at, members)| (at, widest(members))).max_by_key(|(at, (range, _))| (*range, boxes[*at].len())) else { break };
        let mut members = boxes.swap_remove(at);
        members.sort_by_key(|(color, _)| (color[channel], *color));
        let half = members.iter().map(|(_, count)| count).sum::<usize>() / 2;
        let mut seen = 0;
        let split = members.iter().position(|(_, count)| {
            seen += count;
            seen > half
        });
        let upper = members.split_off(split.unwrap_or(0).clamp(1, members.len() - 1));
        boxes.push(members);
        boxes.push(upper);
    }
    boxes.into_iter().flat_map(|members| {
        let total = members.iter().map(|(_, count)| count).sum::<usize>().max(1);
        let mean: [u8; 4] = std::array::from_fn(|channel| ((members.iter().map(|(color, count)| usize::from(color[channel]) * count).sum::<usize>() + total / 2) / total) as u8);
        members.into_iter().map(move |(color, _)| (color, mean))
    }).collect()
}

/// 📥️ The sample a picture becomes: its first frame, sampled down to the solver's bound, with at most 256 palette colours in
/// first-seen order.
pub fn sample_from_image(picture: &SemioImageSnapshot) -> Result<(BitmapInput, Vec<Loss>), String> {
    let (width, height) = (picture.width as usize, picture.height as usize);
    let frame = picture.frames.first().ok_or("the picture has no frame")?;
    if width == 0 || height == 0 || width.checked_mul(height).and_then(|cells| cells.checked_mul(4)) != Some(frame.rgba8.len()) {
        return Err("the picture's pixels do not match its size".into());
    }
    let mut losses = Vec::new();
    if picture.frames.len() > 1 {
        losses.push(Loss::Frames { dropped: picture.frames.len() - 1 });
    }
    if picture.bit_depth > 8 {
        losses.push(Loss::Depth { bits: picture.bit_depth });
    }
    let edge = BITMAP_MAX_EDGE as usize;
    let step = (1..).find(|step| width.div_ceil(*step) <= edge && height.div_ceil(*step) <= edge && width.div_ceil(*step) * height.div_ceil(*step) <= BITMAP_SAMPLE_MAXIMUM_CELLS).unwrap_or(1);
    let (sample_width, sample_height) = (width.div_ceil(step), height.div_ceil(step));
    if step > 1 {
        losses.push(Loss::Resampled { from_width: picture.width, from_height: picture.height, width: sample_width as u32, height: sample_height as u32 });
    }
    let cells: Vec<[u8; 4]> = (0..sample_height).flat_map(|y| (0..sample_width).map(move |x| (y * step * width + x * step) * 4)).map(|at| [frame.rgba8[at], frame.rgba8[at + 1], frame.rgba8[at + 2], frame.rgba8[at + 3]]).collect();
    let mut order = Vec::new();
    let mut counts: BTreeMap<[u8; 4], usize> = BTreeMap::new();
    for cell in &cells {
        let count = counts.entry(*cell).or_default();
        if *count == 0 {
            order.push(*cell);
        }
        *count += 1;
    }
    let mapped = (order.len() > BITMAP_MAX_PALETTE).then(|| median_cut(&order.iter().map(|color| (*color, counts[color])).collect::<Vec<_>>(), BITMAP_MAX_PALETTE));
    let mut palette = Vec::new();
    let mut indices: BTreeMap<[u8; 4], u8> = BTreeMap::new();
    let pixels = cells.iter().map(|cell| {
        let color = mapped.as_ref().map_or(*cell, |mapped| mapped[cell]);
        *indices.entry(color).or_insert_with(|| {
            palette.push(BitmapColor { r: u32::from(color[0]), g: u32::from(color[1]), b: u32::from(color[2]), a: u32::from(color[3]) });
            (palette.len() - 1) as u8
        })
    }).collect();
    if mapped.is_some() {
        losses.push(Loss::Colors { from: order.len(), to: palette.len() });
    }
    Ok((BitmapInput { width: sample_width as u32, height: sample_height as u32, palette, pixels }, losses))
}

fn rgba_of(color: &BitmapColor) -> [u8; 4] {
    [color.r as u8, color.g as u8, color.b as u8, color.a as u8]
}

fn cells_match(palette: &[BitmapColor], output: &BitmapOutputSpec, indices: &[u8]) -> Result<(), String> {
    ((output.width as usize).checked_mul(output.height as usize) == Some(indices.len()) && !indices.is_empty() && indices.iter().all(|index| usize::from(*index) < palette.len())).then_some(()).ok_or_else(|| "the solved pixels do not match the output".to_string())
}

/// 🖼️ The solved output as a picture in what `format` can hold.
pub fn result_image(palette: &[BitmapColor], output: &BitmapOutputSpec, indices: &[u8], format: &str) -> Result<(SemioImageSnapshot, Vec<Loss>), String> {
    cells_match(palette, output, indices)?;
    let mut colors: Vec<[u8; 4]> = palette.iter().map(rgba_of).collect();
    let used: Vec<[u8; 4]> = indices.iter().map(|index| colors[usize::from(*index)]).collect();
    let mut losses = Vec::new();
    match format {
        "jpg" | "bmp" => {
            if used.iter().any(|color| color[3] < 255) {
                losses.push(Loss::Flattened);
                for color in &mut colors {
                    let alpha = u32::from(color[3]);
                    for channel in &mut color[..3] {
                        *channel = ((u32::from(*channel) * alpha + 255 * (255 - alpha) + 127) / 255) as u8;
                    }
                    color[3] = 255;
                }
            }
            if format == "jpg" {
                losses.push(Loss::Compression);
            }
        }
        "gif" => {
            if used.iter().any(|color| color[3] > 0 && color[3] < 255) {
                losses.push(Loss::PartialAlpha);
                colors.iter_mut().filter(|color| color[3] > 0).for_each(|color| color[3] = 255);
            }
            if used.iter().any(|color| color[3] == 0) && used.contains(&[0, 0, 0, 255]) {
                losses.push(Loss::BlackShifted);
                colors.iter_mut().filter(|color| **color == [0, 0, 0, 255]).for_each(|color| color[2] = 1);
            }
        }
        _ => {}
    }
    let rgba8 = indices.iter().flat_map(|index| colors[usize::from(*index)]).collect();
    Ok((SemioImageSnapshot { schema: STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA.into(), width: output.width, height: output.height, colorspace: SemioColorspace::Rgba, bit_depth: 8, frames: vec![SemioImageFrame { delay_ms: 0, rgba8 }], icc: None, metadata: Vec::new() }, losses))
}

/// 🖊️ The solved output as a drawing: one filled rectangle per horizontal run of one palette colour.
pub fn result_drawing(palette: &[BitmapColor], output: &BitmapOutputSpec, indices: &[u8]) -> Result<SemioDrawingSnapshot, String> {
    cells_match(palette, output, indices)?;
    let styles = palette.iter().enumerate().map(|(index, color)| {
        let [r, g, b, a] = rgba_of(color).map(|channel| f32::from(channel) / 255.0);
        DrawStyle { name: format!("c{index}"), fill: Some(SemioRgba { r, g, b, a }), ..Default::default() }
    }).collect();
    let point = |x: usize, y: usize| SemioPoint2 { x: x as f64 * BITMAP_DRAWING_CELL, y: y as f64 * BITMAP_DRAWING_CELL };
    let children = indices.chunks(output.width as usize).enumerate().flat_map(|(y, row)| {
        row.chunk_by(|left, right| left == right).scan(0usize, move |x, run| {
            let (left, right) = (*x, *x + run.len());
            *x = right;
            Some(DrawNode::Path { segments: vec![PathSegment::MoveTo { to: point(left, y) }, PathSegment::LineTo { to: point(right, y) }, PathSegment::LineTo { to: point(right, y + 1) }, PathSegment::LineTo { to: point(left, y + 1) }, PathSegment::Close], style: Some(format!("c{}", run[0])) })
        })
    }).collect();
    let corner = point(output.width as usize, output.height as usize);
    Ok(SemioDrawingSnapshot { schema: STDIO_SEMIODRAWING_DOCUMENT_SCHEMA.into(), canvas: DrawCanvas { width: corner.x, height: corner.y, background: None }, styles, layers: vec![DrawLayer { id: "output".into(), name: "Output".into(), visible: true, root: DrawNode::Group { transform: SemioTransform::identity(), children } }] })
}

fn refused(message: String) -> IoError {
    IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, message))
}

/// 📥️ A registered picture route: a fresh document whose sample is the picture and whose output has its size.
pub fn import_route(payload: &IoPayload, decode: fn(&[u8]) -> Result<SemioImageSnapshot, String>) -> IoResult<BitmapSnapshot> {
    let IoPayload::Binary(bytes) = payload else { return Err(refused(refusal_data(&refusal("wfc.bitmap.import.bytes", &[])))) };
    let (input, losses) = decode(bytes).and_then(|picture| sample_from_image(&picture)).map_err(|detail| refused(refusal_data(&refusal("wfc.bitmap.import.picture", &[("detail", detail)]))))?;
    let output = BitmapOutputSpec { width: input.width, height: input.height, periodic: false };
    Ok(IoOutcome { value: BitmapSnapshot { input, output, ..Default::default() }, diagnostics: diagnostics(&losses) })
}

/// 📌️ The output the document itself holds: its pins, when they name every output pixel.
pub fn kept_output(document: &BitmapSnapshot) -> Option<Vec<u8>> {
    let (width, height) = (document.output.width as usize, document.output.height as usize);
    let cells = width.checked_mul(height).filter(|cells| *cells > 0 && document.pinned.len() >= *cells)?;
    let mut pixels = vec![None; cells];
    for pin in &document.pinned {
        let (x, y) = (pin.x as usize, pin.y as usize);
        if x < width && y < height {
            pixels[y * width + x] = u8::try_from(pin.color).ok();
        }
    }
    pixels.into_iter().collect()
}

/// 📤️ A registered export route: writes the output the document holds. It sees no live or retained solve and starts none, so
/// an output that is not kept is refused.
pub fn export_route(document: &BitmapSnapshot, format: &str) -> IoResult<IoPayload> {
    let pixels = kept_output(document).ok_or_else(|| refused(refusal_data(&refusal("wfc.bitmap.export.unkept", &[]))))?;
    let file = exchange::export_file(document, format, Some(&pixels)).map_err(|reason| refused(refusal_data(&reason)))?;
    Ok(IoOutcome { value: IoPayload::Binary(file.bytes), diagnostics: diagnostics(&file.losses) })
}
