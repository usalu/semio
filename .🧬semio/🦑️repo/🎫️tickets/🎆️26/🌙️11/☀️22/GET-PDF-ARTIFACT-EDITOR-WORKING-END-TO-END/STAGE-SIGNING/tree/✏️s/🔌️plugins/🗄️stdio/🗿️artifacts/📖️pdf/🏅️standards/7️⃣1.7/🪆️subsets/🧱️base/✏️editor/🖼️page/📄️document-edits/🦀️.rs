//! 📄️ PDF page editor document edits: outline, page boxes, metadata, viewer preferences, encryption, forms and font programs.

use super::*;

//#region 📄️DocumentEdits
pub fn set_font_program(snapshot: &PdfSnapshot, id: &str, kind: &str, artifact_id: &str) -> Result<Vec<PdfMutation>, Fault> {
    let mut font = snapshot.fonts.iter().find(|font| font.id == id).cloned().ok_or_else(|| fault(format!("pdf font '{id}' is gone")))?;
    let reference=semio_framework_artifact_reference::ArtifactRef {artifact_id:artifact_id.into(),dialect:semio_framework_artifact_reference::ArtifactDialect {artifact_kind:"s.stdio.binary".into(),standard:"raw".into(),subset:"*".into()}};
    let program = font_program(kind, reference)?;
    let descriptor = snapshot.fonts.iter().find_map(|source| match &source.kind {
        PdfFontKind::Type1 { descriptor, program: Some(linked), .. } | PdfFontKind::TrueType { descriptor, program: Some(linked), .. } if linked == &program => descriptor.as_ref(),
        PdfFontKind::Type0 { descendant, .. } if descendant.program.as_ref() == Some(&program) => Some(&descendant.descriptor),
        _ => None,
    });
    font.kind = place_font_program(font.kind, program)?;
    if let PdfFontKind::Type1 { descriptor: target, base_font, .. } | PdfFontKind::TrueType { descriptor: target, base_font, .. } = &mut font.kind {
        target.get_or_insert_with(|| PdfFontDescriptor { font_name: base_font.clone(), ..descriptor.cloned().unwrap_or_default() });
    }
    Ok(vec![PdfMutation::SetFont(SetFont { font, index: None })])
}

fn font_program(kind:&str,reference:semio_framework_artifact_reference::ArtifactRef)->Result<PdfFontProgram,Fault>{Ok(match kind {"type1"=>PdfFontProgram::Type1 {reference},"truetype"=>PdfFontProgram::TrueType {reference},"cff"=>PdfFontProgram::Cff {reference},"cidcff"=>PdfFontProgram::CidCff {reference},"opentype"=>PdfFontProgram::OpenType {reference},other=>return Err(fault(format!("unknown font program '{other}'")))})}

fn place_font_program(kind: PdfFontKind, program: PdfFontProgram) -> Result<PdfFontKind, Fault> {
    let type1 = matches!(program, PdfFontProgram::Type1 { .. } | PdfFontProgram::Cff { .. });
    let outlined = matches!(program, PdfFontProgram::TrueType { .. } | PdfFontProgram::OpenType { .. });
    let cid = matches!(program, PdfFontProgram::CidCff { .. }) || outlined;
    match kind {
        PdfFontKind::Type1 { base_font, encoding, first_char, widths, descriptor, .. } if type1 => Ok(PdfFontKind::Type1 { base_font, encoding, first_char, widths, descriptor, program: Some(program) }),
        PdfFontKind::Type1 { base_font, encoding, first_char, widths, descriptor, .. } if outlined => Ok(PdfFontKind::TrueType { base_font, encoding, first_char, widths, descriptor, program: Some(program) }),
        PdfFontKind::TrueType { base_font, encoding, first_char, widths, descriptor, .. } if outlined => Ok(PdfFontKind::TrueType { base_font, encoding, first_char, widths, descriptor, program: Some(program) }),
        PdfFontKind::Type0 { base_font, cmap, mut descendant } if cid => {
            descendant.program = Some(program);
            Ok(PdfFontKind::Type0 { base_font, cmap, descendant })
        }
        _ => Err(fault("that font program does not fit this font")),
    }
}

