//! ✍️ PDF page editor authoring: new annotations, form value fill with appearance regeneration, page replace, merge and extract.

use semio_framework_io_base64::{base64_standard_decode_controlled, base64_standard_encode_controlled, Base64Control};
use semio_plugin::Fault;
use semio_s_artifact_stdio_pdf_editor_document::{carry_image_sources, OutputBundle, OutputFile, cancelled, fault, free_entry_key, none_if_empty, page_of, refuse, resolve_page, PdfFault};
use semio_s_artifact_stdio_pdf_io_export::standards::v1_7::subsets::base::io::{export::{encode_pdf, encode_pdf_forgetting, missing_numbers, Carry, EncodeOptions, Translation}, import::{decode_natural_pdf, decode_pdf}, mutation_bridge::apply_pdf_mutation};
use semio_s_artifact_stdio_pdf_mut_family_8::standards::v1_7::subsets::base::schema::mutations::{InsertAnnotation, InsertObject, InsertPage, PdfMutation, MovePage, RemovePage, SetPageRotation, RemoveCatalogEntry, RemoveTrailerEntry, SetCatalogEntry, SetInfo, SetTrailerEntry, SetViewerPreferences, RemoveNamedDestination, ReplacePage, PdfPageAttributes, SetPageAttributes, SetNamedDestination, SetOpenAction, SetOutlines, SetPageLabels, SetAcroForm, SetAnnotation, SetColorSpace, SetExtGState, SetFont, SetForm, SetImage, SetPattern, SetProperties, SetShading, SetEmbeddedFile, SetOptionalContent};
use semio_s_artifact_stdio_pdf_snapshot_2::standards::v1_7::subsets::base::schema::snapshot::{
    PdfAcroForm, PdfAction, PdfActionKind, PdfAnnotation, PdfAnnotationKind, PdfAppearance, PdfAppearanceEntry, PdfAppearanceState, PdfBorderStyle, PdfDestination, PdfDestinationFit, PdfExtGState, PdfColorSpace, PdfFont, PdfFontKind, PdfInfo, PdfFormField, PdfFormFieldKind, PdfDictEntry, PdfFormXObject, PdfMarkupAnnotation, PdfNamedDestination, PdfObject, PdfOp, PdfViewerPreferences, PdfOpenAction, PdfOutlineItem, PdfPage, PdfPageLabelRange, PdfPattern, PdfPatternKind, PdfPropertyList, PdfRect, PdfSnapshot, PdfSoftMask, PdfTextString, PdfEmbeddedFile, PdfFileSpecification, PdfOptionalContentGroup, PdfPageLabelStyle, PdfPageLabels,
};
use serde_json::json;
use std::collections::HashSet;
use std::time::{Duration, Instant};

//#region ✍️Authoring
#[path = "🧳️carry/🦀️.rs"]
mod carry;
use self::carry::{carried, carried_entry, carried_group, field_references, page_references, resource_references, Placement};

#[path = "🗜️optimise/🦀️.rs"]
mod optimise;
pub use self::optimise::{optimise_effects, optimise_report, file_size, OptimiseWork, OPTIMISE_TOOL};

pub const MAX_SOURCE_BYTES: u32 = 16 * 1024 * 1024;
pub const OPERATION_DEADLINE: Duration = Duration::from_secs(20);
const MULTIPLY: &str = "MarkupMultiply";

/// ⏳ One progress report of a merge, replace or extract: the phase and how much of it is done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Progress {
    pub phase: &'static str,
    pub done: usize,
    pub total: usize,
}

pub type Control<'a> = &'a mut dyn FnMut(Progress) -> bool;

/// 🛑 A cancellation source that refuses further work once `limit` has passed.
pub fn deadline_control(limit: Duration) -> impl FnMut(Progress) -> bool {
    let start = Instant::now();
    move |_| start.elapsed() < limit
}

fn step(control: &mut dyn FnMut(Progress) -> bool, phase: &'static str, done: usize, total: usize) -> Result<(), Fault> {
    if control(Progress { phase, done, total }) { Ok(()) } else { Err(refuse(cancelled(phase), format!("the {phase} step was cancelled"))) }
}
const FLAG_RADIO: u32 = 1 << 15;
const FLAG_RADIOS_IN_UNISON: u32 = 1 << 25;
const FLAG_PUSH_BUTTON: u32 = 1 << 16;
const FLAG_COMBO: u32 = 1 << 17;
const FLAG_EDIT: u32 = 1 << 18;
const FLAG_MULTILINE: u32 = 1 << 12;
const FLAG_NO_TOGGLE_TO_OFF: u32 = 1 << 14;
const FLAG_PASSWORD: u32 = 1 << 13;

fn csv_numbers(text: &str) -> Result<Vec<f64>, Fault> {
    text.split(',').map(str::trim).filter(|item| !item.is_empty()).map(|item| item.parse::<f64>().map_err(|_| fault("a list needs numbers"))).collect()
}

fn rect_of(x: f64, y: f64, width: f64, height: f64) -> Result<PdfRect, Fault> {
    if ![x, y, width, height].iter().all(|value| value.is_finite()) || width <= 0.0 || height <= 0.0 {
        return Err(fault("an annotation needs a positive rectangle"));
    }
    Ok([x, y, x + width, y + height])
}

fn quads_of(rect: PdfRect, extra: &str) -> Result<Vec<f64>, Fault> {
    if extra.is_empty() {
        let [left, bottom, right, top] = rect;
        return Ok(vec![left, top, right, top, left, bottom, right, bottom]);
    }
    let quads = csv_numbers(extra)?;
    if quads.is_empty() || quads.len() % 8 != 0 {
        return Err(fault("quad points come in groups of eight numbers"));
    }
    Ok(quads)
}

fn ink_of(extra: &str) -> Result<(Vec<Vec<f64>>, PdfRect), Fault> {
    let paths = extra.split(';').filter(|path| !path.trim().is_empty()).map(csv_numbers).collect::<Result<Vec<_>, _>>()?;
    if paths.is_empty() || paths.iter().any(|path| path.len() < 4 || path.len() % 2 != 0) {
        return Err(fault("an ink stroke needs at least two points"));
    }
    let points = || paths.iter().flat_map(|path| path.chunks(2));
    let fold = |select: fn(&[f64]) -> f64, join: fn(f64, f64) -> f64, start: f64| points().map(select).fold(start, join);
    let (left, right) = (fold(|point| point[0], f64::min, f64::INFINITY), fold(|point| point[0], f64::max, f64::NEG_INFINITY));
    let (bottom, top) = (fold(|point| point[1], f64::min, f64::INFINITY), fold(|point| point[1], f64::max, f64::NEG_INFINITY));
    Ok((paths, [left - 1.0, bottom - 1.0, right + 1.0, top + 1.0]))
}

/// 📌 Creates one annotation (note, highlight, underline, strike-out, ink or link) at the end of the page's annotation list; see [`InsertAnnotation`].
/// 🧼️ The cleaned snapshot as a freshly written file reads back: typed content only, so no object, revision or byte of the former graph survives. That file is retained as the base of the next Save.
pub fn rewritten_whole(cleaned: &PdfSnapshot) -> Result<PdfSnapshot, Fault> {
    let refused = |reason: String| refuse(PdfFault::RedactRewrite, reason);
    let mut staged = cleaned.clone();
    staged.trailer.clear();
    staged.admitted_stream_roles.clear();
    staged.encryption = None;
    let bytes = encode_pdf_forgetting(&staged, &EncodeOptions::export()).map_err(|error| refused(error.to_string()))?;
    let mut rewritten = decode_natural_pdf(&bytes).map_err(|error| refused(format!("{error:?}")))?;
    rewritten.encryption = cleaned.encryption.clone();
    Ok(rewritten)
}

pub fn create_annotation(snapshot: &PdfSnapshot, page: usize, kind: &str, text: &str, extra: &str, x: f64, y: f64, width: f64, height: f64, color: [f64; 3]) -> Result<Vec<PdfMutation>, Fault> {
    let target = page_of(snapshot, page)?;
    let chosen = color.iter().all(|channel| *channel >= 0.0);
    let tinted = |fallback: [f64; 3]| (if chosen { color } else { fallback }).to_vec();
    let mut annotation = match kind {
        "note" => {
            let (width, height) = (if width > 0.0 { width } else { 20.0 }, if height > 0.0 { height } else { 20.0 });
            let mut note = PdfAnnotation::new(rect_of(x, y, width, height)?, PdfAnnotationKind::Text { open: false, icon: Some("Note".into()), state: None, state_model: None });
            note.flags = 28;
            note.color = tinted([1.0, 0.9, 0.2]);
            note
        }
        "highlight" | "underline" | "strikeOut" | "squiggly" => {
            let rect = rect_of(x, y, width, height)?;
            let quad_points = quads_of(rect, extra)?;
            let kind = match kind {
                "highlight" => PdfAnnotationKind::Highlight { quad_points },
                "underline" => PdfAnnotationKind::Underline { quad_points },
                "squiggly" => PdfAnnotationKind::Squiggly { quad_points },
                _ => PdfAnnotationKind::StrikeOut { quad_points },
            };
            let mut markup = PdfAnnotation::new(rect, kind);
            markup.color = tinted(if matches!(markup.kind, PdfAnnotationKind::Highlight { .. }) { [1.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] });
            markup
        }
        "redact" => {
            let rect = rect_of(x, y, width, height)?;
            let quad_points = quads_of(rect, extra)?;
            let interior_color = Some(if chosen { color.to_vec() } else { vec![0.0, 0.0, 0.0] });
            let mut mark = PdfAnnotation::new(rect, PdfAnnotationKind::Redact { quad_points, interior_color, overlay_text: none_if_empty(text), repeat: false, default_appearance: None, quadding: 0 });
            mark.color = vec![1.0, 0.0, 0.0];
            mark
        }
        "ink" => {
            let (paths, rect) = ink_of(extra)?;
            let mut ink = PdfAnnotation::new(rect, PdfAnnotationKind::Ink { paths });
            ink.border = Some(PdfBorderStyle { width: if width > 0.0 { width } else { 2.0 }, style: Some("S".into()), dash: None, radii: None });
            ink.color = tinted([0.0; 3]);
            ink
        }
        "link" => {
            let mut link = PdfAnnotation::link(rect_of(x, y, width, height)?, text);
            if let Some(number) = text.strip_prefix("page:") {
                let destination = resolve_page(snapshot.pages.len(), number.trim().parse::<u64>().map_err(|_| fault("a page link needs an existing page number"))?)?;
                link.kind = PdfAnnotationKind::Link { action: None, destination: Some(PdfDestination::Page { page: destination as u32, fit: PdfDestinationFit::Fit }), highlight: None, quad_points: Vec::new() };
            } else if text.is_empty() {
                return Err(fault("a link needs an address or page:N"));
            }
            return Ok(vec![PdfMutation::InsertAnnotation(InsertAnnotation { index: page, at: target.annotations.len(), annotation: link })]);
        }
        other => return Err(fault(format!("unknown annotation to create '{other}'"))),
    };
    annotation.contents = none_if_empty(text);
    let at = target.annotations.len();
    let id = unused_form_id(snapshot, &format!("Mk{page}_{at}"));
    let mut mutations = Vec::new();
    if let Some(form) = markup_form(&id, &annotation) {
        if matches!(annotation.kind, PdfAnnotationKind::Highlight { .. }) && !snapshot.ext_g_states.iter().any(|state| state.id == MULTIPLY) {
            mutations.push(PdfMutation::SetExtGState(SetExtGState { state: PdfExtGState { id: MULTIPLY.into(), blend_mode: Some(vec!["Multiply".into()]), ..Default::default() }, index: None }));
        }
        mutations.push(PdfMutation::SetForm(SetForm { form, index: None }));
        annotation.appearance = Some(single(&id));
    }
    mutations.push(PdfMutation::InsertAnnotation(InsertAnnotation { index: page, at, annotation }));
    Ok(mutations)
}

/// 🎨️ The appearance of a markup annotation from its geometry and colour.
pub fn markup_form(id: &str, annotation: &PdfAnnotation) -> Option<PdfFormXObject> {
    let channel = |index: usize| annotation.color.get(index).copied().unwrap_or(0.0);
    let (r, g, b) = (channel(0), channel(1), channel(2));
    let stroke = vec![PdfOp::SetStrokeRgb { r, g, b }, PdfOp::SetLineWidth { width: 1.0 }];
    let content = match &annotation.kind {
        PdfAnnotationKind::Highlight { quad_points } => {
            let mut content = vec![PdfOp::SetExtGState { name: MULTIPLY.into() }, PdfOp::SetFillRgb { r, g, b }];
            for quad in quad_points.chunks_exact(8) {
                content.extend([PdfOp::MoveTo { x: quad[0], y: quad[1] }, PdfOp::LineTo { x: quad[2], y: quad[3] }, PdfOp::LineTo { x: quad[6], y: quad[7] }, PdfOp::LineTo { x: quad[4], y: quad[5] }, PdfOp::ClosePath, PdfOp::Fill]);
            }
            content
        }
        PdfAnnotationKind::Underline { quad_points } | PdfAnnotationKind::StrikeOut { quad_points } => {
            let strike = matches!(annotation.kind, PdfAnnotationKind::StrikeOut { .. });
            let mut content = stroke;
            for quad in quad_points.chunks_exact(8) {
                let lift = if strike { 0.5 } else { 0.0 };
                let at = |low: usize, high: usize| quad[low] + (quad[high] - quad[low]) * lift;
                content.extend([PdfOp::MoveTo { x: at(4, 0), y: at(5, 1) }, PdfOp::LineTo { x: at(6, 2), y: at(7, 3) }, PdfOp::Stroke]);
            }
            content
        }
        PdfAnnotationKind::Redact { quad_points, .. } => {
            let mut content = stroke;
            for quad in quad_points.chunks_exact(8) {
                content.extend([PdfOp::MoveTo { x: quad[0], y: quad[1] }, PdfOp::LineTo { x: quad[2], y: quad[3] }, PdfOp::LineTo { x: quad[6], y: quad[7] }, PdfOp::LineTo { x: quad[4], y: quad[5] }, PdfOp::ClosePath, PdfOp::Stroke]);
            }
            content
        }
        PdfAnnotationKind::Squiggly { quad_points } => {
            let mut content = stroke;
            for quad in quad_points.chunks_exact(8) {
                let (across, up) = (quad[6] - quad[4], quad[7] - quad[5]);
                let length = across.hypot(up).max(f64::MIN_POSITIVE);
                let (across, up) = (across / length, up / length);
                let steps = ((length / 2.0).ceil().max(1.0) as usize).min(10_000);
                content.push(PdfOp::MoveTo { x: quad[4], y: quad[5] });
                content.extend((1..=steps).map(|index| {
                    let (along, lift) = ((index as f64 * 2.0).min(length), if index % 2 == 0 { 0.0 } else { 2.0 });
                    PdfOp::LineTo { x: quad[4] + across * along - up * lift, y: quad[5] + up * along + across * lift }
                }));
                content.push(PdfOp::Stroke);
            }
            content
        }
        PdfAnnotationKind::Ink { paths } => {
            let mut content = vec![PdfOp::SetStrokeRgb { r, g, b }, PdfOp::SetLineWidth { width: annotation.border.as_ref().map_or(1.0, |border| border.width) }];
            for path in paths {
                let mut points = path.chunks_exact(2);
                if let Some(first) = points.next() {
                    content.push(PdfOp::MoveTo { x: first[0], y: first[1] });
                    content.extend(points.map(|point| PdfOp::LineTo { x: point[0], y: point[1] }));
                    content.push(PdfOp::Stroke);
                }
            }
            content
        }
        PdfAnnotationKind::Text { .. } => {
            let [left, bottom, right, top] = annotation.rect;
            vec![PdfOp::SetFillRgb { r, g, b }, PdfOp::SetStrokeGray { gray: 0.0 }, PdfOp::SetLineWidth { width: 1.0 }, PdfOp::Rectangle { x: left, y: bottom, width: right - left, height: top - bottom }, PdfOp::FillStroke]
        }
        _ => return None,
    };
    Some(PdfFormXObject::new(id, annotation.rect, content))
}

