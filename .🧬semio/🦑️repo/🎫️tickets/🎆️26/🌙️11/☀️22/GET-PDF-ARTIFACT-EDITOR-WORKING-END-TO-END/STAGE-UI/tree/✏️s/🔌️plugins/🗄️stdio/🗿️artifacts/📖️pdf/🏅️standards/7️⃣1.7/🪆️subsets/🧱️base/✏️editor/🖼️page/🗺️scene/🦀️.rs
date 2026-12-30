//! 🗺️ PDF page editor scene: the addressable page objects, the canvas layers and the hit test.

use super::*;

#[path = "🔡️type3-text/🦀️.rs"]
mod type3_text;

#[path = "🖍️annotation-default/🦀️.rs"]
mod annotation_default;

#[path = "🔠️truetype-text/🦀️.rs"]
mod truetype_text;

#[path = "🧊️paint-cache/🦀️.rs"]
mod paint_cache;
pub use paint_cache::{paint_work, reset_paint_cache, PaintWork};
pub(crate) use paint_cache::{cached_image, hold_image, ImageKey};
pub use paint_cache::{Painted, PaintedObject};
use paint_cache::{cached_page, hold_page, sync_paint_cache};
use semio_framework_value::{DslValue, ToValue};
use semio_s_artifact_stdio_pdf_snapshot_2::standards::v1_7::subsets::base::schema::snapshot::{PdfIndirectObject, PdfShading};
use std::rc::Rc;

//#region 🗺️Scene
/// 🖼️ Host canvas layers for the whole document.
pub fn canvas_layers(snapshot: &PdfSnapshot, sheet: &PageSheet, selected: Option<&str>, locale: Locale) -> String {
    canvas_paint(snapshot, sheet, selected, locale).layers_json()
}

/// 🎨️ The painted canvas: its layers, the zero-based pages that hold content the canvas keeps in the document but cannot paint (a placeholder stands in for it, or the page has operators the editor keeps verbatim), and the pages whose form content exceeds the paint budget or recurses. Each such page carries a localized notice layer at its top.
pub struct CanvasPaint { pub layers: Vec<Value>, pub preserved_pages: Vec<usize>, pub truncated_pages: Vec<usize> }

impl CanvasPaint {
    /// 🧾️ The host canvas layer list.
    pub fn layers_json(&self) -> String { serde_json::to_string(&self.layers).unwrap_or_else(|_| "[]".into()) }

    /// ♿️ The canvas's accessible description: the fixed description, followed by the one-based pages whose content is preserved but not displayed, and those painted incompletely.
    pub fn description(&self, locale: Locale) -> String {
        let labels = pdf_editor_labels(locale);
        let mut description = labels.canvas_description.as_str().to_owned();
        for (held, label) in [(&self.preserved_pages, &labels.preserved_pages), (&self.truncated_pages, &labels.truncated_pages)] {
            if held.is_empty() { continue; }
            let pages = held.iter().map(|page| (page + 1).to_string()).collect::<Vec<_>>().join(", ");
            description = format!("{description} {}", label.fill(&[("pages", pages.as_str())]));
        }
        description
    }
}

/// 📐️ Blank sheets drawn beyond each edge of the painted pages; one strip per edge stands for every page further out.
const OUTLINED_PAGES: usize = 16;

/// 🎨️ Paints every page and marks the pages with preserved or incompletely painted content; see [`CanvasPaint`]. Unchanged pages are reused from the paint cache.
pub fn canvas_paint<'a>(snapshot: &PdfSnapshot, sheet: &PageSheet, selected: impl IntoIterator<Item = &'a str>, locale: Locale) -> CanvasPaint {
    canvas_paint_range(snapshot, sheet, 0..snapshot.pages.len(), selected, locale)
}

/// 📄️ The shared paper layer behind a page preview or export.
pub fn page_paper_layer(id: String, [left, top, width, height]: [f64; 4]) -> OverlayLayer {
    json!({ "id": id, "segments": rect_segments(left, top, width, height), "fill": { "color": [1.0, 1.0, 1.0, 1.0] }, "stroke": { "color": [0.75, 0.75, 0.78, 1.0], "width": 1.0 } })
}

