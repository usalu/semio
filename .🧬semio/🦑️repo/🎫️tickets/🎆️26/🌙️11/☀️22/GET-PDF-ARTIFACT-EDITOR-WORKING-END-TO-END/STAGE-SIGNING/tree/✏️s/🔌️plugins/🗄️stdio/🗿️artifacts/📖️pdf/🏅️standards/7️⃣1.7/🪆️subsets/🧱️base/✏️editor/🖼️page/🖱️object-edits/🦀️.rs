//! 🖱️ PDF page editor object edits: move, resize, insert and restyle of page objects, annotations and fonts.

use super::*;

#[path = "🔀️arrange/🦀️.rs"]
mod arrange;
pub use arrange::*;

#[path = "✍️text-edits/🦀️.rs"]
mod text_edits;
pub use text_edits::*;

//#region 🖱️ObjectEdits
pub fn payload_edit(action: &str, page: Option<u32>, object: String, text: String, extra: String, x: f64, y: f64, width: f64, height: f64, red: f64, green: f64, blue: f64) -> PdfPageEdit {
    PdfPageEdit { action: action.to_string(), payload: json!({ "page": page, "object": object, "text": text, "extra": extra, "x": x, "y": y, "width": width, "height": height, "red": red, "green": green, "blue": blue }).to_string() }
}

pub fn edit_object(snapshot: &PdfSnapshot, action: &str, object_id: &str, x: f64, y: f64, width: f64, height: f64, red: f64, green: f64, blue: f64, text: &str) -> Result<Vec<PdfMutation>, Fault> {
    if object_id.contains(',') { return edit_block(snapshot, action, object_id, x, y, [width, height], [red, green, blue], text); }
    let object = find_object(snapshot, object_id).ok_or_else(|| fault(format!("pdf object '{object_id}' is not on the page")))?;
    if !object_displayed(snapshot, object_id) {
        return Err(refuse(PdfFault::ContentPreserved, format!("PDF object {object_id} is preserved but not displayed")).with_param("page", (object.page + 1).to_string()));
    }
    if object.kind == ObjectKind::Annotation {
        use semio_s_artifact_stdio_pdf_mut_family_8::standards::v1_7::subsets::base::schema::mutations::RemoveAnnotation;
        let (at, mut annotation) = annotation_at(snapshot, object.page, object_id)?;
        let index = object.page;
        match action {
            "delete" => return Ok(std::iter::once(PdfMutation::RemoveAnnotation(RemoveAnnotation { index, at })).chain(retarget_removed_annotation(snapshot, index, at)).collect()),
            "move" => place_annotation(&mut annotation, [x, y, x + object.width, y + object.height]),
            "resize" if width > 0.0 && height > 0.0 => place_annotation(&mut annotation, [x, y, x + width, y + height]),
            "set-text" => annotation.contents = Some(text.to_string()),
            "set-fill" => annotation.color = vec![red, green, blue],
            _ => return Err(fault(format!("unsupported PDF annotation edit '{action}'"))),
        }
        return Ok(vec![PdfMutation::SetAnnotation(SetAnnotation { index, at, annotation })]);
    }
    if object.kind == ObjectKind::Shading && (action == "move" || action == "resize") {
        return edit_shading(snapshot, &object, action, x, y, width, height);
    }
    let page = snapshot.pages.get(object.page).ok_or_else(|| fault("pdf page is gone"))?;
    let mut content: Vec<PdfOp> = page.content.iter().cloned().collect();
    let mut changes = Vec::new();
    match action {
        "set-text" if object.kind == ObjectKind::Text && text.contains('\n') => return set_text_lines(snapshot, object_id, text, None, false),
        "set-text" if object.kind == ObjectKind::Text => {
            let font = font_for_edit(snapshot, &mut changes, &object.font, text)?;
            replace_shown_text(&mut content, &object, text, font)?;
        }
        "set-font-size" if object.kind == ObjectKind::Text => {
            if !height.is_finite() || height <= 0.0 || object.font.is_empty() { return Err(fault("a text run needs an active font and a positive finite size")); }
            if height == object.font_size { return Ok(Vec::new()); }
            let paint = content[object.end].clone();
            restyle_text(&mut content, &object, paint, object.font.clone(), height)?;
        }
        "delete" if object.kind == ObjectKind::Text => delete_text(&mut content, &object)?,
        "delete" => delete_paint(&mut content, &object),
        "move" => translate_object(&mut content, &object, x - object.x, y - object.y)?,
        "resize" => resize_object(&mut content, &object, x, y, width, height)?,
        "set-fill" if matches!(object.kind, ObjectKind::Text | ObjectKind::Vector) => set_fill(&mut content, &object, red, green, blue),
        "set-stroke" if object.kind == ObjectKind::Vector => set_stroke(&mut content, &object, red, green, blue, width),
        other => return Err(fault(format!("pdf object '{object_id}' does not support '{other}'"))),
    }
    changes.push(PdfMutation::SetPageContent(SetPageContent::over(snapshot, object.page, pdf_content(content))));
    Ok(changes)
}