fn on_state(annotation: &PdfAnnotation) -> Option<String> {
    match &annotation.appearance.as_ref()?.normal {
        PdfAppearanceEntry::States { states } => states.iter().map(|entry| entry.state.clone()).find(|state| state != "Off"),
        PdfAppearanceEntry::Single { .. } => None,
    }
}

fn button_appearance_value(value: &str, states: &[String], flags: u32) -> Result<String, PdfFault> {
    if !value.is_empty() && value != "Off" {
        if let Some(state) = states.iter().find(|state| state.as_str() == value) {
            return Ok(state.clone());
        }
    }
    let value = value.trim();
    if flags & FLAG_RADIO != 0 {
        if !matches!(value, "" | "Off") { return Err(PdfFault::FormOptionInvalid); }
        if flags & FLAG_NO_TOGGLE_TO_OFF != 0 { return Err(PdfFault::FormRadioRequired); }
        return Ok("Off".into());
    }
    match value.to_ascii_lowercase().as_str() {
        "" | "off" | "false" | "0" | "no" => Ok("Off".into()),
        "true" | "on" | "1" | "yes" => Ok(states.first().cloned().unwrap_or_else(|| "Yes".into())),
        _ if states.is_empty() => Ok(value.into()),
        _ => states.iter().find(|state| state.as_str() == value).cloned().ok_or(PdfFault::FormOptionInvalid),
    }
}

fn selected_radio_widget(states: &[String], chosen: &str, flags: u32, widget: Option<usize>) -> Result<Option<usize>, &'static str> {
    if let Some(position) = widget {
        if chosen == "Off" || states.get(position).is_none_or(|state| state != chosen) {
            return Err("does not offer the requested appearance at this radio widget");
        }
        return Ok((flags & FLAG_RADIOS_IN_UNISON == 0).then_some(position));
    }
    if chosen == "Off" || flags & FLAG_RADIOS_IN_UNISON != 0 { return Ok(None); }
    let mut matching = states.iter().enumerate().filter(|(_, state)| state.as_str() == chosen);
    let Some((position, _)) = matching.next() else { return Err("does not offer the requested radio appearance"); };
    if matching.next().is_some() { return Err("requires a widget address for this shared appearance"); }
    Ok(Some(position))
}

fn appearance_parts(default_appearance: &str) -> (String, f64, Vec<PdfOp>) {
    let tokens: Vec<&str> = default_appearance.split_whitespace().collect();
    let number = |index: usize| tokens.get(index).and_then(|token| token.parse::<f64>().ok());
    let font = tokens.iter().position(|token| *token == "Tf").filter(|position| *position >= 2);
    let (name, size) = font.map_or((String::new(), 0.0), |position| (tokens[position - 2].trim_start_matches('/').to_string(), number(position - 1).unwrap_or(0.0)));
    let color = tokens.iter().position(|token| matches!(*token, "g" | "rg")).map_or(PdfOp::SetFillGray { gray: 0.0 }, |position| match tokens[position] {
        "g" => PdfOp::SetFillGray { gray: position.checked_sub(1).and_then(number).unwrap_or(0.0) },
        _ => PdfOp::SetFillRgb { r: position.checked_sub(3).and_then(number).unwrap_or(0.0), g: position.checked_sub(2).and_then(number).unwrap_or(0.0), b: position.checked_sub(1).and_then(number).unwrap_or(0.0) },
    });
    (name, size, vec![color])
}

/// 🪟️ The background and border a widget's appearance characteristics ask for, drawn round for radio buttons; see §12.5.6.19.
fn frame_ops(annotation: &PdfAnnotation, radio: bool) -> Vec<PdfOp> {
    let PdfAnnotationKind::Widget { characteristics, .. } = &annotation.kind else { return Vec::new() };
    let (width, height) = (annotation.rect[2] - annotation.rect[0], annotation.rect[3] - annotation.rect[1]);
    let shade = |key: &str| {
        let PdfObject::Array(items) = &characteristics.iter().find(|entry| entry.key == key)?.value else { return None };
        match items.first()? { PdfObject::Int(value) => Some(*value as f64), PdfObject::Real(value) => value.to_string().parse().ok(), _ => None }
    };
    let outline = |inset: f64| {
        if !radio {
            return vec![PdfOp::Rectangle { x: inset, y: inset, width: (width - 2.0 * inset).max(0.0), height: (height - 2.0 * inset).max(0.0) }];
        }
        ellipse(width / 2.0, height / 2.0, (width / 2.0 - inset).max(0.0), (height / 2.0 - inset).max(0.0))
    };
    let mut content = Vec::new();
    if let Some(gray) = shade("BG") {
        content.push(PdfOp::SetFillGray { gray });
        content.extend(outline(0.0));
        content.push(PdfOp::Fill);
    }
    if let Some(gray) = shade("BC") {
        content.extend([PdfOp::SetStrokeGray { gray }, PdfOp::SetLineWidth { width: 1.0 }]);
        content.extend(outline(0.5));
        content.push(PdfOp::Stroke);
    }
    content
}

fn ellipse(cx: f64, cy: f64, rx: f64, ry: f64) -> Vec<PdfOp> {
    let k = 0.5523;
    vec![
        PdfOp::MoveTo { x: cx + rx, y: cy },
        PdfOp::CurveTo { x1: cx + rx, y1: cy + ry * k, x2: cx + rx * k, y2: cy + ry, x3: cx, y3: cy + ry },
        PdfOp::CurveTo { x1: cx - rx * k, y1: cy + ry, x2: cx - rx, y2: cy + ry * k, x3: cx - rx, y3: cy },
        PdfOp::CurveTo { x1: cx - rx, y1: cy - ry * k, x2: cx - rx * k, y2: cy - ry, x3: cx, y3: cy - ry },
        PdfOp::CurveTo { x1: cx + rx * k, y1: cy - ry, x2: cx + rx, y2: cy - ry * k, x3: cx + rx, y3: cy },
        PdfOp::ClosePath,
    ]
}

/// 🧻️ Breaks `text` into the lines of a multi-line field, `columns` characters wide.
fn wrapped(text: &str, columns: usize) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.replace("\r\n", "\n").split(['\n', '\r']) {
        let mut line = String::new();
        for word in paragraph.split(' ') {
            if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > columns {
                lines.push(std::mem::take(&mut line));
            } else if !line.is_empty() {
                line.push(' ');
            }
            for character in word.chars() {
                if line.chars().count() >= columns { lines.push(std::mem::take(&mut line)); }
                line.push(character);
            }
        }
        lines.push(line);
    }
    lines
}

/// 🔤️ How a text appearance lays out its value.
enum TextShape {
    Line,
    Paragraph,
    List(Vec<(String, bool)>),
}

fn text_form(snapshot: &PdfSnapshot, id: &str, annotation: &PdfAnnotation, text: &str, default_appearance: &str, quadding: u32, shape: TextShape) -> Option<PdfFormXObject> {
    let (name, size, color) = appearance_parts(default_appearance);
    let font = snapshot.fonts.iter().find(|font| font.id == name).or_else(|| snapshot.fonts.first())?.id.clone();
    let (width, height) = (annotation.rect[2] - annotation.rect[0], annotation.rect[3] - annotation.rect[1]);
    let size = match (&shape, size > 0.0) {
        (_, true) => size,
        (TextShape::Line, false) => (height - 4.0).clamp(4.0, 12.0),
        _ => 10.0,
    };
    let leading = size * 1.15;
    let left = |line: &str| {
        let advance = line.chars().count() as f64 * size * 0.5;
        match quadding {
            1 => (width - advance) / 2.0,
            2 => width - 2.0 - advance,
            _ => 2.0,
        }
        .max(2.0)
    };
    let rows: Vec<(String, f64, bool)> = match shape {
        TextShape::Line => vec![(text.to_string(), (height - size) / 2.0 + size * 0.22, false)],
        TextShape::Paragraph => wrapped(text, (((width - 4.0) / (size * 0.5)) as usize).max(1)).into_iter().enumerate().map(|(row, line)| (line, height - 2.0 - size * 0.8 - row as f64 * leading, false)).collect(),
        TextShape::List(options) => options.into_iter().enumerate().map(|(row, (option, chosen))| (option, height - 2.0 - size * 0.8 - row as f64 * leading, chosen)).collect(),
    };
    let rows: Vec<_> = rows.into_iter().take_while(|(_, baseline, _)| *baseline > -size).collect();
    let mut content = frame_ops(annotation, false);
    content.extend([PdfOp::BeginMarkedContent { tag: "Tx".into() }, PdfOp::Save, PdfOp::Rectangle { x: 1.0, y: 1.0, width: (width - 2.0).max(1.0), height: (height - 2.0).max(1.0) }, PdfOp::Clip, PdfOp::EndPath]);
    for (_, baseline, _) in rows.iter().filter(|(_, _, chosen)| *chosen) {
        content.extend([PdfOp::SetFillRgb { r: 0.6, g: 0.75, b: 0.95 }, PdfOp::Rectangle { x: 1.0, y: baseline - size * 0.25, width: (width - 2.0).max(1.0), height: leading }, PdfOp::Fill]);
    }
    content.extend([PdfOp::BeginText, PdfOp::SetFont { name: font, size }]);
    content.extend(color);
    for (line, baseline, _) in &rows {
        content.extend([PdfOp::SetTextMatrix { matrix: [1.0, 0.0, 0.0, 1.0, left(line), *baseline] }, PdfOp::ShowText { text: PdfTextString::text(line) }]);
    }
    content.extend([PdfOp::EndText, PdfOp::Restore, PdfOp::EndMarkedContent]);
    Some(PdfFormXObject::new(id, [0.0, 0.0, width, height], content))
}

fn button_form(id: &str, annotation: &PdfAnnotation, radio: bool, on: bool) -> PdfFormXObject {
    let (width, height) = (annotation.rect[2] - annotation.rect[0], annotation.rect[3] - annotation.rect[1]);
    let mut content = frame_ops(annotation, radio);
    match (on, radio) {
        (false, _) => {}
        (true, false) => content.extend([PdfOp::SetLineWidth { width: (height * 0.12).max(1.0) }, PdfOp::SetStrokeGray { gray: 0.0 }, PdfOp::MoveTo { x: width * 0.2, y: height * 0.5 }, PdfOp::LineTo { x: width * 0.42, y: height * 0.22 }, PdfOp::LineTo { x: width * 0.8, y: height * 0.78 }, PdfOp::Stroke]),
        (true, true) => {
            content.push(PdfOp::SetFillGray { gray: 0.0 });
            content.extend(ellipse(width / 2.0, height / 2.0, width * 0.25, height * 0.25));
            content.push(PdfOp::Fill);
        }
    }
    PdfFormXObject::new(id, [0.0, 0.0, width, height], content)
}

/// 🆔️ `stem`, or the first numbered variant of it no form XObject uses.
fn unused_form_id(snapshot: &PdfSnapshot, stem: &str) -> String {
    std::iter::once(stem.to_string()).chain((2..).map(|number| format!("{stem}_{number}"))).find(|id| snapshot.forms.iter().all(|form| &form.id != id)).expect("an endless sequence of ids")
}

fn widget_rect(snapshot: &PdfSnapshot, widget: [u32; 2]) -> Result<PdfAnnotation, Fault> {
    snapshot.pages.get(widget[0] as usize).and_then(|page| page.annotations.get(widget[1] as usize)).cloned().ok_or_else(|| fault("a form widget points at a missing annotation"))
}

fn single(form: &str) -> PdfAppearance {
    PdfAppearance { normal: PdfAppearanceEntry::Single { form: form.to_string() }, rollover: None, down: None }
}

/// 🎛️ Which part of a field the command changes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PdfFormFillTarget {
    #[default]
    Field,
    RadioWidget([u32; 2]),
    ChoiceMembership(bool, Option<u32>),
}

fn choice_position(options: &[(String, String)], export: &str, position: Option<u32>) -> Result<usize, Fault> {
    let invalid = || refuse(PdfFault::FormOptionInvalid, format!("'{export}' does not identify an option at the requested position"));
    if let Some(position) = position {
        let index = position as usize;
        return options.get(index).filter(|(value, _)| value == export).map(|_| index).ok_or_else(invalid);
    }
    let mut matches = options.iter().enumerate().filter(|(_, (value, _))| value == export);
    let Some((index, _)) = matches.next() else { return Err(invalid()) };
    if matches.next().is_some() { return Err(fault("a shared export value needs an exact option index")); }
    Ok(index)
}

