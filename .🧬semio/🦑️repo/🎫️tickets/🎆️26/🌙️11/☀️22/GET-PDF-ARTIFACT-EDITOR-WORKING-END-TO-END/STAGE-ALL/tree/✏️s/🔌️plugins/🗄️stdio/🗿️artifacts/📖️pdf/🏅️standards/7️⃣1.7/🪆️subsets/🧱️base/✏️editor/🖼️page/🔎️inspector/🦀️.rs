//! 🔎️ PDF page editor inspector: the field descriptions, labelled tree rows, inputs and draft targets of the object window.
//! [WAI-ARIA tree view](https://www.w3.org/WAI/ARIA/apg/patterns/treeview/)

use super::*;
use semio_s_artifact_stdio_pdf_snapshot_2::standards::v1_7::subsets::base::schema::snapshot::{PdfActionKind, PdfOpenAction};

//#region 🔎️Inspector
pub struct InspectorField {
    pub id: &'static str,
    pub label_en: &'static str,
    pub label_de: &'static str,
    pub action: &'static str,
    pub key: &'static str,
    pub kind: ui::InputKind,
    pub value: String,
    pub numbers: Vec<(&'static str, f64)>,
    pub text: Option<String>,
    pub object_key: Option<String>,
}

pub fn inspector_fields(snapshot: &PdfSnapshot, object: &PageObject) -> Vec<InspectorField> {
    let mut fields = Vec::new();
    let geometry = |id, label_en, label_de, key, value, x, y, width, height| InspectorField { id, label_en, label_de, action: "resize", key, kind: ui::InputKind::Number, value: shown_number(value), numbers: vec![("x", x), ("y", y), ("width", width), ("height", height)], text: None, object_key: None };
    match object.kind {
        ObjectKind::Text => {
            let font = snapshot.font(&object.font).map(|font| font.base_font().to_string()).unwrap_or_else(|| object.font.clone());
            let block = inspected_block(snapshot, object);
            let multiline = block.contains('\n');
            fields.push(InspectorField { id: "pdf-object-text", label_en: "Text", label_de: "Text", action: if multiline { "set-text-block" } else { "set-text" }, key: "text", kind: ui::InputKind::LongText, value: block.clone(), numbers: Vec::new(), text: None, object_key: None });
            fields.push(InspectorField { id: "pdf-object-font", label_en: "Font", label_de: "Schrift", action: "set-font", key: "text", kind: ui::InputKind::Text, value: font, numbers: Vec::new(), text: None, object_key: None });
            fields.push(placed("pdf-object-x", "X", "X", "move", "x", object.x, &[("y", object.y)]));
            fields.push(placed("pdf-object-y", "Y", "Y", "move", "y", object.y, &[("x", object.x)]));
            fields.push(placed("pdf-object-size", "Font size", "Schriftgröße", "set-font-size", "size", object.font_size, &[]));
            fields.extend(color_fields("set-fill", object.fill, &[]));
            fields.push(InspectorField { id: "pdf-object-wrap", label_en: "Wrap width", label_de: "Umbruchbreite", action: "set-text-block", key: "width", kind: ui::InputKind::Number, value: shown_number(object.width), numbers: Vec::new(), text: Some(block), object_key: None });
            if let Some(placement) = &object.text_placement {
                for (id, label_en, label_de, style, value) in [
                    ("pdf-object-char-spacing", "Character spacing", "Zeichenabstand", "char-spacing", placement.char_spacing),
                    ("pdf-object-word-spacing", "Word spacing", "Wortabstand", "word-spacing", placement.word_spacing),
                    ("pdf-object-horizontal-scale", "Horizontal scale (%)", "Horizontale Skalierung (%)", "horizontal-scale", placement.horizontal_scale),
                    ("pdf-object-rise", "Rise", "Hochstellung", "rise", placement.rise),
                    ("pdf-object-render-mode", "Rendering (0 fill, 1 outline, 2 both, 3 hidden)", "Darstellung (0 Füllung, 1 Kontur, 2 beides, 3 unsichtbar)", "render-mode", f64::from(placement.render_mode)),
                ] {
                    let mut field = placed(id, label_en, label_de, "set-text-style", "x", value, &[]);
                    field.text = Some(style.to_string());
                    fields.push(field);
                }
            }
        }
        ObjectKind::Vector => {
            fields.push(geometry("pdf-object-x", "X", "X", "x", object.x, object.x, object.y, object.width, object.height));
            fields.push(geometry("pdf-object-y", "Y", "Y", "y", object.y, object.x, object.y, object.width, object.height));
            fields.push(geometry("pdf-object-width", "Width", "Breite", "width", object.width, object.x, object.y, object.width, object.height));
            fields.push(geometry("pdf-object-height", "Height", "Höhe", "height", object.height, object.x, object.y, object.width, object.height));
            fields.extend(color_fields("set-fill", object.fill, &[]));
            fields.extend(color_fields("set-stroke", object.stroke, &[("width", object.line_width)]));
            fields.push(placed("pdf-object-line", "Line width", "Linienstärke", "set-stroke", "width", object.line_width, &[("red", object.stroke[0]), ("green", object.stroke[1]), ("blue", object.stroke[2])]));
        }
        ObjectKind::Image | ObjectKind::Form => {
            fields.push(geometry("pdf-object-x", "X", "X", "x", object.x, object.x, object.y, object.width, object.height));
            fields.push(geometry("pdf-object-y", "Y", "Y", "y", object.y, object.x, object.y, object.width, object.height));
            fields.push(geometry("pdf-object-width", "Width", "Breite", "width", object.width, object.x, object.y, object.width, object.height));
            fields.push(geometry("pdf-object-height", "Height", "Höhe", "height", object.height, object.x, object.y, object.width, object.height));
            if object.kind == ObjectKind::Image {
                if let Some(image) = snapshot.image(&object.text) {
                    fields.push(resource_number("pdf-object-interpolate", "Interpolate", "Interpolieren", "x", if image.interpolate { 1.0 } else { 0.0 }, "image.interpolate", &object.text));
                    fields.push(resource_text("pdf-object-intent", "Intent", "Absicht", image.intent.clone().unwrap_or_default(), "image.intent", &object.text));
                    fields.push(resource_text("pdf-object-decode", "Decode", "Dekodierung", image.decode.iter().map(|value| shown_number(*value)).collect::<Vec<_>>().join(","), "image.decode", &object.text));
                }
            }
        }
        ObjectKind::Shading => {
            fields.push(placed("pdf-object-x", "X", "X", "move", "x", object.x, &[("y", object.y)]));
            fields.push(placed("pdf-object-y", "Y", "Y", "move", "y", object.y, &[("x", object.x)]));
            fields.push(geometry("pdf-object-width", "Width", "Breite", "width", object.width, object.x, object.y, object.width, object.height));
            fields.push(geometry("pdf-object-height", "Height", "Höhe", "height", object.height, object.x, object.y, object.width, object.height));
        }
        ObjectKind::Annotation => {
            fields.push(InspectorField { id: "pdf-object-text", label_en: "Text", label_de: "Text", action: "set-annotation", key: "text", kind: ui::InputKind::Text, value: object.text.clone(), numbers: vec![("x", object.x), ("y", object.y), ("width", object.width), ("height", object.height)], text: None, object_key: None });
            fields.push(annotation_box("pdf-object-x", "X", "X", "x", object));
            fields.push(annotation_box("pdf-object-y", "Y", "Y", "y", object));
            fields.push(annotation_box("pdf-object-width", "Width", "Breite", "width", object));
            fields.push(annotation_box("pdf-object-height", "Height", "Höhe", "height", object));
            if let Ok((_, annotation)) = annotation_at(snapshot, object.page, &object.id) {
                fields.extend(annotation_color_fields(snapshot, &annotation));
                let border = annotation.border.as_ref().map(|border| border.width).unwrap_or(0.0);
                fields.push(placed("pdf-object-border", "Border", "Rahmen", "set-annotation-border", "x", border, &[]));

            }
        }
    }
    fields
}

/// 🧾️ One row the selected object adds below its fields: a button, an input, or one choosable value of a form field.
pub enum ObjectRow {
    Action(ActionRow),
    Field(InspectorField),
    Choice(FormChoiceRow),
    Value { id: &'static str, label: &'static str, value: UiText },
}

/// 🔘️ One form option and its current selection.
pub struct FormChoiceRow {
    id: String,
    label: String,
    name: String,
    value: String,
    selected: bool,
    target: PdfFormFillTarget,
}

fn read_only_field_row(field: &PdfFormField, annotation: &PdfAnnotation, locale: Locale) -> Option<ObjectRow> {
    let say = |en: &'static str, de: &'static str| pick_label(locale, en, de);
    let value = match &field.kind {
        PdfFormFieldKind::Text { .. } if field.is_password() => UiText::clipped(say("Hidden", "Verborgen")),
        PdfFormFieldKind::Text { value, .. } => UiText::clipped(value.as_deref().unwrap_or_default()),
        PdfFormFieldKind::Choice { values, options, .. } => match values.split_first() {
            Some((first, rest)) => {
                let display = options.iter().find(|(export, _)| export == first).map_or(first.as_str(), |(_, label)| label.as_str());
                if rest.is_empty() { UiText::clipped(display) } else { UiText::clipped_parts(&[display, " +", &rest.len().to_string()]) }
            }
            None => UiText::clipped(""),
        },
        PdfFormFieldKind::Button { value, .. } if field.flags & (1 << 16) == 0 => {
            let selected = value.as_deref().or(annotation.appearance_state.as_deref()).filter(|state| *state != "Off" && !state.is_empty());
            let text = if field.flags & (1 << 15) != 0 {
                selected.unwrap_or_else(|| say("No selection", "Keine Auswahl"))
            } else if selected.is_some() {
                say("Checked", "Aktiviert")
            } else {
                say("Unchecked", "Deaktiviert")
            };
            UiText::clipped(text)
        }
        _ => return None,
    };
    Some(ObjectRow::Value { id: "pdf-object-field-value", label: say("Field value (read only)", "Feldwert (schreibgeschützt)"), value })
}

/// 🎛️ The controls that fill `field` through one of its widgets: an input for text, a toggle for a checkbox, one row per value of a radio group or list.
fn fill_rows(snapshot: &PdfSnapshot, annotation: &PdfAnnotation, widget: [u32; 2], name: &str, locale: Locale) -> Vec<ObjectRow> {
    let Some(field) = snapshot.acro_form.as_ref().and_then(|form| form.field(name)).filter(|field| field.widgets.contains(&widget)) else { return Vec::new() };
    if field.is_read_only() {
        return read_only_field_row(field, annotation, locale).into_iter().collect();
    }
    let say = |en: &'static str, de: &'static str| pick_label(locale, en, de);
    let row = |index: usize, label: String, selected: bool, value: String, target: PdfFormFillTarget| {
        ObjectRow::Choice(FormChoiceRow { id: format!("pdf-object-field-choice-{index}"), label, name: name.to_string(), value, selected, target })
    };
    match &field.kind {
        PdfFormFieldKind::Text { value, .. } => vec![ObjectRow::Field(InspectorField { id: "pdf-object-field-value", label_en: "Field value", label_de: "Feldwert", action: "fill-form-field", key: "text", kind: if field.is_password() { ui::InputKind::Password } else if field.flags & (1 << 12) != 0 { ui::InputKind::LongText } else { ui::InputKind::Text }, value: value.clone().unwrap_or_default(), numbers: Vec::new(), text: None, object_key: Some(name.to_string()) })],
        PdfFormFieldKind::Choice { values, options, .. } => {
            let multiple = field.is_multiselect_list();
            let positions = multiple.then(|| field.selected_choice_indices()).flatten();
            options.iter().enumerate().map(|(index, (export, display))| {
                let selected = positions.as_ref().map_or_else(|| values.contains(export), |positions| positions.binary_search(&index).is_ok());
                let target = if multiple { PdfFormFillTarget::ChoiceMembership(!selected, u32::try_from(index).ok()) } else { PdfFormFillTarget::Field };
                row(index, display.clone(), selected, export.clone(), target)
            }).collect()
        }
        PdfFormFieldKind::Button { value, .. } if field.flags & (1 << 16) == 0 => {
            if field.flags & (1 << 15) != 0 {
                let options: Vec<_> = field.widgets.iter().copied().enumerate().filter_map(|(index, address @ [page, at])| {
                    let widget = snapshot.pages.get(page as usize)?.annotations.get(at as usize)?;
                    let PdfAppearanceEntry::States { states } = &widget.appearance.as_ref()?.normal else { return None };
                    let state = states.iter().find(|entry| entry.state != "Off")?.state.as_str();
                    Some((index, address, state, widget.appearance_state.as_deref()))
                }).collect();
                let mut counts = std::collections::HashMap::new();
                for &(_, _, state, _) in &options { *counts.entry(state).or_insert(0usize) += 1; }
                let mut checked = false;
                let mut rows: Vec<_> = options.into_iter().map(|(index, address, state, appearance)| {
                    let shared = counts.get(state).is_some_and(|&count| count > 1);
                    let fallback = !shared || field.radios_in_unison();
                    let chosen = appearance.map_or_else(|| fallback && value.as_deref() == Some(state), |appearance| appearance == state);
                    checked |= chosen;
                    let label = if shared { format!("{state} ({} {})", say("option", "Option"), index + 1) } else { state.to_owned() };
                    row(index, label, chosen, state.to_owned(), PdfFormFillTarget::RadioWidget(address))
                }).collect();
                if field.radio_can_clear() {
                    rows.push(row(field.widgets.len(), say("No selection", "Keine Auswahl").into(), !checked, "Off".into(), PdfFormFillTarget::Field));
                }
                rows
            } else {
                let checked = annotation.appearance_state.as_deref().is_some_and(|state| state != "Off");
                vec![row(0, say("Checked", "Aktiviert").to_string(), checked, if checked { "Off" } else { "Yes" }.to_string(), PdfFormFillTarget::Field)]
            }
        }
        _ => Vec::new(),
    }
}

/// 🧰️ What the selected object offers besides its fields: markup around selected text, filling a form widget, answering a comment.
pub fn object_actions(snapshot: &PdfSnapshot, object: &PageObject, selected: &str, locale: Locale) -> Vec<ObjectRow> {
    let say = |en: &'static str, de: &'static str| pick_label(locale, en, de);
    match object.kind {
        ObjectKind::Text => [("pdf-object-highlight", "highlight", say("Highlight text", "Text hervorheben")), ("pdf-object-underline", "underline", say("Underline text", "Text unterstreichen")), ("pdf-object-strikeout", "strikeOut", say("Strike out text", "Text durchstreichen")), ("pdf-object-squiggly", "squiggly", say("Squiggly underline", "Text unterschlängeln"))]
            .into_iter().map(|(id, kind, label)| ObjectRow::Action(ActionRow { id, label, icon: "plus", action: "create-annotation", page: object.page, object: String::new(), kind, numbers: Vec::new(), extra: selected.to_string() }))
            .chain(std::iter::once(ObjectRow::Action(ActionRow { id: "pdf-object-font-file", label: say("Use a font file…", "Schriftdatei verwenden…"), icon: "file-code", action: "font-pick", page: object.page, object: String::new(), kind: "", numbers: Vec::new(), extra: selected.to_string() })))
            .collect(),
        ObjectKind::Annotation => match annotation_at(snapshot, object.page, &object.id) {
            Ok((slot, annotation)) => match &annotation.kind {
                PdfAnnotationKind::Widget { field: Some(name), .. } => {
                    let widget = u32::try_from(object.page).ok().zip(u32::try_from(slot).ok());
                    widget.map_or_else(Vec::new, |(page, slot)| fill_rows(snapshot, &annotation, [page, slot], name, locale))
                }
                PdfAnnotationKind::Link { .. } | PdfAnnotationKind::Popup { .. } | PdfAnnotationKind::Widget { .. } => Vec::new(),
                _ => vec![ObjectRow::Field(InspectorField { id: "pdf-object-reply", label_en: "Reply", label_de: "Antworten", action: "create-annotation", key: "text", kind: ui::InputKind::LongText, value: String::new(), numbers: Vec::new(), text: Some(object.id.clone()), object_key: Some("reply".into()) })],
            },
            Err(_) => Vec::new(),
        },
        _ => Vec::new(),
    }
}

/// 🔘️ A form choice with a spoken name and an independently presented selection state.
pub fn choice_row(page: usize, choice: &FormChoiceRow, controller_id: &str, locale: Locale) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    let accessible_name = UiText::clipped(&choice.label);
    let visual_state = if choice.selected { "● " } else { "○ " };
    let mut row = semio_ui_contract::tree_item(ui::Label(UiText::clipped_parts(&[visual_state, &choice.label])))
        .try_id(&choice.id).map_err(|_| inspector_error("pdf.object.choice-id"))?
        .try_label(accessible_name.as_str()).map_err(|_| inspector_error("pdf.object.choice-label"))?;
    if matches!(choice.target, PdfFormFillTarget::ChoiceMembership(..)) {
        let description = if choice.selected { pick_label(locale, "Selected", "Ausgewählt") } else { pick_label(locale, "Not selected", "Nicht ausgewählt") };
        row = row.try_describe(description).map_err(|_| inspector_error("pdf.object.choice-description"))?;
    } else {
        row = row.selected(choice.selected);
    }
    let address;
    let option;
    let mut arguments = vec![("text", choice.value.as_str())];
    match choice.target {
        PdfFormFillTarget::Field => {}
        PdfFormFillTarget::RadioWidget([page, slot]) => {
            address = format!("p{page}:a{slot}");
            arguments.push(("widget", &address));
        }
        PdfFormFillTarget::ChoiceMembership(include, position) => {
            arguments.push(("membership", if include { "include" } else { "exclude" }));
            if let Some(position) = position {
                option = position.to_string();
                arguments.push(("option", &option));
            }
        }
    }
    row.target(semio_plugin::activation_target((inspector_action(controller_id, "fill-form-field")?, Some(object_args_with(page, &choice.name, "", &[], &arguments)?)))?)
        .try_build()
        .map_err(|_| inspector_error("pdf.object.choice"))
}