pub fn set_image_mask(snapshot: &PdfSnapshot, address: &str, kind: &str, value: &str) -> Result<Vec<PdfMutation>, Fault> {
    let mut image = image_by_address(snapshot, address)?;
    match kind {
        "" => {
            image.mask = None;
            image.soft_mask = None;
        }
        "stencil" if !value.is_empty() => image.mask = Some(PdfImageMask::Stencil { image: value.to_string() }),
        "soft" if !value.is_empty() => image.soft_mask = Some(value.to_string()),
        "colorKey" => {
            let ranges = value.split(',').map(|item| item.trim().parse::<u32>().map_err(|_| fault("a color key is comma-separated integers"))).collect::<Result<Vec<_>, _>>()?;
            if ranges.is_empty() {
                return Err(fault("a color key needs ranges"));
            }
            image.mask = Some(PdfImageMask::ColorKey { ranges });
        }
        "stencil" | "soft" => return Err(fault("a mask needs an image id")),
        other => return Err(fault(format!("unknown image mask '{other}'"))),
    }
    Ok(vec![PdfMutation::SetImage(SetImage { image, index: None })])
}

fn image_by_address(snapshot: &PdfSnapshot, address: &str) -> Result<PdfImage, Fault> {
    if let Some(image) = snapshot.images.iter().find(|image| image.id == address) {
        return Ok(image.clone());
    }
    let object = find_object(snapshot, address).ok_or_else(|| fault(format!("pdf image '{address}' is gone")))?;
    if object.kind != ObjectKind::Image {
        return Err(fault(format!("pdf object '{address}' is not an image")));
    }
    snapshot.images.iter().find(|image| image.id == object.text).cloned().ok_or_else(|| fault(format!("pdf image '{}' is not a stored image", object.text)))
}

pub fn set_form_content(snapshot: &PdfSnapshot, id: &str, text: &str, x: f64, y: f64, width: f64, height: f64) -> Result<Vec<PdfMutation>, Fault> {
    if id.is_empty() {
        return Err(fault("a form needs an id"));
    }
    let mut changes = Vec::new();
    let content = if text.is_empty() {
        vec![PdfOp::Rectangle { x, y, width: width.max(1.0), height: height.max(1.0) }, PdfOp::Fill]
    } else {
        let font = ensure_font(snapshot, &mut changes, text)?;
        vec![PdfOp::BeginText, PdfOp::SetFont { name: font, size: height.max(1.0) }, PdfOp::SetTextMatrix { matrix: [1.0, 0.0, 0.0, 1.0, x, y] }, PdfOp::ShowText { text: PdfTextString::text(text) }, PdfOp::EndText]
    };
    let form = match snapshot.forms.iter().find(|form| form.id == id) {
        Some(form) => {
            let mut form = form.clone();
            form.content = content;
            form
        }
        None => PdfFormXObject::new(id, [x, y, x + width.max(1.0), y + height.max(1.0)], content),
    };
    changes.push(PdfMutation::SetForm(SetForm { form, index: None }));
    Ok(changes)
}

/// 📝️ Fills a form field and shows its value with a font that has the glyphs, embedding one where the field's own font lacks them.
pub fn fill_field(snapshot: &PdfSnapshot, name: &str, value: &str, target: PdfFormFillTarget) -> Result<Vec<PdfMutation>, Fault> {
    let mut filled = fill_form_field(snapshot, name, value, target)?;
    let mut changes = Vec::new();
    let mut fonts = FontMeasurements::new(snapshot);
    for form in filled.iter_mut().filter_map(|change| match change { PdfMutation::SetForm(change) => Some(&mut change.form), _ => None }) {
        let mut content = std::mem::take(&mut form.content);
        let mut selected = None;
        for index in 0..content.len() {
            match &content[index] {
                PdfOp::SetFont { name, .. } => selected = Some((index, name.clone())),
                PdfOp::ShowText { text: PdfTextString::Text { text } } if !text.contains('\n') => {
                    let Some((at, font)) = &selected else { continue };
                    if fonts.codec(font).is_some_and(|codec| codec.shows_text(text)) { continue; }
                    let shown = ensure_font(snapshot, &mut changes, text)?;
                    if let PdfOp::SetFont { name, .. } = &mut content[*at] { *name = shown; }
                }
                _ => {}
            }
        }
        form.content = content;
    }
    changes.extend(filled);
    Ok(changes)
}