/// 📝 Fills one form field with `value` and regenerates the appearance of each of its widgets; see §12.7.4.
pub fn fill_form_field(snapshot: &PdfSnapshot, name: &str, value: &str, target: PdfFormFillTarget) -> Result<Vec<PdfMutation>, Fault> {
    let form = snapshot.acro_form.as_ref().ok_or_else(|| fault("the document has no form"))?;
    let unavailable = || refuse(PdfFault::FormTargetInvalid, format!("pdf form field '{name}' is missing or ambiguous"));
    let field = form.field(name).ok_or_else(unavailable)?;
    if field.is_read_only() {
        return Err(refuse(PdfFault::FormReadOnly, format!("pdf form field '{name}' is read only")));
    }
    let multiple = field.is_multiselect_list();
    let selected_choices = if matches!(target, PdfFormFillTarget::ChoiceMembership(..)) && multiple {
        Some(field.selected_choice_indices().ok_or_else(|| refuse(PdfFault::FormOptionInvalid, "the existing list selection does not identify its option positions"))?)
    } else { None };
    let widget = match target {
        PdfFormFillTarget::RadioWidget(address) => {
            if field.flags & FLAG_RADIO == 0 { return Err(fault("a widget address is only valid for a radio field")); }
            Some(field.widgets.iter().position(|widget| *widget == address).ok_or_else(|| refuse(PdfFault::FormTargetInvalid, "the radio widget is no longer in this field"))?)
        }
        PdfFormFillTarget::ChoiceMembership(..) if !multiple => return Err(refuse(PdfFault::FormTargetInvalid, "option membership is only valid for a multiple-selection list")),
        _ => None,
    };
    let mut form = form.clone();
    let (form_appearance, form_quadding) = (form.default_appearance.clone().unwrap_or_default(), form.quadding.unwrap_or(0));
    let field = form.field_mut(name).ok_or_else(unavailable)?;
    let widgets = field.widgets.clone();
    let mut forms = Vec::new();
    let mut annotations: Vec<(usize, usize, PdfAnnotation)> = Vec::new();
    let appearance = field.default_appearance.clone().unwrap_or(form_appearance);
    let quadding = field.quadding.unwrap_or(form_quadding);
    let mut clearing_choice = false;
    let mut choice_positions = None;
    let display = match &mut field.kind {
        PdfFormFieldKind::Text { value: stored, max_length, .. } => {
            if max_length.is_some_and(|limit| value.chars().count() > limit as usize) {
                return Err(fault(format!("the value is longer than the {} characters '{name}' allows", max_length.unwrap_or(0))));
            }
            *stored = none_if_empty(value);
            Some(if field.flags & FLAG_PASSWORD != 0 { "*".repeat(value.chars().count()) } else { value.to_string() })
        }
        PdfFormFieldKind::Choice { values, options, .. } => {
            let chosen: Vec<String> = if let PdfFormFillTarget::ChoiceMembership(include, option) = target {
                let position = choice_position(options, value, option)?;
                let mut selected = selected_choices.ok_or_else(|| refuse(PdfFault::FormOptionInvalid, "the existing list selection does not identify its option positions"))?;
                match selected.binary_search(&position) {
                    Ok(at) if !include => { selected.remove(at); }
                    Err(at) if include => selected.insert(at, position),
                    _ => return Ok(Vec::new()),
                }
                let changed = selected.iter().map(|&index| options[index].0.clone()).collect();
                choice_positions = Some(selected);
                changed
            } else if multiple && !value.is_empty() && !options.iter().any(|(export, _)| export == value) {
                value.split(',').map(str::trim).filter(|item| !item.is_empty()).map(str::to_string).collect()
            } else if value.is_empty() {
                Vec::new()
            } else {
                vec![value.to_string()]
            };
            let editable = field.flags & FLAG_COMBO != 0 && field.flags & FLAG_EDIT != 0;
            if let Some(unknown) = chosen.iter().find(|item| !editable && !options.iter().any(|(export, _)| export == *item)) {
                return Err(refuse(PdfFault::FormOptionInvalid, format!("'{unknown}' is not an option of '{name}'")));
            }
            clearing_choice = chosen.is_empty();
            let shown = chosen.first().map(|item| options.iter().find(|(export, _)| export == item).map_or(item.clone(), |(_, display)| display.clone())).or_else(|| clearing_choice.then(String::new));
            *values = chosen;
            field.extra.retain(|entry| entry.key != "I");
            shown
        }
        PdfFormFieldKind::Button { value: stored, options, .. } => {
            if field.flags & FLAG_PUSH_BUTTON != 0 {
                return Err(fault(format!("pdf form field '{name}' is a push button and holds no value")));
            }
            let radio = field.flags & FLAG_RADIO != 0;
            let states: Vec<String> = widgets.iter().enumerate().map(|(position, widget)| widget_rect(snapshot, *widget).ok().and_then(|annotation| on_state(&annotation)).or_else(|| options.get(position).cloned().filter(|_| radio)).unwrap_or_else(|| if radio { position.to_string() } else { "Yes".into() })).collect();
            let chosen = button_appearance_value(value, &states, field.flags)
                .map_err(|kind| refuse(kind, format!("pdf form field '{name}' does not admit appearance '{value}'")))?;
            let selected = if radio {
                selected_radio_widget(&states, &chosen, field.flags, widget)
                    .map_err(|detail| fault(format!("pdf form field '{name}' {detail}")))?
            } else { None };
            let value_changed = stored.as_deref() != Some(chosen.as_str());
            if value_changed { *stored = Some(chosen.clone()); }
            for (position, widget) in widgets.iter().enumerate() {
                let mut annotation = widget_rect(snapshot, *widget)?;
                if radio && !matches!(&annotation.kind, PdfAnnotationKind::Widget { field: Some(owner), .. } if owner == name) {
                    return Err(refuse(PdfFault::FormTargetInvalid, "a radio widget no longer belongs to this field"));
                }
                let state = if states[position] == chosen && selected.is_none_or(|slot| slot == position) { chosen.clone() } else { "Off".to_string() };
                if on_state(&annotation).is_some() {
                    if annotation.appearance_state.as_deref() == Some(state.as_str()) { continue; }
                } else {
                    let on_id = unused_form_id(snapshot, &format!("Ap{}_{}_On", widget[0], widget[1]));
                    let off_id = unused_form_id(snapshot, &format!("Ap{}_{}_Off", widget[0], widget[1]));
                    forms.push(button_form(&on_id, &annotation, radio, true));
                    forms.push(button_form(&off_id, &annotation, radio, false));
                    annotation.appearance = Some(PdfAppearance {
                        normal: PdfAppearanceEntry::States { states: vec![PdfAppearanceState { state: states[position].clone(), form: on_id }, PdfAppearanceState { state: "Off".into(), form: off_id }] },
                        rollover: None,
                        down: None,
                    });
                }
                annotation.appearance_state = Some(state);
                annotations.push((widget[0] as usize, widget[1] as usize, annotation));
            }
            if !value_changed && annotations.is_empty() { return Ok(Vec::new()); }
            None
        }
        PdfFormFieldKind::Signature { .. } | PdfFormFieldKind::Container => return Err(fault(format!("pdf form field '{name}' holds no fillable value"))),
    };
    if multiple && field.kind.derived_choice_indices().is_none() {
        let indices = choice_positions.as_ref().ok_or_else(|| fault("a shared export value needs an exact option index"))?;
        field.extra.push(PdfDictEntry::new("I", PdfObject::Array(indices.iter().map(|&index| PdfObject::Int(index as i64)).collect())));
    }
    let multiline = matches!(field.kind, PdfFormFieldKind::Text { .. }) && field.flags & FLAG_MULTILINE != 0;
    let listed = match &field.kind {
        PdfFormFieldKind::Choice { values, options, .. } if field.flags & FLAG_COMBO == 0 => Some(options.iter().enumerate().map(|(index, (export, display))| {
            let selected = choice_positions.as_ref().map_or_else(|| values.contains(export), |positions| positions.binary_search(&index).is_ok());
            (display.clone(), selected)
        }).collect::<Vec<_>>()),
        _ => None,
    };
    let mut complete = true;
    if let Some(shown) = display {
        for widget in &widgets {
            let mut annotation = widget_rect(snapshot, *widget)?;
            let stem = format!("Ap{}_{}", widget[0], widget[1]);
            let id = if clearing_choice { unused_form_id(snapshot, &stem) } else { stem };
            let layout = match &listed {
                Some(options) => TextShape::List(options.clone()),
                None if multiline => TextShape::Paragraph,
                None => TextShape::Line,
            };
            match text_form(snapshot, &id, &annotation, &shown, &appearance, quadding, layout) {
                Some(generated) => {
                    forms.push(generated);
                    if clearing_choice {
                        if let Some(appearance) = &mut annotation.appearance { appearance.normal = PdfAppearanceEntry::Single { form: id.clone() }; } else { annotation.appearance = Some(single(&id)); }
                    } else {
                        annotation.appearance = Some(single(&id));
                    }
                    annotations.push((widget[0] as usize, widget[1] as usize, annotation));
                }
                None if clearing_choice => return Err(fault("cannot regenerate the cleared choice appearance")),
                None => complete = false,
            }
        }
    }
    if !complete {
        form.need_appearances = true;
    }
    let mut mutations: Vec<PdfMutation> = forms.into_iter().map(|form| PdfMutation::SetForm(SetForm { form, index: None })).collect();
    mutations.extend(annotations.into_iter().map(|(page, at, annotation)| PdfMutation::SetAnnotation(SetAnnotation { index: page, at, annotation })));
    mutations.push(PdfMutation::SetAcroForm(SetAcroForm { form: Some(form) }));
    Ok(mutations)
}

/// 💬️ Creates a free text box or a rubber stamp saying `text` on `page`, `x`/`y` being its lower left corner and `font` the id of the text font. `name` chooses the stamp; see §12.5.6.6 and §12.5.6.12.
#[allow(clippy::too_many_arguments)]
pub fn create_text_annotation(snapshot: &PdfSnapshot, page: usize, kind: &str, text: &str, name: &str, x: f64, y: f64, width: f64, height: f64, color: [f64; 3], font: &str) -> Result<Vec<PdfMutation>, Fault> {
    let target = page_of(snapshot, page)?;
    let stamp = match kind {
        "stamp" => true,
        "freeText" => false,
        other => return Err(fault(format!("unknown text annotation '{other}'"))),
    };
    let icon = if name.is_empty() { "Approved" } else { name };
    let shown = if !text.is_empty() { text.to_string() } else if stamp { icon.chars().flat_map(char::to_uppercase).collect() } else { return Err(fault("a free text box needs its text")) };
    let size = if stamp { 16.0 } else { 12.0 };
    let natural = |shown: &str| (shown.lines().map(|line| line.chars().count()).max().unwrap_or(0) as f64 * size * 0.6 + 12.0).clamp(60.0, 320.0);
    let width = if width > 0.0 { width } else { natural(&shown) };
    let height = if height > 0.0 { height } else if stamp { 28.0 } else { wrapped(&shown, (((width - 4.0) / (size * 0.5)) as usize).max(1)).len() as f64 * size * 1.15 + 8.0 };
    let tint = if color.iter().all(|channel| *channel >= 0.0) { color } else if stamp { [0.8, 0.1, 0.1] } else { [0.0; 3] };
    let [r, g, b] = tint;
    let appearance = format!("/{font} {size} Tf {r} {g} {b} rg");
    let kind = if stamp { PdfAnnotationKind::Stamp { icon: Some(icon.to_string()) } } else { PdfAnnotationKind::FreeText { default_appearance: appearance.clone(), quadding: 0, callout: None, line_ending: None, rich_text: None } };
    let mut annotation = PdfAnnotation::new(rect_of(x, y, width, height)?, kind);
    annotation.contents = Some(shown.clone());
    annotation.color = if stamp { tint.to_vec() } else { Vec::new() };
    let at = target.annotations.len();
    let id = unused_form_id(snapshot, &format!("Mk{page}_{at}"));
    let form = text_appearance(snapshot, &id, &annotation, &appearance).ok_or_else(|| fault("a text annotation needs a font"))?;
    annotation.appearance = Some(single(&id));
    Ok(vec![PdfMutation::SetForm(SetForm { form, index: None }), PdfMutation::InsertAnnotation(InsertAnnotation { index: page, at, annotation })])
}

/// 🖋️ The appearance of a free text box or stamp from its current contents and rectangle.
pub fn text_appearance(snapshot: &PdfSnapshot, id: &str, annotation: &PdfAnnotation, default_appearance: &str) -> Option<PdfFormXObject> {
    let shown = annotation.contents.clone().unwrap_or_default();
    let stamp = matches!(annotation.kind, PdfAnnotationKind::Stamp { .. });
    let mut form = text_form(snapshot, id, annotation, &shown, default_appearance, u32::from(stamp), if stamp { TextShape::Line } else { TextShape::Paragraph })?;
    if stamp {
        let [r, g, b] = [0, 1, 2].map(|channel| annotation.color.get(channel).copied().unwrap_or(0.0));
        let (width, height) = (annotation.rect[2] - annotation.rect[0], annotation.rect[3] - annotation.rect[1]);
        form.content.splice(0..0, [PdfOp::SetStrokeRgb { r, g, b }, PdfOp::SetLineWidth { width: 2.0 }, PdfOp::Rectangle { x: 1.0, y: 1.0, width: (width - 2.0).max(1.0), height: (height - 2.0).max(1.0) }, PdfOp::Stroke]);
    }
    Some(form)
}

/// ↩️ Answers the annotation at `at` of `page` with a note that names it as its parent; see §12.5.6.2.
pub fn reply_to_annotation(snapshot: &PdfSnapshot, page: usize, at: usize, text: &str) -> Result<Vec<PdfMutation>, Fault> {
    let target = page_of(snapshot, page)?;
    let parent = target.annotations.get(at).ok_or_else(|| fault("the annotation to answer is gone"))?;
    if matches!(parent.kind, PdfAnnotationKind::Widget { .. } | PdfAnnotationKind::Link { .. } | PdfAnnotationKind::Popup { .. }) {
        return Err(fault("only comments can be answered"));
    }
    if text.trim().is_empty() {
        return Err(fault("a reply needs its text"));
    }
    let [left, bottom, right, top] = parent.rect;
    let mut reply = PdfAnnotation::new([left.min(right), bottom.max(top) - 20.0, left.min(right) + 20.0, bottom.max(top)], PdfAnnotationKind::Text { open: false, icon: Some("Comment".into()), state: None, state_model: None });
    reply.flags = 28;
    reply.contents = Some(text.to_string());
    reply.markup = Some(PdfMarkupAnnotation { in_reply_to: Some(at as u64), reply_type: Some("R".into()), ..Default::default() });
    Ok(vec![PdfMutation::InsertAnnotation(InsertAnnotation { index: page, at: target.annotations.len(), annotation: reply })])
}

