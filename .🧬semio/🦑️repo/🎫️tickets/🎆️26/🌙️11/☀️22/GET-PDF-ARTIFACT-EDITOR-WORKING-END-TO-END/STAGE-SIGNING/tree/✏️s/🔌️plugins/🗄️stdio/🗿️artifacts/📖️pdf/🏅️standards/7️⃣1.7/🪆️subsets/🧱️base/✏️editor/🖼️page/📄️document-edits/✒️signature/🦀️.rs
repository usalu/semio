//! ✒️ Visual signatures: a drawn one is a single ink annotation that collects its strokes, a typed one a free text annotation in an italic face. Both are ordinary annotations that any reader shows and this editor moves and resizes; neither is a digital signature.
//! [PDF 32000-1 §12.5.6 Annotation types](https://opensource.adobe.com/dc-acrobat-sdk-docs/pdfstandards/PDF32000_2008.pdf)

use super::*;

/// 🏷️ What the `/NM` name of a signature annotation starts with.
pub const SIGNATURE_NAME: &str = "Signature";
/// 📏️ How far from a drawn signature, in default user space units, a further stroke still belongs to it.
const STROKE_REACH: f64 = 36.0;
/// 🖋️ The standard 14 face a typed signature is set in.
const SIGNATURE_FACE: &str = "Times-Italic";

fn signature_name(annotations: &[PdfAnnotation]) -> String {
    (1..).map(|index| format!("{SIGNATURE_NAME}{index}")).find(|name| annotations.iter().all(|annotation| annotation.name.as_deref() != Some(name.as_str()))).expect("free signature name")
}

fn is_signature(annotation: &PdfAnnotation) -> bool {
    annotation.name.as_deref().is_some_and(|name| name.starts_with(SIGNATURE_NAME))
}

fn reaches(held: [f64; 4], added: [f64; 4]) -> bool {
    added[0] <= held[2] + STROKE_REACH && added[2] >= held[0] - STROKE_REACH && added[1] <= held[3] + STROKE_REACH && added[3] >= held[1] - STROKE_REACH
}

/// ✒️ Adds the strokes of `extra` (`x,y,…;x,y,…`) to the signature of the same pen next to them on `page`, else starts a new one.
pub fn drawn_signature(snapshot: &PdfSnapshot, page: usize, extra: &str, width: f64, color: [f64; 3]) -> Result<Vec<PdfMutation>, Fault> {
    let mut changes = create_annotation(snapshot, page, "ink", "", extra, 0.0, 0.0, width, 0.0, color)?;
    let Some(PdfMutation::InsertAnnotation(insert)) = changes.last_mut() else { return Ok(changes) };
    let annotations = &snapshot.pages[page].annotations;
    let fresh = insert.annotation.clone();
    let held = annotations.iter().enumerate().rev().find(|(_, held)| {
        is_signature(held) && matches!(held.kind, PdfAnnotationKind::Ink { .. }) && held.color == fresh.color && held.border == fresh.border && reaches(held.rect, fresh.rect)
    });
    let Some((at, held)) = held else {
        insert.annotation.name = Some(signature_name(annotations));
        return Ok(changes);
    };
    let Some(PdfAppearanceEntry::Single { form }) = held.appearance.as_ref().map(|appearance| &appearance.normal) else {
        insert.annotation.name = Some(signature_name(annotations));
        return Ok(changes);
    };
    let mut joined = held.clone();
    if let (PdfAnnotationKind::Ink { paths }, PdfAnnotationKind::Ink { paths: added }) = (&mut joined.kind, &fresh.kind) {
        paths.extend(added.iter().cloned());
    }
    let [left, bottom, right, top] = held.rect;
    joined.rect = [left.min(fresh.rect[0]), bottom.min(fresh.rect[1]), right.max(fresh.rect[2]), top.max(fresh.rect[3])];
    let form = markup_form(form, &joined).ok_or_else(|| fault("a signature needs its strokes"))?;
    Ok(vec![PdfMutation::SetForm(SetForm { form, index: None }), PdfMutation::SetAnnotation(SetAnnotation { index: page, at, annotation: joined })])
}

fn signature_face(snapshot: &PdfSnapshot, changes: &mut Vec<PdfMutation>, text: &str) -> Result<(String, PdfSnapshot), Fault> {
    let held = snapshot.fonts.iter().find(|font| **font == PdfFont::standard(font.id.clone(), SIGNATURE_FACE));
    let face = held.cloned().unwrap_or_else(|| PdfFont::standard(fresh_font(snapshot, changes), SIGNATURE_FACE));
    if !FontMeasurements::new(snapshot).font_codec(&face).as_ref().is_some_and(|codec| codec.shows_text(text)) {
        return font_for(snapshot, changes, text);
    }
    let mut staged = snapshot.clone();
    if held.is_none() {
        staged.fonts.push(face.clone());
        changes.push(PdfMutation::SetFont(SetFont { font: face.clone(), index: None }));
    }
    Ok((face.id, staged))
}

