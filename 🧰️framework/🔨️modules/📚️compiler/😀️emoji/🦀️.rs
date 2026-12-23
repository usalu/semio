//! 😀️ Emoji clusters, the face that draws each one and their SVG: the colour face when it covers the whole cluster, else the
//! monochrome outline face, else a visible placeholder naming the code point. The shared choices are in `🧫️fixtures/🔣️.json`.

use crate::text::{glyph_raster_image, outline_glyph_path, shape, Font, ShapedGlyph};
use semio_framework_io_base64::base64_standard_encode;

const RASTER_PIXELS_PER_EM: u16 = 96;

/// 🎭️ What draws one cluster.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmojiFace {
    Colour,
    Monochrome,
    Placeholder,
}

/// 🗃️ The faces one emoji string is drawn with; `label` writes the code point of a cluster neither emoji face covers.
pub struct EmojiFaces<'f, 'a> {
    pub colour: &'f Font<'a>,
    pub outline: Option<&'f Font<'a>>,
    pub label: &'f Font<'a>,
}

enum Drawing {
    Colour(Vec<u8>),
    Monochrome(Vec<ShapedGlyph>),
    Placeholder,
}

fn is_selector(ch: char) -> bool {
    matches!(ch, '\u{FE0E}' | '\u{FE0F}')
}

fn is_extender(ch: char) -> bool {
    is_selector(ch) || matches!(ch, '\u{200D}' | '\u{20E3}' | '\u{1F3FB}'..='\u{1F3FF}' | '\u{E0020}'..='\u{E007F}')
}

fn is_regional(ch: char) -> bool {
    matches!(ch, '\u{1F1E6}'..='\u{1F1FF}')
}

/// ✂️ Splits `text` into emoji clusters: selectors, joiners, keycaps, skin tones, tags and flag pairs stay with their base.
pub fn emoji_clusters(text: &str) -> Vec<&str> {
    let mut starts = Vec::new();
    let mut previous: Option<char> = None;
    let mut regionals = 0usize;
    for (at, ch) in text.char_indices() {
        let joins = previous.is_some_and(|before| is_extender(ch) || before == '\u{200D}' || (is_regional(ch) && is_regional(before) && regionals % 2 == 1));
        if !joins {
            starts.push(at);
        }
        regionals = if is_regional(ch) { regionals + 1 } else { 0 };
        previous = Some(ch);
    }
    starts.iter().enumerate().map(|(index, &start)| &text[start..starts.get(index + 1).copied().unwrap_or(text.len())]).collect()
}

fn covering_glyphs(face: &Font<'_>, cluster: &str) -> Option<Vec<ShapedGlyph>> {
    let bare: String = cluster.chars().filter(|&ch| !is_selector(ch)).collect();
    let glyphs = shape(face, &bare).glyphs;
    let composed = bare.chars().count() > 1;
    (!glyphs.is_empty() && glyphs.iter().all(|glyph| glyph.glyph_id != 0) && (!composed || glyphs.len() == 1)).then_some(glyphs)
}

fn colour_png(face: &Font<'_>, cluster: &str) -> Option<Vec<u8>> {
    if cluster.contains('\u{FE0E}') {
        return None;
    }
    let glyphs = covering_glyphs(face, cluster)?;
    let [glyph] = glyphs.as_slice() else { return None };
    glyph_raster_image(face, glyph.glyph_id, RASTER_PIXELS_PER_EM).map(|raster| raster.data)
}

fn drawing(faces: &EmojiFaces<'_, '_>, cluster: &str) -> Drawing {
    if let Some(png) = colour_png(faces.colour, cluster) {
        return Drawing::Colour(png);
    }
    if let Some(outline) = faces.outline {
        if let Some(glyphs) = covering_glyphs(outline, cluster).filter(|glyphs| glyphs.iter().all(|glyph| outline_glyph_path(outline, glyph.glyph_id).is_some())) {
            return Drawing::Monochrome(glyphs);
        }
    }
    Drawing::Placeholder
}

/// 🎭️ The face `cluster` is drawn with.
pub fn emoji_face(faces: &EmojiFaces<'_, '_>, cluster: &str) -> EmojiFace {
    match drawing(faces, cluster) {
        Drawing::Colour(_) => EmojiFace::Colour,
        Drawing::Monochrome(_) => EmojiFace::Monochrome,
        Drawing::Placeholder => EmojiFace::Placeholder,
    }
}

