//! 🃏️ Puts card drawings into the neutral page scene, and says what the drawing formats cannot carry.

use crate::interchange::{loss, InterchangeDiagnostic};
use semio_framework_io_ports::{VectorNode, VectorPoint2, VectorRgba, VectorScene, VectorSegment, VectorStyle};
use semio_s_artifact_layout_card_host::contract::drawing::{placement, CardDrawing};
use semio_s_artifact_layout_card_host::contract::{CardColor, CardIssue, CardRule, CardSegment};
use semio_s_artifact_layout_card_host::CardFinished;
use semio_s_artifact_layout_card_host::paint::{self, CardShape};
use semio_s_artifact_layout_layout_engine::scene::cards::{advance_exact, host, DisplayCard};
use semio_s_artifact_layout_layout_model::snapshot::page_projection::layout_snapshot_to_scene;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::{Frame, LayoutBounds, Page};
use std::rc::Rc;

/// 🗃️ Cards already drawn, by [`drawing_key`].
pub type CardDrawings = std::collections::BTreeMap<String, CardDrawing>;

/// 🔑️ What tells one drawn card of a document from another.
pub fn drawing_key(card: &DisplayCard) -> String {
    format!("{}@{}x{}", card.object_id, card.bounds[2], card.bounds[3])
}

/// 🖍️ The drawing of `card`: the one given, or the one its proxy draws now.
fn drawing(card: &DisplayCard, drawings: &CardDrawings) -> Result<CardDrawing, String> {
    if let Some(drawing) = drawings.get(&drawing_key(card)) {
        return Ok(drawing.clone());
    }
    finish(card).map(|finished| finished.drawing.clone()).ok_or_else(|| "layout.export.card-unfinished".into())
}

fn finish(card: &DisplayCard) -> Option<Rc<CardFinished>> {
    (0..TURNS).find_map(|_| advance_exact(card))
}

/// 🚧️ Job turns a cold export grants one card.
const TURNS: usize = 65_536;

/// 🗂️ The parent frames under a page and its own, in projection order.
fn frames<'a>(doc: &'a LayoutSnapshot, page: &'a Page) -> (&'a [Frame], &'a [Frame]) {
    let parent = page.parent_page_id.as_ref().and_then(|id| doc.parent_pages.iter().find(|parent| &parent.id == id));
    (parent.map_or(&[], |parent| parent.frames.as_slice()), &page.frames)
}

fn record(doc: &LayoutSnapshot, frame: &Frame, bounds: Option<&LayoutBounds>) -> Option<DisplayCard> {
    let Frame::Card { id, bounds: own, card_kind, content, link_id, .. } = frame else { return None };
    #[cfg(test)]
    work::card();
    Some(DisplayCard::new(doc, id, bounds.unwrap_or(own), card_kind, content, link_id.as_deref()))
}

fn placed(doc: &LayoutSnapshot, page: &Page, frame: &Frame) -> Option<DisplayCard> {
    record(doc, frame, page.overrides.iter().find(|value| value.object_id == frame.id()).and_then(|value| value.bounds.as_ref()))
}

/// 🔎️ Every card frame of the document with the name the page projection gives its placeholder.
pub fn cards(doc: &LayoutSnapshot) -> impl Iterator<Item = (String, DisplayCard)> + '_ {
    doc.pages.iter().flat_map(move |page| {
        let (parent, own) = frames(doc, page);
        parent.iter().chain(own).filter_map(move |frame| placed(doc, page, frame).map(|card| (format!("frame-{}-{}", page.id, frame.id()), card)))
    })
}

/// 👉️ The first card at or after the frame slot `cursor`, which moves past it.
pub fn next_card(doc: &LayoutSnapshot, cursor: &mut usize) -> Option<DisplayCard> {
    let mut first = 0;
    for page in &doc.pages {
        let (parent, own) = frames(doc, page);
        let end = first + parent.len() + own.len();
        while *cursor < end {
            let index = *cursor - first;
            *cursor += 1;
            if let Some(card) = parent.get(index).or_else(|| own.get(index - parent.len())).and_then(|frame| placed(doc, page, frame)) {
                return Some(card);
            }
        }
        first = end;
    }
    None
}

