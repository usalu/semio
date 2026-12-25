//! 🖊️ The drawing hub into layout, y-down in points. A drawing whose layers each open with a `page-boundary` rectangle
//! gives one page per layer in order; any other drawing gives one page of the canvas size with its layers. Rectangles,
//! text and pictures become frames; other paths have no frame and are named.
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_framework_artifact_reference::Dialect;
use semio_os_kernel::io::io_mechanism::{Deserializer, IoRunControl};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::{CharacterStyle, LayoutBounds, LayoutRect, Page, ParagraphStyle, TextStyleRun};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
use semio_s_artifact_stdio_semio_drawing::schema::geometry::{compose_affine, semio_transform_affine, transform_point, Affine};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawLayer, DrawNode, DrawStyle, PathSegment, SemioDrawingSnapshot};

use crate::export::serializers::artifacts::semio::v1::drawing::{FRAME_BOUNDS, PAGE_BOUNDARY};
use crate::import::deserializers::artifacts::semio::draft;
use crate::interchange::{loss, InterchangeDiagnostic};
use crate::routes::{self, checkpoint, outcome, unpack};

const IDENTITY: Affine = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

/// ▭️ `(x, y, width, height)` of a path that is one closed axis-aligned rectangle.
fn rectangle(segments: &[PathSegment]) -> Option<(f64, f64, f64, f64)> {
    let mut points = Vec::new();
    for (index, segment) in segments.iter().enumerate() {
        match segment {
            PathSegment::MoveTo { to } if index == 0 => points.push(*to),
            PathSegment::LineTo { to } => points.push(*to),
            PathSegment::Close if index + 1 == segments.len() => {}
            _ => return None,
        }
    }
    if points.len() == 5 && points[4] == points[0] {
        points.pop();
    }
    if points.len() != 4 || !matches!(segments.last(), Some(PathSegment::Close)) {
        return None;
    }
    let near = |a: f64, b: f64| (a - b).abs() < 1e-6;
    if !(0..4).all(|index| near(points[index].x, points[(index + 1) % 4].x) != near(points[index].y, points[(index + 1) % 4].y)) {
        return None;
    }
    let low = |values: [f64; 4]| values.into_iter().fold(f64::INFINITY, f64::min);
    let high = |values: [f64; 4]| values.into_iter().fold(f64::NEG_INFINITY, f64::max);
    let xs = [points[0].x, points[1].x, points[2].x, points[3].x];
    let ys = [points[0].y, points[1].y, points[2].y, points[3].y];
    Some((low(xs), low(ys), high(xs) - low(xs), high(ys) - low(ys)))
}

/// 📐️ The frame bounds of a local box under `matrix`, unless the matrix skews or mirrors it.
fn bounds(matrix: &Affine, (x, y, width, height): (f64, f64, f64, f64)) -> Option<LayoutBounds> {
    let [a, b, c, d, _, _] = *matrix;
    let (sx, sy) = (a.hypot(b), c.hypot(d));
    if !(sx > 0.0 && sy > 0.0) || (a * c + b * d).abs() > 1e-8 * sx * sy || a * d - b * c <= 0.0 {
        return None;
    }
    let [cx, cy] = transform_point(matrix, [x + width * 0.5, y + height * 0.5]);
    let (width, height) = (width * sx, height * sy);
    Some(LayoutBounds { x: cx - width * 0.5, y: cy - height * 0.5, width, height, rotation: b.atan2(a) })
}

fn boundary(root: &DrawNode) -> Option<(f64, f64)> {
    let DrawNode::Group { children, .. } = root else { return None };
    match children.first() {
        Some(DrawNode::Path { segments, style: Some(style) }) if style == PAGE_BOUNDARY => rectangle(segments).map(|(_, _, width, height)| (width, height)),
        _ => None,
    }
}

fn text_size(node: &DrawNode) -> Option<f64> {
    let DrawNode::Text { metadata, .. } = node else { return None };
    metadata.as_ref()?.size.as_ref()?.as_unitless().filter(|size| *size > 0.0)
}

struct Walk<'a> {
    styles: &'a [DrawStyle],
    doc: LayoutSnapshot,
    page: Page,
    layer: String,
    paths: usize,
    lost: std::collections::BTreeSet<&'static str>,
}