/// 🔐️ The buttons that protect or unprotect the document and export it.
pub fn protection_actions(snapshot: &PdfSnapshot, page: usize, locale: Locale) -> Vec<ActionRow> {
    let say = |en: &'static str, de: &'static str| pick_label(locale, en, de);
    let row = |id, label, icon, action, extra: &str| ActionRow { id, label, icon, action, page: 0, object: String::new(), kind: "", numbers: Vec::new(), extra: extra.to_string() };
    let mut rows = vec![row("pdf-protect", if snapshot.encryption.is_some() { say("Change protection…", "Schutz ändern…") } else { say("Protect with password…", "Mit Kennwort schützen…") }, "lock", "protect-document", "")];
    if snapshot.encryption.is_some() {
        rows.push(row("pdf-unprotect", say("Remove protection", "Schutz entfernen"), "trash-2", "remove-protection", ""));
    }
    if snapshot.pages.is_empty() { return rows; }
    let every = format!("1-{}", snapshot.pages.len());
    let output = |id, label, action, kind, resolution: f64, extra: &str| ActionRow { id, label, icon: "download", action, page, object: String::new(), kind, numbers: if resolution > 0.0 { vec![("x", resolution)] } else { Vec::new() }, extra: extra.to_string() };
    let png = say("png-en", "png-de");
    rows.extend([
        output("pdf-export-png", say("Export this page as PNG at 150 ppi", "Diese Seite als PNG mit 150 ppi exportieren"), "export-document", png, 150.0, ""),
        output("pdf-export-png-print", say("Export this page as PNG at 300 ppi", "Diese Seite als PNG mit 300 ppi exportieren"), "export-document", png, 300.0, ""),
    ]);
    if snapshot.pages.len() > 1 {
        rows.push(output("pdf-export-all-png", say("Export all pages as PNG at 150 ppi", "Alle Seiten als PNG mit 150 ppi exportieren"), "export-document", png, 150.0, &every));
    }
    rows.push(output("pdf-export-svg", say("Export this page as SVG", "Diese Seite als SVG exportieren"), "export-document", "svg", 0.0, ""));
    if snapshot.pages.len() > 1 {
        rows.push(output("pdf-export-all-svg", say("Export all pages as SVG", "Alle Seiten als SVG exportieren"), "export-document", "svg", 0.0, "all"));
    }
    rows.extend([
        output("pdf-export-images", say("Extract all images of the document", "Alle Bilder des Dokuments extrahieren"), "export-document", say("images-en", "images-de"), 0.0, &every),
        output("pdf-export-text", say("Export the document as text", "Dokument als Text exportieren"), "export-document", "text", 0.0, &every),
        output("pdf-print", say("Print the document", "Dokument drucken"), "print-document", "", 0.0, &every),
        ActionRow { id: "pdf-optimise", label: say("Optimise a copy (smaller file)…", "Optimierte Kopie (kleinere Datei)…"), icon: "download", action: "optimise-copy", page, object: say("en", "de").to_string(), kind: "", numbers: Vec::new(), extra: String::new() },
    ]);
    rows
}