/// 🪟️ [`canvas_paint`] of the `shown` pages alone: the cost and the layers follow the window, never the document.
pub fn canvas_paint_range<'a>(snapshot: &PdfSnapshot, sheet: &PageSheet, shown: std::ops::Range<usize>, selected: impl IntoIterator<Item = &'a str>, locale: Locale) -> CanvasPaint {
    canvas_paint_layers(snapshot, sheet, shown, selected, locale, "")
}

/// 🧅️ [`canvas_paint_range`] with the view's `toggled` layer groups flipped.
pub fn canvas_paint_layers<'a>(snapshot: &PdfSnapshot, sheet: &PageSheet, shown: std::ops::Range<usize>, selected: impl IntoIterator<Item = &'a str>, locale: Locale, toggled: &str) -> CanvasPaint {
    let selected: std::collections::HashSet<_> = selected.into_iter().collect();
    let viewports = sheet.viewports();
    sync_paint_cache(snapshot, toggled);
    let mut layers = Vec::new();
    let outlined = shown.start.saturating_sub(OUTLINED_PAGES)..shown.end.saturating_add(OUTLINED_PAGES).min(viewports.len());
    for (id, beyond) in [("pages:before", 0..outlined.start), ("pages:after", outlined.end..viewports.len())] {
        let (Some(first), Some(last)) = (viewports[beyond.clone()].first(), viewports[beyond.clone()].last()) else { continue };
        let ([_, top, ..], [_, bottom, _, height]) = (first.clip_rect(), last.clip_rect());
        let (left, right) = viewports[beyond].iter().map(|viewport| viewport.clip_rect()).fold((f64::INFINITY, 0.0_f64), |(left, right), rect| (left.min(rect[0]), right.max(rect[0] + rect[2])));
        layers.push(page_paper_layer(id.into(), [left, top, right - left, bottom + height - top]));
    }
    for page_index in outlined.clone() {
        layers.push(page_paper_layer(format!("p{page_index}:paper"), viewports[page_index].clip_rect()));
    }
    for (page_index, viewport) in viewports.iter().enumerate().take(outlined.end).skip(outlined.start) {
        let id = format!("p{page_index}:paper");
        if selected.contains(id.as_str()) {
            let [left, top, width, height] = viewport.clip_rect();
            layers.push(json!({ "id": format!("{id}.selection"), "segments": rect_segments(left, top, width, height), "stroke": { "color": [0.1, 0.45, 0.95, 1.0], "width": 2.0 } }));
        }
    }
    let mut forms = FormPaint::new(FontMeasurements::new(snapshot), Layers::new(snapshot, toggled));
    let (mut preserved_pages, mut truncated_pages) = (Vec::new(), Vec::new());
    for (page_index, (page, viewport)) in snapshot.pages.iter().zip(viewports).enumerate().take(shown.end).skip(shown.start) {
        let painted = page_paint(snapshot, page_index, page, *viewport, &mut forms);
        for object in painted.objects.iter() {
            layers.extend_from_slice(&object.layers);
            if form_widget(snapshot, &object.id).is_some() {
                let [x, y, width, height] = object.frame;
                let mut mark = json!({ "id": format!("{}.field", object.id), "segments": rect_segments(x, y, width, height), "fill": { "color": [0.2, 0.45, 0.95, 0.14] }, "stroke": { "color": [0.15, 0.35, 0.75, 0.9], "width": 1.0, "screenSpace": true } });
                constrain_clip(&mut mark, object.clip);
                layers.push(mark);
            }
            if selected.contains(object.id.as_str()) {
                let [x, y, width, height] = object.frame;
                let mut frame = json!({ "id": format!("{}.selection", object.id), "segments": rect_segments(x, y, width, height), "stroke": { "color": [0.1, 0.45, 0.95, 1.0], "width": 2.0 } });
                constrain_clip(&mut frame, object.clip);
                layers.push(frame);
            }
        }
        if painted.preserved { preserved_pages.push(page_index); }
        if painted.truncated { truncated_pages.push(page_index); }
    }
    let labels = pdf_editor_labels(locale);
    for (pages, kind, notice, offset) in [(&preserved_pages, "preserved", labels.preserved_notice.as_str(), 4.0), (&truncated_pages, "truncated", labels.truncated_notice.as_str(), 18.0)] {
        for &page in pages {
            let [left, top, width, _] = viewports[page].clip_rect();
            layers.push(json!({ "id": format!("p{page}:{kind}"), "kind": "text", "x": left + 4.0, "y": top + offset, "width": (width - 8.0).max(1.0), "height": 12.0, "text": { "content": notice, "size": 10.0, "fontFamily": "Anta" }, "fill": { "color": [0.55, 0.2, 0.05, 1.0] } }));
        }
    }
    CanvasPaint { layers, preserved_pages, truncated_pages }
}