/// 🎨️ Whether the colour face covers every cluster of `text`.
pub fn colour_covers(face: &Font<'_>, text: &str) -> bool {
    emoji_clusters(text).iter().all(|cluster| colour_png(face, cluster).is_some())
}

/// 🖼️ The embedded colour bitmap of `text` when it is one cluster the colour face covers.
pub fn colour_emoji_png(face: &Font<'_>, text: &str) -> Option<Vec<u8>> {
    match emoji_clusters(text).as_slice() {
        [cluster] => colour_png(face, cluster),
        _ => None,
    }
}

fn outline_svg(face: &Font<'_>, glyphs: &[ShapedGlyph], left: f32, middle: f32, size: f32) -> String {
    let advance: i32 = glyphs.iter().map(|glyph| glyph.x_advance).sum();
    let scale = size / if advance > 0 { advance as f32 } else { f32::from(face.units_per_em()) };
    let baseline = middle + (f32::from(face.ascender()) + f32::from(face.descender())) * 0.5 * scale;
    let mut pen = left;
    let mut body = String::new();
    for glyph in glyphs {
        if let Some(path) = outline_glyph_path(face, glyph.glyph_id) {
            body.push_str(&format!(r#"<path transform="translate({:.3} {:.3}) scale({scale:.6} {:.6})" d="{path}"/>"#, pen + glyph.x_offset as f32 * scale, baseline - glyph.y_offset as f32 * scale, -scale));
        }
        pen += glyph.x_advance as f32 * scale;
    }
    body
}

fn placeholder_svg(label: &Font<'_>, cluster: &str, left: f32, top: f32, size: f32) -> String {
    let name = format!("{:04X}", cluster.chars().next().map_or(0, u32::from));
    let inset = size * 0.04;
    let mut body = format!(r#"<path fill="none" stroke="currentColor" stroke-width="{:.3}" d="M{:.3} {:.3}h{:.3}v{:.3}h{:.3}z"/>"#, size * 0.06, left + inset, top + inset, size - 2.0 * inset, size - 2.0 * inset, 2.0 * inset - size);
    let (first, second) = name.split_at(name.len() / 2);
    let scale = size * 0.34 / f32::from(label.units_per_em());
    for (row, baseline) in [(first, top + size * 0.45), (second, top + size * 0.82)] {
        let glyphs = shape(label, row).glyphs;
        let mut pen = left + (size - glyphs.iter().map(|glyph| glyph.x_advance as f32 * scale).sum::<f32>()) * 0.5;
        for glyph in glyphs {
            if let Some(path) = outline_glyph_path(label, glyph.glyph_id) {
                body.push_str(&format!(r#"<path transform="translate({pen:.3} {baseline:.3}) scale({scale:.6} {:.6})" d="{path}"/>"#, -scale));
            }
            pen += glyph.x_advance as f32 * scale;
        }
    }
    body
}

/// 🖨️ `text` as a standalone SVG: one em cell per cluster, the same cell and baseline for every face, monochrome glyphs in
/// `currentColor`. The transparent frame keeps the cells inside the painted bounds, so every face fits an icon at one size.
pub fn emoji_svg(faces: &EmojiFaces<'_, '_>, text: &str, size: f32, margin: f32) -> String {
    let clusters = emoji_clusters(text);
    let width = size * clusters.len() as f32;
    let mut body = format!(r#"<rect x="{margin:.3}" y="{margin:.3}" width="{width:.3}" height="{size:.3}" fill-opacity="0"/>"#);
    for (index, cluster) in clusters.iter().enumerate() {
        let left = margin + size * index as f32;
        body.push_str(&match drawing(faces, cluster) {
            Drawing::Colour(png) => format!(r#"<image x="{left:.3}" y="{margin:.3}" width="{size:.3}" height="{size:.3}" href="data:image/png;base64,{}"/>"#, base64_standard_encode(&png)),
            Drawing::Monochrome(glyphs) => faces.outline.map_or_else(String::new, |outline| outline_svg(outline, &glyphs, left, margin + size * 0.5, size)),
            Drawing::Placeholder => placeholder_svg(faces.label, cluster, left, margin, size),
        });
    }
    let (total_width, total_height) = (width + margin * 2.0, size + margin * 2.0);
    format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {total_width:.3} {total_height:.3}" width="{total_width:.3}" height="{total_height:.3}"><g fill="currentColor">{body}</g></svg>"#)
}

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