/// 📏️ The largest size at which `letters` stay on one line of a box of `width` by `height`.
fn signature_size(width: f64, height: f64, letters: usize) -> f64 {
    (height / 1.4).min((width - 4.0) / (letters.max(1) as f64 * 0.5) * 0.999).max(4.0)
}

fn signature_appearance(font: &str, annotation: &PdfAnnotation, [red, green, blue]: [f64; 3]) -> String {
    let letters = annotation.contents.as_deref().map_or(0, |text| text.chars().count());
    let size = signature_size((annotation.rect[2] - annotation.rect[0]).abs(), (annotation.rect[3] - annotation.rect[1]).abs(), letters);
    format!("/{font} {size:.3} Tf {red} {green} {blue} rg")
}

/// ⌨️ A typed signature: `text` on one line in an italic face, sized to its box; `x`/`y` are its lower left corner, both negative to centre it.
#[allow(clippy::too_many_arguments)]
pub fn typed_signature(snapshot: &PdfSnapshot, page: usize, text: &str, x: f64, y: f64, width: f64, height: f64, color: [f64; 3]) -> Result<Vec<PdfMutation>, Fault> {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.is_empty() {
        return Err(fault("a typed signature needs a name"));
    }
    let height = if height > 0.0 { height } else { 32.0 };
    let width = if width > 0.0 { width } else { (text.chars().count() as f64 * height / 1.4 * 0.5 + 8.0).clamp(60.0, 320.0) };
    let tint = if color.iter().all(|channel| *channel >= 0.0) { color } else { [0.0; 3] };
    let mut changes = Vec::new();
    let (font, staged) = signature_face(snapshot, &mut changes, &text)?;
    let (x, y) = placed_or_centred(snapshot, page, x, y, width, height);
    let mut created = create_text_annotation(&staged, page, "freeText", &text, "", x, y, width, height, tint, &font)?;
    let Some(PdfMutation::InsertAnnotation(insert)) = created.last_mut() else { return Err(fault("a typed signature needs a page")) };
    insert.annotation.name = Some(signature_name(&snapshot.pages[page].annotations));
    let appearance = signature_appearance(&font, &insert.annotation, tint);
    if let PdfAnnotationKind::FreeText { default_appearance, .. } = &mut insert.annotation.kind {
        default_appearance.clone_from(&appearance);
    }
    let Some(PdfAppearanceEntry::Single { form }) = insert.annotation.appearance.as_ref().map(|held| &held.normal) else { return Ok(Vec::new()) };
    let form = text_appearance(&staged, form, &insert.annotation, &appearance).ok_or_else(|| fault("a typed signature needs a font"))?;
    for change in &mut created {
        if let PdfMutation::SetForm(set) = change {
            set.form.clone_from(&form);
        }
    }
    changes.extend(created);
    Ok(changes)
}

/// 🔁️ Sizes a typed signature whose text or box `changes` edits to its new box; any other annotation stays as it is.
pub(super) fn refitted_signature(snapshot: &PdfSnapshot, changes: &mut [PdfMutation], fonts: &mut Vec<PdfMutation>, mut annotation: PdfAnnotation, staged: PdfSnapshot) -> Result<(PdfAnnotation, PdfSnapshot), Fault> {
    if !is_signature(&annotation) || !matches!(annotation.kind, PdfAnnotationKind::FreeText { .. }) {
        return Ok((annotation, staged));
    }
    fonts.clear();
    let (font, staged) = signature_face(snapshot, fonts, annotation.contents.as_deref().unwrap_or(""))?;
    let PdfAnnotationKind::FreeText { default_appearance, .. } = &annotation.kind else { return Ok((annotation, staged)) };
    let mut words = default_appearance.split_whitespace().rev().skip(1);
    let [blue, green, red] = [0; 3].map(|_| words.next().and_then(|word| word.parse().ok()).unwrap_or(0.0));
    let appearance = signature_appearance(&font, &annotation, [red, green, blue]);
    if let PdfAnnotationKind::FreeText { default_appearance, .. } = &mut annotation.kind {
        *default_appearance = appearance;
    }
    for change in changes {
        if let PdfMutation::SetAnnotation(set) = change {
            set.annotation.clone_from(&annotation);
        }
    }
    Ok((annotation, staged))
}