/// 📄️ The object layers of one page, from the cache while the page, its place and its resources are unchanged. The form budget is per page.
fn page_paint<'a>(snapshot: &'a PdfSnapshot, page_index: usize, page: &PdfPage, viewport: PageViewport, forms: &mut FormPaint<'a>) -> Rc<Painted> {
    let [left, top, ..] = viewport.clip_rect();
    if let Some(painted) = cached_page(page_index, page, [left, top]) { return painted; }
    forms.remaining_ops = MAX_FORM_PAINT_OPERATIONS;
    forms.truncated = false;
    let mut preserved = page.content.iter().any(|op| matches!(op, PdfOp::Unknown { .. }));
    let mut objects = Vec::new();
    let mut placed = Vec::new();
    let hidden = forms.layers.hidden_operators(&page.content);
    for object in page_objects(snapshot, page_index, page, &mut forms.metrics) {
        if forms.layers.hides(snapshot, page, &object, &hidden) { continue; }
        placed.push(object.clone());
        let item = Placed::new(object, viewport);
        let mut layers = Vec::new();
        let displayed = paint_object(snapshot, page, &page.content, &item, &mut layers, forms);
        preserved |= !displayed;
        let clip = item.viewport.clip_rect();
        for layer in &mut layers {
            constrain_clip(layer, clip);
        }
        objects.push(PaintedObject { id: item.object.id.clone(), kind: item.object.kind, bounds: [item.object.x, item.object.y, item.object.width, item.object.height], displayed, frame: [item.canvas_x, item.canvas_y, item.canvas_w.max(1.0), item.canvas_h.max(1.0)], clip, layers });
    }
    let painted = Rc::new(Painted { objects: std::sync::Arc::new(objects), placed, preserved, truncated: forms.truncated, picture: Default::default() });
    hold_page(snapshot, page_index, page, [left, top], painted.clone());
    painted
}

/// 🗃️ The painted objects of the `pages` named, with each page's viewport, from the paint cache.
pub fn painted_pages(snapshot: &PdfSnapshot, sheet: &PageSheet, pages: &[usize], toggled: &str) -> Vec<(PageViewport, Rc<Painted>)> {
    let viewports = sheet.viewports();
    sync_paint_cache(snapshot, toggled);
    let mut forms = FormPaint::new(FontMeasurements::new(snapshot), Layers::new(snapshot, toggled));
    pages.iter().filter_map(|&index| {
        let viewport = *viewports.get(index)?;
        Some((viewport, page_paint(snapshot, index, snapshot.pages.get(index)?, viewport, &mut forms)))
    }).collect()
}