fn inspected_block(snapshot: &PdfSnapshot, object: &PageObject) -> String {
    let Some(page) = snapshot.pages.get(object.page) else { return object.text.clone() };
    let content: Vec<PdfOp> = page.content.iter().cloned().collect();
    if object.end >= content.len() { return object.text.clone(); }
    let block = text_block(&content, &page_objects(snapshot, object.page, page, &mut FontMeasurements::new(snapshot)), object);
    if block.first == block.last || !block.text.contains('\n') { object.text.clone() } else { block.text }
}

/// 🔤️ The most fonts the font list offers.
const FONT_CHOICES: usize = 32;
const STANDARD_FONT_NAMES: [&str; 14] = ["Helvetica", "Helvetica-Bold", "Helvetica-Oblique", "Helvetica-BoldOblique", "Times-Roman", "Times-Bold", "Times-Italic", "Times-BoldItalic", "Courier", "Courier-Bold", "Courier-Oblique", "Courier-BoldOblique", "Symbol", "ZapfDingbats"];

/// 📇️ The font names the list offers: the run's own, the standard 14 and the document's fonts.
pub fn font_choices(snapshot: &PdfSnapshot, current: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for name in std::iter::once(current).chain(STANDARD_FONT_NAMES).chain(snapshot.fonts.iter().map(|font| font.base_font())) {
        if !name.is_empty() && names.len() < FONT_CHOICES && UiText::try_from_str(name).is_some() && names.iter().all(|known| known != name) { names.push(name.to_string()); }
    }
    names
}

