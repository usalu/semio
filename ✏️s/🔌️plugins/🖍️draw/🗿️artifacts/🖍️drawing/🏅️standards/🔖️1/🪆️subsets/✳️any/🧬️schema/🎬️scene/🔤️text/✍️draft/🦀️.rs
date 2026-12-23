//! ✍️ The draft of one text being typed, laid out by the same paragraph engine, fonts and line breaks as the committed text.
use super::{invalid, paragraph_style};
use crate::preparation::DocumentSceneError;
use semio_framework_2d_text_font::work::RetainedWorkLedger;
use semio_framework_2d_text_font::{AdmittedFont, FontOutlineLimits, StaticFontBytes};
use semio_framework_2d_text_font_catalog::FontCatalogAdmissionJob;
use semio_framework_2d_text_font_run::paragraph::{FontParagraph, FontParagraphCursor};
use semio_framework_2d_text_font_shape_unicode::line_break::{AdmittedLineBreak, LineBreakDataAdmissionJob, LINE_BREAK_BYTES};
use semio_framework_2d_text_font_shape_unicode::{AdmittedUnicode, UnicodeDataAdmissionJob, UNICODE_BYTES};
use semio_framework_value::{AuthoringWallet, RetainedAllocationEffect as Effect, RetainedCloneGrant};
use semio_s_artifact_draw_drawing_model::font_family::DrawingFontFamily;
use semio_s_artifact_draw_drawing_model::typography::DrawingTextTypography;
use semio_s_artifact_draw_drawing_model::text_path::{point_at, DrawingTextPath, DrawingTextPathSide, GlyphPlacement};
use semio_s_artifact_draw_drawing_model::PathSegment;
use semio_ui_scene::{TextOverlayLine, TextOverlayStop};
use std::cell::RefCell;
use std::rc::Rc;

/// 🧮️ The longest draft the engine lays out, in bytes.
pub const DRAFT_TEXT_BYTES: usize = 16384;

const TURNS: usize = 1 << 26;
const TURN_WORK: u64 = 1 << 40;

/// 🖋️ Glyph outlines and caret stops of one draft in the text's local frame: x from the anchor, y from the top of the first line.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DraftTextLayout {
    pub segments: Vec<PathSegment>,
    pub lines: Vec<TextOverlayLine>,
    /// 🧮️ Paragraph engine turns this call spent; paragraphs unchanged since the last call cost none.
    pub turns: usize,
    pub glyphs: Vec<DraftGlyph>,
}

/// 🔡️ One glyph of a draft: its pen, its advance and the outline segments that are its own.
#[derive(Clone, Debug, PartialEq)]
pub struct DraftGlyph {
    pub x: f64,
    pub advance: f64,
    pub segments: std::ops::Range<usize>,
}

const BREAKS: [char; 7] = ['\n', '\r', '\u{b}', '\u{c}', '\u{85}', '\u{2028}', '\u{2029}'];

/// 🧷️ What one paragraph lays out to, independent of its place in the draft: offsets from its start, `top` from its first line.
#[derive(PartialEq)]
struct ParagraphKey {
    text: String,
    face: &'static str,
    size: u64,
    typography: DrawingTextTypography,
}

struct LayoutData {
    unicode: AdmittedUnicode<StaticFontBytes>,
    line_break: AdmittedLineBreak<StaticFontBytes>,
}