pub fn insert_object(snapshot: &PdfSnapshot, action: &str, page_index: usize, x: f64, y: f64, width: f64, height: f64, red: f64, green: f64, blue: f64, text: &str) -> Result<Vec<PdfMutation>, Fault> {
    let page = page_of(snapshot, page_index)?;
    let mut content = isolated_page_content(page)?;
    content.push(PdfOp::Save);
    let mut extra = Vec::new();
    match action {
        "insert-text" => {
            let font_id = ensure_font(snapshot, &mut extra, text)?;
            let size = if height > 0.0 { height } else { 12.0 };
            let mut text = std::borrow::Cow::Borrowed(text);
            if width > 0.0 {
                let fonts = FontMeasurements::new(snapshot);
                let staged = extra.iter().find_map(|change| match change { PdfMutation::SetFont(change) if change.font.id == font_id => Some(&change.font), _ => None });
                let codec = staged.or_else(|| snapshot.font(&font_id)).and_then(|font| fonts.font_codec(font));
                text = std::borrow::Cow::Owned(wrap_text(&text, width, |line| line_advance(codec.as_ref(), size, [0.0; 2], 1.0, line)));
            }
            content.extend([
                PdfOp::BeginText,
                PdfOp::SetFont { name: font_id, size },
                PdfOp::SetFillRgb { r: red, g: green, b: blue },
                PdfOp::SetTextMatrix { matrix: [1.0, 0.0, 0.0, 1.0, x, y] },
            ]);
            if text.contains('\n') {
                content.push(PdfOp::SetLeading { leading: size * 1.2 });
            }
            for (index, line) in text.split('\n').enumerate() {
                if index > 0 {
                    content.push(PdfOp::NextLine);
                }
                content.push(PdfOp::ShowText { text: PdfTextString::text(line.strip_suffix('\r').unwrap_or(line)) });
            }
            content.push(PdfOp::EndText);
        }
        "insert-rectangle" => content.extend([PdfOp::SetFillRgb { r: red, g: green, b: blue }, PdfOp::Rectangle { x, y, width, height }, PdfOp::Fill]),
        "insert-ellipse" => {
            content.push(PdfOp::SetFillRgb { r: red, g: green, b: blue });
            content.extend(ellipse_path(x, y, width, height));
            content.push(PdfOp::Fill);
        }
        "insert-line" => content.extend([
            PdfOp::SetStrokeRgb { r: red, g: green, b: blue },
            PdfOp::SetLineWidth { width: 1.0 },
            PdfOp::MoveTo { x, y },
            PdfOp::LineTo { x: x + width, y: y + height },
            PdfOp::Stroke,
        ]),
        "insert-image" => {
            let id = format!("Im{}", snapshot.images.len() + 1);
            let image = PdfImage::rgb8(&id, 8, 8, vec![180; 8 * 8 * 3]);
            extra.push(PdfMutation::SetImage(SetImage { image, index: None }));
            content.extend([PdfOp::Transform { matrix: [width.max(1.0), 0.0, 0.0, height.max(1.0), x, y] }, PdfOp::PaintXObject { name: id }]);
        }
        other => return Err(fault(format!("unknown pdf page action '{other}'"))),
    }
    content.push(PdfOp::Restore);
    extra.push(PdfMutation::SetPageContent(SetPageContent::over(snapshot, page_index, pdf_content(content))));
    Ok(extra)
}

/// ⬭️ The ellipse inscribed in a rectangle as four cubic Bézier quarters.
pub fn ellipse_path(x: f64, y: f64, width: f64, height: f64) -> [PdfOp; 6] {
    const QUARTER: f64 = 0.552_284_749_830_793_4;
    let (rx, ry) = (width / 2.0, height / 2.0);
    let (cx, cy) = (x + rx, y + ry);
    let (kx, ky) = (rx * QUARTER, ry * QUARTER);
    [
        PdfOp::MoveTo { x: cx + rx, y: cy },
        PdfOp::CurveTo { x1: cx + rx, y1: cy + ky, x2: cx + kx, y2: cy + ry, x3: cx, y3: cy + ry },
        PdfOp::CurveTo { x1: cx - kx, y1: cy + ry, x2: cx - rx, y2: cy + ky, x3: cx - rx, y3: cy },
        PdfOp::CurveTo { x1: cx - rx, y1: cy - ky, x2: cx - kx, y2: cy - ry, x3: cx, y3: cy - ry },
        PdfOp::CurveTo { x1: cx + kx, y1: cy - ry, x2: cx + rx, y2: cy - ky, x3: cx + rx, y3: cy },
        PdfOp::ClosePath,
    ]
}