/// 🖼️ The small picture of every page `pages` names, drawn from the same painted objects as the canvas; `None` where no picture can be made.
pub fn page_pictures<'a>(snapshot: &'a PdfSnapshot, sheet: &'a PageSheet, toggled: &'a str) -> impl FnMut(usize) -> Option<Rc<str>> + 'a {
    let mut forms = None;
    move |page_index| {
        let (page, viewport) = (snapshot.pages.get(page_index)?, sheet.viewport(page_index)?);
        let forms = forms.get_or_insert_with(|| {
            sync_paint_cache(snapshot, toggled);
            FormPaint::new(FontMeasurements::new(snapshot), Layers::new(snapshot, toggled))
        });
        let painted = page_paint(snapshot, page_index, page, viewport, forms);
        painted.picture.get_or_init(|| page_picture(painted.objects.iter().flat_map(|object| &object.layers), viewport.clip_rect(), THUMBNAIL_EDGE).map(Rc::from)).clone()
    }
}

/// 📄️ The zero-based page an object id (`p{page}:…`) names.
pub fn object_page_index(id: &str) -> Option<usize> {
    id.strip_prefix('p')?.split_once(':')?.0.parse().ok()
}

/// 👁️ [`objects`] the default layers with the view's `toggled` groups leave visible: what can be picked, listed and found.
pub fn visible_objects(snapshot: &PdfSnapshot, toggled: &str) -> Vec<PageObject> {
    let layers = Layers::new(snapshot, toggled);
    let concealed: Vec<_> = snapshot.pages.iter().map(|page| layers.hidden_operators(&page.content)).collect();
    objects(snapshot).into_iter().filter(|object| !layers.hides(snapshot, &snapshot.pages[object.page], object, &concealed[object.page])).collect()
}

/// 🫥️ Whether the canvas paints object `id` itself rather than a placeholder for content it keeps but cannot display; edits of an undisplayed object are refused.
pub fn object_displayed(snapshot: &PdfSnapshot, id: &str) -> bool {
    let Some(page) = object_page_index(id) else { return true };
    painted_pages(snapshot, &PageSheet::arranged(snapshot, PageLayout::COLUMN), &[page], "").first().and_then(|(_, painted)| painted.objects.iter().find(|object| object.id == id).map(|object| object.displayed)).unwrap_or(true)
}

const MAX_FORM_PAINT_DEPTH: usize = 24;
const MAX_FORM_PAINT_OPERATIONS: usize = 50_000;

struct FormPaint<'a> {
    active: Vec<&'a str>,
    active_fonts: Vec<&'a str>,
    remaining_ops: usize,
    truncated: bool,
    metrics: FontMeasurements<'a>,
    layers: Layers,
}