thread_local! {
    static DATA: RefCell<Option<Rc<LayoutData>>> = const { RefCell::new(None) };
    static PARAGRAPHS: RefCell<Vec<(ParagraphKey, Rc<DraftTextLayout>)>> = const { RefCell::new(Vec::new()) };
    static FONTS: RefCell<Vec<(&'static str, Rc<Vec<AdmittedFont<StaticFontBytes>>>)>> = const { RefCell::new(Vec::new()) };
}

fn drive(mut turn: impl FnMut(&mut RetainedWorkLedger, &mut Effect<'_>) -> Result<bool, &'static str>) -> Result<usize, DocumentSceneError> {
    let grant = RetainedCloneGrant { maximum_items: usize::MAX, maximum_copy_bytes: usize::MAX, maximum_capacity_bytes: usize::MAX, maximum_release_bytes: usize::MAX, maximum_depth: usize::MAX };
    let mut wallet = AuthoringWallet::self_funded();
    for turns in 1..=TURNS {
        let mut work = RetainedWorkLedger::new(grant);
        let done = wallet.run_invoked(grant, TURN_WORK, |effect| turn(&mut work, effect)).map_err(|_| invalid("Draft layout authority refused"))?;
        if done.ok_or_else(|| invalid("Draft layout quote refused"))?.output.map_err(invalid)? {
            return Ok(turns);
        }
    }
    Err(invalid("Draft layout did not finish"))
}

fn limits() -> FontOutlineLimits {
    FontOutlineLimits { max_glyphs: 65536, max_segments: 65536, max_work: 1_000_000_000, ..Default::default() }
}

fn data() -> Result<Rc<LayoutData>, DocumentSceneError> {
    if let Some(data) = DATA.with(|data| data.borrow().clone()) {
        return Ok(data);
    }
    let mut unicode = UnicodeDataAdmissionJob::new(StaticFontBytes(UNICODE_BYTES), limits().max_work);
    drive(|work, effect| Ok(unicode.advance(1, work, effect)?.done))?;
    let mut line_break = LineBreakDataAdmissionJob::new(StaticFontBytes(LINE_BREAK_BYTES), limits().max_work);
    drive(|work, effect| Ok(line_break.advance(1, work, effect)?.done))?;
    let data = Rc::new(LayoutData { unicode: unicode.take_result().map_err(invalid)?, line_break: line_break.take_result().map_err(invalid)? });
    DATA.with(|slot| *slot.borrow_mut() = Some(data.clone()));
    Ok(data)
}

fn fonts(face: &'static str) -> Result<Rc<Vec<AdmittedFont<StaticFontBytes>>>, DocumentSceneError> {
    if let Some(fonts) = FONTS.with(|fonts| fonts.borrow().iter().find(|(name, _)| *name == face).map(|(_, fonts)| fonts.clone())) {
        return Ok(fonts);
    }
    let mut catalog = FontCatalogAdmissionJob::new(face, 400, limits());
    drive(|work, effect| Ok(catalog.advance(1, work, effect)?.done))?;
    let fonts = Rc::new(catalog.take_result().map_err(invalid)?);
    FONTS.with(|slot| slot.borrow_mut().push((face, fonts.clone())));
    Ok(fonts)
}

/// ✂️ The hard-broken paragraphs of `text`, each with its terminator.
fn paragraphs(text: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut start = 0;
    for (at, character) in text.char_indices() {
        let end = at + character.len_utf8();
        if BREAKS.contains(&character) && !(character == '\r' && text[end..].starts_with('\n')) {
            found.push(&text[start..end]);
            start = end;
        }
    }
    if start < text.len() {
        found.push(&text[start..]);
    }
    found
}

/// 🖋️ Lays out `text` as the committed text layer of the same family, size and typography is laid out, anchored at the origin.
/// Only paragraphs that changed since the last call run the engine; the others move down or up.
pub fn layout_draft_text(text: &str, family: DrawingFontFamily, typography: Option<DrawingTextTypography>, size: f64) -> Result<DraftTextLayout, DocumentSceneError> {
    if text.len() > DRAFT_TEXT_BYTES {
        return Err(invalid("Draft text exceeds its layout limit"));
    }
    let typography = typography.unwrap_or_default();
    let style = paragraph_style(&typography, 0.0, 0.0, size);
    let anchor = typography.box_width.map_or(0.0, |width| width * typography.alignment().factor());
    let face = family.face(typography.italic_or_default());
    let previous = PARAGRAPHS.with(|cache| cache.take());
    let mut kept = Vec::new();
    let mut whole = DraftTextLayout::default();
    let mut offset = 0;
    for paragraph in paragraphs(text) {
        let key = ParagraphKey { text: paragraph.to_owned(), face, size: size.to_bits(), typography };
        let laid = match previous.iter().chain(&kept).find(|(known, _)| *known == key) {
            Some((_, laid)) => laid.clone(),
            None => {
                let data = data()?;
                let fonts = fonts(face)?;
                let mut cursor = FontParagraphCursor::new(paragraph, fonts.len(), paragraph_style(&typography, 0.0, 0.0, size), &[], limits(), data.unicode.layout, data.line_break.layout);
                let turns = drive(|work, effect| Ok(cursor.advance(paragraph, &fonts, &[], data.unicode.source.0, data.line_break.source.0, 1, work, effect)?.done))?;
                whole.turns += turns;
                let shaped = cursor.take_result().map_err(invalid)?;
                let glyphs = shaped.glyphs.iter().map(|glyph| DraftGlyph { x: glyph.origin[0], advance: glyph.advance, segments: glyph.segment_start..glyph.segment_start + glyph.segment_count }).collect();
                Rc::new(DraftTextLayout { segments: shaped.segments.iter().map(semio_s_artifact_draw_drawing_geometry::from_kernel_segment).collect(), lines: caret_lines(paragraph, &shaped, anchor, style.line_height), turns, glyphs })
            }
        };
        let top = whole.lines.len() as f64 * style.line_height;
        let first = whole.segments.len();
        whole.glyphs.extend(laid.glyphs.iter().map(|glyph| DraftGlyph { x: glyph.x, advance: glyph.advance, segments: first + glyph.segments.start..first + glyph.segments.end }));
        whole.segments.extend(semio_s_artifact_draw_drawing_geometry::transform_path_by_matrix(&laid.segments, [1.0, 0.0, 0.0, 1.0, 0.0, top]));
        whole.lines.extend(laid.lines.iter().map(|line| TextOverlayLine { top: top + line.top, height: line.height, stops: line.stops.iter().map(|stop| TextOverlayStop { offset: offset + stop.offset, x: stop.x, frame: None }).collect() }));
        offset += utf16(paragraph, paragraph.len());
        kept.push((key, laid));
    }
    if text.is_empty() || text.ends_with(BREAKS) {
        whole.lines.push(empty_line(offset, whole.lines.len(), anchor, style.line_height));
    }
    PARAGRAPHS.with(|cache| *cache.borrow_mut() = kept);
    Ok(whole)
}

/// 🛤️ Stands a straight draft of a text at `[x, y]` on its measured path, as the committed text stands: every glyph turned at its
/// advance midpoint, glyphs past an end dropped, and every caret stop framed by the point and tangent at its arc length.
pub fn draft_text_on_path(layout: &DraftTextLayout, line: &[[f64; 5]], path: &DrawingTextPath, [x, y]: [f64; 2], size: f64) -> DraftTextLayout {
    let mut segments = Vec::new();
    for glyph in &layout.glyphs {
        let Some(placement) = GlyphPlacement::on(line, path, [x, y + size], x + glyph.x, glyph.advance) else { continue };
        let straight = semio_s_artifact_draw_drawing_geometry::transform_path_by_matrix(&layout.segments[glyph.segments.clone()], [1.0, 0.0, 0.0, 1.0, x, y]);
        segments.extend(straight.into_iter().map(|segment| placement.segment(segment)));
    }
    let segments = semio_s_artifact_draw_drawing_geometry::transform_path_by_matrix(&segments, [1.0, 0.0, 0.0, 1.0, -x, -y]);
    let total = line.last().map_or(0.0, |vertex| vertex[2]);
    let frame = |arc: f64, top: f64| {
        let at = (path.start_offset + arc).clamp(0.0, total);
        let ([px, py], [tx, ty]) = match path.side {
            DrawingTextPathSide::Left => point_at(line, at)?,
            DrawingTextPathSide::Right => point_at(line, total - at).map(|(point, [tx, ty])| (point, [-tx, -ty]))?,
        };
        let below = top - size;
        Some([px - ty * below - x, py + tx * below - y, tx, ty])
    };
    let lines = layout.lines.iter().map(|row| TextOverlayLine { top: row.top, height: row.height, stops: row.stops.iter().map(|stop| TextOverlayStop { offset: stop.offset, x: stop.x, frame: frame(stop.x, row.top) }).collect() }).collect();
    DraftTextLayout { segments, lines, turns: layout.turns, glyphs: Vec::new() }
}

fn utf16(text: &str, byte: usize) -> u32 {
    text[..byte].encode_utf16().count() as u32
}

fn empty_line(offset: u32, index: usize, x: f64, height: f64) -> TextOverlayLine {
    TextOverlayLine { top: index as f64 * height, height, stops: vec![TextOverlayStop { offset, x, frame: None }] }
}

/// 🧷️ One stop before every cluster of a line and one behind its last, in UTF-16 offsets of the draft.
fn caret_lines(text: &str, paragraph: &FontParagraph, anchor: f64, height: f64) -> Vec<TextOverlayLine> {
    let mut glyphs = paragraph.glyphs.iter().collect::<Vec<_>>();
    glyphs.sort_by_key(|glyph| (glyph.line, glyph.source_at));
    let mut next = 0;
    let mut lines = Vec::new();
    for (index, line) in paragraph.lines.iter().enumerate() {
        let end = line.start + text[line.start..line.end].trim_end_matches(BREAKS).len();
        let backwards = line.level % 2 == 1;
        let mut clusters: Vec<(usize, f64, f64)> = Vec::new();
        while next < glyphs.len() && glyphs[next].line <= index {
            let glyph = glyphs[next];
            next += 1;
            let (left, right) = (glyph.origin[0], glyph.origin[0] + glyph.advance);
            match clusters.last_mut() {
                Some(cluster) if cluster.0 == glyph.source_at => (cluster.1, cluster.2) = (cluster.1.min(left), cluster.2.max(right)),
                _ => clusters.push((glyph.source_at, left, right)),
            }
        }
        let mut stops = clusters.iter().filter(|cluster| cluster.0 >= line.start && cluster.0 < end).map(|cluster| TextOverlayStop { offset: utf16(text, cluster.0), x: if backwards { cluster.2 } else { cluster.1 }, frame: None }).collect::<Vec<_>>();
        let behind = clusters.iter().filter(|cluster| cluster.0 < end).map(|cluster| if backwards { cluster.1 } else { cluster.2 }).reduce(|a, b| if backwards { a.min(b) } else { a.max(b) });
        stops.push(TextOverlayStop { offset: utf16(text, end), x: behind.unwrap_or(anchor), frame: None });
        lines.push(TextOverlayLine { top: index as f64 * height, height, stops });
    }
    if lines.is_empty() {
        lines.push(empty_line(0, 0, anchor, height));
    }
    lines
}

/// 🔠️ One straight glyph of a text on a path: its pen position, advance and outline.
type StraightGlyph = (f64, f64, Vec<PathSegment>);

thread_local! {
    static FOLLOWED: RefCell<Option<(ParagraphKey, [u64; 2], Rc<Vec<StraightGlyph>>)>> = const { RefCell::new(None) };
}

/// 🧵️ The outlines of a text on a path as the committed scene places them, for a reference that is not committed yet. The
/// straight layout is kept between calls, so a drag only moves glyphs.
#[allow(clippy::too_many_arguments)]
pub fn layout_path_text(text: &str, family: DrawingFontFamily, typography: Option<DrawingTextTypography>, [x, y]: [f64; 2], size: f64, line: &[[f64; 5]], path: &DrawingTextPath) -> Result<Vec<PathSegment>, DocumentSceneError> {
    if text.len() > DRAFT_TEXT_BYTES {
        return Err(invalid("Draft text exceeds its layout limit"));
    }
    let typography = DrawingTextTypography { box_width: None, ..typography.unwrap_or_default() };
    let face = family.face(typography.italic_or_default());
    let single = text.replace(['\n', '\r'], " ");
    let key = ParagraphKey { text: single.clone(), face, size: size.to_bits(), typography };
    let origin = [x.to_bits(), y.to_bits()];
    let laid = match FOLLOWED.with(|cache| cache.borrow().as_ref().filter(|(known, at, _)| *known == key && *at == origin).map(|(_, _, laid)| laid.clone())) {
        Some(laid) => laid,
        None => {
            let data = data()?;
            let fonts = fonts(face)?;
            let mut cursor = FontParagraphCursor::new(&single, fonts.len(), paragraph_style(&typography, x, y, size), &[], limits(), data.unicode.layout, data.line_break.layout);
            drive(|work, effect| Ok(cursor.advance(&single, &fonts, &[], data.unicode.source.0, data.line_break.source.0, 1, work, effect)?.done))?;
            let shaped = cursor.take_result().map_err(invalid)?;
            let segments = shaped.segments.iter().map(semio_s_artifact_draw_drawing_geometry::from_kernel_segment).collect::<Vec<_>>();
            let laid = Rc::new(shaped.glyphs.iter().map(|glyph| (glyph.origin[0], glyph.advance, segments[glyph.segment_start..glyph.segment_start + glyph.segment_count].to_vec())).collect::<Vec<_>>());
            FOLLOWED.with(|cache| *cache.borrow_mut() = Some((key, origin, laid.clone())));
            laid
        }
    };
    let mut placed = Vec::new();
    for (glyph_x, advance, segments) in laid.iter() {
        if let Some(placement) = GlyphPlacement::on(line, path, [x, y + size], *glyph_x, *advance) {
            placed.extend(segments.iter().map(|segment| placement.segment(segment.clone())));
        }
    }
    Ok(placed)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