/// 🅱️ The font of a text run as a selectable list.
pub fn font_row(snapshot: &PdfSnapshot, object: &PageObject, current: &str, controller_id: &str, locale: Locale) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    let label = pick_label(locale, "Font", "Schrift");
    let mut select = ui::select(inspector_text(current)?).try_id("pdf-object-font").map_err(|_| inspector_error("pdf.object.font-id"))?.try_label(label).map_err(|_| inspector_error("pdf.object.font-label"))?;
    for name in font_choices(snapshot, current) {
        select = select.try_item(inspector_text(&name)?, ui::Label(UiText::clipped(&name))).map_err(|_| inspector_error("pdf.object.font-item"))?;
    }
    let arguments = object_args(object.page, &object.id, "text", &[])?;
    let select = select.try_on_with(ui::Trigger::Change, inspector_action(controller_id, "set-font")?, arguments).map_err(|_| inspector_error("pdf.object.font-binding"))?.try_build().map_err(|_| inspector_error("pdf.object.font"))?;
    control_row("pdf-object-font", label, select)
}

/// 🔀️ The stacking, duplication and alignment commands offered for `count` selected objects of one page.
pub fn arrange_rows(count: usize) -> Vec<(&'static str, &'static str, &'static str, &'static str)> {
    [
        (1, "front", "Bring to front", "In den Vordergrund", "arrow-up"), (1, "forward", "Bring forward", "Eine Ebene nach vorne", "arrow-up"), (1, "backward", "Send backward", "Eine Ebene nach hinten", "arrow-down"), (1, "back", "Send to back", "In den Hintergrund", "arrow-down"), (1, "duplicate", "Duplicate", "Duplizieren", "plus"),
        (2, "align-left", "Align left", "Links ausrichten", "arrow-up"), (2, "align-center", "Align centre", "Zentriert ausrichten", "arrow-up"), (2, "align-right", "Align right", "Rechts ausrichten", "arrow-up"), (2, "align-top", "Align top", "Oben ausrichten", "arrow-up"), (2, "align-middle", "Align middle", "Mittig ausrichten", "arrow-up"), (2, "align-bottom", "Align bottom", "Unten ausrichten", "arrow-down"),
        (3, "distribute-horizontal", "Distribute horizontally", "Horizontal verteilen", "arrow-up"), (3, "distribute-vertical", "Distribute vertically", "Vertikal verteilen", "arrow-up"),
    ].into_iter().filter(|(least, ..)| count >= *least).map(|(_, operation, en, de, icon)| (operation, en, de, icon)).collect()
}

/// 🗂️ One arrange button over the comma-separated objects of `page`.
pub fn arrange_row(page: usize, ids: &str, (operation, en, de, icon): (&str, &'static str, &'static str, &str), controller_id: &str, locale: Locale) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    let arguments = insert_named_text_arg(object_args(page, ids, "", &[])?, "text", operation)?;
    semio_ui_contract::tree_item(ui::Label(UiText::clipped(pick_label(locale, en, de))))
        .icon(inspector_text(icon)?)
        .try_id(format!("pdf-arrange-{operation}"))
        .map_err(|_| inspector_error("pdf.object.arrange-id"))?
        .target(semio_plugin::activation_target((inspector_action(controller_id, "arrange-objects")?, Some(arguments)))?)
        .try_build()
        .map_err(|_| inspector_error("pdf.object.arrange"))
}

/// 🎬️ One button row of the object window: the row itself is the button, so it costs one node.
pub struct ActionRow {
    pub id: &'static str,
    pub label: &'static str,
    pub icon: &'static str,
    pub action: &'static str,
    pub page: usize,
    pub object: String,
    pub kind: &'static str,
    pub numbers: Vec<(&'static str, f64)>,
    pub extra: String,
}

/// 🖱️ Builds an [`ActionRow`] whose activation fires its action with its argument map.
pub fn action_row(row: &ActionRow, controller_id: &str) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    let (kind, language) = match row.kind.split_once('-') {
        Some((kind @ ("images" | "png"), language @ ("en" | "de"))) if row.action == "export-document" => (kind, Some(language)),
        _ => (row.kind, None),
    };
    let object = if kind.is_empty() { row.object.as_str() } else { kind };
    let field = if row.action == "delete" { "delete" } else { "" };
    let mut arguments = object_args(row.page, object, field, &row.numbers)?;
    if let Some(language) = language {
        arguments = insert_named_text_arg(arguments, "text", language)?;
    }
    if !row.extra.is_empty() {
        arguments = insert_named_text_arg(arguments, "extra", &row.extra)?;
    }
    semio_ui_contract::tree_item(ui::Label(UiText::clipped(row.label)))
        .icon(inspector_text(row.icon)?)
        .try_id(row.id)
        .map_err(|_| inspector_error("pdf.object.action-id"))?
        .target(semio_plugin::activation_target((inspector_action(controller_id, row.action)?, Some(arguments)))?)
        .try_build()
        .map_err(|_| inspector_error("pdf.object.action-row"))
}

/// ✍️ The page-level authoring buttons: create annotations, merge, replace, extract and remove; see [`create_annotation`].
pub fn authoring_actions(page: usize, size: (f64, f64), locale: Locale) -> Vec<ActionRow> {
    let label = |en: &'static str, de: &'static str| pick_label(locale, en, de);
    let top = (size.1 - 72.0).max(0.0);
    let place = |width: f64, height: f64| vec![("x", 36.0), ("y", top), ("width", width), ("height", height)];
    let strokes = format!("36,{top},156,{}", top + 20.0);
    let mut rows = Vec::new();
    for (id, kind, en, de, numbers, extra) in [
        ("pdf-add-note", "note", "Add note", "Notiz hinzufügen", place(20.0, 20.0), ""),
        ("pdf-add-free-text", "freeText", "Add free text", "Freitext hinzufügen", Vec::new(), ""),
        ("pdf-add-stamp", "stamp", "Add stamp", "Stempel hinzufügen", Vec::new(), ""),
        ("pdf-add-highlight", "highlight", "Add highlight", "Hervorhebung hinzufügen", place(120.0, 14.0), ""),
        ("pdf-add-underline", "underline", "Add underline", "Unterstreichung hinzufügen", place(120.0, 14.0), ""),
        ("pdf-add-strikeout", "strikeOut", "Add strike-out", "Durchstreichung hinzufügen", place(120.0, 14.0), ""),
        ("pdf-add-squiggly", "squiggly", "Add squiggly underline", "Wellenlinie hinzufügen", place(120.0, 14.0), ""),
        ("pdf-add-ink", "ink", "Add freehand stroke", "Freihandlinie hinzufügen", Vec::new(), strokes.as_str()),
        ("pdf-add-redaction", "redact", "Mark for redaction", "Zum Schwärzen markieren", place(120.0, 14.0), ""),
    ] {
        rows.push(ActionRow { id, label: label(en, de), icon: "plus", action: "create-annotation", page, object: String::new(), kind, numbers, extra: extra.to_string() });
    }
    for (id, kind, en, de) in [
        ("pdf-add-field-text", "text", "Add text field", "Textfeld hinzufügen"),
        ("pdf-add-field-multiline", "multiline", "Add multi-line field", "Mehrzeiliges Feld hinzufügen"),
        ("pdf-add-field-checkbox", "checkbox", "Add checkbox", "Kontrollkästchen hinzufügen"),
        ("pdf-add-field-radio", "radio", "Add radio button", "Optionsfeld hinzufügen"),
        ("pdf-add-field-list", "list", "Add list box", "Listenfeld hinzufügen"),
        ("pdf-add-field-combo", "combo", "Add combo box", "Auswahlfeld hinzufügen"),
        ("pdf-add-field-button", "button", "Add push button", "Schaltfläche hinzufügen"),
    ] {
        rows.push(ActionRow { id, label: label(en, de), icon: "plus", action: "create-form-field", page, object: String::new(), kind, numbers: Vec::new(), extra: String::new() });
    }
    for (id, action, icon, en, de, extra, number) in [
        ("pdf-merge-pick", "merge-pick", "plus", "Insert pages from PDF", "Seiten aus PDF einfügen", String::new(), page + 1),
        ("pdf-replace-pick", "replace-page-pick", "file-code", "Replace page from PDF", "Seite aus PDF ersetzen", String::new(), page),
        ("pdf-replace-blank", "replace-page", "file-code", "Replace page with blank page", "Seite durch leere Seite ersetzen", String::new(), page),
        ("pdf-extract-page", "extract-pages", "file-code", "Extract page to PDF", "Seite als PDF extrahieren", (page + 1).to_string(), page),
        ("pdf-apply-redactions", "apply-redactions", "trash-2", "Apply redactions", "Schwärzungen anwenden", String::new(), page),
        ("pdf-remove-hidden", "remove-hidden-information", "trash-2", "Remove hidden information", "Verborgene Informationen entfernen", String::new(), page),
    ] {
        rows.push(ActionRow { id, label: label(en, de), icon, action, page: number, object: String::new(), kind: "", numbers: Vec::new(), extra });
    }
    rows
}

