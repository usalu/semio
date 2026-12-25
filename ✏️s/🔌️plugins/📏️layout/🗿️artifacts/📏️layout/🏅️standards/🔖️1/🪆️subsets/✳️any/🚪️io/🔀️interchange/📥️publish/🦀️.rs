//! 📥️ Turns an imported file into the document an edit publishes: frames and stories in the Layout, geometry in owned Drawing members.
use super::*;
use semio_framework_artifact_reference::{ArtifactDialect, ArtifactRef};
use semio_framework_diagnostic::notice::Notice;
use semio_framework_io_ports::{VectorCanvas, VectorLayer, VectorNode, VectorPoint2, VectorPoint3, VectorQuaternion, VectorRgba, VectorScene, VectorSegment, VectorStyle, VectorTransform};
use semio_os_kernel::os_store::artifact_child::ArtifactChild;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_layout_layout_model::{CharacterStyle, LayoutDrawingBirthSource, LayoutDrawingMember, ParagraphStyle, TextStyleRun};
use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint2, SemioRgba, SemioTransform};
use semio_s_artifact_stdio_semio_drawing::io::SemioDrawingFormat;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawNode, DrawStyle, PathSegment, SemioDrawingSnapshot};
use semio_s_artifact_stdio_semio_drawing_import::decode_drawing;

/// 🪆️ One Drawing member an imported document refers to.
pub struct ImportedDrawing { pub child_id: String, pub drawing: DrawingSnapshot }
/// 📦️ A document ready to publish with the Drawings it refers to and what the import had to adjust.
pub struct ImportedDocument { pub document: LayoutSnapshot, pub drawings: Vec<ImportedDrawing>, pub notices: Vec<Notice> }

const DEFAULT_TEXT_SIZE: f64 = 12.0;
const TEXT_ADVANCE: f64 = 0.6;
const DEPTH_LIMIT: usize = 64;
type Affine = [f64; 6];
const IDENTITY: Affine = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

fn compose(outer: &Affine, inner: &Affine) -> Affine {
    let [a, b, c, d, e, f] = *outer;
    let [g, h, i, j, k, l] = *inner;
    [a * g + c * h, b * g + d * h, a * i + c * j, b * i + d * j, a * k + c * l + e, b * k + d * l + f]
}
fn apply(m: &Affine, p: (f64, f64)) -> (f64, f64) { (m[0] * p.0 + m[2] * p.1 + m[4], m[1] * p.0 + m[3] * p.1 + m[5]) }
fn affine_of(t: &SemioTransform) -> Affine {
    let angle = 2.0 * t.rotation.z.atan2(t.rotation.w);
    let (sin, cos) = angle.sin_cos();
    [cos * t.scale.x, sin * t.scale.x, -sin * t.scale.y, cos * t.scale.y, t.translation.x, t.translation.y]
}
fn rgba(color: SemioRgba) -> VectorRgba { VectorRgba { r: color.r, g: color.g, b: color.b, a: color.a } }
fn point(p: SemioPoint2) -> VectorPoint2 { VectorPoint2 { x: p.x, y: p.y } }
fn segment(value: &PathSegment) -> VectorSegment {
    match *value {
        PathSegment::MoveTo { to } => VectorSegment::MoveTo { to: point(to) },
        PathSegment::LineTo { to } => VectorSegment::LineTo { to: point(to) },
        PathSegment::CubicTo { c1, c2, to } => VectorSegment::CubicTo { c1: point(c1), c2: point(c2), to: point(to) },
        PathSegment::QuadTo { c, to } => VectorSegment::QuadTo { c: point(c), to: point(to) },
        PathSegment::ArcTo { rx, ry, x_rotation, large_arc, sweep, to } => VectorSegment::ArcTo { rx, ry, x_rotation, large_arc, sweep, to: point(to) },
        PathSegment::Close => VectorSegment::Close,
    }
}

struct Split<'a, 'c> {
    styles: &'a [DrawStyle],
    document: LayoutSnapshot,
    page: Page,
    texts: usize,
    paths: usize,
    notices: Vec<Notice>,
    control: &'a mut InterchangeControl<'c>,
    nodes: usize,
}