/// 🧾️ The kinds of field [`create_form_field`] creates, with the size one gets when none is drawn.
pub const FIELD_KINDS: [(&str, f64, f64); 7] = [("text", 160.0, 18.0), ("multiline", 200.0, 60.0), ("checkbox", 14.0, 14.0), ("radio", 14.0, 14.0), ("list", 140.0, 60.0), ("combo", 140.0, 18.0), ("button", 90.0, 22.0)];

/// 🆕️ Creates a form field with its widget and appearance on `page`, `x`/`y` being the lower left corner. `extra` holds the comma-separated options of a list or combo box, the value a radio button stands for, or a push button's caption; a radio button named like an existing group joins it. `font` is the id of the text font. See §12.7.
#[allow(clippy::too_many_arguments)]
pub fn create_form_field(snapshot: &PdfSnapshot, page: usize, name: &str, kind: &str, extra: &str, x: f64, y: f64, width: f64, height: f64, font: &str) -> Result<Vec<PdfMutation>, Fault> {
    let target = page_of(snapshot, page)?;
    let &(kind, default_width, default_height) = FIELD_KINDS.iter().find(|(known, ..)| *known == kind).ok_or_else(|| fault(format!("unknown form field kind '{kind}'")))?;
    let name = name.trim();
    if name.is_empty() || name.contains('.') {
        return Err(fault("a form field needs a name without dots"));
    }
    let mut form = snapshot.acro_form.clone().unwrap_or_default();
    let existing = form.fields.iter().position(|field| field.name == name);
    let radio = kind == "radio";
    if existing.is_some_and(|at| !radio || form.fields[at].flags & FLAG_RADIO == 0) {
        return Err(fault(format!("a form field named '{name}' exists")));
    }
    let rect = rect_of(x, y, if width > 0.0 { width } else { default_width }, if height > 0.0 { height } else { default_height })?;
    let options: Vec<String> = extra.split(',').map(str::trim).filter(|option| !option.is_empty()).map(str::to_string).collect();
    if matches!(kind, "list" | "combo") && options.is_empty() {
        return Err(fault("a list or combo box needs its options, separated by commas"));
    }
    let caption = if extra.trim().is_empty() { name } else { extra.trim() };
    let mut characteristics = vec![PdfDictEntry::new("BC", PdfObject::Array(vec![PdfObject::Int(0)])), PdfDictEntry::new("BG", PdfObject::Array(vec![PdfObject::Int(1)]))];
    if kind == "button" {
        characteristics.push(PdfDictEntry::new("CA", PdfObject::Text(caption.to_string())));
    }
    let mut annotation = PdfAnnotation::new(rect, PdfAnnotationKind::Widget { field: Some(name.to_string()), highlight: None, characteristics, action: None, additional_actions: Vec::new() });
    let at = target.annotations.len();
    let id = unused_form_id(snapshot, &format!("Fw{page}_{at}"));
    let appearance = format!("/{font} 0 Tf 0 g");
    let mut forms = Vec::new();
    let text = |text: &str, quadding, layout| text_form(snapshot, &id, &annotation, text, &appearance, quadding, layout).ok_or_else(|| fault("a form field needs a font"));
    let generated = match kind {
        "text" => Some(text("", 0, TextShape::Line)?),
        "multiline" => Some(text("", 0, TextShape::Paragraph)?),
        "combo" => Some(text("", 0, TextShape::Line)?),
        "list" => Some(text("", 0, TextShape::List(options.iter().map(|option| (option.clone(), false)).collect()))?),
        "button" => Some(text(caption, 1, TextShape::Line)?),
        _ => None,
    };
    let export = options.first().cloned().unwrap_or_else(|| if radio { format!("Option{}", existing.map_or(1, |at| form.fields[at].widgets.len() + 1)) } else { "Yes".to_string() });
    match generated {
        Some(generated) => {
            forms.push(generated);
            annotation.appearance = Some(single(&id));
        }
        None => {
            let off = format!("{id}Off");
            forms.push(button_form(&id, &annotation, radio, true));
            forms.push(button_form(&off, &annotation, radio, false));
            annotation.appearance = Some(PdfAppearance { normal: PdfAppearanceEntry::States { states: vec![PdfAppearanceState { state: export.clone(), form: id.clone() }, PdfAppearanceState { state: "Off".into(), form: off }] }, rollover: None, down: None });
            annotation.appearance_state = Some("Off".into());
        }
    }
    let widget = [page as u32, at as u32];
    match existing {
        Some(at) => form.fields[at].widgets.push(widget),
        None => {
            let (field_kind, flags) = match kind {
                "text" => (PdfFormFieldKind::Text { value: None, default_value: None, max_length: None, rich_value: None }, 0),
                "multiline" => (PdfFormFieldKind::Text { value: None, default_value: None, max_length: None, rich_value: None }, FLAG_MULTILINE),
                "list" => (PdfFormFieldKind::Choice { values: Vec::new(), default_values: Vec::new(), options: options.iter().map(|option| (option.clone(), option.clone())).collect(), top_index: None }, 0),
                "combo" => (PdfFormFieldKind::Choice { values: Vec::new(), default_values: Vec::new(), options: options.iter().map(|option| (option.clone(), option.clone())).collect(), top_index: None }, FLAG_COMBO),
                "button" => (PdfFormFieldKind::Button { value: None, default_value: None, options: Vec::new() }, FLAG_PUSH_BUTTON),
                _ => (PdfFormFieldKind::Button { value: Some("Off".into()), default_value: None, options: Vec::new() }, if radio { FLAG_RADIO | FLAG_NO_TOGGLE_TO_OFF } else { 0 }),
            };
            form.fields.push(PdfFormField { name: name.to_string(), kind: field_kind, flags, alternate_name: None, mapping_name: None, default_appearance: Some(appearance.clone()), quadding: None, widgets: vec![widget], children: Vec::new(), additional_actions: Vec::new(), extra: Vec::new() });
        }
    }
    form.default_appearance.get_or_insert(appearance);
    if !form.default_fonts.iter().any(|known| known == font) {
        form.default_fonts.push(font.to_string());
    }
    let mut mutations: Vec<PdfMutation> = forms.into_iter().map(|form| PdfMutation::SetForm(SetForm { form, index: None })).collect();
    mutations.push(PdfMutation::InsertAnnotation(InsertAnnotation { index: page, at, annotation }));
    mutations.push(PdfMutation::SetAcroForm(SetAcroForm { form: Some(form) }));
    Ok(mutations)
}

fn page_selection_ranges(selection: &str, count: usize) -> impl Iterator<Item = Result<(usize, usize), Fault>> + '_ {
    selection.split(',').map(str::trim).filter(|part| !part.is_empty()).map(move |part| {
        let (first, last) = part.split_once('-').map_or((part, part), |(first, last)| (first.trim(), last.trim()));
        let (first, last) = (first.parse::<usize>(), last.parse::<usize>());
        let (Ok(first), Ok(last)) = (first, last) else { return Err(fault(format!("'{part}' is not a page range"))) };
        if first == 0 || last < first || last > count {
            return Err(fault(format!("page range '{part}' is outside the {count} pages")));
        }
        Ok((first - 1, last - 1))
    })
}

/// 🔢 Reads 1-based page numbers and ranges such as `1-3,5` into ascending-or-given 0-based indices.
pub fn parse_page_selection(selection: &str, count: usize) -> Result<Vec<usize>, Fault> {
    let mut picks = Vec::new();
    for range in page_selection_ranges(selection, count) {
        let (first, last) = range?;
        picks.try_reserve(last - first + 1).map_err(|_| fault("there is not enough memory to select the requested pages"))?;
        picks.extend(first..=last);
    }
    if picks.is_empty() {
        return Err(fault("a page selection needs at least one page"));
    }
    Ok(picks)
}

/// 🧮 Admits sorted, unique positions for batch edits before expanding any overlapping ranges.
pub fn parse_batch_page_selection(selection: &str, count: usize) -> Result<Vec<usize>, Fault> {
    let mut ranges = Vec::new();
    for range in page_selection_ranges(selection, count) {
        let range = range?;
        ranges.try_reserve(1).map_err(|_| fault("there is not enough memory to sort the requested page ranges"))?;
        ranges.push(range);
    }
    if ranges.is_empty() {
        return Err(fault("a page selection needs at least one page"));
    }
    ranges.sort_unstable();
    let mut picks = Vec::new();
    let mut next = 0;
    for (first, last) in ranges {
        let first = first.max(next);
        if first <= last {
            picks.try_reserve(last - first + 1).map_err(|_| fault("there is not enough memory to select the requested pages"))?;
            picks.extend(first..=last);
        }
        next = next.max(last + 1);
    }
    Ok(picks)
}

fn never_cancelled(_: semio_framework_io_base64::Base64Progress) -> bool {
    true
}

/// 📥 Decodes a picked PDF (data URL or plain base64) into a snapshot; a protected source takes the open-secret envelope of natural files.
pub fn decode_source(payload: &str) -> Result<PdfSnapshot, Fault> {
    let encoded = payload.split_once("base64,").map_or(payload, |(_, rest)| rest);
    let mut progress = never_cancelled;
    let bytes = base64_standard_decode_controlled(encoded.trim().as_bytes(), &mut Base64Control { maximum_output_bytes: MAX_SOURCE_BYTES as usize, progress: &mut progress }).map_err(|error| fault(format!("the picked pdf is not readable: {error}")))?;
    decode_natural_pdf(&bytes).map_err(|error| fault(format!("the picked pdf is not a valid pdf: {error:?}")))
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Kind {
    Font,
    XObject,
    GState,
    Shading,
    Pattern,
    Space,
    Props,
}

fn visit_ops<'a>(ops: impl IntoIterator<Item = &'a mut PdfOp>, visit: &mut dyn FnMut(Kind, &mut String)) {
    for op in ops {
        match op {
            PdfOp::SetExtGState { name } => visit(Kind::GState, name),
            PdfOp::SetFont { name, .. } => visit(Kind::Font, name),
            PdfOp::SetStrokeColorSpace { name } | PdfOp::SetFillColorSpace { name } => visit(Kind::Space, name),
            PdfOp::SetStrokeColorN { pattern: Some(name), .. } | PdfOp::SetFillColorN { pattern: Some(name), .. } => visit(Kind::Pattern, name),
            PdfOp::PaintShading { name } => visit(Kind::Shading, name),
            PdfOp::PaintXObject { name } => visit(Kind::XObject, name),
            PdfOp::MarkedContentPointWithProperties { properties: PdfPropertyList::Named { name }, .. } | PdfOp::BeginMarkedContentWithProperties { properties: PdfPropertyList::Named { name }, .. } => visit(Kind::Props, name),
            _ => {}
        }
    }
}

fn visit_appearance(appearance: &mut PdfAppearance, visit: &mut dyn FnMut(Kind, &mut String)) {
    let mut entry = |entry: &mut PdfAppearanceEntry| match entry {
        PdfAppearanceEntry::Single { form } => visit(Kind::XObject, form),
        PdfAppearanceEntry::States { states } => states.iter_mut().for_each(|state| visit(Kind::XObject, &mut state.form)),
    };
    entry(&mut appearance.normal);
    appearance.rollover.iter_mut().chain(appearance.down.iter_mut()).for_each(&mut entry);
}

fn visit_page(page: &mut PdfPage, visit: &mut dyn FnMut(Kind, &mut String)) {
    visit_ops(&mut page.content, visit);
    page.annotations.iter_mut().filter_map(|annotation| annotation.appearance.as_mut()).for_each(|appearance| visit_appearance(appearance, visit));
    page.annotations.iter_mut().filter_map(|annotation| annotation.optional_content.as_mut()).for_each(|membership| visit(Kind::Props, membership));
}

fn visit_font(font: &mut PdfFont, visit: &mut dyn FnMut(Kind, &mut String)) {
    if let PdfFontKind::Type3 { char_procs, .. } = &mut font.kind {
        char_procs.iter_mut().for_each(|procedure| visit_ops(&mut procedure.content, visit));
    }
}

fn visit_pattern(pattern: &mut PdfPattern, visit: &mut dyn FnMut(Kind, &mut String)) {
    match &mut pattern.kind {
        PdfPatternKind::Tiling { content, .. } => visit_ops(content, visit),
        PdfPatternKind::Shading { shading, ext_g_state } => {
            visit(Kind::Shading, shading);
            if let Some(state) = ext_g_state {
                visit(Kind::GState, state);
            }
        }
    }
}

fn visit_state(state: &mut PdfExtGState, visit: &mut dyn FnMut(Kind, &mut String)) {
    if let Some((font, _)) = &mut state.font {
        visit(Kind::Font, font);
    }
    if let Some(PdfSoftMask::Alpha { group, .. } | PdfSoftMask::Luminosity { group, .. }) = &mut state.soft_mask {
        visit(Kind::XObject, group);
    }
}

fn exists(source: &PdfSnapshot, kind: Kind, name: &str) -> bool {
    match kind {
        Kind::Font => source.fonts.iter().any(|item| item.id == name),
        Kind::XObject => source.forms.iter().any(|item| item.id == name) || source.images.iter().any(|item| item.id == name),
        Kind::GState => source.ext_g_states.iter().any(|item| item.id == name),
        Kind::Shading => source.shadings.iter().any(|item| item.id == name),
        Kind::Pattern => source.patterns.iter().any(|item| item.id == name),
        Kind::Space => source.color_spaces.iter().any(|item| item.name == name),
        Kind::Props => source.properties.iter().any(|item| item.name == name),
    }
}

fn used_resources(source: &PdfSnapshot, pages: &[PdfPage]) -> HashSet<(Kind, String)> {
    let mut used = HashSet::new();
    let mut note = |kind: Kind, name: &mut String| {
        if exists(source, kind, name) {
            used.insert((kind, name.clone()));
        }
    };
    pages.iter().cloned().for_each(|mut page| visit_page(&mut page, &mut note));
    loop {
        let before = used.len();
        let mut grown = used.clone();
        let mut note = |kind: Kind, name: &mut String| {
            if exists(source, kind, name) {
                grown.insert((kind, name.clone()));
            }
        };
        for (kind, name) in &used {
            match kind {
                Kind::XObject => {
                    let memberships = source.forms.iter().filter(|form| &form.id == name).filter_map(|form| form.optional_content.clone());
                    memberships.chain(source.images.iter().filter(|image| &image.id == name).filter_map(|image| image.optional_content.clone())).for_each(|mut membership| note(Kind::Props, &mut membership));
                    source.forms.iter().filter(|form| &form.id == name).for_each(|form| visit_ops(&mut form.content.clone(), &mut note));
                    source.images.iter().filter(|image| &image.id == name).for_each(|image| image.soft_mask.clone().into_iter().for_each(|mut mask| note(Kind::XObject, &mut mask)));
                }
                Kind::Font => source.fonts.iter().filter(|font| &font.id == name).for_each(|font| visit_font(&mut font.clone(), &mut note)),
                Kind::Pattern => source.patterns.iter().filter(|pattern| &pattern.id == name).for_each(|pattern| visit_pattern(&mut pattern.clone(), &mut note)),
                Kind::GState => source.ext_g_states.iter().filter(|state| &state.id == name).for_each(|state| visit_state(&mut state.clone(), &mut note)),
                _ => {}
            }
        }
        used = grown;
        if used.len() == before {
            return used;
        }
    }
}