/// 📐️ Gives `annotation` the rectangle `rect` and carries its ink strokes, line, vertices, quadrilaterals and callout along, so the markup every reader regenerates or reads stays inside its box; see §12.5.6.
pub fn place_annotation(annotation: &mut PdfAnnotation, rect: [f64; 4]) {
    let [left, bottom, right, top] = annotation.rect;
    let (from_x, from_y) = (left.min(right), bottom.min(top));
    let (width, height) = ((right - left).abs(), (top - bottom).abs());
    let scale_x = if width > 0.0 { (rect[2] - rect[0]) / width } else { 1.0 };
    let scale_y = if height > 0.0 { (rect[3] - rect[1]) / height } else { 1.0 };
    let carry = |points: &mut [f64]| {
        for point in points.chunks_exact_mut(2) {
            point[0] = rect[0] + (point[0] - from_x) * scale_x;
            point[1] = rect[1] + (point[1] - from_y) * scale_y;
        }
    };
    match &mut annotation.kind {
        PdfAnnotationKind::Ink { paths } => paths.iter_mut().for_each(|path| carry(path)),
        PdfAnnotationKind::Line { points, .. } => carry(points),
        PdfAnnotationKind::Polygon { vertices, .. } | PdfAnnotationKind::PolyLine { vertices, .. } => carry(vertices),
        PdfAnnotationKind::Link { quad_points, .. }
        | PdfAnnotationKind::Highlight { quad_points }
        | PdfAnnotationKind::Underline { quad_points }
        | PdfAnnotationKind::Squiggly { quad_points }
        | PdfAnnotationKind::StrikeOut { quad_points }
        | PdfAnnotationKind::Redact { quad_points, .. } => carry(quad_points),
        PdfAnnotationKind::FreeText { callout: Some(callout), .. } => carry(callout),
        _ => {}
    }
    annotation.rect = rect;
}

pub fn edit_annotation(snapshot: &PdfSnapshot, page_index: usize, object_id: &str, text: &str, x: f64, y: f64, width: f64, height: f64) -> Result<Vec<PdfMutation>, Fault> {
    let (index, mut annotation) = annotation_at(snapshot, page_index, object_id)?;
    if ![x, y, width, height].iter().all(|value| value.is_finite()) || width <= 0.0 || height <= 0.0 {
        return Err(fault("an annotation needs a positive rectangle"));
    }
    annotation.contents = Some(text.to_string());
    place_annotation(&mut annotation, [x, y, x + width, y + height]);
    Ok(vec![PdfMutation::SetAnnotation(SetAnnotation { index: page_index, at: index, annotation })])
}

pub fn replace_image_samples(snapshot: &PdfSnapshot, object_id: &str, width: f64, height: f64, hex: &str) -> Result<Vec<PdfMutation>, Fault> {
    let object = find_object(snapshot, object_id).ok_or_else(|| fault(format!("pdf object '{object_id}' is not on the page")))?;
    if object.kind != ObjectKind::Image {
        return Err(fault(format!("pdf object '{object_id}' is not an image")));
    }
    let pixel_width = width.max(1.0).round() as u32;
    let pixel_height = height.max(1.0).round() as u32;
    let packed=hex.split(|character:char|character==','||character.is_whitespace()).filter(|part|!part.is_empty()).map(|part|part.parse::<u8>().map_err(|_|fault("image samples must be logical values from 0 to 255"))).collect::<Result<Vec<_>,_>>()?;
    let color_space = image_color_space(pixel_width, pixel_height, packed.len())?;
    if let Some(image) = snapshot.images.iter().find(|image| image.id == object.text) {
        let mut image = image.clone();
        image.width = pixel_width;
        image.height = pixel_height;
        image.body=PdfImageBody::Samples {packed:packed.clone()};
        image.bits_per_component = 8;
        image.color_space = Some(color_space);
        return Ok(vec![PdfMutation::SetImage(SetImage { image, index: None })]);
    }
    let page = snapshot.pages.get(object.page).ok_or_else(|| fault("pdf page is gone"))?;
    let mut content: Vec<PdfOp> = page.content.iter().cloned().collect();
    let Some(PdfOp::InlineImage { image }) = content.get_mut(object.end) else { return Err(fault(format!("pdf image '{object_id}' is not a stored image"))) };
    image.width = pixel_width;
    image.height = pixel_height;
    image.body=PdfImageBody::Samples {packed};
    image.bits_per_component = 8;
    image.color_space = Some(color_space);
    Ok(vec![PdfMutation::SetPageContent(SetPageContent::over(snapshot, object.page, pdf_content(content)))])
}