impl<'a> FormPaint<'a> {
    fn new(metrics: FontMeasurements<'a>, layers: Layers) -> Self { Self { active: Vec::new(), active_fonts: Vec::new(), remaining_ops: MAX_FORM_PAINT_OPERATIONS, truncated: false, metrics, layers } }
}

/// 🖌️ Paints one placed object; false when only a placeholder stands in for content the canvas cannot display.
fn paint_object<'a>(snapshot: &'a PdfSnapshot, page: &PdfPage, content: &dyn PdfProgram, item: &Placed, layers: &mut Vec<Value>, forms: &mut FormPaint<'a>) -> bool {
    let form = match item.object.kind {
        ObjectKind::Form => snapshot.form(&item.object.text).map(|form| (form, item.object.ctm)),
        ObjectKind::Annotation => match page.annotations.get(item.object.start) {
            Some(annotation) if !annotation_visible(annotation) => return true,
            Some(annotation) => annotation_appearance(snapshot, annotation),
            None => None,
        },
        _ => None,
    };
    if let Some((form, ctm)) = form {
        paint_form(snapshot, page, item, form, ctm, layers, forms);
        return true;
    }
    let first = layers.len();
    let mut displayed = true;
    let color = [item.object.fill[0] as f32, item.object.fill[1] as f32, item.object.fill[2] as f32, 1.0];
    let stroke = [item.object.stroke[0] as f32, item.object.stroke[1] as f32, item.object.stroke[2] as f32, 1.0];
    match item.object.kind {
        ObjectKind::Text => {
            let mode = item.object.text_placement.as_ref().map_or(0, |text| text.render_mode);
            if mode == 3 { return true; }
            if type3_text::paint_type3_text(snapshot, page, item, content, layers, forms) {
                attach_clips(page, item, &mut layers[first..]);
                return true;
            }
            let paint = mode & 3;
            if paint == 3 { return true; }
            if truetype_text::paint_truetype_text(item, content, paint, color, stroke, layers, forms) {
                apply_transparency(item.object.transparency, &mut layers[first..]);
                attach_clips(page, item, &mut layers[first..]);
                return true;
            }
            let display = |x: f64, y: f64| {
                let (x, y) = apply(item.object.text_transform, x, -y);
                display_point(page, [item.viewport.left, item.top], x, y)
            };
            let (x, y) = display(0.0, 0.0);
            let (along_x, along_y) = display(1.0, 0.0);
            let (down_x, down_y) = display(0.0, 1.0);
            let font_size = item.object.font_size.max(1.0);
            let base_font = snapshot.font(&item.object.font).map(|font| font.base_font()).unwrap_or(&item.object.font);
            let family = if base_font.starts_with("Courier") {
                "Share Tech Mono"
            } else if base_font.starts_with("Times") {
                "Kelly Slab"
            } else {
                "Anta"
            };
            let mut layer = json!({
                "id": item.object.id,
                "kind": "text",
                "x": 0.0,
                "y": -font_size,
                "transform": [along_x - x, along_y - y, down_x - x, down_y - y, x, y],
                "width": item.canvas_w.max(1.0),
                "height": item.canvas_h.max(1.0),
                "text": { "content": item.object.text, "size": font_size, "fontFamily": family },
            });
            if paint != 1 { layer["fill"] = json!({ "color": color }); }
            if paint != 0 { layer["stroke"] = json!({ "color": stroke, "width": item.object.line_width }); }
            layers.push(layer);
        }
        ObjectKind::Vector => {
            let (fill, even_odd, stroke_path) = vector_paint(item, content.get(item.object.end).expect("placed vector operator"));
            let segments = match stroke_path {
                Some((inverse, _, _)) => mapped_vector_segments(&item.object.path, |(x, y)| apply(inverse, x, y), !item.object.vector_stroke.dash.is_empty()),
                None => vector_segments(page, [item.viewport.left, item.top], &item.object.path),
            };
            let mut layer = json!({ "id": item.object.id, "segments": segments });
            if fill {
                layer["fill"] = json!({ "color": color });
                layer["fillRule"] = json!(if even_odd { "evenodd" } else { "nonzero" });
            }
            if let Some((_, transform, width)) = stroke_path {
                let style = &item.object.vector_stroke;
                layer["transform"] = json!(transform);
                layer["stroke"] = json!({
                    "color": stroke, "width": width, "dash": style.dash.as_ref(), "dashOffset": style.phase,
                    "cap": style.cap, "join": style.join, "miterLimit": style.miter_limit,
                });
            }
            layers.push(layer);
        }
        ObjectKind::Annotation if page.annotations.get(item.object.start).is_some_and(|annotation| annotation_default::paint_default_annotation(snapshot, page, item, annotation, layers)) => {}
        ObjectKind::Image | ObjectKind::Form | ObjectKind::Shading | ObjectKind::Annotation => {
            let preview = match item.object.kind {
                ObjectKind::Image => image_layer(snapshot, content, item),
                ObjectKind::Shading => shading_layer(snapshot, page, item),
                _ => None,
            };
            if let Some(layer) = preview {
                layers.extend(photo_backdrop(snapshot, item).filter(|_| item.object.transparency == Transparency::default()));
                layers.push(layer);
            } else {
                displayed = false;
                layers.push(json!({ "id": item.object.id, "segments": rect_segments(item.canvas_x, item.canvas_y, item.canvas_w.max(1.0), item.canvas_h.max(1.0)), "fill": { "color": if item.object.kind == ObjectKind::Image { [0.85, 0.88, 0.92, 1.0] } else { color } }, "stroke": { "color": stroke, "width": 1.0 } }));
                if item.object.kind == ObjectKind::Annotation && !item.object.text.is_empty() {
                    layers.push(json!({ "id": format!("{}.label", item.object.id), "kind": "text", "x": item.canvas_x + 4.0, "y": item.canvas_y + 4.0, "width": item.canvas_w.max(1.0), "height": 12.0, "text": { "content": item.object.text, "size": 12.0, "fontFamily": "Anta" }, "fill": { "color": [0.1, 0.1, 0.12, 1.0] } }));
                }
            }
        }
    }
    apply_transparency(item.object.transparency, &mut layers[first..]);
    attach_clips(page, item, &mut layers[first..]);
    displayed
}