pub fn set_page_extra(snapshot: &PdfSnapshot, page: usize, kind: &str, text: &str, extra: &str, x: f64, y: f64) -> Result<Vec<PdfMutation>, Fault> {
    if let Some(kind) = kind.strip_prefix("box.") {
        return set_page_boundary(snapshot, page, kind, text);
    }
    require_page(snapshot, page)?;
    let mut next = snapshot.pages[page].clone();
    let target = &mut next;
    match kind {
        "thumbnail" => target.thumbnail = none_if_empty(text),
        "metadata" => target.metadata = none_if_empty(text),
        "structParents" => target.struct_parents = (x >= 0.0).then_some(x.round() as u32),
        "group" if text == "clear" => target.group = None,
        "group" => {
            let color_space = match text {
                "" => None,
                "deviceGray" => Some(PdfColorSpace::DeviceGray),
                "deviceRgb" => Some(PdfColorSpace::DeviceRgb),
                "deviceCmyk" => Some(PdfColorSpace::DeviceCmyk),
                other => return Err(fault(format!("unknown group color space '{other}'"))),
            };
            target.group = Some(PdfTransparencyGroup { color_space, isolated: x >= 0.5, knockout: y >= 0.5 });
        }
        "action" | "entry" => {
            if extra.is_empty() {
                return Err(fault("a page entry needs a key"));
            }
            let entries = if kind == "action" { &mut target.additional_actions } else { &mut target.extra };
            if text.is_empty() {
                entries.retain(|item| item.key != extra);
            } else if let Some(existing) = entries.iter_mut().find(|item| item.key == extra) {
                *existing = PdfDictEntry::new(extra, PdfObject::Name(text.to_string()));
            } else {
                entries.push(PdfDictEntry::new(extra, PdfObject::Name(text.to_string())));
            }
        }
        other => return Err(fault(format!("unknown page extra '{other}'"))),
    }
    Ok(vec![PdfMutation::SetPageAttributes(SetPageAttributes { index: page, attributes: PdfPageAttributes::of(&next) })])
}
//#endregion 📄️DocumentEdits

//#region 🆕️Creation
#[path = "✒️signature/🦀️.rs"]
mod signature;
pub use self::signature::*;

/// 🔤️ A font that shows `text`, and the snapshot as it will be once the changes choosing it are applied.
fn font_for(snapshot: &PdfSnapshot, changes: &mut Vec<PdfMutation>, text: &str) -> Result<(String, PdfSnapshot), Fault> {
    let shown: String = text.chars().filter(|character| !character.is_control()).collect();
    let font = ensure_font(snapshot, changes, &shown)?;
    let mut staged = snapshot.clone();
    for change in changes.iter() {
        if let PdfMutation::SetFont(SetFont { font, .. }) = change {
            match staged.fonts.iter_mut().find(|known| known.id == font.id) {
                Some(known) => *known = font.clone(),
                None => staged.fonts.push(font.clone()),
            }
        }
    }
    Ok((font, staged))
}

/// 📐️ `x`/`y` as given, or the lower left corner that centres a box on the page when both are negative.
fn placed_or_centred(snapshot: &PdfSnapshot, page: usize, x: f64, y: f64, width: f64, height: f64) -> (f64, f64) {
    let Some(page) = snapshot.pages.get(page).filter(|_| x < 0.0 && y < 0.0) else { return (x, y) };
    let [x0, y0, x1, y1] = page.crop_box.unwrap_or(page.media_box);
    (x0.min(x1) + ((x1 - x0).abs() - width) / 2.0, y0.min(y1) + ((y1 - y0).abs() - height) / 2.0)
}