pub fn embed_font_file(snapshot: &PdfSnapshot, object_id: &str, payload: &str) -> Result<Vec<PdfMutation>, Fault> {
    use semio_s_artifact_stdio_pdf_fonts::standards::v1_7::subsets::base::modules::fonts::embedding::{embed_file, FontFileRefusal, MAXIMUM_FONT_FILE_BYTES};
    let encoded = payload.split_once("base64,").map_or(payload, |(_, data)| data).trim();
    let unusable = || refuse(PdfFault::FontFileUnusable, "the picked file is not an embeddable TrueType font");
    if encoded.len() > MAXIMUM_FONT_FILE_BYTES.div_ceil(3) * 4 { return Err(unusable()); }
    let bytes = semio_framework_io_base64::base64_standard_decode(encoded).map_err(|_| unusable())?;
    let id = (1..).map(|index| format!("F{index}")).find(|id| snapshot.font(id).is_none()).expect("available PDF font id");
    let embedded = embed_file(&id, &bytes).map_err(|refusal| match refusal {
        FontFileRefusal::Unusable => unusable(),
        FontFileRefusal::Forbidden => refuse(PdfFault::FontEmbeddingForbidden, "the font's permission forbids embedding it"),
    })?;
    let base_font = embedded.font.base_font().to_string();
    let mut changes = Vec::new();
    let mut working = snapshot.clone();
    if !snapshot.fonts.iter().any(|font| font.base_font() == base_font) {
        let number = snapshot.objects.iter().map(|object| object.id.num).max().unwrap_or(0).checked_add(1).ok_or_else(|| fault("PDF object numbers are exhausted"))?;
        let object = PdfIndirectObject { id: ObjRef { num: number, gen: 0 }, value: embedded.program };
        working.objects.push(object.clone());
        working.fonts.push(embedded.font.clone());
        changes.push(PdfMutation::InsertObject(InsertObject { id: object.id, value: object.value, index: None, admitted_stream_roles: None }));
        changes.push(PdfMutation::SetFont(SetFont { font: embedded.font, index: None }));
    }
    if !object_id.is_empty() { changes.extend(set_font_of_text(&working, object_id, &base_font)?); }
    Ok(changes)
}

/// 🔠️ Shows the text `object_id` names in the font called `base_font`.
pub fn set_font_of_text(snapshot: &PdfSnapshot, object_id: &str, base_font: &str) -> Result<Vec<PdfMutation>, Fault> {
    if base_font.is_empty() {
        return Err(fault("a text run needs a font name"));
    }
    if object_id.contains(',') { return font_block(snapshot, object_id, base_font); }
    let object = find_object(snapshot, object_id).ok_or_else(|| fault(format!("pdf object '{object_id}' is not on the page")))?;
    if object.kind != ObjectKind::Text {
        return Err(fault(format!("pdf object '{object_id}' is not text")));
    }
    let font = font_for_base(snapshot, base_font)?;
    if font.id == object.font { return Ok(Vec::new()); }
    let mut fonts = FontMeasurements::new(snapshot);
    let target = fonts.font_codec(&font).ok_or_else(|| fault("the selected PDF font is unavailable"))?;
    let page = snapshot.pages.get(object.page).ok_or_else(|| fault("pdf page is gone"))?;
    let mut content: Vec<PdfOp> = page.content.iter().cloned().collect();
    let paint = target.rebind_show(&content[object.end], fonts.codec(&object.font))
        .ok_or_else(|| fault("the selected PDF font cannot preserve the shown text"))?;
    restyle_text(&mut content, &object, paint, font.id.clone(), object.font_size)?;
    let mut mutations = Vec::new();
    if let std::borrow::Cow::Owned(font) = font {
        mutations.push(PdfMutation::SetFont(SetFont { font, index: None }));
    }
    mutations.push(PdfMutation::SetPageContent(SetPageContent::over(snapshot, object.page, pdf_content(content))));
    Ok(mutations)
}

fn font_for_base<'a>(snapshot: &'a PdfSnapshot, name: &str) -> Result<std::borrow::Cow<'a, PdfFont>, Fault> {
    use semio_s_artifact_stdio_pdf_fonts::standards::v1_7::subsets::base::modules::fonts::standard_font;
    if let Some(font) = snapshot.fonts.iter().find(|font| font.base_font() == name) {
        return Ok(std::borrow::Cow::Borrowed(font));
    }
    standard_font(name).filter(|font| font.name == name).ok_or_else(|| fault("the PDF font is not admitted"))?;
    Ok(std::borrow::Cow::Owned(new_standard_font(snapshot, name)))
}

/// 📃️ The page whose paper `id` names.
pub fn paper_page_index(snapshot: &PdfSnapshot, id: &str) -> Option<usize> {
    id.strip_prefix('p')?.strip_suffix(":paper")?.parse::<usize>().ok()
        .filter(|page| *page < snapshot.pages.len())
}

//#endregion 🖱️ObjectEdits