/// 🫧️ Carries the constant alpha into every colour of the layers of one object, into the layer opacity of its images, and names the blend mode.
fn apply_transparency(state: Transparency, layers: &mut [Value]) {
    if state == Transparency::default() { return; }
    for layer in layers {
        if let Some(color) = layer.get_mut("fill").and_then(|fill| fill.get_mut("color")) { fade(color, state.fill()); }
        if let Some(stops) = layer.get_mut("fill").and_then(|fill| fill.get_mut("stops")).and_then(Value::as_array_mut) {
            for stop in stops { if let Some(color) = stop.get_mut("color") { fade(color, state.fill()); } }
        }
        if let Some(color) = layer.get_mut("stroke").and_then(|stroke| stroke.get_mut("color")) { fade(color, state.stroke()); }
        if layer.get("image").is_some() && state.fill() < 1.0 { layer["opacity"] = json!(layer["opacity"].as_f64().unwrap_or(1.0) * state.fill()); }
        if state.mode() != "normal" { layer["blendMode"] = json!(state.mode()); }
    }
}

fn fade(color: &mut Value, alpha: f64) {
    let Some(channels) = color.as_array_mut().filter(|channels| channels.len() >= 3) else { return };
    let faded = channels.get(3).and_then(Value::as_f64).unwrap_or(1.0) * alpha;
    channels.truncate(3);
    channels.push(json!(faded));
}

fn attach_clips(page: &PdfPage, item: &Placed, layers: &mut [Value]) {
    if !item.object.clip_quads.is_empty() {
        let clips: Vec<_> = item.object.clip_quads.iter().map(|quad| json!(display_clip(item, *quad))).collect();
        for layer in layers.iter_mut() { add_clips(layer, "clipPolygons", &clips); }
    }
    if !item.object.clip_paths.is_empty() {
        let paths: Vec<_> = item.object.clip_paths.iter().map(|clip| json!({
            "fillRule": if clip.even_odd { "evenodd" } else { "nonzero" },
            "segments": vector_segments(page, [item.viewport.left, item.top], &clip.path),
        })).collect();
        for layer in layers { add_clips(layer, "clipPaths", &paths); }
    }
}

fn add_clips(layer: &mut Value, field: &str, clips: &[Value]) {
    if let Some(existing) = layer.get_mut(field).and_then(Value::as_array_mut) { existing.extend_from_slice(clips); }
    else { layer[field] = Value::Array(clips.to_vec()); }
}

fn annotation_visible(annotation: &PdfAnnotation) -> bool { annotation.flags & (2 | 32) == 0 }

fn annotation_appearance<'a>(snapshot: &'a PdfSnapshot, annotation: &PdfAnnotation) -> Option<(&'a PdfFormXObject, PdfMatrix)> {
    let form_id = match &annotation.appearance.as_ref()?.normal {
        PdfAppearanceEntry::Single { form } => form,
        PdfAppearanceEntry::States { states } => {
            let state = annotation.appearance_state.as_deref()?;
            &states.iter().find(|appearance| appearance.state == state)?.form
        }
    };
    let form = snapshot.form(form_id)?;
    let (left, bottom, width, height) = semio_s_artifact_stdio_pdf_page_coordinates::bounds(&form_corners(form, PDF_IDENTITY_MATRIX));
    let [x0, y0, x1, y1] = annotation.rect;
    let [x, y, w, h] = [x0.min(x1), y0.min(y1), (x1 - x0).abs(), (y1 - y0).abs()];
    if width <= 0.0 || height <= 0.0 || w <= 0.0 || h <= 0.0 { return None; }
    let [sx, sy] = [w / width, h / height];
    let matrix = [sx, 0.0, 0.0, sy, x - left * sx, y - bottom * sy];
    matrix.iter().all(|value| value.is_finite()).then_some((form, matrix))
}