/// 🔗️ The input that links the page to an address or another page.
pub fn link_field(size: (f64, f64)) -> InspectorField {
    let numbers = vec![("x", 36.0), ("y", (size.1 - 72.0).max(0.0)), ("width", 120.0), ("height", 14.0)];
    InspectorField { id: "pdf-add-link", label_en: "Add link (address or page:N)", label_de: "Link hinzufügen (Adresse oder page:N)", action: "create-annotation", key: "text", kind: ui::InputKind::Text, value: String::new(), numbers, text: None, object_key: Some("link".into()) }
}

/// ⌨️ The input that writes a typed signature at the foot of the page.
pub fn signature_field() -> InspectorField {
    let numbers = vec![("x", 36.0), ("y", 36.0)];
    InspectorField { id: "pdf-add-typed-signature", label_en: "Type signature (not a digital signature)", label_de: "Unterschrift tippen (keine digitale Signatur)", action: "create-annotation", key: "text", kind: ui::InputKind::Text, value: String::new(), numbers, text: None, object_key: Some("signature".into()) }
}

fn lower_first(name: String) -> String {
    let mut characters = name.chars();
    characters.next().map(|first| first.to_lowercase().chain(characters).collect()).unwrap_or_default()
}

fn text_field(id: &'static str, label_en: &'static str, label_de: &'static str, action: &'static str, key: &'static str, value: String, numbers: Vec<(&'static str, f64)>, object_key: Option<&str>) -> InspectorField {
    InspectorField { id, label_en, label_de, action, key, kind: ui::InputKind::Text, value, numbers, text: None, object_key: object_key.map(str::to_string) }
}

/// 📚 Document-level inputs: layout, mode, metadata, tagging, bookmark, destination, document id, open link and page label prefix.
fn document_fields(snapshot: &PdfSnapshot, page: usize) -> Vec<InspectorField> {
    let flag = |value: bool| if value { 1.0 } else { 0.0 };
    let mark = snapshot.mark_info.as_ref().map_or((0.0, 0.0, 0.0), |mark| (flag(mark.marked), flag(mark.user_properties), flag(mark.suspects)));
    let identity = |index: usize| snapshot.document_id.as_ref().map(|id| String::from_utf8_lossy(&id[index]).into_owned()).unwrap_or_default();
    let identities = (identity(0), identity(1));
    let label = snapshot.page_labels.iter().filter(|range| range.start_index as usize <= page).max_by_key(|range| range.start_index);
    let label_style = label.and_then(|range| range.style.clone()).map(|style| lower_first(format!("{style:?}"))).unwrap_or_default();
    let label_prefix = label.and_then(|range| range.prefix.clone()).unwrap_or_default();
    let label_start = label.filter(|range| range.start_index as usize == page).map_or(1.0, |range| f64::from(range.start));
    let open_link = snapshot.open_action.as_ref().and_then(|open_action| {
        let PdfOpenAction::Action { action } = open_action else { return None };
        match &action.kind {
            PdfActionKind::Uri { uri, .. } => Some(uri.clone()),
            _ => None,
        }
    }).unwrap_or_default();
    let companion = |mut field: InspectorField, text: String| { field.text = Some(text); field };
    vec![
        text_field("pdf-doc-layout", "Page layout (singlePage, oneColumn, twoColumnLeft, twoColumnRight, twoPageLeft, twoPageRight)", "Seitenlayout (singlePage, oneColumn, twoColumnLeft, twoColumnRight, twoPageLeft, twoPageRight)", "set-page-layout", "text", snapshot.page_layout.as_ref().map(|layout| lower_first(format!("{layout:?}"))).unwrap_or_default(), Vec::new(), Some("")),
        text_field("pdf-doc-mode", "Page mode (useNone, useOutlines, useThumbs, fullScreen, useOc, useAttachments)", "Seitenmodus (useNone, useOutlines, useThumbs, fullScreen, useOc, useAttachments)", "set-page-mode", "text", snapshot.page_mode.as_ref().map(|mode| lower_first(format!("{mode:?}"))).unwrap_or_default(), Vec::new(), Some("")),
        text_field("pdf-doc-metadata", "XMP metadata", "XMP-Metadaten", "set-metadata", "text", snapshot.metadata.clone().unwrap_or_default(), Vec::new(), Some("")),
        placed("pdf-doc-marked", "Tagged (1 yes, 0 no)", "Mit Tags (1 ja, 0 nein)", "set-mark-info", "x", mark.0, &[("y", mark.1), ("width", mark.2)]),
        placed("pdf-doc-user-properties", "User properties (1 yes, 0 no)", "Benutzereigenschaften (1 ja, 0 nein)", "set-mark-info", "y", mark.1, &[("x", mark.0), ("width", mark.2)]),
        placed("pdf-doc-suspects", "Suspects (1 yes, 0 no)", "Verdachtsfälle (1 ja, 0 nein)", "set-mark-info", "width", mark.2, &[("x", mark.0), ("y", mark.1)]),
        companion(text_field("pdf-doc-id-permanent", "Permanent document id", "Dauerhafte Dokumentkennung", "set-document-id", "text", identities.0.clone(), Vec::new(), Some("")), identities.1.clone()),
        companion(text_field("pdf-doc-id-changing", "Changing document id", "Wechselnde Dokumentkennung", "set-document-id", "extra", identities.1, Vec::new(), Some("")), identities.0),
        text_field("pdf-doc-open-link", "Open action link address", "Adresse der Öffnen-Aktion", "set-open-action", "text", open_link, Vec::new(), Some("uri")),
        text_field("pdf-page-bookmark", "Add bookmark for this page", "Lesezeichen für diese Seite hinzufügen", "set-outline", "text", String::new(), vec![("x", -1.0)], Some("")),
        text_field("pdf-page-destination", "Named destination for this page", "Benanntes Ziel für diese Seite", "set-named-destination", "object", String::new(), Vec::new(), Some("")),
        companion(text_field("pdf-page-label-prefix", "Page label prefix", "Präfix der Seitenbeschriftung", "set-page-label", "extra", label_prefix, vec![("x", label_start)], Some("")), label_style),
    ]
}

