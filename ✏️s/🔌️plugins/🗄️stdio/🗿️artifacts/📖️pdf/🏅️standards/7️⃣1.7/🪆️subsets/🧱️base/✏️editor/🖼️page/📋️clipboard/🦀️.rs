//! 📋️ Portable positioned PDF page objects for the editor clipboard.

use super::*;
use semio_plugin::kernel::{ClipboardError, ClipboardFragment, PasteAnchor, PastePlacement};
use semio_plugin::{MediaClass, MediaForm, MediaType};
use std::collections::BTreeMap;

const SCHEMA: &str = "stdio.pdf.clipboard.objects";
const MAX_OBJECTS: usize = 4096;

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ClipboardObject {
    page: usize,
    bounds: [f64; 4],
    paint: ClipboardPaint,
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
enum ClipboardPaint {
    Text(TextRun),
    Rectangle(RectangleRun),
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct RectangleRun {
    rect: [f64; 4],
    matrix: [f64; 6],
    fill: Option<SolidColor>,
    stroke: Option<RectangleStroke>,
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct RectangleStroke {
    color: SolidColor,
    width: f64,
    cap: String,
    join: String,
    dash: Vec<f64>,
    phase: f64,
    miter_limit: f64,
}

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
enum SolidColor {
    Gray(f64),
    Rgb([f64; 3]),
}

impl SolidColor {
    fn operator(self, stroke: bool) -> PdfOp {
        match (self, stroke) {
            (Self::Gray(gray), false) => PdfOp::SetFillGray { gray },
            (Self::Gray(gray), true) => PdfOp::SetStrokeGray { gray },
            (Self::Rgb([r, g, b]), false) => PdfOp::SetFillRgb { r, g, b },
            (Self::Rgb([r, g, b]), true) => PdfOp::SetStrokeRgb { r, g, b },
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
enum TextPart {
    Text(String),
    Adjust(f64),
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct TextRun {
    text: String,
    parts: Option<Vec<TextPart>>,
    font: String,
    size: f64,
    matrix: [f64; 6],
    fill: [f64; 3],
    stroke: [f64; 3],
    line_width: f64,
    char_spacing: f64,
    word_spacing: f64,
    render_mode: u32,
}

pub fn media_type() -> MediaType {
    MediaType { class: MediaClass::Text, form: MediaForm::Document }
}

fn invalid(reason: impl std::fmt::Display) -> ClipboardError {
    ClipboardError::ParseFailed(reason.to_string())
}

fn selection(snapshot: &PdfSnapshot, ids: &[String]) -> Result<Vec<PageObject>, ClipboardError> {
    let object_ids = ids.iter().filter(|id| paper_page_index(snapshot, id).is_none());
    let count = object_ids.clone().take(MAX_OBJECTS + 1).count();
    if count == 0 { return Err(ClipboardError::EmptySelection); }
    if count > MAX_OBJECTS { return Err(invalid("too many selected PDF objects")); }
    let mut objects = object_ids.map(|id| find_object(snapshot, id)
        .filter(|object| matches!(object.kind, ObjectKind::Text | ObjectKind::Vector) && object_displayed(snapshot, id))
        .ok_or_else(|| invalid("the selection must contain visible PDF text or solid rectangles")))
        .collect::<Result<Vec<_>, _>>()?;
    objects.sort_by_key(|object| (object.page, object.end));
    objects.dedup_by_key(|object| (object.page, object.end));
    Ok(objects)
}

fn copy_text(snapshot: &PdfSnapshot, object: PageObject, metrics: &mut FontMeasurements) -> Result<TextRun, ClipboardError> {
    let parts = if let Some(PdfOp::ShowTextArray { items }) = snapshot.pages[object.page].content.get(object.end) {
        let mut parts = Vec::new();
        for item in items {
            match item {
                PdfTextArrayItem::Adjust { amount } if !parts.is_empty() => parts.push(TextPart::Adjust(*amount)),
                PdfTextArrayItem::Adjust { .. } => {}
                PdfTextArrayItem::Text { text } if !text.is_empty() => parts.push(TextPart::Text(text.clone())),
                PdfTextArrayItem::Text { .. } => {}
                PdfTextArrayItem::Codes { codes } if !codes.is_empty() => {
                    let (text, _, _, _) = metrics.measure(&object.font, None, codes).ok_or_else(|| invalid("cannot decode positioned PDF text"))?;
                    parts.push(TextPart::Text(text));
                }
                PdfTextArrayItem::Codes { .. } => {}
            }
        }
        Some(parts)
    } else {
        None
    };
    Ok(TextRun {
        text: object.text, parts, font: object.font, size: object.font_size,
        matrix: object.text_transform, fill: object.fill,
        stroke: object.stroke, line_width: object.line_width,
        char_spacing: object.text_placement.as_ref().map_or(0.0, |state| state.char_spacing),
        word_spacing: object.text_placement.as_ref().map_or(0.0, |state| state.word_spacing),
        render_mode: object.text_placement.as_ref().map_or(0, |state| state.render_mode),
    })
}

fn rectangle(snapshot: &PdfSnapshot, object: &PageObject) -> Result<RectangleRun, ClipboardError> {
    let unsupported = || invalid("the selected PDF path must be a single unclipped solid rectangle");
    if !object.clip_quads.is_empty() || !object.clip_paths.is_empty() {
        return Err(unsupported());
    }
    let program = &snapshot.pages[object.page].content;
    let Some(PdfOp::Rectangle { x, y, width, height }) = program.get(object.start) else { return Err(unsupported()); };
    if program.iter().skip(object.start + 1).take(object.end - object.start - 1).any(|op| !matches!(op,
        PdfOp::ClosePath | PdfOp::SetFillRgb { .. } | PdfOp::SetFillGray { .. } |
        PdfOp::SetStrokeRgb { .. } | PdfOp::SetStrokeGray { .. } |
        PdfOp::SetLineWidth { .. } | PdfOp::SetLineCap { .. } | PdfOp::SetLineJoin { .. } |
        PdfOp::SetMiterLimit { .. } | PdfOp::SetDash { .. }
    )) { return Err(unsupported()); }
    let (fill, stroke) = match program.get(object.end) {
        Some(PdfOp::Fill | PdfOp::FillEvenOdd) => (true, false),
        Some(PdfOp::Stroke | PdfOp::CloseStroke) => (false, true),
        Some(PdfOp::FillStroke | PdfOp::FillStrokeEvenOdd | PdfOp::CloseFillStroke | PdfOp::CloseFillStrokeEvenOdd) => (true, true),
        _ => return Err(unsupported()),
    };
    let mut state = (Some(SolidColor::Gray(0.0)), Some(SolidColor::Gray(0.0)), true);
    let mut saved = Vec::new();
    for op in program.iter().take(object.end) {
        match op {
            PdfOp::Save => saved.push(state),
            PdfOp::Restore => state = saved.pop().ok_or_else(unsupported)?,
            PdfOp::SetFillGray { gray } => state.0 = Some(SolidColor::Gray(*gray)),
            PdfOp::SetStrokeGray { gray } => state.1 = Some(SolidColor::Gray(*gray)),
            PdfOp::SetFillRgb { r, g, b } => state.0 = Some(SolidColor::Rgb([*r, *g, *b])),
            PdfOp::SetStrokeRgb { r, g, b } => state.1 = Some(SolidColor::Rgb([*r, *g, *b])),
            PdfOp::SetFillColorSpace { .. } | PdfOp::SetFillColor { .. } | PdfOp::SetFillColorN { .. } | PdfOp::SetFillCmyk { .. } => state.0 = None,
            PdfOp::SetStrokeColorSpace { .. } | PdfOp::SetStrokeColor { .. } | PdfOp::SetStrokeColorN { .. } | PdfOp::SetStrokeCmyk { .. } => state.1 = None,
            PdfOp::SetExtGState { .. } | PdfOp::SetRenderingIntent { .. } | PdfOp::Unknown { .. } => state.2 = false,
            _ => {}
        }
    }
    if !state.2 || object.width <= 0.0 || object.height <= 0.0 {
        return Err(unsupported());
    }
    let style = &object.vector_stroke;
    let fill = fill.then(|| state.0.ok_or_else(unsupported)).transpose()?;
    let stroke = if stroke {
        Some(RectangleStroke {
            color: state.1.ok_or_else(unsupported)?, width: object.line_width, cap: style.cap.into(), join: style.join.into(),
            dash: style.dash.to_vec(), phase: style.phase, miter_limit: style.miter_limit,
        })
    } else { None };
    Ok(RectangleRun {
        rect: [*x, *y, *width, *height], matrix: object.ctm, fill, stroke,
    })
}

pub fn copy(snapshot: &PdfSnapshot, ids: &[String], source: &str) -> Result<ClipboardFragment, ClipboardError> {
    let mut metrics = FontMeasurements::new(snapshot);
    let copied = selection(snapshot, ids)?.into_iter().map(|object| {
        let page = object.page;
        let bounds = [object.x, object.y, object.width, object.height];
        let paint = if object.kind == ObjectKind::Text {
            ClipboardPaint::Text(copy_text(snapshot, object, &mut metrics)?)
        } else {
            ClipboardPaint::Rectangle(rectangle(snapshot, &object)?)
        };
        Ok(ClipboardObject { page, bounds, paint })
    }).collect::<Result<Vec<_>, ClipboardError>>()?;
    let bytes = serde_json::to_vec(&copied).map_err(invalid)?;
    if bytes.len() > semio_plugin::kernel::CLIPBOARD_TEXT_MAX_BYTES { return Err(invalid("PDF selection exceeds clipboard capacity")); }
    let text = copied.iter().filter_map(|object| match &object.paint {
        ClipboardPaint::Text(run) => Some(run.text.as_str()),
        ClipboardPaint::Rectangle(_) => None,
    }).collect::<Vec<_>>().join("\n");
    Ok(ClipboardFragment { schema: SCHEMA.into(), media_type: media_type(), dsl_text: text, pack_bytes: Some(bytes), source_app: source.into(), label: "PDF".into() })
}

pub fn cut(snapshot: &PdfSnapshot, ids: &[String]) -> Result<Vec<PdfMutation>, ClipboardError> {
    let objects = selection(snapshot, ids)?;
    for object in &objects {
        if object.kind == ObjectKind::Vector { rectangle(snapshot, object)?; }
    }
    let mut pages = BTreeMap::new();
    for object in objects.iter().rev() {
        let content = pages.entry(object.page).or_insert_with(|| snapshot.pages[object.page].content.iter().cloned().collect());
        if object.kind == ObjectKind::Text {
            delete_text(content, object).map_err(|fault| invalid(fault.message))?;
        } else {
            delete_paint(content, object);
        }
    }
    Ok(page_changes(pages))
}

fn page_changes(pages: BTreeMap<usize, Vec<PdfOp>>) -> Vec<PdfMutation> {
    pages.into_iter().map(|(index, content)| PdfMutation::SetPageContent(SetPageContent { index, content: pdf_content(content) })).collect()
}

pub fn paste(snapshot: &PdfSnapshot, fragment: &ClipboardFragment, placement: &PastePlacement) -> Result<Vec<PdfMutation>, ClipboardError> {
    if fragment.schema != SCHEMA || fragment.media_type != media_type() { return Err(ClipboardError::IncompatibleMediaType(fragment.media_type)); }
    let bytes = fragment.pack_bytes.as_deref().filter(|bytes| bytes.len() <= semio_plugin::kernel::CLIPBOARD_TEXT_MAX_BYTES).ok_or_else(|| invalid("missing PDF clipboard objects"))?;
    let objects: Vec<ClipboardObject> = serde_json::from_slice(bytes).map_err(invalid)?;
    if objects.is_empty() || objects.len() > MAX_OBJECTS || snapshot.pages.is_empty() { return Err(invalid("invalid PDF clipboard selection or target")); }
    let [left, bottom, right, top] = objects.iter().fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |[l,b,r,t], object| {
        let [x,y,w,h] = object.bounds;
        [l.min(x), b.min(y), r.max(x+w), t.max(y+h)]
    });
    let anchor = match placement.anchor {
        PasteAnchor::Original => match &objects[0].paint {
            ClipboardPaint::Text(run) => [run.matrix[4], run.matrix[5]],
            ClipboardPaint::Rectangle(_) => [objects[0].bounds[0], objects[0].bounds[1]],
        },
        PasteAnchor::Centroid => {
            let count = objects.len() as f64;
            objects.iter().fold([0.0, 0.0], |[x,y], object| [x + (object.bounds[0]+object.bounds[2]/2.0)/count, y + (object.bounds[1]+object.bounds[3]/2.0)/count])
        }
        PasteAnchor::Middle => [(left + right) / 2.0, (bottom + top) / 2.0],
        PasteAnchor::BottomLeft => [left,bottom], PasteAnchor::BottomRight => [right,bottom],
        PasteAnchor::TopLeft => [left,top], PasteAnchor::TopRight => [right,top],
    };
    let translation = placement.position.map_or([0.0,0.0], |[x,y,_]| [x-anchor[0],y-anchor[1]]);
    if !translation.iter().all(|coordinate| coordinate.is_finite()) { return Err(invalid("invalid PDF object placement")); }
    let mut pages = BTreeMap::new();
    let mut changes = Vec::new();
    let mut metrics = FontMeasurements::new(snapshot);
    for object in objects {
        let index = object.page.min(snapshot.pages.len()-1);
        let content = match pages.entry(index) {
            std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::btree_map::Entry::Vacant(entry) => entry.insert(isolated_page_content(&snapshot.pages[index]).map_err(|fault| invalid(fault.message))?),
        };
        match object.paint {
            ClipboardPaint::Text(run) => append_text(content, run, translation, snapshot, &mut metrics, &mut changes)?,
            ClipboardPaint::Rectangle(run) => append_rectangle(content, run, translation)?,
        }
    }
    changes.extend(page_changes(pages));
    Ok(changes)
}

fn translated_matrix(mut matrix: [f64; 6], [dx, dy]: [f64; 2]) -> Result<[f64; 6], ClipboardError> {
    matrix[4] += dx;
    matrix[5] += dy;
    if !matrix.iter().all(|coordinate| coordinate.is_finite()) { return Err(invalid("invalid PDF clipboard transform")); }
    Ok(matrix)
}

fn append_text(content: &mut Vec<PdfOp>, run: TextRun, translation: [f64; 2], snapshot: &PdfSnapshot, metrics: &mut FontMeasurements, changes: &mut Vec<PdfMutation>) -> Result<(), ClipboardError> {
    if run.size <= 0.0 || run.render_mode > 7 || run.line_width < 0.0 { return Err(invalid("invalid PDF text placement")); }
    let font = if metrics.codec(&run.font).is_some_and(|codec| codec.shows_text(&run.text)) { run.font } else {
        let (font, mutation) = ensure_font(snapshot, &run.text).map_err(|fault| invalid(fault.message))?;
        if let Some(mutation) = mutation { if !changes.contains(&mutation) { changes.push(mutation); } }
        font
    };
    let [r,g,b] = run.fill;
    let matrix = translated_matrix(run.matrix, translation)?;
    let [sr, sg, sb] = run.stroke;
    let show = match run.parts {
        Some(parts) => PdfOp::ShowTextArray {
            items: parts.into_iter().map(|part| match part {
                TextPart::Text(text) => PdfTextArrayItem::Text { text },
                TextPart::Adjust(amount) => PdfTextArrayItem::Adjust { amount },
            }).collect(),
        },
        None => PdfOp::ShowText { text: PdfTextString::text(run.text) },
    };
    content.extend([
        PdfOp::Save, PdfOp::BeginText,
        PdfOp::SetFont { name: font, size: run.size },
        PdfOp::SetCharSpacing { spacing: run.char_spacing },
        PdfOp::SetWordSpacing { spacing: run.word_spacing },
        PdfOp::SetTextRenderingMode { mode: run.render_mode },
        PdfOp::SetLineWidth { width: run.line_width },
        PdfOp::SetStrokeRgb { r: sr, g: sg, b: sb },
        PdfOp::SetFillRgb { r, g, b },
        PdfOp::SetTextMatrix { matrix },
        show, PdfOp::EndText, PdfOp::Restore,
    ]);
    Ok(())
}

fn append_rectangle(content: &mut Vec<PdfOp>, run: RectangleRun, translation: [f64; 2]) -> Result<(), ClipboardError> {
    let [x, y, width, height] = run.rect;
    if width == 0.0 || height == 0.0 { return Err(invalid("invalid PDF rectangle dimensions")); }
    let matrix = translated_matrix(run.matrix, translation)?;
    content.extend([PdfOp::Save, PdfOp::Transform { matrix }]);
    if let Some(fill) = run.fill { content.push(fill.operator(false)); }
    let paint = match (run.fill, run.stroke) {
        (fill, Some(stroke)) => {
            let cap = match stroke.cap.as_str() {
                "butt" => PdfLineCap::Butt, "round" => PdfLineCap::Round, "square" => PdfLineCap::Square,
                _ => return Err(invalid("invalid PDF rectangle line cap")),
            };
            let join = match stroke.join.as_str() {
                "miter" => PdfLineJoin::Miter, "round" => PdfLineJoin::Round, "bevel" => PdfLineJoin::Bevel,
                _ => return Err(invalid("invalid PDF rectangle line join")),
            };
            if stroke.width < 0.0 || stroke.miter_limit < 1.0 || stroke.dash.iter().any(|length| *length < 0.0) {
                return Err(invalid("invalid PDF rectangle stroke"));
            }
            content.extend([
                stroke.color.operator(true), PdfOp::SetLineWidth { width: stroke.width },
                PdfOp::SetLineCap { cap }, PdfOp::SetLineJoin { join }, PdfOp::SetMiterLimit { limit: stroke.miter_limit },
                PdfOp::SetDash { array: stroke.dash, phase: stroke.phase },
            ]);
            if fill.is_some() { PdfOp::FillStroke } else { PdfOp::Stroke }
        }
        (Some(_), None) => PdfOp::Fill,
        (None, None) => return Err(invalid("a clipboard rectangle needs paint")),
    };
    content.extend([PdfOp::Rectangle { x, y, width, height }, paint, PdfOp::Restore]);
    Ok(())
}


/// 🪄️ Installs the shared positioned-object clipboard for a PDF 1.7 editor controller.
#[macro_export]
macro_rules! pdf_object_clipboard {
    ($controller:expr) => {
        fn clipboard_media_type() -> Option<semio_plugin::MediaType> {
            Some(crate::editor::page::clipboard::media_type())
        }

        fn copy_fragment(doc: &semio_plugin::ArtifactView<'_, Self::Snapshot>, _: &semio_plugin::ConfigView<'_, Self::Config>, interaction: &semio_plugin::app::InteractionView<'_>) -> Result<semio_plugin::kernel::ClipboardFragment, semio_plugin::kernel::ClipboardError> {
            crate::editor::page::clipboard::copy(doc.snapshot, &interaction.selection(crate::editor::page::OBJECT_DOMAIN).ids, $controller)
        }

        fn cut_operations(doc: &semio_plugin::ArtifactView<'_, Self::Snapshot>, _: &semio_plugin::ConfigView<'_, Self::Config>, interaction: &semio_plugin::app::InteractionView<'_>) -> Vec<Self::Mutation> {
            crate::editor::page::clipboard::cut(doc.snapshot, &interaction.selection(crate::editor::page::OBJECT_DOMAIN).ids).unwrap_or_default()
        }

        fn paste_operations(doc: &semio_plugin::ArtifactView<'_, Self::Snapshot>, fragment: &semio_plugin::kernel::ClipboardFragment, placement: &semio_plugin::kernel::PastePlacement) -> Result<Vec<Self::Mutation>, semio_plugin::kernel::ClipboardError> {
            crate::editor::page::clipboard::paste(doc.snapshot, fragment, placement)
        }
    };
}

pub use crate::pdf_object_clipboard;