fn paint_form<'a>(snapshot: &'a PdfSnapshot, page: &PdfPage, item: &Placed, form: &'a PdfFormXObject, ctm: PdfMatrix, layers: &mut Vec<Value>, paint: &mut FormPaint<'a>) {
    if paint.active.len() >= MAX_FORM_PAINT_DEPTH || paint.active.contains(&form.id.as_str()) || form.content.len() > paint.remaining_ops {
        paint.truncated = true;
        return;
    }
    paint.active.push(&form.id);
    paint.remaining_ops -= form.content.len();
    let clip = [item.canvas_x, item.canvas_y, item.canvas_w, item.canvas_h];
    let first = layers.len();
    let hidden = paint.layers.hidden_operators(&form.content);
    for mut object in form_objects(snapshot, form, &item.object, ctm, &mut paint.metrics) {
        if paint.layers.hides(snapshot, page, &object, &hidden) { continue; }
        object.id = format!("{}/{}", item.object.id, object.id);
        let (canvas_x, canvas_y, canvas_w, canvas_h) = item.viewport.rect(object.x, object.y, object.width, object.height);
        let child = Placed { object, top: item.top, viewport: item.viewport, canvas_x, canvas_y, canvas_w, canvas_h };
        paint_object(snapshot, page, &form.content, &child, layers, paint);
    }
    paint.active.pop();
    let quad = canvas_form_quad(page, item, form, ctm);
    let oriented = quad.iter().zip(quad.iter().cycle().skip(1)).any(|(a, b)| a[0] != b[0] && a[1] != b[1]);
    for layer in &mut layers[first..] {
        constrain_clip(layer, clip);
        if oriented {
            let mut polygons = layer.get_mut("clipPolygons").and_then(Value::as_array_mut);
            if let Some(polygons) = &mut polygons {
                polygons.push(json!(quad));
            } else {
                layer["clipPolygons"] = json!([quad]);
            }
        }
    }
}

fn display_clip(item: &Placed, quad: ClipQuad) -> [[f64; 2]; 4] {
    quad.map(|(x, y)| {
        let (x, y) = item.viewport.point(x, y);
        [x, y]
    })
}

fn canvas_form_quad(page: &PdfPage, item: &Placed, form: &PdfFormXObject, ctm: PdfMatrix) -> [[f64; 2]; 4] {
    form_corners(form, ctm).map(|(x, y)| {
        let (x, y) = display_point(page, [item.viewport.left, item.top], x, y);
        [x, y]
    })
}

use semio_s_artifact_stdio_pdf_page_coordinates::{quad_contains, stroke_contains, vector_contains};

pub fn constrain_clip(layer: &mut Value, clip: [f64; 4]) {
    let current = layer.get("clipRect").and_then(|rect| {
        Some([rect[0].as_f64()?, rect[1].as_f64()?, rect[2].as_f64()?, rect[3].as_f64()?])
    });
    let [x, y, width, height] = clip;
    layer["clipRect"] = if let Some([left, top, w, h]) = current {
        let (intersection_x, intersection_y) = (x.max(left), y.max(top));
        json!([intersection_x, intersection_y, ((x + width).min(left + w) - intersection_x).max(0.0), ((y + height).min(top + h) - intersection_y).max(0.0)])
    } else {
        json!(clip)
    };
}