impl<'a> Walk<'a> {
    fn style(&self, name: &Option<String>) -> Option<&'a DrawStyle> {
        name.as_ref().and_then(|name| self.styles.iter().find(|style| &style.name == name))
    }

    /// 🔤️ One text frame for the lines of a text block whose first baseline is at `first`.
    fn text(&mut self, frame: LayoutBounds, inset: LayoutRect, lines: &[&str], size: f64, leading: f64, colour: Option<[f32; 4]>) -> Result<(), String> {
        let content = lines.join("\n");
        let paragraph = format!("paragraph-{size}-{leading}");
        if !self.doc.paragraph_styles.iter().any(|style| style.id == paragraph) {
            self.doc.paragraph_styles.push(ParagraphStyle { id: paragraph.clone(), name: format!("Text {size}"), font_family: "Helvetica".into(), font_size: size, font_weight: 400, leading, tracking: 0.0, alignment: "left".into(), ..Default::default() });
        }
        let character = colour.map(|colour| {
            let id = format!("character-{}", colour.map(|channel| channel.to_string()).join("-"));
            if !self.doc.character_styles.iter().any(|style| style.id == id) {
                self.doc.character_styles.push(CharacterStyle { id: id.clone(), name: None, font_family: None, font_size: None, font_weight: None, italic: None, color: Some(colour), tracking: None });
            }
            id
        });
        let runs = if content.is_empty() { Vec::new() } else { vec![TextStyleRun { start: 0, end: content.len() as u64, paragraph_style_id: Some(paragraph), character_style_id: character }] };
        draft::text(&mut self.doc, &mut self.page, &self.layer, frame, inset, content, runs)
    }

    fn colour(&self, name: &Option<String>) -> Option<[f32; 4]> {
        self.style(name).and_then(|style| style.fill).map(|fill| [fill.r, fill.g, fill.b, fill.a])
    }

    /// 🔲️ The group of one text frame: its `frame-bounds` rectangle and one node per line.
    fn text_group(&mut self, matrix: &Affine, children: &[DrawNode]) -> Result<bool, String> {
        let Some((DrawNode::Path { segments, style: Some(marker) }, lines)) = children.split_first() else { return Ok(false) };
        let Some(local) = rectangle(segments).filter(|_| marker == FRAME_BOUNDS) else { return Ok(false) };
        let texts: Vec<(&str, SemioPoint2, &Option<String>)> = lines.iter().filter_map(|node| match node {
            DrawNode::Text { value, at, style, .. } => Some((value.as_str(), *at, style)),
            _ => None,
        }).collect();
        let (Some(frame), Some(&(_, at, style)), true) = (bounds(matrix, local), texts.first(), texts.len() == lines.len()) else { return Ok(false) };
        let size = lines.first().and_then(text_size).unwrap_or(12.0);
        let leading = texts.get(1).map(|next| next.1.y - at.y).filter(|leading| *leading > 0.0).unwrap_or(size * 1.2);
        let inset = LayoutRect { x: at.x - local.0, y: at.y - local.1 - size, width: 0.0, height: 0.0 };
        let colour = self.colour(style);
        self.text(frame, inset, &texts.iter().map(|text| text.0).collect::<Vec<_>>(), size, leading, colour)?;
        Ok(true)
    }

    fn node(&mut self, matrix: &Affine, node: &DrawNode) -> Result<(), String> {
        match node {
            DrawNode::Group { transform, children } => {
                let matrix = compose_affine(matrix, &semio_transform_affine(transform));
                if !self.text_group(&matrix, children)? {
                    children.iter().try_for_each(|child| self.node(&matrix, child))?;
                }
            }
            DrawNode::Path { segments, style } => {
                if matches!(style.as_deref(), Some(PAGE_BOUNDARY | FRAME_BOUNDS)) {
                    return Ok(());
                }
                let Some(frame) = rectangle(segments).and_then(|local| bounds(matrix, local)) else {
                    self.paths += 1;
                    return Ok(());
                };
                let paint = self.style(style);
                let colour = |value: Option<semio_s_artifact_stdio_semio_base::schema::geometry::SemioRgba>| value.map(|value| [value.r, value.g, value.b, value.a]);
                let (fill, stroke) = (colour(paint.and_then(|style| style.fill)), colour(paint.and_then(|style| style.stroke)));
                if paint.is_some_and(|style| style.paint.is_some() || style.opacity.is_some_and(|opacity| opacity < 1.0) || style.stroke_width.is_some_and(|width| width != 1.0)) {
                    self.lost.insert("layout.import.paint-simplified");
                }
                draft::rect(&mut self.page, &self.layer, frame, fill, stroke)?;
            }
            DrawNode::Text { value, at, style, .. } => {
                let size = text_size(node).unwrap_or(12.0);
                let width = (value.chars().count() as f64 * size * 0.6).max(size);
                let Some(frame) = bounds(matrix, (at.x, at.y - size, width, size * 1.2)) else {
                    self.lost.insert("layout.import.skew-dropped");
                    return Ok(());
                };
                self.lost.insert("layout.import.text-bounds-estimated");
                let colour = self.colour(style);
                self.text(frame, LayoutRect { x: 0.0, y: 0.0, width: 0.0, height: 0.0 }, &[value], size, size * 1.2, colour)?;
            }
            DrawNode::Image { at, width, height, mime, bytes } => match bounds(matrix, (at.x, at.y, *width, *height)) {
                Some(frame) => draft::image(&mut self.doc, &mut self.page, &self.layer, frame, mime, bytes)?,
                None => {
                    self.lost.insert("layout.import.skew-dropped");
                }
            },
        }
        Ok(())
    }
}

