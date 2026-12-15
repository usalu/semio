//! 🎬️ PDF page editor actions: action payloads turned into mutations, the page edit emission and the pointer interaction.

use super::*;

//#region 🎬️Actions
/// 🧾 Reads a page-edit action into a replayable payload.
pub fn edit_from_action(action: &str, args: Option<&semio_framework_value::DslValue>) -> Result<PdfPageEdit, Fault> {
    if !is_page_action(action) {
        return Err(fault(format!("unknown pdf page action '{action}'")));
    }
    let page_number = || req_page(args, "page").map(Some);
    let object_id = || req_text(args, "object");
    let text_value = || req_text(args, "text");
    let (page, object, text, extra, x, y, width, height, red, green, blue) = match action {
        view if is_view_action(view) => (opt_page(args, "page"), String::new(), text_arg(args, "text"), String::new(), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "presence-pointer" => (opt_page(args, "page"), String::new(), String::new(), String::new(), opt_num(args, "x", 0.0), opt_num(args, "y", 0.0), 0.0, 0.0, 0.0, 0.0, 0.0),
        "presence-caret" => (None, text_arg(args, "object"), String::new(), String::new(), opt_num(args, "offset", 0.0), opt_num(args, "anchor", opt_num(args, "offset", 0.0)), 0.0, 0.0, 0.0, 0.0, 0.0),
        "presence-pointer-leave" | "presence-caret-clear" => (None, String::new(), String::new(), String::new(), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "move-page" => (Some(req_page(args, "page").or_else(|error| text_arg(args, "page").trim().parse().map_err(|_| error))?), String::new(), String::new(), String::new(), req_num(args, "x")?, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "set-font-size" => (page_number()?, object_id()?, String::new(), String::new(), 0.0, 0.0, 0.0, req_num(args, "size")?, 0.0, 0.0, 0.0),
        "set-text" => (page_number()?, object_id()?, text_value()?, String::new(), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "move" => (page_number()?, object_id()?, String::new(), String::new(), req_num(args, "x")?, req_num(args, "y")?, 0.0, 0.0, 0.0, 0.0, 0.0),
        "delete" => (page_number()?, object_id()?, String::new(), String::new(), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "remove-page" => (page_number()?, String::new(), String::new(), String::new(), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "resize" => (page_number()?, object_id()?, String::new(), String::new(), req_num(args, "x")?, req_num(args, "y")?, req_num(args, "width")?, req_num(args, "height")?, 0.0, 0.0, 0.0),
        "insert-rectangle" | "insert-line" => (page_number()?, String::new(), String::new(), String::new(), req_num(args, "x")?, req_num(args, "y")?, req_num(args, "width")?, req_num(args, "height")?, opt_num(args, "red", 0.0), opt_num(args, "green", 0.0), opt_num(args, "blue", 0.0)),
        "set-fill" => (page_number()?, object_id()?, String::new(), String::new(), 0.0, 0.0, 0.0, 0.0, req_num(args, "red")?, req_num(args, "green")?, req_num(args, "blue")?),
        "set-stroke" => (page_number()?, object_id()?, String::new(), String::new(), 0.0, 0.0, req_num(args, "width")?, 0.0, req_num(args, "red")?, req_num(args, "green")?, req_num(args, "blue")?),
        "insert-text" => (page_number()?, String::new(), text_value()?, String::new(), req_num(args, "x")?, req_num(args, "y")?, 0.0, req_num(args, "height")?, opt_num(args, "red", 0.0), opt_num(args, "green", 0.0), opt_num(args, "blue", 0.0)),
        "insert-image" | "insert-page" | "set-page-size" => (page_number()?, String::new(), String::new(), String::new(), opt_num(args, "x", 0.0), opt_num(args, "y", 0.0), req_num(args, "width")?, req_num(args, "height")?, 0.0, 0.0, 0.0),
        "set-info" => {
            let mut fields = serde_json::Map::new();
            if let Some(semio_framework_value::DslValue::Object(entries)) = args {
                let directed = text_arg(args, "field");
                for key in ["text", "extra", "object"] {
                    if directed == key || entries.iter().any(|(name, _)| name == key) {
                        fields.insert(key.into(), Value::String(req_text(args, key)?));
                    }
                }
            }
            return Ok(PdfPageEdit { action: action.into(), payload: Value::Object(fields).to_string() });
        }
        "set-annotation" => (page_number()?, object_id()?, text_value()?, String::new(), req_num(args, "x")?, req_num(args, "y")?, req_num(args, "width")?, req_num(args, "height")?, 0.0, 0.0, 0.0),
        "set-image" => (page_number()?, object_id()?, text_value()?, String::new(), 0.0, 0.0, req_num(args, "width")?, req_num(args, "height")?, 0.0, 0.0, 0.0),
        "set-font" => (page_number()?, object_id()?, text_value()?, String::new(), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "set-outline" => (page_number()?, String::new(), text_value()?, String::new(), opt_num(args, "x", -1.0), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "set-page-rotation" | "set-page-user-unit" => (page_number()?, String::new(), String::new(), String::new(), req_num(args, "x")?, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "set-page-box" => (page_number()?, text_value()?, String::new(), String::new(), req_num(args, "x")?, req_num(args, "y")?, req_num(args, "width")?, req_num(args, "height")?, 0.0, 0.0, 0.0),
        "set-language" | "set-page-layout" | "set-page-mode" | "set-metadata" => (None, String::new(), text_value()?, String::new(), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "set-optional-content" => (None, object_id()?, text_value()?, String::new(), opt_num(args, "x", 1.0), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "set-embedded-file" => (None, object_id()?, text_arg(args, "text"), text_arg(args, "extra"), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "remove-embedded-file" | "remove-named-destination" => (None, object_id()?, String::new(), String::new(), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "set-named-destination" => (page_number()?, object_id()?, String::new(), String::new(), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "set-page-label" => (page_number()?, String::new(), text_arg(args, "text"), text_arg(args, "extra"), opt_num(args, "x", 1.0), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "set-mark-info" => (None, String::new(), String::new(), String::new(), opt_num(args, "x", 0.0), opt_num(args, "y", 0.0), opt_num(args, "width", 0.0), 0.0, 0.0, 0.0, 0.0),
        "set-viewer-preferences" => {
            let key = object_id()?;
            let (text, value) = viewer_preference_input(args, &key)?;
            (None, key, text, String::new(), value, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
        }
        "set-info-field" => (None, text_arg(args, "object"), text_arg(args, "text"), String::new(), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "set-page-extra" => (page_number()?, text_arg(args, "object"), page_extra_text(args)?, text_arg(args, "extra"), opt_num(args, "x", 0.0), opt_num(args, "y", 0.0), 0.0, 0.0, 0.0, 0.0, 0.0),
        "set-annotation-style" => (page_number()?, object_id()?, text_value()?, text_arg(args, "extra"), opt_num(args, "x", 0.0), 0.0, 0.0, 0.0, opt_num(args, "red", 0.0), opt_num(args, "green", 0.0), opt_num(args, "blue", 0.0)),
        "set-annotation-border" => (page_number()?, object_id()?, text_arg(args, "text"), text_arg(args, "extra"), opt_num(args, "x", 0.0), opt_num(args, "y", -1.0), opt_num(args, "width", 0.0), 0.0, 0.0, 0.0, 0.0),
        "set-annotation-markup" => (page_number()?, object_id()?, text_value()?, text_arg(args, "extra"), opt_num(args, "x", 0.0), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "set-form-settings" => (None, text_arg(args, "object"), text_arg(args, "text"), text_arg(args, "extra"), opt_num(args, "x", 0.0), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "set-extra-entry" => (None, text_arg(args, "object"), text_arg(args, "text"), text_arg(args, "extra"), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "set-annotation-kind" => (page_number()?, object_id()?, text_value()?, text_arg(args, "extra"), opt_num(args, "x", 0.0), opt_num(args, "y", 0.0), opt_num(args, "width", 0.0), opt_num(args, "height", 0.0), opt_num(args, "red", 0.0), opt_num(args, "green", 0.0), opt_num(args, "blue", 0.0)),
        "set-field-data" => (None, object_id()?, text_value()?, text_arg(args, "extra"), opt_num(args, "x", 0.0), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "set-resource-detail" => (None, object_id()?, text_value()?, text_arg(args, "extra"), opt_num(args, "x", 0.0), opt_num(args, "y", 0.0), opt_num(args, "width", 0.0), opt_num(args, "height", 0.0), opt_num(args, "red", 0.0), opt_num(args, "green", 0.0), opt_num(args, "blue", 0.0)),
        "set-encryption" => (None, text_arg(args, "object"), text_arg(args, "text"), text_arg(args, "extra"), opt_num(args, "x", -1.0), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "set-output-intent" | "set-form-field" | "set-document-id" => (None, text_arg(args, "object"), text_arg(args, "text"), text_arg(args, "extra"), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "set-open-action" => (open_action_page(args)?, text_arg(args, "object"), text_arg(args, "text"), String::new(), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "set-font-reference" => (None, object_id()?, text_value()?, text_arg(args, "extra"), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "set-graphics-state" => (None, object_id()?, text_arg(args, "text"), String::new(), req_num(args, "x")?, req_num(args, "y")?, 0.0, 0.0, 0.0, 0.0, 0.0),
        "set-pattern" => (None, object_id()?, text_arg(args, "text"), String::new(), opt_num(args, "x", 0.0), opt_num(args, "y", 0.0), opt_num(args, "width", 8.0), opt_num(args, "height", 8.0), 0.0, 0.0, 0.0),
        "set-color-space" => (None, object_id()?, text_value()?, text_arg(args, "extra"), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "set-properties" => (None, object_id()?, text_value()?, text_arg(args, "extra"), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "set-font-metrics" => (None, object_id()?, text_arg(args, "text"), text_arg(args, "extra"), opt_num(args, "x", -1.0), opt_num(args, "y", 0.0), 0.0, 0.0, 0.0, 0.0, 0.0),
        "set-image-mask" | "set-catalog-entry" | "set-trailer-entry" => (None, object_id()?, text_arg(args, "text"), text_arg(args, "extra"), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "set-form-content" => (None, object_id()?, text_arg(args, "text"), String::new(), opt_num(args, "x", 0.0), opt_num(args, "y", 0.0), opt_num(args, "width", 8.0), opt_num(args, "height", 8.0), 0.0, 0.0, 0.0),
        "set-page-transition" => (page_number()?, String::new(), text_arg(args, "text"), text_arg(args, "extra"), opt_num(args, "x", 0.0), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "set-annotation-appearance" => (page_number()?, object_id()?, text_arg(args, "text"), String::new(), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "set-glyph" => (None, object_id()?, text_value()?, String::new(), opt_num(args, "x", 0.0), opt_num(args, "y", 0.0), opt_num(args, "width", 10.0), opt_num(args, "height", 10.0), 0.0, 0.0, 0.0),
        "set-indirect-object" => (None, String::new(), text_arg(args, "text"), String::new(), req_num(args, "x")?, opt_num(args, "y", 0.0), 0.0, 0.0, 0.0, 0.0, 0.0),
        "set-mesh-reference" => (None, object_id()?, text_arg(args, "text"), text_arg(args, "extra"), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "set-entry" => (None, object_id()?, text_arg(args, "text"), text_arg(args, "extra"), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "create-annotation" => (page_number()?, object_id()?, text_arg(args, "text"), text_arg(args, "extra"), opt_num(args, "x", 0.0), opt_num(args, "y", 0.0), opt_num(args, "width", 0.0), opt_num(args, "height", 0.0), opt_num(args, "red", -1.0), opt_num(args, "green", -1.0), opt_num(args, "blue", -1.0)),
        "fill-form-field" => (None, object_id()?, text_arg(args, "text"), String::new(), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "replace-page" | "merge-document" => (page_number()?, String::new(), text_arg(args, "payload"), text_arg(args, "extra"), 0.0, 0.0, opt_num(args, "width", 0.0), opt_num(args, "height", 0.0), 0.0, 0.0, 0.0),
        "replace-page-pick" | "merge-pick" => (page_number()?, String::new(), String::new(), text_arg(args, "extra"), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "extract-pages" => (None, String::new(), String::new(), text_arg(args, "extra"), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "canvasPointerDown" | "canvasPointerMove" | "canvasPointerUp" => (None, String::new(), String::new(), if pointer_extend(args) { "shift".into() } else { String::new() }, opt_num(args, "worldX", opt_num(args, "x", 0.0)), opt_num(args, "worldY", opt_num(args, "y", 0.0)), 0.0, 0.0, 0.0, 0.0, 0.0),
        _ => return Err(fault(format!("unknown pdf page action '{action}'"))),
    };
    Ok(payload_edit(action, page, object, text, extra, x, y, width, height, red, green, blue))
}

/// 🎚️ Requires the value appropriate to the preference. An explicit empty text clears a text preference.
fn viewer_preference_input(args: Option<&semio_framework_value::DslValue>, key: &str) -> Result<(String, f64), Fault> {
    const TEXT_KEYS: [&str; 9] = ["nonFullScreenPageMode", "printPageRange", "direction", "viewArea", "viewClip", "printArea", "printClip", "printScaling", "duplex"];
    if TEXT_KEYS.contains(&key) { Ok((req_text(args, "text")?, opt_num(args, "x", 0.0))) } else { Ok((String::new(), req_num(args, "x")?)) }
}

/// 📄️ The one-based destination page of an open action: only the `page` kind carries one, and it must be given.
fn open_action_page(args: Option<&semio_framework_value::DslValue>) -> Result<Option<u32>, Fault> {
    if text_arg(args, "object") == "page" { req_page(args, "page").map(Some) } else { Ok(opt_page(args, "page")) }
}

fn page_extra_text(args: Option<&semio_framework_value::DslValue>) -> Result<String, Fault> {
    let text = text_arg(args, "text");
    if text_arg(args, "object").starts_with("box.") { canonical_quad(&text, typed_locale(args, "text")) } else { Ok(text) }
}

/// 🧮 The page slots an action may address: every page, and one past the last where the action inserts pages.
pub fn page_slots(snapshot: &PdfSnapshot, action: &str) -> usize {
    snapshot.pages.len() + usize::from(matches!(action, "insert-page" | "merge-pick" | "merge-document"))
}

/// 🧬 Applies a replayable page edit to the typed document.
pub fn apply_payload(snapshot: &PdfSnapshot, action: &str, payload: &str) -> Result<Vec<PdfMutation>, Fault> {
    let value: Value = serde_json::from_str(payload).map_err(|error| fault(error.to_string()))?;
    let page = match value.get("page").and_then(Value::as_u64) {
        Some(number) => resolve_page(page_slots(snapshot, action), number)?,
        None => 0,
    };
    let object = value.get("object").and_then(Value::as_str).unwrap_or("").to_string();
    let text = value.get("text").and_then(Value::as_str).unwrap_or("").to_string();
    let extra = value.get("extra").and_then(Value::as_str).unwrap_or("").to_string();
    let x = json_f64(&value, "x");
    let y = json_f64(&value, "y");
    let width = json_f64(&value, "width");
    let height = json_f64(&value, "height");
    let red = json_f64(&value, "red");
    let green = json_f64(&value, "green");
    let blue = json_f64(&value, "blue");
    match action {
        "set-info" => {
            let mut info = snapshot.info.clone();
            for (key, field) in [("text", &mut info.title), ("extra", &mut info.author), ("object", &mut info.subject)] {
                if let Some(input) = value.get(key).and_then(Value::as_str) {
                    *field = none_if_empty(input);
                }
            }
            Ok(vec![PdfMutation::SetInfo(SetInfo { info })])
        }
        "insert-page" => {
            let mut mutations = vec![PdfMutation::InsertPage(InsertPage { index: page, page: PdfPage::new(width.max(1.0), height.max(1.0)) })];
            mutations.extend(retarget_pages(snapshot, &insert_page_map(page, 1)));
            Ok(mutations)
        }
        "remove-page" => {
            let mut mutations = vec![PdfMutation::RemovePage(RemovePage { index: page })];
            mutations.extend(retarget_pages(snapshot, &remove_page_map(page)));
            Ok(mutations)
        }
        "move-page" => {
            let to = resolve_page(snapshot.pages.len(), x.max(0.0).round() as u64)?;
            let mut mutations = vec![PdfMutation::MovePage(MovePage { from: page, to })];
            mutations.extend(retarget_pages(snapshot, &move_page_map(page, to, snapshot.pages.len())));
            Ok(mutations)
        }
        "set-page-size" => {
            let target = &snapshot.pages[page];
            let [left, bottom, ..] = target.media_box;
            let media_box = [left, bottom, left + width.max(1.0), bottom + height.max(1.0)];
            Ok(vec![PdfMutation::SetPageMediaBox(SetPageMediaBox { index: page, media_box })])
        }
        "insert-text" | "insert-rectangle" | "insert-line" | "insert-image" => insert_object(snapshot, action, page, x, y, width, height, red, green, blue, &text),
        "set-image" => replace_image_samples(snapshot, &object, width, height, &text),
        "set-font" => set_font_of_text(snapshot, &object, &text),
        "set-outline" => set_outline(snapshot, page, x, &text),
        "set-page-rotation" => set_page_rotation(snapshot, page, x),
        "set-page-box" => set_page_box(snapshot, page, &object, x, y, width, height),
        "set-page-user-unit" => set_page_user_unit(snapshot, page, x),
        "set-language" => Ok(vec![PdfMutation::SetLanguage(SetLanguage { language: none_if_empty(&text) })]),
        "set-page-layout" => Ok(vec![PdfMutation::SetPageLayout(SetPageLayout { layout: page_layout(&text)? })]),
        "set-page-mode" => Ok(vec![PdfMutation::SetPageMode(SetPageMode { mode: page_mode(&text)? })]),
        "set-optional-content" => set_optional_content(snapshot, &object, &text, x),
        "set-embedded-file" => set_embedded_file(snapshot, &object, &text, &extra),
        "remove-embedded-file" => existing_named(snapshot.embedded_files.iter().any(|file| file.id == object), &object, "an embedded file needs an id").map(|id| vec![PdfMutation::RemoveEmbeddedFile(RemoveEmbeddedFile { id })]),
        "set-named-destination" => set_named_destination(&object, page),
        "remove-named-destination" => existing_named(snapshot.named_destinations.iter().any(|item| item.name == object), &object, "a named destination needs a name").map(|name| vec![PdfMutation::RemoveNamedDestination(RemoveNamedDestination { name })]),
        "set-page-label" => set_page_label(snapshot, page, &text, &extra, x),
        "set-mark-info" => Ok(set_mark_info(x, y, width)),
        "set-metadata" => Ok(vec![PdfMutation::SetMetadata(SetMetadata { xmp: none_if_empty(&text) })]),
        "set-viewer-preferences" => set_viewer_preference(snapshot, &object, &text, x),
        "set-info-field" => set_info_field(snapshot, &object, &text),
        "set-page-extra" => set_page_extra(snapshot, page, &object, &text, &extra, x, y),
        "set-annotation-style" => set_annotation_style(snapshot, page, &object, &text, &extra, red, green, blue, x),
        "set-annotation-border" => set_annotation_border(snapshot, page, &object, &text, &extra, x, y, width),
        "set-annotation-markup" => set_annotation_markup(snapshot, page, &object, &text, &extra, x),
        "set-form-settings" => set_form_settings(snapshot, &object, &text, &extra, x),
        "set-extra-entry" => set_extra_entry(snapshot, &object, &extra, &text),
        "set-annotation-kind" => set_annotation_kind(snapshot, page, &object, &text, &extra, x, y, width, height, red, green, blue),
        "set-field-data" => set_field_data(snapshot, &object, &text, &extra, x),
        "set-resource-detail" => set_resource_detail(snapshot, &object, &text, &extra, x, y, width, height, red, green, blue),
        "set-encryption" => set_encryption(&text, &extra, &object, x),
        "set-output-intent" => set_output_intent(snapshot, &object, &text, &extra),
        "set-form-field" => set_form_field(snapshot, &object, &text, &extra),
        "set-open-action" => set_open_action(&object, &text, page),
        "set-document-id" => Ok(set_document_id(&text, &extra)),
        "set-font-reference" => set_font_program(snapshot, &object, &text, &extra),
        "set-graphics-state" => set_graphics_state(snapshot, &object, &text, x, y),
        "set-pattern" => set_pattern(snapshot, &object, &text, x, y, width, height),
        "set-color-space" => set_color_space(snapshot, &object, &text, &extra),
        "set-properties" => set_properties(snapshot, &object, &text, &extra),
        "set-font-metrics" => set_font_metrics(snapshot, &object, &text, &extra, x, y),
        "set-image-mask" => set_image_mask(snapshot, &object, &text, &extra),
        "set-form-content" => set_form_content(snapshot, &object, &text, x, y, width, height),
        "set-page-transition" => set_page_transition(snapshot, page, &text, &extra, x),
        "set-catalog-entry" => free_entry_key("catalog", &object).and_then(|()| set_named_object(&object, &text, "a catalog entry needs a key", |key| PdfMutation::RemoveCatalogEntry(RemoveCatalogEntry { key }), |key, value| PdfMutation::SetCatalogEntry(SetCatalogEntry { key, value, index: None }))),
        "set-trailer-entry" => free_entry_key("trailer", &object).and_then(|()| set_named_object(&object, &text, "a trailer entry needs a key", |key| PdfMutation::RemoveTrailerEntry(RemoveTrailerEntry { key }), |key, value| PdfMutation::SetTrailerEntry(SetTrailerEntry { key, value, index: None }))),
        "set-annotation-appearance" => set_annotation_appearance(snapshot, page, &object, &text),
        "set-glyph" => set_glyph(snapshot, &object, &text, x, y, width, height),
        "set-indirect-object" => set_indirect_object(snapshot, x, y, &text),
        "set-mesh-reference" => set_mesh_reference(snapshot, &object, &text, &extra),
        "set-annotation" => edit_annotation(snapshot, page, &object, &text, x, y, width, height),
        "set-entry" => set_entry(snapshot, &object, &extra, &text),
        "create-annotation" => create_annotation(snapshot, page, &object, &text, &extra, x, y, width, height, [red, green, blue]),
        "fill-form-field" => fill_form_field(snapshot, &object, &text),
        "replace-page" => replace_page_with(snapshot, page, &text, &extra, width, height),
        "merge-document" => merge_document(snapshot, page, &text, &extra),
        "replace-page-pick" | "merge-pick" | "extract-pages" | "canvasPointerDown" | "canvasPointerMove" | "canvasPointerUp" => Ok(Vec::new()),
        _ => edit_object(snapshot, action, &object, x, y, width, height, red, green, blue, &text),
    }
}

/// 🖱️ A page edit, or a canvas hit that redispatches selection and leaves the PDF unchanged.
pub fn emit_page_edit(snapshot: &PdfSnapshot, action: &str, payload: &str) -> Result<semio_plugin::Emit<PdfMutation>, Fault> {
    match action {
        "canvasPointerMove" | "canvasPointerUp" => Ok(semio_plugin::Emit::default()),
        "canvasPointerDown" => {
            let effect = pointer_down_effect(snapshot, payload)?;
            Ok(semio_plugin::Emit::effect(effect))
        }
        "replace-page-pick" | "merge-pick" => {
            let value: Value = serde_json::from_str(payload).map_err(|error| fault(error.to_string()))?;
            let number = value.get("page").and_then(Value::as_u64).unwrap_or(0);
            resolve_page(page_slots(snapshot, action), number)?;
            let selection = value.get("extra").and_then(Value::as_str).unwrap_or("");
            Ok(semio_plugin::Emit { effects: vec![pick_source_effect(if action == "merge-pick" { "merge-document" } else { "replace-page" }, number, selection)], ..Default::default() })
        }
        "extract-pages" => {
            let value: Value = serde_json::from_str(payload).map_err(|error| fault(error.to_string()))?;
            let selection = value.get("extra").and_then(Value::as_str).unwrap_or("");
            Ok(semio_plugin::Emit { effects: extract_effects(snapshot, selection)?, ..Default::default() })
        }
        _ => {
            let mutations = apply_payload(snapshot, action, payload)?;
            Ok(semio_plugin::Emit { artifact_mutations: mutations, ..Default::default() })
        }
    }
}

/// 🎯 Declares the page-object selection domain, points the page window, the Object window, the text layer and the thumbnail strip at it (a selection verb repaints only the windows that declare its domain, and one dispatched from a window that declares none faults `interaction.window-without-selection`, so the Object pane follows a pick made in the text layer or a thumbnail) and puts the framework's interaction verbs on the app roster, which the builder's own injection cannot do for a domain installed after the build: without `interactionSelect` on the roster, a keyboard pick on a thumbnail row is dropped as undeclared.
pub fn install_object_interaction(definition: &mut semio_plugin::AppDefinition) {
    definition.interactions.push(semio_plugin::InteractionDefinition {
        id: OBJECT_DOMAIN.into(),
        label: LocalizedLabel::native("Objects", "Objekte"),
        granularities: vec![semio_plugin::GranularityDefinition { id: "object".into(), label: LocalizedLabel::native("Object", "Objekt"), icon_id: "square".into() }],
        hierarchy: semio_plugin::HierarchyProvider::Topology,
        hover: semio_plugin::HoverSpec::default(),
        selection: semio_plugin::SelectionSpec {
            modes: vec![semio_plugin::SelectionMode::Multiple, semio_plugin::SelectionMode::Single],
            methods: vec![semio_plugin::SelectionMethod::Pick],
            merges: vec![semio_plugin::MergeMode::Replace, semio_plugin::MergeMode::Invertive],
            transitive: false,
            broadcast: true,
        },
    });
    for window in definition.window_kinds.iter_mut() {
        if window.id == WINDOW_KIND_ID || window.id == INSPECTOR_WINDOW_KIND_ID || window.id == TEXT_LAYER_WINDOW_KIND_ID || window.id == THUMBNAILS_WINDOW_KIND_ID {
            window.interactions = vec![semio_plugin::InteractionRef::new(OBJECT_DOMAIN)];
        }
    }
    for action in semio_plugin::interaction_action_definitions(definition) {
        if !definition.actions.iter().any(|declared| declared.id == action.id) {
            definition.actions.push(action);
        }
    }
}

/// 🗺️ The selectable nodes of the object domain: every page's paper with its objects as children, in reading order, so `selectAll` and range picks have something to enumerate (a `Flat` domain has no topology) and a pick of a paper id is still a member.
pub fn object_topology(snapshot: &PdfSnapshot) -> semio_plugin::InteractionTopology {
    let node = |id: String, parent: Option<String>| semio_plugin::TopologyNode { id, granularity: "object".into(), parent };
    let mut ordered = Vec::new();
    let mut all = objects(snapshot).into_iter().peekable();
    for page in 0..snapshot.pages.len() {
        let paper = format!("p{page}:paper");
        ordered.push(node(paper.clone(), None));
        while all.peek().is_some_and(|object| object.page == page) {
            let Some(object) = all.next() else { break };
            ordered.push(node(object.id, Some(paper.clone())));
        }
    }
    semio_plugin::InteractionTopology { domains: std::collections::BTreeMap::from([(OBJECT_DOMAIN.to_string(), semio_plugin::DomainTopology { ordered })]) }
}

fn pointer_down_effect(snapshot: &PdfSnapshot, payload: &str) -> Result<semio_plugin::Effect, Fault> {
    let value: Value = serde_json::from_str(payload).map_err(|error| fault(error.to_string()))?;
    let extend = value.get("extra").and_then(Value::as_str) == Some("shift") || value.get("shift").and_then(Value::as_bool).unwrap_or(false) || json_f64(&value, "shift") >= 0.5;
    let merge = if extend { "invertive" } else { "replace" };
    let (x, y) = (json_f64(&value, "x"), json_f64(&value, "y"));
    let target = hit_test(snapshot, x, y).or_else(|| {
        page_viewports(snapshot).position(|viewport| viewport.contains(x, y)).map(|page| format!("p{page}:paper"))
    });
    Ok(match target {
        Some(id) => select_effect(&id, merge),
        None => semio_plugin::Effect::DispatchAction { req: semio_plugin::RequestId(113), action: semio_plugin::CLEAR_SELECTION_ACTION_ID.into(), args: None, delay_ms: 0 },
    })
}

fn select_effect(id: &str, merge: &str) -> semio_plugin::Effect {
    semio_plugin::Effect::DispatchAction {
        req: semio_plugin::RequestId(115),
        action: semio_plugin::INTERACTION_SELECT_ACTION_ID.into(),
        args: Some(semio_framework_value::DslValue::from(json!({ "domainId": OBJECT_DOMAIN, "targets": json!([{ "granularity": "object", "id": id }]).to_string(), "merge": merge, "method": "pick" }))),
        delay_ms: 0,
    }
}

fn pointer_extend(args: Option<&semio_framework_value::DslValue>) -> bool {
    let Some(semio_framework_value::DslValue::Object(entries)) = args else { return false };
    entries.iter().any(|(key, value)| {
        (key == "shift" || key == "ctrl" || key == "meta") && match value {
            semio_framework_value::DslValue::Bool(flag) => *flag,
            semio_framework_value::DslValue::Number(number) => number.as_f64() >= 0.5,
            semio_framework_value::DslValue::String(text) => text == "true" || text == "1",
            _ => false,
        }
    })
}
//#endregion 🎬️Actions