fn unused_prefix(snapshot: &PdfSnapshot) -> String {
    let taken = |prefix: &str| {
        snapshot.embedded_files.iter().map(|item| &item.id).chain(snapshot.optional_content.iter().flat_map(|content| &content.groups).map(|item| &item.id)).chain(snapshot.fonts.iter().map(|item| &item.id)).chain(snapshot.images.iter().map(|item| &item.id)).chain(snapshot.forms.iter().map(|item| &item.id)).chain(snapshot.ext_g_states.iter().map(|item| &item.id)).chain(snapshot.shadings.iter().map(|item| &item.id)).chain(snapshot.patterns.iter().map(|item| &item.id)).chain(snapshot.color_spaces.iter().map(|item| &item.name)).chain(snapshot.properties.iter().map(|item| &item.name)).any(|name| name.starts_with(prefix))
    };
    (1..).map(|number| format!("m{number}_")).find(|prefix| !taken(prefix)).unwrap_or_default()
}

pub enum ImportTarget {
    Insert(usize),
    Replace(usize),
}

fn page_destination(page: &mut PdfPage, positions: &[Option<u32>], names: &[PdfNamedDestination]) {
    let map = |target: u32| positions.get(target as usize).copied().flatten();
    let imported = |mut destination: PdfDestination| {
        if let PdfDestination::Named { name } = &destination {
            if let Some(named) = names.iter().find(|named| &named.name == name) {
                destination = named.destination.clone();
            }
        }
        match destination {
            PdfDestination::Page { page, fit } => map(page).map(|page| PdfDestination::Page { page, fit }),
            other => Some(other),
        }
    };
    let local = imported_local(&map, names);
    retarget_additional_actions(&mut page.additional_actions, &local);
    for annotation in &mut page.annotations {
        if let PdfAnnotationKind::Widget { additional_actions, .. } | PdfAnnotationKind::Screen { additional_actions, .. } = &mut annotation.kind {
            retarget_additional_actions(additional_actions, &local);
        }
        match &mut annotation.kind {
            PdfAnnotationKind::Link { action, destination, .. } => {
                *destination = destination.take().and_then(&imported);
                *action = action.take().and_then(|action| retarget_action(&action, &imported));
            }
            PdfAnnotationKind::Widget { action, .. } | PdfAnnotationKind::Screen { action, .. } => *action = action.take().and_then(|action| retarget_action(&action, &imported)),
            _ => {}
        }
    }
}

fn retarget_action(action: &PdfAction, destination: &dyn Fn(PdfDestination) -> Option<PdfDestination>) -> Option<PdfAction> {
    let mut next: Vec<PdfAction> = action.next.iter().filter_map(|next| retarget_action(next, destination)).collect();
    let kind = match &action.kind {
        PdfActionKind::GoTo { destination: target } => match destination(target.clone()) {
            Some(destination) => PdfActionKind::GoTo { destination },
            None => {
                if next.is_empty() {
                    return None;
                }
                let mut head = next.remove(0);
                head.next.append(&mut next);
                return Some(head);
            }
        },
        other => other.clone(),
    };
    Some(PdfAction { kind, next })
}

/// 📍️ A go-to target that names its page by index, with the index replaced; `None` when the page is gone.
fn shift_local(items: &[PdfObject], map: &dyn Fn(u32) -> Option<u32>) -> Option<PdfObject> {
    let mut items = items.to_vec();
    if let Some(PdfObject::Int(page)) = items.first() {
        items[0] = PdfObject::Int(i64::from(map(u32::try_from(*page).ok()?)?));
    }
    Some(PdfObject::Array(items))
}

/// 🏷️ The explicit form of a source document's named destination, as an additional action of an imported page needs it.
fn local_destination(destination: &PdfDestination, map: &dyn Fn(u32) -> Option<u32>) -> Option<PdfObject> {
    let PdfDestination::Page { page, fit } = destination else { return None };
    let number = |value: &Option<f64>| value.map_or(PdfObject::Null, PdfObject::number);
    let (kind, operands) = match fit {
        PdfDestinationFit::Xyz { left, top, zoom } => ("XYZ", vec![number(left), number(top), number(zoom)]),
        PdfDestinationFit::Fit => ("Fit", Vec::new()),
        PdfDestinationFit::FitHorizontal { top } => ("FitH", vec![number(top)]),
        PdfDestinationFit::FitVertical { left } => ("FitV", vec![number(left)]),
        PdfDestinationFit::FitRectangle { rect } => ("FitR", rect.iter().map(|value| PdfObject::number(*value)).collect()),
        PdfDestinationFit::FitBoundingBox => ("FitB", Vec::new()),
        PdfDestinationFit::FitBoundingBoxHorizontal { top } => ("FitBH", vec![number(top)]),
        PdfDestinationFit::FitBoundingBoxVertical { left } => ("FitBV", vec![number(left)]),
    };
    Some(PdfObject::Array([PdfObject::Int(i64::from(map(*page)?)), PdfObject::Name(kind.into())].into_iter().chain(operands).collect()))
}

/// 🧳️ Go-to targets of an imported document's additional actions, moved to the imported pages with its named destinations made explicit.
fn imported_local<'a>(map: &'a dyn Fn(u32) -> Option<u32>, names: &'a [PdfNamedDestination]) -> impl Fn(&PdfObject) -> Option<PdfObject> + 'a {
    move |target| {
        let named = match target {
            PdfObject::Array(items) => return shift_local(items, map),
            PdfObject::Name(name) | PdfObject::Text(name) => names.iter().find(|named| &named.name == name),
            PdfObject::Str(bytes) => names.iter().find(|named| named.name.as_bytes() == bytes.as_slice()),
            _ => None,
        };
        named.map_or_else(|| Some(target.clone()), |named| local_destination(&named.destination, map))
    }
}

/// ⚡️ One action of an `/AA` chain with its go-to targets rewritten; a go-to whose page is gone hands its place to the actions that follow it.
fn retarget_local_action(value: &PdfObject, target: &dyn Fn(&PdfObject) -> Option<PdfObject>) -> Option<PdfObject> {
    let PdfObject::Dict(dict) = value else { return Some(value.clone()) };
    let go_to = dict.iter().any(|entry| entry.key == "S" && entry.value.as_name() == Some("GoTo"));
    let mut next: Vec<PdfObject> = match dict.iter().find(|entry| entry.key == "Next").map(|entry| &entry.value) {
        Some(PdfObject::Array(items)) => items.iter().filter_map(|item| retarget_local_action(item, target)).collect(),
        Some(item) => retarget_local_action(item, target).into_iter().collect(),
        None => Vec::new(),
    };
    let mut kept = Vec::new();
    for entry in dict.iter().filter(|entry| entry.key != "Next") {
        match (go_to && entry.key == "D").then(|| target(&entry.value)) {
            Some(Some(value)) => kept.push(PdfDictEntry::new(entry.key.clone(), value)),
            Some(None) => {
                if next.is_empty() {
                    return None;
                }
                let head = next.remove(0);
                return Some(chain_actions(head, next));
            }
            None => kept.push(entry.clone()),
        }
    }
    Some(chain_actions(PdfObject::Dict(kept), next))
}

fn chain_actions(head: PdfObject, mut tail: Vec<PdfObject>) -> PdfObject {
    let PdfObject::Dict(mut dict) = head else { return head };
    if let Some(at) = dict.iter().position(|entry| entry.key == "Next") {
        match dict.remove(at).value {
            PdfObject::Array(mut items) => {
                items.append(&mut tail);
                tail = items;
            }
            item => tail.insert(0, item),
        }
    }
    match tail.len() {
        0 => {}
        1 => dict.extend(tail.pop().map(|item| PdfDictEntry::new("Next", item))),
        _ => dict.push(PdfDictEntry::new("Next", PdfObject::Array(tail))),
    }
    PdfObject::Dict(dict)
}

fn retarget_additional_actions(entries: &mut Vec<PdfDictEntry>, target: &dyn Fn(&PdfObject) -> Option<PdfObject>) {
    *entries = entries.iter().filter_map(|entry| retarget_local_action(&entry.value, target).map(|value| PdfDictEntry::new(entry.key.clone(), value))).collect();
}

fn shifted_local(map: impl Fn(u32) -> Option<u32>) -> impl Fn(&PdfObject) -> Option<PdfObject> {
    move |target| match target {
        PdfObject::Array(items) => shift_local(items, &map),
        other => Some(other.clone()),
    }
}

fn retarget_field_actions(fields: &mut [PdfFormField], target: &dyn Fn(&PdfObject) -> Option<PdfObject>) {
    for field in fields {
        retarget_additional_actions(&mut field.additional_actions, target);
        retarget_field_actions(&mut field.children, target);
    }
}

fn retarget_fields(fields: &mut [PdfFormField], map: &dyn Fn([u32; 2]) -> Option<[u32; 2]>) {
    for field in fields {
        field.widgets = field.widgets.iter().filter_map(|widget| map(*widget)).collect();
        retarget_fields(&mut field.children, map);
    }
}

fn form_mutation(snapshot: &PdfSnapshot, map: &dyn Fn([u32; 2]) -> Option<[u32; 2]>, pages: &dyn Fn(u32) -> Option<u32>) -> Option<PdfMutation> {
    let form = snapshot.acro_form.as_ref()?;
    let mut next = form.clone();
    retarget_fields(&mut next.fields, map);
    retarget_field_actions(&mut next.fields, &shifted_local(pages));
    (&next != form).then(|| PdfMutation::SetAcroForm(SetAcroForm { form: Some(next) }))
}

/// 🔀️ One change of the page list; it says where every old page goes and how the page-label ranges follow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageShift {
    Insert { at: usize, count: usize },
    Remove { at: usize },
    Move { from: usize, to: usize },
}

impl PageShift {
    /// 🧭️ The new index of the old page `page`, or `None` when the page is gone.
    pub fn map(self, page: u32) -> Option<u32> {
        let index = page as usize;
        match self {
            Self::Insert { at, count } => Some(if index >= at { page + count as u32 } else { page }),
            Self::Remove { at } => (index != at).then(|| if index > at { page - 1 } else { page }),
            Self::Move { from, to } => Some(match () {
                _ if index == from => to as u32,
                _ if from < to && index > from && index <= to => page - 1,
                _ if from > to && index >= to && index < from => page + 1,
                _ => page,
            }),
        }
    }

    /// 🖨️ The `/PrintPageRange` pairs (one-based, ISO 32000-1 §12.2) after this change to a document of `pages` pages: each pair keeps exactly the pages it named, split where they no longer adjoin.
    pub fn print_range(self, range: &[u32], pages: usize) -> Vec<u32> {
        let last = u32::try_from(pages).unwrap_or(u32::MAX);
        let mut next = Vec::new();
        for pair in range.chunks_exact(2) {
            let mut kept: Vec<u32> = (pair[0].max(1)..=pair[1].min(last)).filter_map(|number| self.map(number - 1).map(|page| page + 1)).collect();
            kept.sort_unstable();
            let start = next.len();
            for number in kept {
                match next[start..].last() {
                    Some(&end) if end + 1 == number => {
                        let at = next.len() - 1;
                        next[at] = number;
                    }
                    _ => next.extend([number, number]),
                }
            }
        }
        next
    }

    /// 🔢️ The page-label ranges (ISO 32000-1 §12.4.2) after this change to a document of `pages` pages: each range stays with the pages it labels, an arriving page joins the range it lands in, a range left without a page is dropped, and a one-page range travels with its page.
    pub fn labels(self, ranges: &[PdfPageLabelRange], pages: usize) -> Vec<PdfPageLabelRange> {
        if ranges.is_empty() {
            return Vec::new();
        }
        let mut next = ranges.to_vec();
        next.sort_by_key(|range| range.start_index);
        match self {
            Self::Insert { at, count } => {
                next.iter_mut().filter(|range| range.start_index as usize >= at).for_each(|range| range.start_index += count as u32);
            }
            Self::Remove { at } => {
                next.iter_mut().filter(|range| range.start_index as usize > at).for_each(|range| range.start_index -= 1);
                next.dedup_by(|later, earlier| {
                    let same = later.start_index == earlier.start_index;
                    if same {
                        std::mem::swap(later, earlier);
                    }
                    same
                });
                next.retain(|range| (range.start_index as usize) < pages.saturating_sub(1));
            }
            Self::Move { from, to } => {
                if from == to {
                    return ranges.to_vec();
                }
                let own = next.iter().find(|range| range.start_index as usize == from).cloned();
                let alone = own.filter(|_| from + 1 == pages || next.iter().any(|range| range.start_index as usize == from + 1));
                let without = Self::Remove { at: from }.labels(&next, pages);
                let Some(mut own) = alone else { return Self::Insert { at: to, count: 1 }.labels(&without, pages - 1) };
                let around = without.iter().rev().find(|range| (range.start_index as usize) < to).cloned();
                next = without;
                next.iter_mut().filter(|range| range.start_index as usize >= to).for_each(|range| range.start_index += 1);
                own.start_index = to as u32;
                next.push(own);
                if let Some(mut rest) = around.filter(|_| to + 1 < pages && !next.iter().any(|range| range.start_index as usize == to + 1)) {
                    rest.start += to as u32 - rest.start_index;
                    rest.start_index = to as u32 + 1;
                    next.push(rest);
                }
                next.sort_by_key(|range| range.start_index);
            }
        }
        if let Some(first) = next.first_mut() {
            first.start_index = 0;
        }
        next
    }
}

fn retarget_outline(items: &mut [PdfOutlineItem], destination: &dyn Fn(PdfDestination) -> Option<PdfDestination>) {
    for item in items {
        item.destination = item.destination.take().and_then(destination);
        item.action = item.action.take().and_then(|action| retarget_action(&action, destination));
        retarget_outline(&mut item.children, destination);
    }
}