/// 🆕️ [`create_form_field`] with a name, options and place filled in where none were given.
#[allow(clippy::too_many_arguments)]
pub fn create_field(snapshot: &PdfSnapshot, page: usize, kind: &str, name: &str, extra: &str, x: f64, y: f64, width: f64, height: f64) -> Result<Vec<PdfMutation>, Fault> {
    let kinds = FIELD_KINDS.iter().find(|(known, ..)| *known == kind).ok_or_else(|| fault(format!("unknown form field kind '{kind}'")))?;
    let fields = snapshot.acro_form.as_ref().map(|form| form.fields.as_slice()).unwrap_or_default();
    let name = match name.trim() {
        "" if kind == "radio" => "Radio1".to_string(),
        "" => (1..).map(|number| format!("Field{number}")).find(|name| fields.iter().all(|field| &field.name != name)).expect("an endless sequence of names"),
        name => name.to_string(),
    };
    let extra = if extra.trim().is_empty() && matches!(kind, "list" | "combo") { "Option 1,Option 2,Option 3" } else { extra };
    let mut changes = Vec::new();
    let (font, staged) = font_for(snapshot, &mut changes, &format!("{name}{extra}"))?;
    let (x, y) = placed_or_centred(snapshot, page, x, y, if width > 0.0 { width } else { kinds.1 }, if height > 0.0 { height } else { kinds.2 });
    changes.extend(create_form_field(&staged, page, &name, kind, extra, x, y, width, height, &font)?);
    Ok(changes)
}

/// ⬛️ The quads and bounding box around the text objects `ids` names, in reading order of the selection.
fn text_quads(snapshot: &PdfSnapshot, page: usize, ids: &str) -> Result<(String, [f64; 4]), Fault> {
    let mut quads = Vec::new();
    let mut bounds = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    for id in ids.split(',').map(str::trim).filter(|id| !id.is_empty()) {
        let object = find_object(snapshot, id).filter(|object| object.page == page && object.kind == ObjectKind::Text).ok_or_else(|| fault(format!("pdf object '{id}' is not a text on this page")))?;
        let [lower_left, lower_right, upper_right, upper_left] = object.quad;
        let below = |low: (f64, f64), high: (f64, f64)| (low.0 - 0.2 * (high.0 - low.0), low.1 - 0.2 * (high.1 - low.1));
        let above = |low: (f64, f64), high: (f64, f64)| (high.0 - 0.2 * (high.0 - low.0), high.1 - 0.2 * (high.1 - low.1));
        for (x, y) in [above(lower_left, upper_left), above(lower_right, upper_right), below(lower_left, upper_left), below(lower_right, upper_right)] {
            quads.extend([x, y]);
            bounds = [bounds[0].min(x), bounds[1].min(y), bounds[2].max(x), bounds[3].max(y)];
        }
    }
    if quads.is_empty() {
        return Err(fault("select the text to mark"));
    }
    Ok((quads.iter().map(f64::to_string).collect::<Vec<_>>().join(","), bounds))
}