/// 🏷️ A tree row that shows `label` next to its one control.
pub fn control_row(id: &str, label: &str, control: semio_ui_contract::BuiltNode) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    semio_ui_contract::tree_item(ui::Label(UiText::clipped(label)))
        .try_id(format!("{id}.row"))
        .map_err(|_| inspector_error("pdf.object.row-id"))?
        .try_child(control)
        .map_err(|_| inspector_error("pdf.object.row-control"))?
        .try_build()
        .map_err(|_| inspector_error("pdf.object.row"))
}

/// 👁️ A read-only row: the label with its value, clipped to what one row carries.
pub fn value_row(id: &str, label: &str, value: &str) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    semio_ui_contract::tree_item(ui::Label(UiText::clipped(label)))
        .description(UiText::clipped(value))
        .try_id(id)
        .map_err(|_| inspector_error("pdf.object.value-id"))?
        .try_build()
        .map_err(|_| inspector_error("pdf.object.value"))
}

/// 🗝️ One editable dictionary entry, or the add input taking `key=value` when `key` is empty; an entry too long for an input stays readable.
fn entry_input(family: &str, id: &str, label: &str, key: &str, value: &str, controller_id: &str, publication_revision: semio_plugin::UiPublicationRevision) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    let draft_target = inspector_draft_target(controller_id, "set-entry", 0, &format!("{family}/{key}"), "text");
    let (Ok(draft_target), Some(shown)) = (draft_target, UiText::try_from_str(value)) else { return value_row(id, label, value) };
    let mut arguments = object_args(0, family, "text", &[])?;
    arguments = insert_named_text_arg(arguments, "extra", key)?;
    let input = ui::input(ui::InputKind::Text)
        .value(shown)
        .commit(inspector_text("blur")?)
        .draft_target(draft_target)
        .publication_revision(publication_revision)
        .try_label(label)
        .map_err(|_| inspector_error("pdf.entry.label"))?
        .try_id(id)
        .map_err(|_| inspector_error("pdf.entry.id"))?
        .try_on_with(ui::Trigger::Commit, inspector_action(controller_id, "set-entry")?, arguments)
        .map_err(|_| inspector_error("pdf.entry.binding"))?
        .try_build()
        .map_err(|_| inspector_error("pdf.entry.input"))?;
    control_row(id, label, input)
}

/// 🗝️ Row `index` of a dictionary family: the add input first, then one row per entry, read-only for values an input cannot hold.
pub fn entry_row(family: &str, rows: &[(String, String, bool)], index: usize, controller_id: &str, publication_revision: semio_plugin::UiPublicationRevision, locale: Locale) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    let Some(entry) = index.checked_sub(1) else {
        let add = pick(locale, "Add entry (key=value)", "Eintrag hinzufügen (Schlüssel=Wert)");
        return entry_input(family, &format!("pdf-entry-{family}-add"), &add, "", "", controller_id, publication_revision);
    };
    let (key, value, editable) = rows.get(entry).ok_or_else(|| inspector_error("pdf.entry.row"))?;
    let id = format!("pdf-entry-{family}-{entry}");
    if *editable {
        entry_input(family, &id, key, key, value, controller_id, publication_revision)
    } else {
        value_row(&id, key, value)
    }
}

/// 🗝️ Every document dictionary family with its section title.
pub fn entry_families(locale: Locale) -> [(&'static str, &'static str); 4] {
    let heading = |en: &'static str, de: &'static str| pick_label(locale, en, de);
    [("catalog", heading("Catalog entries", "Katalogeinträge")), ("trailer", heading("Trailer entries", "Trailer-Einträge")), ("info", heading("Extra info entries", "Zusätzliche Infoeinträge")), ("viewer", heading("Extra viewer preferences", "Zusätzliche Betrachtereinstellungen"))]
}

pub fn page_fields(snapshot: &PdfSnapshot, index: usize) -> Vec<InspectorField> {
    let (width, height, rotation, user_unit) = snapshot.pages.get(index).map(|page| (page.width(), page.height(), page.rotate as f64, page.user_unit.unwrap_or(1.0))).unwrap_or((0.0, 0.0, 0.0, 1.0));
    use semio_s_artifact_stdio_pdf_snapshot_2::standards::v1_7::subsets::base::io::text::snapshot::date::print_pdf_date;
    let text = |value: &Option<String>| value.clone().unwrap_or_default();
    let info = &snapshot.info;
    [
        ("pdf-page-title", "Title", "Titel", "title", text(&info.title)),
        ("pdf-page-author", "Author", "Autor", "author", text(&info.author)),
        ("pdf-page-subject", "Subject", "Thema", "subject", text(&info.subject)),
        ("pdf-page-keywords", "Keywords", "Schlagwörter", "keywords", text(&info.keywords)),
        ("pdf-page-creator", "Creator", "Erstellt mit", "creator", text(&info.creator)),
        ("pdf-page-producer", "Producer", "PDF-Generator", "producer", text(&info.producer)),
        ("pdf-page-created", "Creation date", "Erstellungsdatum", "creationDate", info.creation_date.as_ref().map(print_pdf_date).unwrap_or_default()),
        ("pdf-page-modified", "Modification date", "Änderungsdatum", "modificationDate", info.modification_date.as_ref().map(print_pdf_date).unwrap_or_default()),
        ("pdf-page-trapped", "Trapped", "Trapping", "trapped", text(&info.trapped)),
    ].into_iter().map(|(id, label_en, label_de, key, value)| InspectorField { id, label_en, label_de, action: "set-info-field", key: "text", kind: ui::InputKind::Text, value, numbers: Vec::new(), text: None, object_key: Some(key.into()) }).chain([
        InspectorField { id: "pdf-page-language", label_en: "Language", label_de: "Sprache", action: "set-language", key: "text", kind: ui::InputKind::Text, value: snapshot.language.clone().unwrap_or_default(), numbers: Vec::new(), text: None, object_key: Some(String::new()) },
        placed("pdf-page-width", "Page width", "Seitenbreite", "set-page-size", "width", width, &[("height", height)]),
        placed("pdf-page-height", "Page height", "Seitenhöhe", "set-page-size", "height", height, &[("width", width)]),
        placed("pdf-page-rotation", "Rotation", "Drehung", "set-page-rotation", "x", rotation, &[]),
        placed("pdf-page-user-unit", "User unit scale", "Maßstab der Benutzereinheit", "set-page-user-unit", "x", user_unit, &[]),
    ]).chain(document_fields(snapshot, index)).collect()
}

pub fn page_boundary_fields(page: &PdfPage) -> impl Iterator<Item = InspectorField> {
    [
        ("pdf-page-media-box", "Media box", "Medienrahmen", "box.media", Some(page.media_box)),
        ("pdf-page-crop-box", "Crop box", "Beschnittrahmen", "box.crop", page.crop_box),
        ("pdf-page-bleed-box", "Bleed box", "Anschnittrahmen", "box.bleed", page.bleed_box),
        ("pdf-page-trim-box", "Trim box", "Endformatrahmen", "box.trim", page.trim_box),
        ("pdf-page-art-box", "Art box", "Objektrahmen", "box.art", page.art_box),
    ].into_iter().map(|(id, label_en, label_de, kind, rect)| InspectorField {
        id, label_en, label_de, action: "set-page-extra", key: "text", kind: ui::InputKind::Text,
        value: rect.map(|coordinates| coordinates.map(|value| value.to_string()).join(" ")).unwrap_or_default(),
        numbers: Vec::new(), text: None, object_key: Some(kind.into()),
    })
}