fn shifted(shift: PageShift) -> impl Fn(PdfDestination) -> Option<PdfDestination> {
    move |destination| match destination {
        PdfDestination::Page { page, fit } => shift.map(page).map(|page| PdfDestination::Page { page, fit }),
        other => Some(other),
    }
}

/// 🧭️ Rewrites everything outside the form that addresses a page by index: links and annotation actions, outlines, named destinations, the open action and the page labels. A reference to a removed page is dropped, never redirected.
pub fn retarget_documents(snapshot: &PdfSnapshot, shift: PageShift) -> Vec<PdfMutation> {
    let local = shifted_local(|page| shift.map(page));
    let mut mutations = Vec::new();
    for (old, page) in snapshot.pages.iter().enumerate() {
        let Some(new) = shift.map(old as u32) else { continue };
        let mut next = page.clone();
        retarget_additional_actions(&mut next.additional_actions, &local);
        if next.additional_actions != page.additional_actions {
            mutations.push(PdfMutation::SetPageAttributes(SetPageAttributes { index: new as usize, attributes: PdfPageAttributes::of(&next) }));
        }
    }
    mutations.extend(retarget_links(snapshot, shift));
    if let Some(PdfDictEntry { value: PdfObject::Dict(actions), .. }) = snapshot.catalog_extra.iter().find(|entry| entry.key == "AA") {
        let mut next = actions.clone();
        retarget_additional_actions(&mut next, &local);
        if &next != actions {
            mutations.push(PdfMutation::SetCatalogEntry(SetCatalogEntry { key: "AA".into(), value: PdfObject::Dict(next), index: None }));
        }
    }
    if let Some(preferences) = &snapshot.viewer_preferences {
        let print_page_range = shift.print_range(&preferences.print_page_range, snapshot.pages.len());
        if print_page_range != preferences.print_page_range {
            mutations.push(PdfMutation::SetViewerPreferences(SetViewerPreferences { preferences: Some(PdfViewerPreferences { print_page_range, ..preferences.clone() }) }));
        }
    }
    let destination = shifted(shift);
    let mut outlines = snapshot.outlines.clone();
    retarget_outline(&mut outlines, &destination);
    if outlines != snapshot.outlines {
        mutations.push(PdfMutation::SetOutlines(SetOutlines { outlines }));
    }
    for PdfNamedDestination { name, destination: old } in &snapshot.named_destinations {
        match destination(old.clone()) {
            Some(next) if &next == old => {}
            Some(next) => mutations.push(PdfMutation::SetNamedDestination(SetNamedDestination { destination: PdfNamedDestination { name: name.clone(), destination: next }, index: None })),
            None => mutations.push(PdfMutation::RemoveNamedDestination(RemoveNamedDestination { name: name.clone() })),
        }
    }
    let action = snapshot.open_action.clone().and_then(|open| match open {
        PdfOpenAction::Destination { destination: target } => destination(target).map(|destination| PdfOpenAction::Destination { destination }),
        PdfOpenAction::Action { action } => retarget_action(&action, &destination).map(|action| PdfOpenAction::Action { action }),
    });
    if action != snapshot.open_action {
        mutations.push(PdfMutation::SetOpenAction(SetOpenAction { action }));
    }
    let labels = shift.labels(&snapshot.page_labels, snapshot.pages.len());
    if labels != snapshot.page_labels {
        mutations.push(PdfMutation::SetPageLabels(SetPageLabels { labels }));
    }
    mutations
}

/// 🔗️ Rewrites the link destinations and annotation go-to actions of the surviving pages; each page must already hold its new index.
pub fn retarget_links(snapshot: &PdfSnapshot, shift: PageShift) -> Vec<PdfMutation> {
    let destination = shifted(shift);
    let mut mutations = Vec::new();
    for (old, page) in snapshot.pages.iter().enumerate() {
        let Some(new) = shift.map(old as u32) else { continue };
        for (at, annotation) in page.annotations.iter().enumerate() {
            let mut next = annotation.clone();
            match &mut next.kind {
                PdfAnnotationKind::Link { action, destination: target, .. } => {
                    *target = target.take().and_then(&destination);
                    *action = action.take().and_then(|action| retarget_action(&action, &destination));
                }
                PdfAnnotationKind::Widget { action, additional_actions, .. } | PdfAnnotationKind::Screen { action, additional_actions, .. } => {
                    *action = action.take().and_then(|action| retarget_action(&action, &destination));
                    retarget_additional_actions(additional_actions, &shifted_local(|page| shift.map(page)));
                }
                _ => continue,
            }
            if &next != annotation {
                mutations.push(PdfMutation::SetAnnotation(SetAnnotation { index: new as usize, at, annotation: next }));
            }
        }
    }
    mutations
}

/// 🔢️ Retargets every page reference, form widgets included, after a page insert, move or remove.
pub fn retarget_pages(snapshot: &PdfSnapshot, shift: PageShift) -> Vec<PdfMutation> {
    let mut mutations = retarget_documents(snapshot, shift);
    mutations.extend(form_mutation(snapshot, &|[page, annotation]| shift.map(page).map(|page| [page, annotation]), &|page| shift.map(page)));
    mutations
}

/// 📍️ Retargets the references into a page's annotation list after annotation `at` of page `index` was removed: form widgets, popup parents, popups and replies.
pub fn retarget_removed_annotation(snapshot: &PdfSnapshot, index: usize, at: usize) -> Vec<PdfMutation> {
    let shifted = |old: u64| (old != at as u64).then(|| if old > at as u64 { old - 1 } else { old });
    let mut mutations = Vec::new();
    for (old, annotation) in snapshot.pages.get(index).into_iter().flat_map(|page| page.annotations.iter().enumerate()).filter(|(old, _)| *old != at) {
        let mut next = annotation.clone();
        if let PdfAnnotationKind::Popup { parent, .. } = &mut next.kind {
            *parent = parent.and_then(shifted);
        }
        if let Some(markup) = &mut next.markup {
            markup.popup = markup.popup.and_then(shifted);
            if markup.in_reply_to.is_some() {
                markup.in_reply_to = markup.in_reply_to.and_then(shifted);
                if markup.in_reply_to.is_none() {
                    markup.reply_type = None;
                }
            }
        }
        if &next != annotation {
            mutations.push(PdfMutation::SetAnnotation(SetAnnotation { index, at: if old > at { old - 1 } else { old }, annotation: next }));
        }
    }
    mutations.extend(form_mutation(snapshot, &|[page, annotation]| {
        if page as usize != index {
            return Some([page, annotation]);
        }
        shifted(u64::from(annotation)).map(|annotation| [page, annotation as u32])
    }, &Some));
    mutations
}

fn field_widgets(field: &mut PdfFormField, map: &dyn Fn(u32) -> Option<u32>) -> bool {
    field.widgets = field.widgets.iter().filter_map(|[page, annotation]| map(*page).map(|page| [page, *annotation])).collect();
    field.children.retain_mut(|child| field_widgets(child, map));
    !field.widgets.is_empty() || !field.children.is_empty()
}

/// 🛡️ Refuses a page removal that would leave the document without a page.
pub fn ensure_pages_remain(count: usize, removed: usize) -> Result<(), Fault> {
    if removed >= count { Err(fault("a document keeps at least one page")) } else { Ok(()) }
}

/// 🗂️ Applies `op` (`delete`, `duplicate`, `left`, `right`, `up`, `down`) to every page of `picks`, retargeting all page references step by step.
pub fn batch_pages(snapshot: &PdfSnapshot, op: &str, picks: &[usize]) -> Result<Vec<PdfMutation>, Fault> {
    let mut picks = picks.to_vec();
    picks.sort_unstable();
    picks.dedup();
    let count = snapshot.pages.len();
    if picks.last().is_none_or(|last| *last >= count) { return Err(fault("the page selection is outside the document")); }
    if matches!(op, "left" | "right") {
        let turn = if op == "left" { 270 } else { 90 };
        return Ok(picks.into_iter().map(|index| {
            let rotate = snapshot.pages[index].rotate.rem_euclid(360);
            PdfMutation::SetPageRotation(SetPageRotation { index, rotation: ((rotate + turn) % 360) as u16 })
        }).collect());
    }
    if op == "delete" { ensure_pages_remain(count, picks.len())?; }
    if matches!(op, "delete" | "duplicate" | "down") { picks.reverse(); }
    let mut working = snapshot.clone();
    let mut mutations = Vec::new();
    let mut blocked = if op == "down" { count } else { 0 };
    for page in picks {
        let step = match op {
            "delete" => {
                let mut step = vec![PdfMutation::RemovePage(RemovePage { index: page })];
                step.extend(retarget_pages(&working, PageShift::Remove { at: page }));
                step
            }
            "duplicate" => import_pages(&working, &working, &[page], ImportTarget::Insert(page + 1), None)?,
            "up" | "down" => {
                let to = if op == "up" { (page > blocked).then(|| page - 1) } else { (page + 1 < blocked).then(|| page + 1) };
                blocked = match op { "up" => to.map_or(page + 1, |to| to + 1), _ => to.unwrap_or(page) };
                let Some(to) = to else { continue };
                let mut step = vec![PdfMutation::MovePage(MovePage { from: page, to })];
                step.extend(retarget_pages(&working, PageShift::Move { from: page, to }));
                step
            }
            _ => return Err(fault("unknown page operation")),
        };
        for mutation in step {
            let _ = apply_pdf_mutation(&mut working, &mutation);
            mutations.push(mutation);
        }
    }
    Ok(mutations)
}

/// 📚 Plans the mutations that bring the picked `source` pages into `snapshot`, with every used resource renamed under a fresh prefix and form fields rewired.
pub fn import_pages(snapshot: &PdfSnapshot, source: &PdfSnapshot, picks: &[usize], target: ImportTarget, prefix: Option<&str>) -> Result<Vec<PdfMutation>, Fault> {
    import_pages_controlled(snapshot, source, picks, target, prefix, &mut deadline_control(OPERATION_DEADLINE))
}

/// 📚 Like [`import_pages`], reporting [`Progress`] and stopping with a fault as soon as `control` returns false; nothing is applied then.
pub fn import_pages_controlled(snapshot: &PdfSnapshot, source: &PdfSnapshot, picks: &[usize], target: ImportTarget, prefix: Option<&str>, control: Control<'_>) -> Result<Vec<PdfMutation>, Fault> {
    step(control, "scan", 0, picks.len())?;
    let mut plan = ImportPlan::new(snapshot, std::sync::Arc::new(source.clone()), picks, target, prefix)?;
    while !plan.resources_done() {
        step(control, "resources", plan.done(), plan.total())?;
        plan.advance(1);
    }
    step(control, "pages", plan.done(), plan.total())?;
    plan.finish(snapshot)
}

enum Task {
    Font(usize),
    Image(usize),
    Form(usize),
    State(usize),
    Shading(usize),
    Pattern(usize),
    Space(usize),
    Props(usize),
}

/// 📚 A resumable page import: one resource per [`ImportPlan::advance`] unit, so a retained job can yield, report progress and stop between units.
pub struct ImportPlan {
    source: std::sync::Arc<PdfSnapshot>,
    picks: Vec<usize>,
    start: usize,
    replacing: bool,
    prefix: String,
    used: HashSet<(Kind, String)>,
    pages: Vec<PdfPage>,
    positions: Vec<Option<u32>>,
    tasks: Vec<Task>,
    cursor: usize,
    mutations: Vec<PdfMutation>,
}

fn first_page_positions(count: usize, start: usize, picks: &[usize]) -> Vec<Option<u32>> {
    let mut positions = vec![None; count];
    for (position, &pick) in picks.iter().enumerate() {
        if positions[pick].is_none() { positions[pick] = Some((start + position) as u32); }
    }
    positions
}

#[cfg(test)]
mod position_tests {
    use super::first_page_positions;

    #[test]
    fn first_destination_preserves_order_duplicates_and_exclusions() {
        assert_eq!(first_page_positions(5, 3, &[4, 0, 2]), [Some(4), None, Some(5), None, Some(3)]);
        assert_eq!(first_page_positions(4, 7, &[2, 1, 2, 1]), [None, Some(8), Some(7), None]);
        assert_eq!(first_page_positions(5, 0, &[3]), [None, None, None, Some(0), None]);
        assert_eq!(first_page_positions(2, 4, &[]), [None, None]);
    }
}

impl ImportPlan {
    pub fn new(snapshot: &PdfSnapshot, source: std::sync::Arc<PdfSnapshot>, picks: &[usize], target: ImportTarget, prefix: Option<&str>) -> Result<Self, Fault> {
        if picks.iter().any(|pick| *pick >= source.pages.len()) {
            return Err(fault("the picked pdf does not have that page"));
        }
        let prefix = prefix.map_or_else(|| unused_prefix(snapshot), str::to_string);
        let (start, replacing) = match target {
            ImportTarget::Insert(at) => (at.min(snapshot.pages.len()), false),
            ImportTarget::Replace(page) if page < snapshot.pages.len() && picks.len() == 1 => (page, true),
            ImportTarget::Replace(_) => return Err(fault("replace needs one existing page and one picked page")),
        };
        let mut pages: Vec<PdfPage> = picks.iter().map(|pick| source.pages[*pick].clone()).collect();
        let used = used_resources(&source, &pages);
        let positions = first_page_positions(source.pages.len(), start, picks);
        {
            let mut rename = |kind: Kind, name: &mut String| {
                if used.contains(&(kind, name.clone())) {
                    *name = format!("{prefix}{name}");
                }
            };
            for page in &mut pages {
                visit_page(page, &mut rename);
                page_destination(page, &positions, &source.named_destinations);
            }
        }
        let named = |kind: Kind, name: &str| used.contains(&(kind, name.to_string()));
        let mut tasks = Vec::new();
        tasks.extend(source.fonts.iter().enumerate().filter(|(_, item)| named(Kind::Font, &item.id)).map(|(index, _)| Task::Font(index)));
        tasks.extend(source.images.iter().enumerate().filter(|(_, item)| named(Kind::XObject, &item.id)).map(|(index, _)| Task::Image(index)));
        tasks.extend(source.forms.iter().enumerate().filter(|(_, item)| named(Kind::XObject, &item.id)).map(|(index, _)| Task::Form(index)));
        tasks.extend(source.ext_g_states.iter().enumerate().filter(|(_, item)| named(Kind::GState, &item.id)).map(|(index, _)| Task::State(index)));
        tasks.extend(source.shadings.iter().enumerate().filter(|(_, item)| named(Kind::Shading, &item.id)).map(|(index, _)| Task::Shading(index)));
        tasks.extend(source.patterns.iter().enumerate().filter(|(_, item)| named(Kind::Pattern, &item.id)).map(|(index, _)| Task::Pattern(index)));
        tasks.extend(source.color_spaces.iter().enumerate().filter(|(_, item)| named(Kind::Space, &item.name)).map(|(index, _)| Task::Space(index)));
        tasks.extend(source.properties.iter().enumerate().filter(|(_, item)| named(Kind::Props, &item.name)).map(|(index, _)| Task::Props(index)));
        Ok(Self { source, picks: picks.to_vec(), start, replacing, prefix, used, pages, positions, tasks, cursor: 0, mutations: Vec::new() })
    }