/// 📄️ The pages of `drawing` and what they do not carry.
pub fn drawing_into_layout(drawing: &SemioDrawingSnapshot, mut proceed: impl FnMut() -> bool) -> Result<(LayoutSnapshot, Vec<InterchangeDiagnostic>), String> {
    let sizes: Option<Vec<(f64, f64)>> = drawing.layers.iter().map(|layer| boundary(&layer.root)).collect();
    let paged = sizes.as_ref().is_some_and(|sizes| !sizes.is_empty());
    let pages: Vec<((f64, f64), &[DrawLayer])> = if paged { drawing.layers.iter().zip(sizes.unwrap_or_default()).map(|(layer, size)| (size, std::slice::from_ref(layer))).collect() } else { vec![((drawing.canvas.width, drawing.canvas.height), drawing.layers.as_slice())] };
    let mut doc = draft::document();
    let mut lost = std::collections::BTreeSet::new();
    let mut paths = 0;
    for ((width, height), layers) in pages {
        let page = draft::page(&doc, width, height)?;
        let mut walk = Walk { styles: &drawing.styles, doc, page, layer: String::new(), paths: 0, lost };
        for (index, layer) in layers.iter().enumerate() {
            if !proceed() {
                return Err("layout.import.cancelled".into());
            }
            walk.layer = format!("layer-{}-{}", walk.page.id, index + 1);
            let name = if paged { "Content".into() } else { layer.name.clone() };
            draft::layer(&mut walk.page, walk.layer.clone(), name, layer.visible);
            match &layer.root {
                DrawNode::Group { children, .. } if paged => {
                    walk.page.name = layer.name.clone();
                    children.iter().try_for_each(|child| walk.node(&IDENTITY, child))?;
                }
                root => walk.node(&IDENTITY, root)?,
            }
        }
        if walk.page.layers.is_empty() {
            let layer = format!("layer-{}-1", walk.page.id);
            draft::layer(&mut walk.page, layer, "Content".into(), true);
        }
        paths += walk.paths;
        lost = walk.lost;
        doc = walk.doc;
        doc.pages.push(walk.page);
    }
    let mut losses: Vec<_> = lost.into_iter().map(|code| loss(code, None)).collect();
    if paths > 0 {
        losses.push(loss("layout.import.paths-dropped", Some(&paths.to_string())));
    }
    Ok((draft::finish(doc)?, losses))
}

pub struct DrawingIntoLayout;

impl Deserializer<LayoutSnapshot> for DrawingIntoLayout {
    const FROM: Dialect = routes::DRAWING;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<LayoutSnapshot> {
        checkpoint(control)?;
        let drawing = unpack(payload)?;
        let (doc, losses) = drawing_into_layout(&drawing, || control.checkpoint().is_ok()).map_err(routes::refusal)?;
        Ok(outcome(doc, losses))
    }
}