impl Split<'_, '_> {
    fn note(&mut self, code: &str) {
        if !self.notices.iter().any(|notice| notice.code.as_str() == code) {
            self.notices.push(sentences::notice(&diagnostic(code, "")));
        }
    }
    fn text(&mut self, value: &str, at: SemioPoint2, style: Option<&str>, metadata: Option<&semio_s_artifact_stdio_semio_drawing::schema::snapshot::DrawingSourceTextMetadata>, outer: &Affine) {
        if value.is_empty() { return; }
        let matrix = metadata.and_then(|metadata| metadata.transform).map_or(*outer, |transform| compose(outer, &transform.as_array()));
        let scale = matrix[0].hypot(matrix[1]);
        let stated = metadata.and_then(|metadata| metadata.size.as_ref()).and_then(|size| size.as_unitless());
        if stated.is_none() { self.note("layout.import.text-size"); }
        let size = stated.unwrap_or(DEFAULT_TEXT_SIZE) * if scale > 0.0 { scale } else { 1.0 };
        let family = metadata.and_then(|metadata| metadata.family.as_ref()).map_or_else(|| "Anta".to_string(), |family| family.as_str().to_string());
        let color = style.and_then(|name| self.styles.iter().find(|style| style.name == name)).and_then(|style| style.fill.or(style.stroke)).map_or([0.0, 0.0, 0.0, 1.0], |c| [c.r, c.g, c.b, c.a]);
        let anchor = apply(&matrix, (at.x, at.y));
        let rotation = matrix[1].atan2(matrix[0]);
        let (width, height) = ((size * TEXT_ADVANCE * value.chars().count() as f64).max(size), size * 1.2);
        let (sin, cos) = rotation.sin_cos();
        let (dx, dy) = (width * 0.5, height * 0.5 - size);
        let center = (anchor.0 + dx * cos - dy * sin, anchor.1 + dx * sin + dy * cos);
        self.texts += 1;
        let key = self.texts;
        let (story_id, paragraph_id, character_id, frame_id) = (format!("story-{key}"), format!("paragraph-{key}"), format!("character-{key}"), format!("text-{key}"));
        self.document.paragraph_styles.push(ParagraphStyle { id: paragraph_id.clone(), name: format!("Imported {key}"), font_family: family, font_size: size, font_weight: 400, leading: height, tracking: 0.0, alignment: "left".into(), ..Default::default() });
        self.document.character_styles.push(CharacterStyle { id: character_id.clone(), name: None, font_family: None, font_size: None, font_weight: None, italic: None, color: Some(color), tracking: None });
        self.document.stories.push(TextStory { id: story_id.clone(), content: value.into(), style_runs: vec![TextStyleRun { start: 0, end: value.len() as u64, paragraph_style_id: Some(paragraph_id), character_style_id: Some(character_id) }] });
        self.page.layers[0].object_ids.push(frame_id.clone());
        self.page.frames.push(Frame::Text { id: frame_id, layer_id: self.page.layer_ids[0].clone(), bounds: LayoutBounds { x: center.0 - width * 0.5, y: center.1 - height * 0.5, width, height, rotation }, story_id, thread_next: None, columns: 1, inset: LayoutRect { x: 0.0, y: 0.0, width: 0.0, height: 0.0 }, wrap_mode: "none".into(), locked: None, visible: None, vertical_align: None });
    }
    fn node(&mut self, node: &DrawNode, matrix: &Affine, depth: usize) -> Result<Option<VectorNode>, String> {
        self.nodes += 1;
        if depth > DEPTH_LIMIT { return Err("layout.drawing.depth".into()); }
        if self.nodes > MAX_INTERCHANGE_ITEMS { return Err("layout.interchange.item-limit".into()); }
        if self.nodes % 64 == 0 { checkpoint(self.control, self.nodes, self.nodes + 1)?; }
        Ok(match node {
            DrawNode::Path { segments, style } => {
                self.paths += 1;
                Some(VectorNode::Path { segments: segments.iter().map(segment).collect(), style: Some(style.clone().unwrap_or_else(|| UNSTYLED.into())) })
            }
            DrawNode::Text { value, at, style, metadata } => {
                self.text(value, *at, style.as_deref(), metadata.as_ref(), matrix);
                None
            }
            DrawNode::Group { transform, children } => {
                let inner = compose(matrix, &affine_of(transform));
                let mut rows = Vec::with_capacity(children.len());
                for child in children {
                    rows.extend(self.node(child, &inner, depth + 1)?);
                }
                let t = transform;
                (!rows.is_empty()).then(|| VectorNode::Group { transform: VectorTransform { translation: VectorPoint3 { x: t.translation.x, y: t.translation.y, z: 0.0 }, rotation: VectorQuaternion { x: 0.0, y: 0.0, z: t.rotation.z, w: t.rotation.w }, scale: VectorPoint3 { x: t.scale.x, y: t.scale.y, z: 1.0 } }, children: rows })
            }
            DrawNode::Image { at, width, height, mime, bytes } => {
                if mime == "image/png" {
                    self.paths += 1;
                    Some(VectorNode::Image { at: point(*at), width: *width, height: *height, mime: mime.clone(), bytes: bytes.clone() })
                } else {
                    self.note("layout.import.image-format");
                    None
                }
            }
        })
    }
}