    pub fn total(&self) -> usize {
        self.tasks.len() + self.pages.len()
    }

    pub fn done(&self) -> usize {
        self.cursor
    }

    pub fn resources_done(&self) -> bool {
        self.cursor >= self.tasks.len()
    }

    /// ▶️ Copies up to `units` resources; each unit renames one resource and the references it holds.
    pub fn advance(&mut self, units: usize) {
        let Self { source, used, prefix, tasks, cursor, mutations, .. } = self;
        let mut rename = |kind: Kind, name: &mut String| {
            if used.contains(&(kind, name.clone())) {
                *name = format!("{prefix}{name}");
            }
        };
        let renamed = |id: &str| format!("{prefix}{id}");
        for _ in 0..units {
            let Some(task) = tasks.get(*cursor) else { return };
            *cursor += 1;
            mutations.push(match task {
                Task::Font(index) => {
                    let mut font = source.fonts[*index].clone();
                    visit_font(&mut font, &mut rename);
                    font.id = renamed(&font.id);
                    PdfMutation::SetFont(SetFont { font, index: None })
                }
                Task::Image(index) => {
                    let mut image = source.images[*index].clone();
                    image.soft_mask = image.soft_mask.map(|mask| if used.contains(&(Kind::XObject, mask.clone())) { renamed(&mask) } else { mask });
                    image.id = renamed(&image.id);
                    image.optional_content = image.optional_content.map(|name| if used.contains(&(Kind::Props, name.clone())) { renamed(&name) } else { carried_group(source, prefix, &name) });
                    PdfMutation::SetImage(SetImage { image, index: None })
                }
                Task::Form(index) => {
                    let mut form = source.forms[*index].clone();
                    visit_ops(&mut form.content, &mut rename);
                    form.id = renamed(&form.id);
                    form.optional_content = form.optional_content.map(|name| if used.contains(&(Kind::Props, name.clone())) { renamed(&name) } else { carried_group(source, prefix, &name) });
                    PdfMutation::SetForm(SetForm { form, index: None })
                }
                Task::State(index) => {
                    let mut state = source.ext_g_states[*index].clone();
                    visit_state(&mut state, &mut rename);
                    state.id = renamed(&state.id);
                    PdfMutation::SetExtGState(SetExtGState { state, index: None })
                }
                Task::Shading(index) => {
                    let mut shading = source.shadings[*index].clone();
                    shading.id = renamed(&shading.id);
                    PdfMutation::SetShading(SetShading { shading, index: None })
                }
                Task::Pattern(index) => {
                    let mut pattern = source.patterns[*index].clone();
                    visit_pattern(&mut pattern, &mut rename);
                    pattern.id = renamed(&pattern.id);
                    PdfMutation::SetPattern(SetPattern { pattern, index: None })
                }
                Task::Space(index) => {
                    let mut color_space = source.color_spaces[*index].clone();
                    color_space.name = renamed(&color_space.name);
                    PdfMutation::SetColorSpace(SetColorSpace { color_space, index: None })
                }
                Task::Props(index) => {
                    let mut properties = source.properties[*index].clone();
                    properties.name = renamed(&properties.name);
                    properties.entries.iter_mut().for_each(|entry| carried_entry(source, prefix, &mut entry.value));
                    PdfMutation::SetProperties(SetProperties { properties, index: None })
                }
            });
        }
    }

    /// 🏁 Adds the pages, renumbered links and merged form fields and returns every planned mutation.
    pub fn finish(self, snapshot: &PdfSnapshot) -> Result<Vec<PdfMutation>, Fault> {
        self.assemble(snapshot, None)
    }

    /// 🔗️ [`Self::finish`], also bringing over the verbatim entries of `info`. Every reference the imported values hold addresses the source's retained graph, so the objects they name are inserted into the target's graph under free numbers; an import within one graph keeps its addresses.
    fn assemble(mut self, snapshot: &PdfSnapshot, info: Option<&mut PdfInfo>) -> Result<Vec<PdfMutation>, Fault> {
        let one_graph = !self.source.objects.is_empty() && self.source.objects == snapshot.objects;
        let mut translation = (!one_graph).then(|| {
            let free = snapshot.objects.iter().map(|object| object.id.num).max().unwrap_or(0) + 1;
            let mut translation = Translation::new(&self.source, Carry::Renumbered(free));
            translation.avoid(missing_numbers(snapshot.objects.iter(), &snapshot.trailer, free));
            translation
        });
        let incoming = merged_form(snapshot, &self.source, &self.positions, self.start, self.picks.len(), self.replacing, &mut self.pages, translation.as_mut());
        let (start, replacing, count) = (self.start, self.replacing, self.picks.len());
        let placement = Placement { picks: &self.picks, positions: &self.positions, start, replacing, prefix: &self.prefix };
        let documents = carried(snapshot, &self.source, &placement, &mut self.pages, translation.as_mut())?;
        let mut mutations = self.mutations;
        if let Some(translation) = translation.as_mut() {
            mutations.iter_mut().for_each(|mutation| resource_references(translation, mutation));
            self.pages.iter_mut().for_each(|page| page_references(translation, page));
            if let Some(info) = info {
                translation.rewrite(&mut info.extra);
            }
            mutations.extend(translation.carried().into_iter().map(|object| PdfMutation::InsertObject(InsertObject { id: object.id, value: object.value, index: None, admitted_stream_roles: None })));
        }
        for (offset, page) in self.pages.into_iter().enumerate() {
            mutations.push(if replacing { PdfMutation::ReplacePage(ReplacePage { index: start, page }) } else { PdfMutation::InsertPage(InsertPage { index: start + offset, page }) });
        }
        if !replacing {
            mutations.extend(retarget_documents(snapshot, PageShift::Insert { at: start, count }));
        }
        if let Some(form) = incoming {
            mutations.push(PdfMutation::SetAcroForm(SetAcroForm { form: Some(form) }));
        }
        mutations.extend(documents);
        Ok(mutations)
    }
}

/// 📨️ A resumable read of a picked PDF: the base64, then the paged natural decoder, one governed turn at a time.
pub struct SourceJob {
    payload: String,
    bytes: Option<Vec<u8>>,
    decoder: Option<Box<dyn semio_plugin::NaturalFileDecodeCursor<PdfSnapshot>>>,
}

fn natural_contract() -> semio_plugin::ToolExecutionContract {
    semio_plugin::ToolExecutionContract::bounded_first_step(MAX_SOURCE_BYTES as usize, 4_096, 1, MAX_SOURCE_BYTES as usize, 7_500)
}

impl SourceJob {
    pub fn new(payload: String) -> Self {
        Self { payload, bytes: None, decoder: None }
    }

    pub fn stage(&self) -> &'static str {
        match (&self.decoder, &self.bytes) {
            (Some(_), _) => "decode",
            (None, Some(_)) => "open",
            _ => "read",
        }
    }

    /// ▶️ One bounded unit of work; `Some` carries the decoded document.
    pub fn advance(&mut self, context: Option<&mut semio_plugin::__job::StepContext<'_>>) -> Result<Option<PdfSnapshot>, Fault> {
        let invalid = |error: String| fault(format!("the picked pdf is not a valid pdf: {error}"));
        if let Some(decoder) = self.decoder.as_mut() {
            let context = context.ok_or_else(|| fault("the paged decoder needs a step context"))?;
            return Ok(match decoder.advance(context).map_err(|error| invalid(format!("{error:?}")))? {
                semio_plugin::NaturalFileDecodeStep::Complete { snapshot, .. } => {
                    self.decoder = None;
                    Some(snapshot)
                }
                semio_plugin::NaturalFileDecodeStep::Yield | semio_plugin::NaturalFileDecodeStep::Progress(_) => None,
            });
        }
        if let Some(bytes) = self.bytes.take() {
            if context.is_none() {
                return decode_natural_pdf(&bytes).map(Some).map_err(|error| invalid(format!("{error:?}")));
            }
            return match semio_s_artifact_stdio_pdf_io_export::standards::v1_7::subsets::base::io::import::build_pdf_natural_decode(bytes, natural_contract()).map_err(|error| fault(format!("the picked pdf could not be opened: {error:?}")))? {
                semio_plugin::NaturalFileDecodeOwner::Controlled(cursor) => {
                    self.decoder = Some(cursor);
                    Ok(None)
                }
                semio_plugin::NaturalFileDecodeOwner::Synchronous(bytes) => decode_natural_pdf(&bytes).map(Some).map_err(|error| invalid(format!("{error:?}"))),
            };
        }
        let encoded = self.payload.split_once("base64,").map_or(self.payload.as_str(), |(_, rest)| rest).trim();
        let mut progress = never_cancelled;
        self.bytes = Some(base64_standard_decode_controlled(encoded.as_bytes(), &mut Base64Control { maximum_output_bytes: MAX_SOURCE_BYTES as usize, progress: &mut progress }).map_err(|error| fault(format!("the picked pdf is not readable: {error}")))?);
        self.payload = String::new();
        Ok(None)
    }
}

/// 📥 A resumable merge or replace from a picked PDF: [`SourceJob`], then plan resource by resource.
pub struct ImportJob {
    source: SourceJob,
    selection: String,
    page: usize,
    replace: bool,
    plan: Option<ImportPlan>,
}

impl ImportJob {
    pub fn new(page: usize, payload: String, selection: String, replace: bool) -> Self {
        Self { source: SourceJob::new(payload), selection, page, replace, plan: None }
    }

    pub fn stage(&self) -> &'static str {
        if self.plan.is_some() { "resources" } else { self.source.stage() }
    }

    fn plan_from(&mut self, snapshot: &PdfSnapshot, source: PdfSnapshot) -> Result<(), Fault> {
        let picks = if self.selection.is_empty() { if self.replace { vec![0] } else { (0..source.pages.len()).collect() } } else { parse_page_selection(&self.selection, source.pages.len())? };
        let target = if self.replace { ImportTarget::Replace(self.page) } else { ImportTarget::Insert(self.page) };
        self.plan = Some(ImportPlan::new(snapshot, std::sync::Arc::new(source), &picks, target, None)?);
        Ok(())
    }

    /// ▶️ One bounded unit of work; `Some` carries the finished mutations.
    pub fn advance(&mut self, snapshot: &PdfSnapshot, units: usize, context: Option<&mut semio_plugin::__job::StepContext<'_>>) -> Result<Option<Vec<PdfMutation>>, Fault> {
        let Some(plan) = self.plan.as_mut() else {
            if let Some(source) = self.source.advance(context)? {
                self.plan_from(snapshot, source)?;
            }
            return Ok(None);
        };
        if !plan.resources_done() {
            plan.advance(units);
            return Ok(None);
        }
        self.plan.take().map(|plan| plan.finish(snapshot)).transpose()
    }
}

/// ✂️ A resumable extraction of one page selection to PDF bytes.
pub struct ExtractJob {
    source: std::sync::Arc<PdfSnapshot>,
    picks: Vec<usize>,
    out: PdfSnapshot,
    plan: Option<ImportPlan>,
    pending: std::collections::VecDeque<PdfMutation>,
    assembling: bool,
}

impl ExtractJob {
    pub fn new(source: std::sync::Arc<PdfSnapshot>, selection: &str) -> Result<Self, Fault> {
        let picks = parse_page_selection(selection, source.pages.len())?;
        let mut out = PdfSnapshot::default();
        out.info = source.info.clone();
        out.language = source.language.clone();
        out.metadata = source.metadata.clone();
        Ok(Self { source, picks, out, plan: None, pending: Default::default(), assembling: false })
    }

    pub fn stage(&self) -> &'static str {
        if self.plan.is_none() && !self.assembling { "scan" } else if self.assembling { "assemble" } else { "resources" }
    }

    pub fn advance(&mut self, units: usize) -> Result<Option<Vec<u8>>, Fault> {
        if self.assembling {
            for _ in 0..units {
                let Some(mutation) = self.pending.pop_front() else {
                    if self.out.pages.len() != self.picks.len() {
                        return Err(fault("the extracted pages could not be assembled"));
                    }
                    carry_image_sources(&self.source, &mut self.out);
                    return encode_pdf(&self.out).map(Some).map_err(|error| fault(format!("the extracted pdf could not be written: {error}")));
                };
                let _ = apply_pdf_mutation(&mut self.out, &mutation);
            }
            return Ok(None);
        }
        let Some(plan) = self.plan.as_mut() else {
            self.plan = Some(ImportPlan::new(&self.out, self.source.clone(), &self.picks, ImportTarget::Insert(0), Some(""))?);
            return Ok(None);
        };
        if !plan.resources_done() {
            plan.advance(units);
            return Ok(None);
        }
        let mut info = std::mem::take(&mut self.out.info);
        let mutations = self.plan.take().map(|plan| plan.assemble(&self.out, Some(&mut info))).transpose();
        self.out.info = info;
        self.pending = mutations?.unwrap_or_default().into();
        self.assembling = true;
        Ok(None)
    }
}