/// 🖍️ Every `create-annotation` kind: markup around selected text, comments placed by a click or centred, replies, and the rest of [`create_annotation`].
#[allow(clippy::too_many_arguments)]
pub fn add_annotation(snapshot: &PdfSnapshot, page: usize, kind: &str, text: &str, extra: &str, x: f64, y: f64, width: f64, height: f64, color: [f64; 3]) -> Result<Vec<PdfMutation>, Fault> {
    match kind {
        "highlight" | "underline" | "strikeOut" | "squiggly" if extra.contains(':') => {
            let (quads, [left, bottom, right, top]) = text_quads(snapshot, page, extra)?;
            create_annotation(snapshot, page, kind, text, &quads, left, bottom, right - left, top - bottom, color)
        }
        "signature" if extra.is_empty() => typed_signature(snapshot, page, text, x, y, width, height, color),
        "signature" => drawn_signature(snapshot, page, extra, width, color),
        "freeText" | "stamp" => {
            let text = if text.is_empty() && kind == "freeText" { "Text" } else { text };
            let mut changes = Vec::new();
            let (font, staged) = font_for(snapshot, &mut changes, &format!("{text}{extra}{}", extra.to_uppercase()))?;
            let (x, y) = placed_or_centred(snapshot, page, x, y, if width > 0.0 { width } else { 120.0 }, if height > 0.0 { height } else { 28.0 });
            changes.extend(create_text_annotation(&staged, page, kind, text, extra, x, y, width, height, color, &font)?);
            Ok(changes)
        }
        "reply" => {
            let (at, _) = annotation_at(snapshot, page, extra)?;
            reply_to_annotation(snapshot, page, at, text)
        }
        "note" => {
            let (x, y) = placed_or_centred(snapshot, page, x, y, 20.0, 20.0);
            create_annotation(snapshot, page, kind, text, extra, x, y, width, height, color)
        }
        _ => create_annotation(snapshot, page, kind, text, extra, x, y, width, height, color),
    }
}

/// 🖋️ Redraws a free text box or stamp whose text or rectangle `changes` edits, so other readers show what the annotation now says.
pub fn with_redrawn_text(snapshot: &PdfSnapshot, mut changes: Vec<PdfMutation>) -> Result<Vec<PdfMutation>, Fault> {
    let edited = changes.iter().find_map(|change| match change { PdfMutation::SetAnnotation(set) => Some(set.annotation.clone()), _ => None });
    let Some(annotation) = edited.filter(|annotation| matches!(annotation.kind, PdfAnnotationKind::FreeText { .. } | PdfAnnotationKind::Stamp { .. })) else { return Ok(changes) };
    if !matches!(annotation.appearance.as_ref().map(|appearance| &appearance.normal), Some(PdfAppearanceEntry::Single { .. })) {
        return Ok(changes);
    }
    let mut fonts = Vec::new();
    let (font, staged) = font_for(snapshot, &mut fonts, annotation.contents.as_deref().unwrap_or(""))?;
    let (annotation, staged) = refitted_signature(snapshot, &mut changes, &mut fonts, annotation, staged)?;
    let appearance = match &annotation.kind {
        PdfAnnotationKind::FreeText { default_appearance, .. } => default_appearance.clone(),
        _ => format!("/{font} 16 Tf {} {} {} rg", annotation.color.first().unwrap_or(&0.8), annotation.color.get(1).unwrap_or(&0.1), annotation.color.get(2).unwrap_or(&0.1)),
    };
    let Some(PdfAppearanceEntry::Single { form }) = annotation.appearance.as_ref().map(|appearance| &appearance.normal) else { return Ok(changes) };
    if let Some(form) = text_appearance(&staged, form, &annotation, &appearance) {
        changes.extend(fonts);
        changes.push(PdfMutation::SetForm(SetForm { form, index: None }));
    }
    Ok(changes)
}
//#endregion 🆕️Creation

//#region 🪪️InfoMetadata
/// 🪪️ The XMP property of each info field that both carry, with the shape of its value. [XMP and the information dictionary](https://pdfa.org/resource/xmp/)
const XMP_PROPERTIES: [(&str, &str, &str); 8] = [("title", "dc:title", "Alt"), ("author", "dc:creator", "Seq"), ("subject", "dc:description", "Alt"), ("keywords", "pdf:Keywords", ""), ("creator", "xmp:CreatorTool", ""), ("producer", "pdf:Producer", ""), ("creationDate", "xmp:CreateDate", ""), ("modificationDate", "xmp:ModifyDate", "")];
const XMP_NAMESPACES: &str = "xmlns:dc=\"http://purl.org/dc/elements/1.1/\" xmlns:pdf=\"http://ns.adobe.com/pdf/1.3/\" xmlns:xmp=\"http://ns.adobe.com/xap/1.0/\"";