fn resource_number(id: &'static str, label_en: &'static str, label_de: &'static str, key: &'static str, value: f64, aspect: &str, resource_id: &str) -> InspectorField {
    InspectorField { id, label_en, label_de, action: "set-resource-detail", key, kind: ui::InputKind::Number, value: shown_number(value), numbers: Vec::new(), text: Some(aspect.to_string()), object_key: Some(resource_id.to_string()) }
}

fn resource_text(id: &'static str, label_en: &'static str, label_de: &'static str, value: String, aspect: &str, resource_id: &str) -> InspectorField {
    InspectorField { id, label_en, label_de, action: "set-resource-detail", key: "extra", kind: ui::InputKind::Text, value, numbers: Vec::new(), text: Some(aspect.to_string()), object_key: Some(resource_id.to_string()) }
}

pub fn placed(id: &'static str, label_en: &'static str, label_de: &'static str, action: &'static str, key: &'static str, value: f64, numbers: &[(&'static str, f64)]) -> InspectorField {
    InspectorField { id, label_en, label_de, action, key, kind: ui::InputKind::Number, value: shown_number(value), numbers: numbers.to_vec(), text: None, object_key: None }
}

fn annotation_color_fields(snapshot: &PdfSnapshot, annotation: &PdfAnnotation) -> Vec<InspectorField> {
    let color = annotation_colour_rgb(snapshot, &annotation.color).unwrap_or([0.0; 3]);
    let mut fields = color_fields("set-annotation-style", color, &[]);
    if annotation.color.len() == 4 {
        let labels = [
            ("Red (convert to RGB)", "Rot (in RGB umwandeln)"),
            ("Green (convert to RGB)", "Grün (in RGB umwandeln)"),
            ("Blue (convert to RGB)", "Blau (in RGB umwandeln)"),
        ];
        for (field, (en, de)) in fields.iter_mut().zip(labels) {
            (field.label_en, field.label_de) = (en, de);
        }
    }
    fields
}

fn color_fields(action: &'static str, color: [f64; 3], extra: &[(&'static str, f64)]) -> Vec<InspectorField> {
    let channels = [("red", "Red", "Rot", color[0]), ("green", "Green", "Grün", color[1]), ("blue", "Blue", "Blau", color[2])];
    channels
        .into_iter()
        .map(|(key, en, de, value)| {
            let mut numbers = vec![("red", color[0]), ("green", color[1]), ("blue", color[2])];
            numbers.extend_from_slice(extra);
            let id = match action {
                "set-fill" => match key { "red" => "pdf-object-fill-red", "green" => "pdf-object-fill-green", _ => "pdf-object-fill-blue" },
                "set-annotation-style" => match key { "red" => "pdf-object-color-red", "green" => "pdf-object-color-green", _ => "pdf-object-color-blue" },
                _ => match key { "red" => "pdf-object-stroke-red", "green" => "pdf-object-stroke-green", _ => "pdf-object-stroke-blue" },
            };
            let text = (action == "set-annotation-style").then(|| "color".to_string());
            InspectorField { id, label_en: en, label_de: de, action, key, kind: ui::InputKind::Number, value: shown_number(value), numbers, text, object_key: None }
        })
        .collect()
}

fn annotation_box(id: &'static str, label_en: &'static str, label_de: &'static str, key: &'static str, object: &PageObject) -> InspectorField {
    let value = match key {
        "x" => object.x,
        "y" => object.y,
        "width" => object.width,
        _ => object.height,
    };
    InspectorField { id, label_en, label_de, action: "set-annotation", key, kind: ui::InputKind::Number, value: shown_number(value), numbers: vec![("x", object.x), ("y", object.y), ("width", object.width), ("height", object.height)], text: Some(object.text.clone()), object_key: None }
}

/// 🎛️ One field as a labelled row holding its input; a value too long for an input stays readable.
pub fn field_row(
    page: usize,
    object_id: &str,
    field: &InspectorField,
    controller_id: &str,
    publication_revision: semio_plugin::UiPublicationRevision,
    locale: Locale,
) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    let label = match locale {
        Locale::De => field.label_de,
        Locale::En => field.label_en,
    };
    let admitted = UiText::try_from_str(&field.value).is_some() && field.text.as_deref().is_none_or(|text| UiText::try_from_str(text).is_some());
    if !admitted {
        let value = if field.kind == ui::InputKind::Password { pick_label(locale, "Hidden", "Verborgen") } else { &field.value };
        return value_row(&format!("{}.row", field.id), label, value);
    }
    control_row(field.id, label, field_input(page, object_id, field, controller_id, publication_revision, locale)?)
}

fn field_input(
    page: usize,
    object_id: &str,
    field: &InspectorField,
    controller_id: &str,
    publication_revision: semio_plugin::UiPublicationRevision,
    locale: Locale,
) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    let label = match locale {
        Locale::De => field.label_de,
        Locale::En => field.label_en,
    };
    let mut numbers = field.numbers.clone();
    numbers.retain(|(key, _)| *key != field.key);
    let object_id = field.object_key.as_deref().unwrap_or(object_id);
    let companion = field.text.as_deref().map(|text| (if field.action == "create-annotation" || field.action == "set-document-id" && field.key == "text" { "extra" } else { "text" }, text));
    let texts: Vec<(&str, &str)> = companion.into_iter().chain([("locale", locale.as_str())]).collect();
    let arguments = object_args_with(page, object_id, field.key, &numbers, &texts)?;
    let draft_target = inspector_draft_target(controller_id, field.action, page, object_id, field.key)?;
    let quad = field.action == "set-page-extra" && object_id.starts_with("box.");
    let (kind, shown) = match field.kind {
        ui::InputKind::Number => (ui::InputKind::Text, localized_number(&field.value, locale)),
        other if quad => (other, localized_quad(&field.value, locale)),
        other => (other, field.value.clone()),
    };
    let builder = ui::input(kind)
        .value(inspector_text(&shown)?)
        .commit(inspector_text("blur")?)
        .draft_target(draft_target)
        .publication_revision(publication_revision)
        .try_label(label)
        .map_err(|_| inspector_error("pdf.object.input-label"))?
        .try_id(field.id)
        .map_err(|_| inspector_error("pdf.object.input-id"))?;
    builder.try_on_with(ui::Trigger::Commit, inspector_action(controller_id, field.action)?, arguments).map_err(|_| inspector_error("pdf.object.binding"))?.try_build().map_err(|_| inspector_error("pdf.object.input"))
}

fn inspector_draft_target(controller_id: &str, action_id: &str, page: usize, object_id: &str, field: &str) -> UiAssemblyResult<UiText> {
    inspector_text(&format!(
        "pdf-inspector.v1/{}/{}/{}/{}/{}/{}/{}/{}/{}",
        controller_id.len(),
        controller_id,
        action_id.len(),
        action_id,
        object_id.len(),
        object_id,
        field.len(),
        field,
        page
    ))
    .map_err(|_| inspector_error("pdf.object.draft-target"))
}

pub fn object_args(page: usize, object_id: &str, field: &str, numbers: &[(&str, f64)]) -> UiAssemblyResult<UiValue> {
    object_args_with(page, object_id, field, numbers, &[])
}