fn merged_form(snapshot: &PdfSnapshot, source: &PdfSnapshot, positions: &[Option<u32>], start: usize, added: usize, replacing: bool, pages: &mut [PdfPage], translation: Option<&mut Translation<'_>>) -> Option<PdfAcroForm> {
    let mut incoming: Vec<PdfFormField> = source.acro_form.as_ref().map(|form| form.fields.clone()).unwrap_or_default();
    let map = |page: u32| positions.get(page as usize).copied().flatten();
    incoming.retain_mut(|field| field_widgets(field, &map));
    retarget_field_actions(&mut incoming, &imported_local(&map, &source.named_destinations));
    if let Some(translation) = translation {
        field_references(translation, &mut incoming);
    }
    if incoming.is_empty() && snapshot.acro_form.is_none() {
        return None;
    }
    let mut form = snapshot.acro_form.clone().unwrap_or_else(|| PdfAcroForm { need_appearances: source.acro_form.as_ref().is_some_and(|form| form.need_appearances), ..Default::default() });
    let shift = |page: u32| if replacing { (page as usize != start).then_some(page) } else if page as usize >= start { Some(page + added as u32) } else { Some(page) };
    retarget_fields(&mut form.fields, &|[page, annotation]| shift(page).map(|page| [page, annotation]));
    if !replacing {
        retarget_field_actions(&mut form.fields, &shifted_local(shift));
    }
    for mut field in incoming {
        let old = field.name.clone();
        let taken = |name: &str| form.fields.iter().any(|existing| existing.name == name);
        if taken(&old) {
            field.name = (2..).map(|number| format!("{old}_{number}")).find(|name| !taken(name)).unwrap_or(old.clone());
            for page in pages.iter_mut() {
                for annotation in &mut page.annotations {
                    if let PdfAnnotationKind::Widget { field: Some(name), .. } = &mut annotation.kind {
                        if *name == old || name.starts_with(&format!("{old}.")) {
                            *name = format!("{}{}", field.name, &name[old.len()..]);
                        }
                    }
                }
            }
        }
        form.fields.push(field);
    }
    Some(form)
}

/// ✂️ Builds the standalone PDF bytes holding the picked pages of `snapshot`.
pub fn extract_pdf(snapshot: &PdfSnapshot, picks: &[usize]) -> Result<Vec<u8>, Fault> {
    extract_pdf_controlled(snapshot, picks, &mut deadline_control(OPERATION_DEADLINE))
}

/// ✂️ Like [`extract_pdf`], reporting [`Progress`] and stopping as soon as `control` returns false.
pub fn extract_pdf_controlled(snapshot: &PdfSnapshot, picks: &[usize], control: Control<'_>) -> Result<Vec<u8>, Fault> {
    let selection = picks.iter().map(|pick| (pick + 1).to_string()).collect::<Vec<_>>().join(",");
    let mut job = ExtractJob::new(std::sync::Arc::new(snapshot.clone()), &selection)?;
    loop {
        step(control, job.stage(), 0, picks.len())?;
        if let Some(bytes) = job.advance(1)? {
            return Ok(bytes);
        }
    }
}

pub fn download_effect(name: &str, bytes: &[u8]) -> Result<semio_plugin::Effect, Fault> {
    let mut progress = never_cancelled;
    let data = base64_standard_encode_controlled(bytes, &mut Base64Control { maximum_output_bytes: (MAX_SOURCE_BYTES as usize).div_ceil(3) * 4 * 4, progress: &mut progress }).map_err(|error| fault(format!("the extracted pdf is too large: {error}")))?;
    Ok(semio_plugin::Effect::DownloadMediaExport { filename: name.to_string(), mime_type: "application/pdf".into(), data, encoding: Some("base64".into()) })
}

/// 🏷️ The file name of the `number`th (0-based) extracted selection.
pub fn extract_file_name(number: usize, group: &str) -> String {
    format!("pages-{}-{}.pdf", number + 1, group.replace(['-', ','], "_"))
}

/// 🧾 The page-edit payload fields the retained authoring work reads.
pub struct Fields {
    pub page: usize,
    pub text: String,
    pub extra: String,
    pub width: f64,
    pub height: f64,
}

/// 🧾 Reads the retained work's payload; the one-based page number it carries becomes the page index among `slots`.
pub fn fields(payload: &str, slots: usize) -> Result<Fields, Fault> {
    let mut value: serde_json::Value = serde_json::from_str(payload).map_err(|error| fault(error.to_string()))?;
    let number = |key: &str| value.get(key).and_then(serde_json::Value::as_f64).unwrap_or(0.0);
    let page = match value.get("page").and_then(serde_json::Value::as_u64) {
        Some(page) => resolve_page(slots, page)?,
        None => 0,
    };
    let (width, height) = (number("width"), number("height"));
    let mut text = |key: &str| match value.get_mut(key) {
        Some(serde_json::Value::String(text)) => std::mem::take(text),
        _ => String::new(),
    };
    Ok(Fields { page, text: text("text"), extra: text("extra"), width, height })
}

/// ✂️ Extracts each `;`-separated page selection into its own PDF download.
pub fn extract_effects(snapshot: &PdfSnapshot, selections: &str) -> Result<Vec<semio_plugin::Effect>, Fault> {
    let groups: Vec<&str> = selections.split(';').map(str::trim).filter(|group| !group.is_empty()).collect();
    if groups.is_empty() {
        return Err(fault("extract needs a page selection"));
    }
    groups.iter().enumerate().map(|(number, group)| download_effect(&extract_file_name(number, group), &extract_pdf(snapshot, &parse_page_selection(group, snapshot.pages.len())?)?)).collect()
}

/// 📥 Asks the host for a PDF and re-dispatches `action` with its data URL and the one-based page number `page`.
pub fn pick_source_effect(action: &str, page: u64, selection: &str) -> semio_plugin::Effect {
    semio_plugin::Effect::RequestFileOpen {
        req: semio_plugin::RequestId(0x5044_4650),
        accept: "application/pdf,.pdf".into(),
        read_as: Some("dataUrl".into()),
        import_action: action.into(),
        args: Some(semio_framework_value::DslValue::from(json!({ "page": page, "extra": selection }))),
        multiple: false,
        max_file_bytes: Some(MAX_SOURCE_BYTES),
    }
}

/// 📚 Merges picked pages of the PDF in `payload` before page `page`.
pub fn merge_document(snapshot: &PdfSnapshot, page: usize, payload: &str, selection: &str) -> Result<Vec<PdfMutation>, Fault> {
    let source = decode_source(payload)?;
    let picks = if selection.is_empty() { (0..source.pages.len()).collect() } else { parse_page_selection(selection, source.pages.len())? };
    import_pages(snapshot, &source, &picks, ImportTarget::Insert(page), None)
}

/// 🪄 Replaces page `page` with a blank page, or with one page of the PDF in `payload`.
pub fn replace_page_with(snapshot: &PdfSnapshot, page: usize, payload: &str, selection: &str, width: f64, height: f64) -> Result<Vec<PdfMutation>, Fault> {
    let existing = page_of(snapshot, page)?;
    if payload.is_empty() {
        let (width, height) = (if width > 0.0 { width } else { existing.width() }, if height > 0.0 { height } else { existing.height() });
        return Ok(vec![PdfMutation::ReplacePage(ReplacePage { index: page, page: PdfPage::new(width, height) })]);
    }
    let source = decode_source(payload)?;
    let picks = if selection.is_empty() { vec![0] } else { parse_page_selection(selection, source.pages.len())? };
    import_pages(snapshot, &source, &picks, ImportTarget::Replace(page), None)
}
/// 🗝️ The document key-value families the generic entry form edits; see [`set_entry`].
pub const ENTRY_FAMILIES: [&str; 4] = ["catalog", "trailer", "info", "viewer"];

fn upsert_name(entries: &mut Vec<PdfDictEntry>, key: &str, value: &str) {
    entries.retain(|entry| entry.key != key);
    if !value.is_empty() {
        entries.push(PdfDictEntry::new(key, PdfObject::Name(value.to_string())));
    }
}

/// 🗝️ Sets (or, with an empty value, removes) one name-valued entry of a document dictionary family; with an empty `key` the `value` reads `key=value`.
pub fn set_entry(snapshot: &PdfSnapshot, family: &str, key: &str, value: &str) -> Result<Vec<PdfMutation>, Fault> {
    let (key, value) = if key.is_empty() {
        let (key, value) = value.split_once('=').ok_or_else(|| fault("an entry needs key=value"))?;
        (key.trim().to_string(), value.trim().to_string())
    } else {
        (key.to_string(), value.to_string())
    };
    if key.is_empty() {
        return Err(fault("an entry needs a key"));
    }
    free_entry_key(family, &key)?;
    Ok(vec![match family {
        "catalog" if value.is_empty() => PdfMutation::RemoveCatalogEntry(RemoveCatalogEntry { key }),
        "catalog" => PdfMutation::SetCatalogEntry(SetCatalogEntry { key, value: PdfObject::Name(value), index: None }),
        "trailer" if value.is_empty() => PdfMutation::RemoveTrailerEntry(RemoveTrailerEntry { key }),
        "trailer" => PdfMutation::SetTrailerEntry(SetTrailerEntry { key, value: PdfObject::Name(value), index: None }),
        "info" => {
            let mut info = snapshot.info.clone();
            upsert_name(&mut info.extra, &key, &value);
            PdfMutation::SetInfo(SetInfo { info })
        }
        "viewer" => {
            let mut preferences = snapshot.viewer_preferences.clone().unwrap_or_default();
            upsert_name(&mut preferences.extra, &key, &value);
            PdfMutation::SetViewerPreferences(SetViewerPreferences { preferences: (preferences != PdfViewerPreferences::default()).then_some(preferences) })
        }
        other => return Err(fault(format!("unknown entry family '{other}'"))),
    }])
}

/// 🗝️ The current entries of one family as `(key, editable name value or read-only summary, editable)`.
pub fn entry_rows(snapshot: &PdfSnapshot, family: &str) -> Vec<(String, String, bool)> {
    let entries: &[PdfDictEntry] = match family {
        "catalog" => &snapshot.catalog_extra,
        "trailer" => &snapshot.trailer,
        "info" => &snapshot.info.extra,
        "viewer" => snapshot.viewer_preferences.as_ref().map_or(&[], |preferences| &preferences.extra),
        _ => &[],
    };
    entries.iter().map(|entry| match &entry.value {
        PdfObject::Name(name) => (entry.key.clone(), name.clone(), true),
        other => (entry.key.clone(), format!("{other:?}").chars().take(60).collect(), false),
    }).collect()
}
//#endregion ✍️Authoring

//#region ✍️Work
use semio_plugin::__job::{OriginalTurnFailure, StepContext};
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep};
use semio_plugin::ArtifactApp;

pub const TOOLS: [&str; 3] = ["merge-document", "replace-page", "extract-pages"];
const UNITS: usize = 8;

/// 🧵 Retained work for merge, replace-from-PDF and extract: one bounded unit per scheduler step with progress, fuel yielding and cancellation between units.
enum Job {
    Import(ImportJob),
    Extract { groups: std::collections::VecDeque<(usize, String)>, current: Option<ExtractJob>, files: OutputBundle },
}

pub struct PageAuthoringWork<A: ArtifactApp> {
    tool: &'static str,
    payload: fn(&A::Command) -> Option<&str>,
    maximum_items: usize,
    job: Option<Job>,
}

impl<A: ArtifactApp> PageAuthoringWork<A> {
    /// 🧵 `payload` reads the page-edit payload out of the editor's command; `maximum_items` is the editor's declared retained extent.
    pub fn new(tool: &'static str, payload: fn(&A::Command) -> Option<&str>, maximum_items: usize) -> Self {
        Self { tool, payload, maximum_items, job: None }
    }
}

fn refused(message: &str) -> OriginalTurnFailure {
    Fault::from(message).into()
}

impl<A: ArtifactApp<Snapshot = PdfSnapshot, Mutation = PdfMutation>> ArtifactCommandWork<A> for PageAuthoringWork<A> {
    fn tool_id(&self) -> &'static str {
        self.tool
    }

    fn extent(&self, command: &A::Command, _snapshot: &PdfSnapshot, _interaction: &semio_plugin::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<A>>) -> Option<usize> {
        (self.payload)(command).map(|_| self.maximum_items)
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(size_of::<Self>())
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, A>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<A>, OriginalTurnFailure> {
        if cx.is_cancelled() {
            return Err(refused("pdf-authoring-cancelled"));
        }
        let Some(payload) = (self.payload)(input.command) else { return Err(refused("pdf-authoring-command-mismatch")) };
        if cx.fuel_remaining() < UNITS as u64 {
            return Ok(ArtifactCommandWorkStep::Pending { stage: "authoring-yield", preview: b"" });
        }
        cx.consume_fuel(UNITS as u64);
        let snapshot = input.snapshot;
        let outcome: Result<ArtifactCommandWorkStep<A>, semio_plugin::Fault> = (|| {
            if self.job.is_none() {
                let Fields { page, text, extra, width, height } = fields(payload, snapshot.pages.len() + usize::from(self.tool != "replace-page"))?;
                self.job = Some(match self.tool {
                    "extract-pages" => Job::Extract { groups: extra.split(';').map(str::trim).filter(|group| !group.is_empty()).map(str::to_string).enumerate().collect(), current: None, files: OutputBundle::default() },
                    "replace-page" if text.is_empty() => {
                        let mutations = replace_page_with(snapshot, page, "", "", width, height)?;
                        return Ok(ArtifactCommandWorkStep::Complete(semio_plugin::Emit { artifact_mutations: mutations, ..Default::default() }));
                    }
                    other => Job::Import(ImportJob::new(page, text, extra, other == "replace-page")),
                });
            }
            match self.job.as_mut().expect("authoring job") {
                Job::Import(job) => match job.advance(snapshot, UNITS, Some(&mut *cx))? {
                    Some(mutations) => Ok(ArtifactCommandWorkStep::Complete(semio_plugin::Emit { artifact_mutations: mutations, ..Default::default() })),
                    None => Ok(ArtifactCommandWorkStep::Progress { stage: job.stage(), preview: b"" }),
                },
                Job::Extract { groups, current, files } => {
                    if current.is_none() {
                        let Some((_, group)) = groups.front() else {
                            let Some(download) = std::mem::take(files).download("pages.zip")? else {
                                return Err(Fault::from("extract needs a page selection"));
                            };
                            return Ok(ArtifactCommandWorkStep::CompleteDownload { download, ephemeral: Default::default() });
                        };
                        let source = input.snapshot_owner.cloned().unwrap_or_else(|| std::sync::Arc::new(snapshot.clone()));
                        *current = Some(ExtractJob::new(source, group)?);
                    }
                    let job = current.as_mut().expect("extract job");
                    match job.advance(UNITS)? {
                        Some(bytes) => {
                            let (number, group) = groups.pop_front().expect("extract group");
                            files.push(OutputFile { name: extract_file_name(number, &group), mime_type: "application/pdf", bytes })?;
                            *current = None;
                            Ok(ArtifactCommandWorkStep::Progress { stage: "encode", preview: b"" })
                        }
                        None => Ok(ArtifactCommandWorkStep::Progress { stage: job.stage(), preview: b"" }),
                    }
                }
            }
        })();
        outcome.map_err(OriginalTurnFailure::from)
    }

}
//#endregion ✍️Work