fn info_value(info: &PdfInfo, field: &str) -> Option<String> {
    match field {
        "title" => info.title.clone(),
        "author" => info.author.clone(),
        "subject" => info.subject.clone(),
        "keywords" => info.keywords.clone(),
        "creator" => info.creator.clone(),
        "producer" => info.producer.clone(),
        "creationDate" => info.creation_date.as_ref().map(xmp_date),
        _ => info.modification_date.as_ref().map(xmp_date),
    }
}

fn set_info_value(info: &mut PdfInfo, field: &str, value: Option<String>) {
    match field {
        "title" => info.title = value,
        "author" => info.author = value,
        "subject" => info.subject = value,
        "keywords" => info.keywords = value,
        "creator" => info.creator = value,
        "producer" => info.producer = value,
        "creationDate" => info.creation_date = value.as_deref().and_then(info_date),
        _ => info.modification_date = value.as_deref().and_then(info_date),
    }
}

fn xmp_date(date: &PdfDate) -> String {
    let zone = match date.offset_minutes {
        None => String::new(),
        Some(0) => "Z".to_string(),
        Some(offset) => format!("{}{:02}:{:02}", if offset < 0 { '-' } else { '+' }, offset.abs() / 60, offset.abs() % 60),
    };
    format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}{zone}", date.year, date.month, date.day, date.hour, date.minute, date.second)
}

fn info_date(value: &str) -> Option<PdfDate> {
    let (day, time) = value.split_once('T').unwrap_or((value, ""));
    let zone = time.find(['Z', '+', '-']).map_or("", |at| &time[at..]);
    let digits = |text: &str| text.chars().filter(char::is_ascii_digit).collect::<String>();
    let zone = match zone.chars().next() {
        None => String::new(),
        Some('Z') => "Z".to_string(),
        Some(sign) => { let zone = digits(zone); format!("{sign}{}'{}'", zone.get(..2)?, zone.get(2..4).unwrap_or("00")) }
    };
    parse_optional_date(&format!("D:{}{}{zone}", digits(day), digits(time.split(['Z', '+', '-', '.']).next().unwrap_or("")))).ok().flatten()
}