const UNSTYLED: &str = "layout-unstyled";

fn extent(node: &DrawNode, matrix: &Affine, size: &mut (f64, f64), depth: usize) {
    let mut grow = |p: (f64, f64)| { size.0 = size.0.max(p.0); size.1 = size.1.max(p.1); };
    match node {
        DrawNode::Path { segments, .. } => for value in segments {
            match *value {
                PathSegment::MoveTo { to } | PathSegment::LineTo { to } | PathSegment::ArcTo { to, .. } => grow(apply(matrix, (to.x, to.y))),
                PathSegment::QuadTo { c, to } => { grow(apply(matrix, (c.x, c.y))); grow(apply(matrix, (to.x, to.y))); }
                PathSegment::CubicTo { c1, c2, to } => { grow(apply(matrix, (c1.x, c1.y))); grow(apply(matrix, (c2.x, c2.y))); grow(apply(matrix, (to.x, to.y))); }
                PathSegment::Close => {}
            }
        },
        DrawNode::Text { at, .. } => grow(apply(matrix, (at.x, at.y))),
        DrawNode::Image { at, width, height, .. } => grow(apply(matrix, (at.x + width, at.y + height))),
        DrawNode::Group { transform, children } => if depth < DEPTH_LIMIT {
            let inner = compose(matrix, &affine_of(transform));
            for child in children { extent(child, &inner, size, depth + 1); }
        },
    }
}

/// 🧩️ Splits a standard drawing into one page: its texts become editable text frames, everything else one vector scene.
fn page_of_drawing(drawing: &SemioDrawingSnapshot, name: &str, control: &mut InterchangeControl<'_>) -> Result<(LayoutSnapshot, Option<VectorScene>, Vec<Notice>), String> {
    let (mut width, mut height) = (drawing.canvas.width, drawing.canvas.height);
    if !(width > 0.0 && height > 0.0) {
        let mut size = (0.0, 0.0);
        for layer in &drawing.layers { extent(&layer.root, &IDENTITY, &mut size, 0); }
        (width, height) = (size.0, size.1);
    }
    check_dimensions(width, height)?;
    let mut split = Split { styles: &drawing.styles, document: document(name), page: page("page-1".into(), width, height), texts: 0, paths: 0, notices: Vec::new(), control, nodes: 0 };
    let mut layers = Vec::new();
    for layer in &drawing.layers {
        if let Some(root) = split.node(&layer.root, &IDENTITY, 0)? {
            layers.push(VectorLayer { id: layer.id.clone(), name: layer.name.clone(), visible: layer.visible, root });
        }
    }
    let mut styles: Vec<VectorStyle> = Vec::new();
    for style in &drawing.styles {
        let mut fill = style.fill;
        if let Some(paint) = style.paint.as_ref().filter(|paint| !paint.is_plain()) {
            split.note("layout.import.paint-simplified");
            fill = fill.or_else(|| paint.gradient.as_ref().and_then(|gradient| gradient.stops.first()).map(|stop| stop.color));
        }
        styles.push(VectorStyle { name: style.name.clone(), fill: fill.map(rgba), stroke: style.stroke.map(rgba), stroke_width: style.stroke_width, opacity: style.opacity });
    }
    styles.push(VectorStyle { name: UNSTYLED.into(), fill: None, stroke: Some(VectorRgba { r: 0.0, g: 0.0, b: 0.0, a: 1.0 }), stroke_width: Some(1.0), opacity: None });
    let scene = (split.paths > 0).then(|| VectorScene { schema: String::new(), canvas: VectorCanvas { width, height, background: drawing.canvas.background.map(rgba) }, styles, layers });
    let Split { mut document, page, notices, texts, paths, .. } = split;
    if texts == 0 && paths == 0 { return Err("layout.import.empty".into()); }
    document.pages.push(page);
    finish_document(&mut document);
    Ok((document, scene, notices))
}