/// 🧱 Builds the whole argument map in one pass: the page, object and field, the numeric companions and the text companions (copying a built map again spends the arena's page grant).
pub fn object_args_with(page: usize, object_id: &str, field: &str, numbers: &[(&str, f64)], texts: &[(&str, &str)]) -> UiAssemblyResult<UiValue> {
    let mut entries = vec![("page", UiValue::Number(page_number(page) as f64)), ("object", UiValue::Text(inspector_text(object_id)?)), ("field", UiValue::Text(inspector_text(field)?))];
    for (key, value) in numbers {
        entries.push((key, UiValue::Number(*value)));
    }
    for (key, value) in texts {
        entries.push((key, UiValue::Text(inspector_text(value)?)));
    }
    let mut map = UiMapBuilder::try_new().ok_or_else(|| inspector_error("pdf.object.args"))?;
    for (key, value) in entries {
        map.try_insert(key.to_string(), value).map_err(|_| inspector_error("pdf.object.arg"))?;
    }
    Ok(UiValue::Map(map.finish()))
}

pub fn insert_named_text_arg(arguments: UiValue, key: &str, text: &str) -> UiAssemblyResult<UiValue> {
    let UiValue::Map(map) = arguments else { return Err(inspector_error("pdf.object.args")) };
    let mut rebuilt = UiMapBuilder::try_new().ok_or_else(|| inspector_error("pdf.object.args"))?;
    for (key, value) in map.iter() {
        rebuilt.try_insert(key.as_str().to_string(), value.credited_clone().ok_or_else(|| inspector_error("pdf.object.arg"))?).map_err(|_| inspector_error("pdf.object.arg"))?;
    }
    rebuilt.try_insert(key.to_string(), UiValue::Text(inspector_text(text)?)).map_err(|_| inspector_error("pdf.object.arg"))?;
    Ok(UiValue::Map(rebuilt.finish()))
}

fn inspector_text(value: &str) -> UiAssemblyResult<UiText> {
    UiText::try_from_str(value).ok_or_else(|| inspector_error("pdf.object.text"))
}

fn shown_number(value: f64) -> String {
    format_pdf_number(value, None)
}

fn localized_number(canonical: &str, locale: Locale) -> String {
    parse_pdf_number(canonical, None).map_or_else(|| canonical.to_string(), |value| format_pdf_number(value, Some(locale)))
}

fn localized_quad(canonical: &str, locale: Locale) -> String {
    canonical.split_whitespace().map(|token| token.replace('.', &pdf_decimal_separator(Some(locale)).to_string())).collect::<Vec<_>>().join(" ")
}
#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_stdio_pdf_snapshot_2::standards::v1_7::subsets::base::schema::snapshot::PdfAcroForm;

    fn field(name: &str, flags: u32, kind: PdfFormFieldKind) -> PdfFormField {
        PdfFormField { name: name.into(), flags, kind, alternate_name: None, mapping_name: None, default_appearance: None, quadding: None, widgets: vec![[0, 0]], children: Vec::new(), additional_actions: Vec::new(), extra: Vec::new() }
    }

    #[test]
    fn radio_rows_distinguish_widgets_with_the_same_appearance() {
        use semio_s_artifact_stdio_pdf_snapshot_2::standards::v1_7::subsets::base::schema::snapshot::{PdfAppearance, PdfAppearanceState, PdfPage};
        let mut first = PdfAnnotation::new([2.0, 2.0, 4.0, 4.0], PdfAnnotationKind::Widget { field: Some("Group".into()), highlight: None, characteristics: Vec::new(), action: None, additional_actions: Vec::new() });
        first.appearance = Some(PdfAppearance {
            normal: PdfAppearanceEntry::States { states: vec![
                PdfAppearanceState { state: "Yes".into(), form: "On".into() },
                PdfAppearanceState { state: "Off".into(), form: "Off".into() },
            ] },
            rollover: None,
            down: None,
        });
        first.appearance_state = Some("Off".into());
        let mut second = first.clone();
        second.appearance_state = Some("Yes".into());
        let mut page = PdfPage::new(100.0, 100.0);
        page.annotations = vec![first, second];
        let mut group = field("Group", 1 << 15, PdfFormFieldKind::Button { value: Some("Yes".into()), default_value: None, options: Vec::new() });
        group.widgets.push([0, 1]);
        let snapshot = PdfSnapshot { pages: vec![page], acro_form: Some(PdfAcroForm { fields: vec![group], ..Default::default() }), ..Default::default() };
        let widget = &snapshot.pages[0].annotations[0];
        let english = fill_rows(&snapshot, widget, [0, 0], "Group", Locale::En);
        assert!(matches!(english.as_slice(), [
            ObjectRow::Choice(FormChoiceRow { label: first, selected: false, target: PdfFormFillTarget::RadioWidget([0, 0]), .. }),
            ObjectRow::Choice(FormChoiceRow { label: second, selected: true, target: PdfFormFillTarget::RadioWidget([0, 1]), .. }),
            ObjectRow::Choice(FormChoiceRow { label: clear, selected: false, value, target: PdfFormFillTarget::Field, .. }),
        ] if first == "Yes (option 1)" && second == "Yes (option 2)" && clear == "No selection" && value == "Off"));
        let german = fill_rows(&snapshot, widget, [0, 0], "Group", Locale::De);
        assert!(matches!(german.get(1), Some(ObjectRow::Choice(FormChoiceRow { label, selected: true, target: PdfFormFillTarget::RadioWidget([0, 1]), .. })) if label == "Yes (Option 2)"));
    }

    #[test]
    fn read_only_widget_shows_value_and_refuses_ambiguous_mismatched_and_password_rows() {
        let datum = || PdfFormFieldKind::Text { value: Some("example".into()), default_value: None, max_length: None, rich_value: None };
        let widget = PdfAnnotation::new([2.0, 2.0, 4.0, 4.0], PdfAnnotationKind::Widget { field: Some("Group.Value".into()), highlight: None, characteristics: Vec::new(), action: None, additional_actions: Vec::new() });
        let mut group = field("Group", 0, PdfFormFieldKind::Container);
        group.children.push(field("Value", 1, datum()));
        let mut snapshot = PdfSnapshot { acro_form: Some(PdfAcroForm { fields: vec![group], ..Default::default() }), ..Default::default() };
        let rows = |source: &PdfSnapshot, slot, locale| fill_rows(source, &widget, slot, "Group.Value", locale);
        let english = rows(&snapshot, [0, 0], Locale::En);
        assert!(matches!(english.as_slice(), [ObjectRow::Value { label: "Field value (read only)", value, .. }] if value.as_str() == "example"));
        assert!(rows(&snapshot, [0, 1], Locale::En).is_empty());

        snapshot.acro_form.as_mut().unwrap().field_mut("Group.Value").unwrap().flags = 1 | (1 << 13);
        let german = rows(&snapshot, [0, 0], Locale::De);
        assert!(matches!(german.as_slice(), [ObjectRow::Value { label: "Feldwert (schreibgeschützt)", value, .. }] if value.as_str() == "Verborgen"));

        snapshot.acro_form.as_mut().unwrap().field_mut("Group.Value").unwrap().flags = 0;
        assert!(matches!(rows(&snapshot, [0, 0], Locale::En).as_slice(), [ObjectRow::Field(input)] if input.action == "fill-form-field"));

        snapshot.acro_form.as_mut().unwrap().fields.push(field("Group.Value", 1, datum()));
        assert!(rows(&snapshot, [0, 0], Locale::En).is_empty());
        assert!(snapshot.acro_form.as_mut().unwrap().field_mut("Group.Value").is_none());
    }
}
//#endregion 🔎️Inspector