/// 👣️ Spends one job turn on the card at or after the frame slot `next`; `true` once every card is drawn.
pub fn prepare_one(doc: &LayoutSnapshot, next: &mut usize, drawings: &CardDrawings) -> bool {
    let mut after = *next;
    let Some(card) = next_card(doc, &mut after) else { return true };
    let done = drawings.contains_key(&drawing_key(&card)) || advance_exact(&card).is_some();
    *next = if done { after } else { after - 1 };
    false
}

/// 🧵️ Spends one job turn on the card of `frame` and keeps its finished drawing; `true` once nothing is left to draw.
pub fn draw_turn(doc: &LayoutSnapshot, frame: &Frame, drawings: &mut CardDrawings) -> bool {
    let Some(card) = record(doc, frame, None) else { return true };
    let key = drawing_key(&card);
    if drawings.contains_key(&key) {
        return true;
    }
    let Some(finished) = advance_exact(&card) else { return false };
    drawings.insert(key, finished.drawing.clone());
    true
}

/// 🏁️ Draws the card of `frame`, asking `check` before every turn whether to go on.
pub fn draw_checked(doc: &LayoutSnapshot, frame: &Frame, drawings: &mut CardDrawings, mut check: impl FnMut() -> Result<(), String>) -> Result<(), String> {
    for _ in 0..TURNS {
        check()?;
        if draw_turn(doc, frame, drawings) {
            return Ok(());
        }
    }
    Err("layout.export.card-unfinished".into())
}

fn segment(segment: &CardSegment) -> VectorSegment {
    let point = |[x, y]: [f64; 2]| VectorPoint2 { x, y };
    match *segment {
        CardSegment::Move { to } => VectorSegment::MoveTo { to: point(to) },
        CardSegment::Line { to } => VectorSegment::LineTo { to: point(to) },
        CardSegment::Quad { ctrl, to } => VectorSegment::QuadTo { c: point(ctrl), to: point(to) },
        CardSegment::Cubic { ctrl1, ctrl2, to } => VectorSegment::CubicTo { c1: point(ctrl1), c2: point(ctrl2), to: point(to) },
        CardSegment::Close => VectorSegment::Close,
    }
}

/// 🧱️ The filled area of a path as closed outlines of trapezoids and triangles, its clips applied.
fn pieces(paint: &paint::CardPaint, path: &semio_s_artifact_layout_card_host::contract::CardPath) -> Vec<Vec<CardSegment>> {
    let identity = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
    let mut regions = vec![(paint::lines(&path.segments, &paint.map), path.rule == CardRule::EvenOdd)];
    regions.extend(paint.clips.iter().map(|clip| (paint::lines(&clip.segments, &identity), clip.even_odd)));
    paint::trapezoids(&regions).into_iter().map(|corners| {
        let outline = corners.into_iter().enumerate().map(|(index, to)| if index == 0 { CardSegment::Move { to } } else { CardSegment::Line { to } });
        outline.chain([CardSegment::Close]).collect()
    }).collect()
}