fn attach(document: &mut LayoutSnapshot, source: &LayoutDrawingBirthSource, member: LayoutDrawingMember) -> Result<(), String> {
    match source {
        LayoutDrawingBirthSource::Document => document.background_drawing = Some(member),
        LayoutDrawingBirthSource::Page { page_id } => document.pages.iter_mut().find(|page| &page.id == page_id).ok_or("layout.import.page-missing")?.background_drawing = Some(member),
    }
    Ok(())
}

/// 📥️ Reads `bytes` in `format` into a document and the Drawing members it owns; `child_id` names the member of each drawing.
pub fn import_for_publication(format: &str, bytes: &[u8], name: &str, child_id: &mut dyn FnMut(usize) -> Result<String, String>, control: &mut InterchangeControl<'_>) -> Result<ImportedDocument, String> {
    let result = import_document(format, bytes, name, control)?;
    let states_members = |document: &LayoutSnapshot| document.background_drawing.is_some() || document.pages.iter().any(|page| page.background_drawing.is_some());
    let (mut document, sources, notices) = match result.value {
        LayoutImportSourcePlan::Document { document, drawing_sources } => {
            let mut notices: Vec<Notice> = result.diagnostics.iter().map(sentences::notice).collect();
            if format == "json" && states_members(&document) { notices.push(sentences::notice(&diagnostic("layout.import.drawing-reference", ""))); }
            (document, drawing_sources, notices)
        }
        LayoutImportSourcePlan::External { format, source, name } => {
            let standard = match format { LayoutExternalDrawingFormat::Svg => SemioDrawingFormat::Svg, LayoutExternalDrawingFormat::Dxf => SemioDrawingFormat::Dxf, LayoutExternalDrawingFormat::Dwg => SemioDrawingFormat::Dwg };
            let read = decode_drawing(&source, standard)?;
            checkpoint(control, source.len(), source.len())?;
            let (document, scene, mut notices) = page_of_drawing(&read.value, &name, control)?;
            notices.extend(read.notices);
            if format == LayoutExternalDrawingFormat::Dxf { notices.push(sentences::notice(&diagnostic("layout.import.dxf-attributes", ""))); }
            let sources = scene.into_iter().map(|scene| PendingDrawingSource { source: LayoutDrawingBirthSource::Page { page_id: "page-1".into() }, scene }).collect();
            (document, sources, notices)
        }
    };
    let mut drawings = Vec::with_capacity(sources.len());
    for (index, source) in sources.into_iter().enumerate() {
        let id = child_id(index)?;
        let drawing = lift_vector_scene(source.scene, id.clone(), &mut |work| control(InterchangeProgress { completed: work, total: work + 1 }))?;
        let target = ArtifactRef { artifact_id: id.clone(), dialect: ArtifactDialect { artifact_kind: "s.draw.drawing".into(), standard: "1".into(), subset: "*".into() } };
        attach(&mut document, &source.source, LayoutDrawingMember { handle: ArtifactChild::new(id.clone(), target) })?;
        drawings.push(ImportedDrawing { child_id: id, drawing });
    }
    admit_document(&document)?;
    Ok(ImportedDocument { document, drawings, notices })
}