fn vector_paint(item: &Placed, op: &PdfOp) -> (bool, bool, Option<(PdfMatrix, PdfMatrix, f64)>) {
    let fill = !matches!(op, PdfOp::Stroke | PdfOp::CloseStroke);
    let even_odd = matches!(op, PdfOp::FillEvenOdd | PdfOp::FillStrokeEvenOdd | PdfOp::CloseFillStrokeEvenOdd);
    let mut stroke = None;
    if !matches!(op, PdfOp::Fill | PdfOp::FillEvenOdd) {
        let ctm = item.object.ctm;
        if let Some(inverse) = invert(ctm) {
            let display = |x, y| { let (x, y) = apply(ctm, x, y); item.viewport.point(x, y) };
            let ((x, y), (a, b), (c, d)) = (display(0.0, 0.0), display(1.0, 0.0), display(0.0, 1.0));
            let transform = [a - x, b - y, c - x, d - y, x, y];
            let width = item.object.line_width;
            let width = if width == 0.0 { 0.5 / (a - x).hypot(b - y).max((c - x).hypot(d - y)) } else { width };
            if width > 0.0 && width.is_finite() { stroke = Some((inverse, transform, width)); }
        }
    }
    (fill, even_odd, stroke)
}

/// 🎯 Top-most selectable object at the canvas point.
pub fn hit_test(snapshot: &PdfSnapshot, sheet: &PageSheet, x: f64, y: f64) -> Option<String> {
    hit_test_layers(snapshot, sheet, x, y, "")
}

/// 🧅️ [`hit_test`] that skips what the view's `toggled` layer state hides.
pub fn hit_test_layers(snapshot: &PdfSnapshot, sheet: &PageSheet, x: f64, y: f64, toggled: &str) -> Option<String> {
    let page_index = sheet.page_at(x, y)?;
    let viewport = sheet.viewport(page_index)?;
    let (_, painted) = painted_pages(snapshot, sheet, &[page_index], toggled).into_iter().next()?;
    painted.placed.iter().rev().map(|object| Placed::new(object.clone(), viewport)).find(|item| {
        if !item.object.clip_quads.iter().all(|quad| quad_contains(display_clip(item, *quad), x, y))
            || !item.object.clip_paths.iter().all(|clip| vector_contains(&clip.path, item.viewport, (x, y), true, clip.even_odd, None)) { return false; }
        if item.object.kind == ObjectKind::Vector {
            let op = &snapshot.pages[item.object.page].content[item.object.end];
            let (fill, even_odd, stroke) = vector_paint(item, op);
            let padding = stroke.map_or(0.0, |(_, [a, b, c, d, ..], width)| {
                width * (a.hypot(b) + c.hypot(d)) * item.object.vector_stroke.miter_limit.max(2.0) / 2.0
            });
            if x < item.canvas_x - padding || x > item.canvas_x + item.canvas_w + padding
                || y < item.canvas_y - padding || y > item.canvas_y + item.canvas_h + padding { return false; }
            return (fill && vector_contains(&item.object.path, item.viewport, (x, y), true, even_odd, None))
                || stroke.is_some_and(|(inverse, transform, width)| {
                    stroke_contains(&item.object.path, inverse, transform, (x, y), width, &item.object.vector_stroke)
                });
        }
        x >= item.canvas_x && x <= item.canvas_x + item.canvas_w && y >= item.canvas_y && y <= item.canvas_y + item.canvas_h
            && match item.object.kind {
                ObjectKind::Image => {
                    let quad = semio_s_artifact_stdio_pdf_page_coordinates::unit_square(item.object.ctm).map(|(u, v)| {
                        let (cx, cy) = item.viewport.point(u, v);
                        [cx, cy]
                    });
                    quad_contains(quad, x, y)
                }
                ObjectKind::Form => snapshot.form(&item.object.text).is_none_or(|form| quad_contains(canvas_form_quad(&snapshot.pages[item.object.page], item, form, item.object.ctm), x, y)),
                ObjectKind::Annotation => snapshot.pages[item.object.page].annotations.get(item.object.start).is_some_and(annotation_visible),
                _ => true,
            }
    }).map(|item| item.object.id)
}
//#endregion 🗺️Scene