/// 🖼️ The scene nodes of one card, centred on its frame as the projection's frame group expects. With `solid`
/// a fill becomes solid pieces without a line of their own, for the writers that fill only triangles and quadrilaterals.
fn nodes(name: &str, card: &DisplayCard, drawings: &CardDrawings, styles: &mut Vec<VectorStyle>, solid: bool) -> Result<Vec<VectorNode>, String> {
    let drawing = drawing(card, drawings)?;
    let [_, _, width, height, _] = card.bounds;
    let map = placement(drawing.size, -width * 0.5, -height * 0.5, width, height, 0.0);
    let rgba = |[r, g, b, a]: CardColor| VectorRgba { r, g, b, a };
    let mut out = Vec::new();
    for (index, paint) in paint::paints(&drawing, &map).iter().enumerate() {
        match &paint.shape {
            CardShape::Path(path) => {
                let scale = (paint.map[0] * paint.map[3] - paint.map[1] * paint.map[2]).abs().sqrt();
                let fill = path.fill.filter(|fill| fill[3] > 0.0);
                let dashed = path.stroke.as_ref().is_some_and(|stroke| !stroke.dash.is_empty());
                let line = |stroke: &Option<semio_s_artifact_layout_card_host::contract::CardStroke>| stroke.as_ref().map(|stroke| (rgba(stroke.color), Some(stroke.width * scale)));
                let mut pass = |fill: Option<CardColor>, stroke: Option<semio_s_artifact_layout_card_host::contract::CardStroke>, pen: Option<(VectorRgba, Option<f64>)>, outlines: Option<Vec<Vec<CardSegment>>>, styles: &mut Vec<VectorStyle>| {
                    let style = format!("{name}-{index}-{}", styles.len());
                    styles.push(VectorStyle { name: style.clone(), fill: fill.map(rgba), stroke: pen.map(|pen| pen.0), stroke_width: pen.and_then(|pen| pen.1), opacity: None });
                    let outlines = outlines.unwrap_or_else(|| {
                        let mut part = path.clone();
                        (part.fill, part.stroke) = (fill, stroke);
                        paint::outlines(&paint::CardPaint { shape: CardShape::Path(part), ..paint.clone() })
                    });
                    out.extend(outlines.iter().map(|outline| VectorNode::Path { segments: outline.iter().map(segment).collect(), style: Some(style.clone()) }));
                };
                match fill.filter(|_| solid) {
                    Some(color) => {
                        let hidden = VectorRgba { r: 0.0, g: 0.0, b: 0.0, a: 0.0 };
                        pass(Some(color), None, Some((hidden, None)), Some(pieces(paint, path)), styles);
                        let pen = line(&path.stroke).or(Some((rgba(color), None)));
                        let stroke = path.stroke.clone();
                        pass(None, stroke.clone(), pen, if stroke.is_none() { Some(paint::outlines(paint)) } else { None }, styles);
                    }
                    None if fill.is_some() && dashed => {
                        pass(path.fill, None, None, None, styles);
                        pass(None, path.stroke.clone(), line(&path.stroke), None, styles);
                    }
                    None => pass(path.fill, path.stroke.clone(), line(&path.stroke), None, styles),
                }
            }
            CardShape::Image(image) => {
                let png = semio_framework_pixels::encode_png(&semio_framework_pixels::RasterImage { width: image.columns, height: image.rows, pixels: image.pixels.clone() }).map_err(|error| error.to_string())?;
                let at = semio_s_artifact_layout_card_host::contract::drawing::apply(&paint.map, image.at);
                out.push(VectorNode::Image { at: VectorPoint2 { x: at[0], y: at[1] }, width: image.size[0] * paint.map[0].hypot(paint.map[1]), height: image.size[1] * paint.map[2].hypot(paint.map[3]), mime: "image/png".into(), bytes: png });
            }
            CardShape::Open(_) | CardShape::Close => {}
        }
    }
    Ok(out)
}

fn fill(node: &mut VectorNode, cards: &[(String, DisplayCard)], drawings: &CardDrawings, styles: &mut Vec<VectorStyle>, solid: bool) -> Result<(), String> {
    let VectorNode::Group { children, .. } = node else { return Ok(()) };
    if let [VectorNode::Path { style: Some(style), .. }] = children.as_slice() {
        if let Some((name, card)) = cards.iter().find(|(name, _)| name == style) {
            styles.retain(|known| &known.name != name);
            *children = nodes(name, card, drawings, styles, solid)?;
            return Ok(());
        }
    }
    children.iter_mut().try_for_each(|child| fill(child, cards, drawings, styles, solid))
}

/// 🖍️ The page scene with every card drawn in place of its placeholder.
pub fn layout_drawing_scene(doc: &LayoutSnapshot, drawings: &CardDrawings, solid: bool) -> Result<VectorScene, String> {
    let mut scene = layout_snapshot_to_scene(doc)?;
    let cards: Vec<_> = cards(doc).collect();
    if !cards.is_empty() {
        for layer in &mut scene.layers {
            fill(&mut layer.root, &cards, drawings, &mut scene.styles, solid)?;
        }
    }
    Ok(scene)
}

/// 🧮️ The most pixels the picture of one card takes.
const PICTURE_PIXELS: usize = 1 << 20;

/// 🖼️ The PNG of one card frame's drawing with its pixel size and pixels per point; other frames have none.
pub fn card_picture(doc: &LayoutSnapshot, frame: &Frame, drawings: &CardDrawings) -> Result<Option<(Vec<u8>, u32, u32, f64)>, String> {
    let Some(card) = record(doc, frame, None) else { return Ok(None) };
    let (width, height, scale, pixels) = paint::picture(&drawing(&card, drawings)?, PICTURE_PIXELS);
    let png = semio_framework_pixels::encode_png(&semio_framework_pixels::RasterImage { width, height, pixels }).map_err(|error| error.to_string())?;
    Ok(Some((png, width, height, scale)))
}