fn escaped(value: &str) -> String {
    value.chars().filter(|character| !character.is_control() || matches!(character, '\t' | '\n' | '\r')).collect::<String>().replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn unescaped(value: &str) -> String {
    value.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&")
}

/// ✂️ The byte range of property `name` and its raw value, written as an element or as an attribute.
fn xmp_property(xmp: &str, name: &str) -> Option<(std::ops::Range<usize>, String)> {
    let open = format!("<{name}");
    for (start, _) in xmp.match_indices(&open) {
        let rest = &xmp[start + open.len()..];
        if !rest.starts_with(|next: char| next == '>' || next == '/' || next.is_whitespace()) { continue; }
        let head = rest.find('>')?;
        if rest[..head].ends_with('/') { return Some((start..start + open.len() + head + 1, String::new())); }
        let close = format!("</{name}>");
        let body = &rest[head + 1..];
        let length = body.find(&close)?;
        let inner = &body[..length];
        let value = inner.split_once("<rdf:li").and_then(|(_, item)| item.split_once('>')).map_or(inner, |(_, item)| item.split('<').next().unwrap_or(""));
        return Some((start..start + open.len() + head + 1 + length + close.len(), unescaped(value.trim())));
    }
    let attribute = format!("{name}=");
    let (start, _) = xmp.match_indices(&attribute).find(|(start, _)| xmp[..*start].ends_with(char::is_whitespace))?;
    let rest = &xmp[start + attribute.len()..];
    let quote = rest.chars().next().filter(|quote| matches!(quote, '"' | '\''))?;
    let length = rest[1..].find(quote)?;
    Some((start..start + attribute.len() + length + 2, unescaped(&rest[1..=length])))
}

/// ✍️ `xmp` with every shared property replaced by what `info` holds; properties of other kinds stay as they are.
fn metadata_with(xmp: Option<&str>, info: &PdfInfo) -> Option<String> {
    let mut packet = match xmp.filter(|xmp| !xmp.trim().is_empty()) {
        Some(xmp) => xmp.to_string(),
        None if XMP_PROPERTIES.iter().all(|(field, ..)| info_value(info, field).is_none()) => return None,
        None => "<?xpacket begin=\"\u{feff}\" id=\"W5M0MpCehiHzreSzNTczkc9d\"?><x:xmpmeta xmlns:x=\"adobe:ns:meta/\"><rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\"></rdf:RDF></x:xmpmeta><?xpacket end=\"w\"?>".to_string(),
    };
    if !packet.contains("</rdf:RDF>") { return Some(packet); }
    let mut body = String::new();
    for (field, name, shape) in XMP_PROPERTIES {
        while let Some((range, _)) = xmp_property(&packet, name) { packet.replace_range(range, ""); }
        let Some(value) = info_value(info, field) else { continue };
        let value = escaped(&value);
        body.push_str(&match shape {
            "" => format!("<{name}>{value}</{name}>"),
            "Alt" => format!("<{name}><rdf:Alt><rdf:li xml:lang=\"x-default\">{value}</rdf:li></rdf:Alt></{name}>"),
            _ => format!("<{name}><rdf:{shape}><rdf:li>{value}</rdf:li></rdf:{shape}></{name}>"),
        });
    }
    let shared = format!("<rdf:Description rdf:about=\"\" {XMP_NAMESPACES}>");
    while let Some(start) = packet.find(&format!("{shared}</rdf:Description>")) { packet.replace_range(start..start + shared.len() + "</rdf:Description>".len(), ""); }
    if !body.is_empty() {
        let at = packet.rfind("</rdf:RDF>")?;
        packet.insert_str(at, &format!("{shared}{body}</rdf:Description>"));
    }
    Some(packet)
}

/// 🔗️ Keeps the information dictionary and the XMP packet saying the same after an edit of either, for every route that edits them.
pub fn with_synchronized_metadata(snapshot: &PdfSnapshot, mut mutations: Vec<PdfMutation>) -> Vec<PdfMutation> {
    let Some(info) = mutations.iter().find_map(|mutation| match mutation { PdfMutation::SetInfo(SetInfo { info }) => Some(info.clone()), _ => None }) else {
        return match mutations.as_slice() {
            [PdfMutation::SetMetadata(SetMetadata { xmp })] => set_metadata_and_info(snapshot, xmp.as_deref().unwrap_or_default()),
            _ => mutations,
        };
    };
    if XMP_PROPERTIES.iter().all(|(field, ..)| info_value(&info, field) == info_value(&snapshot.info, field)) { return mutations; }
    let xmp = metadata_with(snapshot.metadata.as_deref(), &info);
    if xmp != snapshot.metadata { mutations.push(PdfMutation::SetMetadata(SetMetadata { xmp })); }
    mutations
}

/// 🔗️ Replaces the XMP packet and carries its values into the information dictionary: a property the new packet names wins, one it dropped is cleared, and one neither packet had is added from the dictionary.
pub fn set_metadata_and_info(snapshot: &PdfSnapshot, text: &str) -> Vec<PdfMutation> {
    let new = none_if_empty(text);
    let mut info = snapshot.info.clone();
    for (field, name, _) in XMP_PROPERTIES {
        match new.as_deref().and_then(|xmp| xmp_property(xmp, name)) {
            Some((_, value)) => {
                let value = none_if_empty(&value);
                if value != info_value(&info, field) { set_info_value(&mut info, field, value); }
            }
            None if new.is_some() && snapshot.metadata.as_deref().is_some_and(|old| xmp_property(old, name).is_some()) => set_info_value(&mut info, field, None),
            None => {}
        }
    }
    let xmp = new.as_deref().and_then(|xmp| metadata_with(Some(xmp), &info));
    let mut mutations = vec![PdfMutation::SetMetadata(SetMetadata { xmp })];
    if info != snapshot.info { mutations.push(PdfMutation::SetInfo(SetInfo { info })); }
    mutations
}
//#endregion 🪪️InfoMetadata
