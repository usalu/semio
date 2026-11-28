//! 📋️ Portable positioned text runs for the PDF editor clipboard.

use super::*;
use semio_plugin::kernel::{ClipboardError, ClipboardFragment, PasteAnchor, PastePlacement};
use semio_plugin::{MediaClass, MediaForm, MediaType};
use std::collections::BTreeMap;

const SCHEMA: &str = "stdio.pdf.clipboard.text";
const MAX_RUNS: usize = 4096;

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
enum TextPart {
    Text(String),
    Adjust(f64),
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct TextRun {
    page: usize,
    text: String,
    parts: Option<Vec<TextPart>>,
    font: String,
    size: f64,
    matrix: [f64; 6],
    bounds: [f64; 4],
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
    if ids.is_empty() { return Err(ClipboardError::EmptySelection); }
    if ids.len() > MAX_RUNS { return Err(invalid("too many selected PDF text runs")); }
    let mut objects = ids.iter().map(|id| find_object(snapshot, id).filter(|object| object.kind == ObjectKind::Text && object_displayed(snapshot, id)).ok_or_else(|| invalid("the selection must contain visible PDF text runs"))).collect::<Result<Vec<_>, _>>()?;
    objects.sort_by_key(|object| (object.page, object.end));
    objects.dedup_by_key(|object| (object.page, object.end));
    Ok(objects)
}

pub fn copy(snapshot: &PdfSnapshot, ids: &[String], source: &str) -> Result<ClipboardFragment, ClipboardError> {
    let mut metrics = FontMeasurements::new(snapshot);
    let runs = selection(snapshot, ids)?.into_iter().map(|object| {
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
            page: object.page, text: object.text, parts, font: object.font, size: object.font_size,
            matrix: object.text_transform, bounds: [object.x, object.y, object.width, object.height], fill: object.fill,
            stroke: object.stroke, line_width: object.line_width,
            char_spacing: object.text_placement.as_ref().map_or(0.0, |state| state.char_spacing),
            word_spacing: object.text_placement.as_ref().map_or(0.0, |state| state.word_spacing),
            render_mode: object.text_placement.as_ref().map_or(0, |state| state.render_mode),
        })
    }).collect::<Result<Vec<_>, ClipboardError>>()?;
    let bytes = serde_json::to_vec(&runs).map_err(invalid)?;
    if bytes.len() > semio_plugin::kernel::CLIPBOARD_TEXT_MAX_BYTES { return Err(invalid("PDF text selection exceeds clipboard capacity")); }
    let text = runs.iter().map(|run| run.text.as_str()).collect::<Vec<_>>().join("\n");
    Ok(ClipboardFragment { schema: SCHEMA.into(), media_type: media_type(), dsl_text: text, pack_bytes: Some(bytes), source_app: source.into(), label: "PDF".into() })
}

pub fn cut(snapshot: &PdfSnapshot, ids: &[String]) -> Result<Vec<PdfMutation>, ClipboardError> {
    let mut pages = BTreeMap::new();
    for object in selection(snapshot, ids)?.iter().rev() {
        let content = pages.entry(object.page).or_insert_with(|| snapshot.pages[object.page].content.iter().cloned().collect());
        delete_text(content, object).map_err(|fault| invalid(fault.message))?;
    }
    Ok(page_changes(pages))
}

fn page_changes(pages: BTreeMap<usize, Vec<PdfOp>>) -> Vec<PdfMutation> {
    pages.into_iter().map(|(index, content)| PdfMutation::SetPageContent(SetPageContent { index, content: pdf_content(content) })).collect()
}

pub fn paste(snapshot: &PdfSnapshot, fragment: &ClipboardFragment, placement: &PastePlacement) -> Result<Vec<PdfMutation>, ClipboardError> {
    if fragment.schema != SCHEMA || fragment.media_type != media_type() { return Err(ClipboardError::IncompatibleMediaType(fragment.media_type)); }
    let bytes = fragment.pack_bytes.as_deref().filter(|bytes| bytes.len() <= semio_plugin::kernel::CLIPBOARD_TEXT_MAX_BYTES).ok_or_else(|| invalid("missing PDF text runs"))?;
    let runs: Vec<TextRun> = serde_json::from_slice(bytes).map_err(invalid)?;
    if runs.is_empty() || runs.len() > MAX_RUNS || snapshot.pages.is_empty() { return Err(invalid("invalid PDF clipboard selection or target")); }
    let [left, bottom, right, top] = runs.iter().fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |[l,b,r,t], run| {
        let [x,y,w,h] = run.bounds;
        [l.min(x), b.min(y), r.max(x+w), t.max(y+h)]
    });
    let anchor = match placement.anchor {
        PasteAnchor::Original => [runs[0].matrix[4], runs[0].matrix[5]],
        PasteAnchor::Centroid => {
            let count = runs.len() as f64;
            runs.iter().fold([0.0, 0.0], |[x,y], run| [x + (run.bounds[0]+run.bounds[2]/2.0)/count, y + (run.bounds[1]+run.bounds[3]/2.0)/count])
        }
        PasteAnchor::Middle => [(left + right) / 2.0, (bottom + top) / 2.0],
        PasteAnchor::BottomLeft => [left,bottom], PasteAnchor::BottomRight => [right,bottom],
        PasteAnchor::TopLeft => [left,top], PasteAnchor::TopRight => [right,top],
    };
    let [dx,dy] = placement.position.map_or([0.0,0.0], |[x,y,_]| [x-anchor[0],y-anchor[1]]);
    let mut pages = BTreeMap::new();
    let mut changes = Vec::new();
    let mut metrics = FontMeasurements::new(snapshot);
    for run in runs {
        if run.size <= 0.0 || run.render_mode > 7 || run.line_width < 0.0 || !dx.is_finite() || !dy.is_finite() { return Err(invalid("invalid PDF text placement")); }
        let font = if metrics.codec(&run.font).is_some_and(|codec| codec.shows_text(&run.text)) { run.font } else {
            let (font, mutation) = ensure_font(snapshot, &run.text).map_err(|fault| invalid(fault.message))?;
            if let Some(mutation) = mutation { if !changes.contains(&mutation) { changes.push(mutation); } }
            font
        };
        let index = run.page.min(snapshot.pages.len()-1);
        let content = match pages.entry(index) {
            std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::btree_map::Entry::Vacant(entry) => entry.insert(isolated_page_content(&snapshot.pages[index]).map_err(|fault| invalid(fault.message))?),
        };
        let [r,g,b] = run.fill;
        let mut matrix = run.matrix;
        matrix[4] += dx;
        matrix[5] += dy;
        if !matrix.iter().all(|coordinate| coordinate.is_finite()) { return Err(invalid("invalid PDF text transform")); }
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
    }
    changes.extend(page_changes(pages));
    Ok(changes)
}


/// 🪄️ Installs the shared positioned-text clipboard for a PDF 1.7 editor controller.
#[macro_export]
macro_rules! pdf_text_clipboard {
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

pub use crate::pdf_text_clipboard;