/// 〰️ One flattened card contour in frame points, for the writers that take polylines.
#[derive(Clone, Debug)]
pub struct CardContour {
    pub points: Vec<[f64; 2]>,
    pub closed: bool,
    pub fill: Option<CardColor>,
    pub stroke: Option<CardColor>,
}

/// 🧵️ The contours of one card frame, origin at its top left corner and unrotated; other frames have none.
pub fn card_contours(doc: &LayoutSnapshot, frame: &Frame, drawings: &CardDrawings) -> Result<Vec<CardContour>, String> {
    let Some(card) = record(doc, frame, None) else { return Ok(Vec::new()) };
    let bounds = frame.bounds();
    #[cfg(test)]
    work::contour();
    let drawing = drawing(&card, drawings)?;
    let map = placement(drawing.size, 0.0, 0.0, bounds.width, bounds.height, 0.0);
    Ok(paint::paints(&drawing, &map).iter().flat_map(|paint| {
        let (outlines, fill, stroke) = match &paint.shape {
            CardShape::Open(_) | CardShape::Close => (Vec::new(), None, None),
            CardShape::Path(path) => (paint::outlines(paint), path.fill, path.stroke.as_ref().map(|stroke| stroke.color)),
            CardShape::Image(image) => (vec![paint::image_outline(&paint.map, image)], None, Some([0.0, 0.0, 0.0, 1.0])),
        };
        outlines.into_iter().flat_map(|outline| paint::lines(&outline, &[1.0, 0.0, 0.0, 1.0, 0.0, 0.0])).map(move |line| CardContour { points: line.points, closed: line.closed, fill, stroke }).collect::<Vec<_>>()
    }).collect())
}

/// 🚫️ Why a card exports as a grey cross: what the export drew from the stored original, else what the preview asset draws.
fn refusal(doc: &LayoutSnapshot, card: &DisplayCard) -> Option<CardIssue> {
    let original = card.link_index.and_then(|index| doc.links.get(index)).and_then(|link| {
        let mut original = card.clone();
        original.use_original(&link.hash);
        let [_, _, width, height, _] = original.bounds;
        host::shared(|cache| cache.refusal(&original.kind, &original.content, original.asset_hash, [width, height]))
    });
    original.unwrap_or_else(|| finish(card).and_then(|finished| finished.issues.first().filter(|_| finished.refused).cloned()))
}

/// 💬️ The issue of the refused card frame `id`.
pub fn card_issue(doc: &LayoutSnapshot, id: &str) -> Option<CardIssue> {
    cards(doc).find(|(_, card)| card.object_id == id).and_then(|(_, card)| refusal(doc, &card))
}

/// 🚦️ What `format` cannot carry of the document's cards: one entry for every card frame it concerns, and one carrying
/// the issue code, as `layout.export.card-refused.<issue>`, for every card that could not be drawn.
pub fn card_diagnostics(doc: &LayoutSnapshot, format: &str) -> Vec<InterchangeDiagnostic> {
    let code = match format {
        "dxf" | "dwg" => Some("layout.export.card-geometry-only"),
        "pdf" | "step" | "stp" => Some("layout.export.card-outlines"),
        "idml" => Some("layout.export.card-picture"),
        "svg" | "png" => None,
        _ => return Vec::new(),
    };
    let mut named = std::collections::BTreeSet::new();
    cards(doc)
        .filter(|(_, card)| named.insert(card.object_id.clone()))
        .flat_map(|(_, card)| {
            let format_loss = code.map(|code| loss(code, Some(&card.object_id)));
            let refused = refusal(doc, &card).map(|issue| loss(&format!("layout.export.card-refused.{}", issue.code), Some(&card.object_id)));
            format_loss.into_iter().chain(refused)
        })
        .collect()
}

/// 🧮️ Work counters the complexity laws read.
#[cfg(test)]
mod work {
    use std::cell::Cell;

    thread_local! {
        static CARDS: Cell<usize> = const { Cell::new(0) };
        static CONTOURS: Cell<usize> = const { Cell::new(0) };
    }

    pub fn reset() {
        CARDS.set(0);
        CONTOURS.set(0);
    }

    pub fn card() {
        CARDS.set(CARDS.get() + 1);
    }

    pub fn contour() {
        CONTOURS.set(CONTOURS.get() + 1);
    }

    pub fn cards() -> usize {
        CARDS.get()
    }

    pub fn contours() -> usize {
        CONTOURS.get()
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
