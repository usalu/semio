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
        "set-alt-text" => (None, object_id()?, text_arg(args, "text"), String::new(), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        SHOW_PAGE_RANGE => {
            let mut fields = serde_json::Map::new();
            for key in ["y", "height", "revision"] { fields.insert(key.into(), json!(req_num(args, key)?)); }
            if let Some(semio_framework_value::DslValue::Object(entries)) = args {
                for key in ["zoom", "layoutZoom"] {
                    if entries.iter().any(|(name, _)| name == key) { fields.insert(key.into(), json!(req_num(args, key)?)); }
                }
            }
            return Ok(PdfPageEdit { action: action.into(), payload: Value::Object(fields).to_string() });
        }
        CONTINUE_FIND => {
            let text = req_text(args, "text")?;
            FindContinuation::from_wire(&text).ok_or_else(|| invalid_find_argument("text"))?;
            return Ok(PdfPageEdit { action: action.into(), payload: json!({ "text": text }).to_string() });
        }
        view if is_view_action(view) => (opt_page(args, "page"), text_arg(args, "object"), text_arg(args, "text"), text_arg(args, "extra"), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "presence-pointer" => (opt_page(args, "page"), String::new(), String::new(), String::new(), opt_num(args, "x", 0.0), opt_num(args, "y", 0.0), 0.0, 0.0, 0.0, 0.0, 0.0),
        "presence-caret" => (None, text_arg(args, "object"), String::new(), String::new(), opt_num(args, "offset", 0.0), opt_num(args, "anchor", opt_num(args, "offset", 0.0)), 0.0, 0.0, 0.0, 0.0, 0.0),
        "presence-pointer-leave" | "presence-caret-clear" => (None, String::new(), String::new(), String::new(), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "move-page" => (Some(req_page(args, "page").or_else(|error| text_arg(args, "page").trim().parse().map_err(|_| error))?), String::new(), String::new(), String::new(), req_num(args, "x")?, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "set-font-size" => (page_number()?, object_id()?, String::new(), String::new(), 0.0, 0.0, 0.0, req_num(args, "size")?, 0.0, 0.0, 0.0),
        "arrange-objects" => (page_number()?, object_id()?, text_value()?, String::new(), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "save-image" => (page_number()?, object_id()?, String::new(), String::new(), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "set-text-style" => (page_number()?, object_id()?, text_value()?, String::new(), req_num(args, "x")?, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "set-text-block" => (page_number()?, object_id()?, text_value()?, String::new(), 0.0, 0.0, opt_num(args, "width", 0.0), 0.0, 0.0, 0.0, 0.0),
        "replace-match" => {
            let hit = ReplaceMatchArgs {
                page: req_page(args, "page")?,
                object: object_id()?,
                text: replacement_text_arg(args)?,
                extra: req_text(args, "extra")?,
                x: find_case_arg(args)?,
                y: replace_match_offset(Some(req_num(args, "y")?))?,
                source_instance: find_source_instance(args)?,
                source_document: read_find_source_text(args, "sourceDocument")?,
                source_revision: read_find_source_text(args, "sourceRevision")?,
            };
            validate_find_target_page(Some(u64::from(hit.page)), &hit.object)?;
            if !valid_find_revision(&hit.source_revision) { return Err(invalid_find_argument("sourceRevision")); }
            let payload = serde_json::to_string(&hit).map_err(|error| fault(error.to_string()))?;
            return Ok(PdfPageEdit { action: action.into(), payload });
        }
        "replace-all" => {
            let object = req_text(args, "object")?;
            if !matches!(object.as_str(), "en" | "de") { return Err(invalid_find_argument("object")); }
            let replace = ReplaceAllArgs {
                text: replacement_text_arg(args)?,
                extra: req_text(args, "extra")?,
                object,
                x: f64::from(find_case_arg(args)?),
                layers: optional_find_layers(args)?,
                hidden: include_hidden_arg(args)?,
                source_instance: find_source_instance(args)?,
                source_document: read_find_source_text(args, "sourceDocument")?,
                source_revision: read_find_source_text(args, "sourceRevision")?,
            };
            if !valid_find_revision(&replace.source_revision) { return Err(invalid_find_argument("sourceRevision")); }
            let payload = serde_json::to_string(&replace).map_err(|error| fault(error.to_string()))?;
            return Ok(PdfPageEdit { action: action.into(), payload });
        }
        "set-text" => (page_number()?, object_id()?, text_value()?, String::new(), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "move" => (page_number()?, object_id()?, String::new(), String::new(), req_num(args, "x")?, req_num(args, "y")?, 0.0, 0.0, 0.0, 0.0, 0.0),
        "delete" => (page_number()?, object_id()?, String::new(), String::new(), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "remove-page" => (page_number()?, String::new(), String::new(), String::new(), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "resize" => (page_number()?, object_id()?, String::new(), String::new(), req_num(args, "x")?, req_num(args, "y")?, req_num(args, "width")?, req_num(args, "height")?, 0.0, 0.0, 0.0),
        "insert-rectangle" | "insert-line" | "insert-ellipse" => (page_number()?, String::new(), String::new(), String::new(), req_num(args, "x")?, req_num(args, "y")?, req_num(args, "width")?, req_num(args, "height")?, opt_num(args, "red", 0.0), opt_num(args, "green", 0.0), opt_num(args, "blue", 0.0)),
        "set-fill" => (page_number()?, object_id()?, String::new(), String::new(), 0.0, 0.0, 0.0, 0.0, req_num(args, "red")?, req_num(args, "green")?, req_num(args, "blue")?),
        "set-stroke" => (page_number()?, object_id()?, String::new(), String::new(), 0.0, 0.0, req_num(args, "width")?, 0.0, req_num(args, "red")?, req_num(args, "green")?, req_num(args, "blue")?),
        "insert-text" => (page_number()?, String::new(), text_value()?, String::new(), req_num(args, "x")?, req_num(args, "y")?, opt_num(args, "width", 0.0), req_num(args, "height")?, opt_num(args, "red", 0.0), opt_num(args, "green", 0.0), opt_num(args, "blue", 0.0)),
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
        "set-optional-content" => (None, object_id()?, text_arg(args, "text"), String::new(), opt_num(args, "x", 1.0), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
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
        "set-encryption" => (None, protection_custody(args)?, text_arg(args, "text"), String::new(), requested_permissions(args), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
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
        "create-annotation" => (page_number()?, object_id()?, text_arg(args, "text"), text_arg(args, "extra"), opt_num(args, "x", -1.0), opt_num(args, "y", -1.0), opt_num(args, "width", 0.0), opt_num(args, "height", 0.0), opt_num(args, "red", -1.0), opt_num(args, "green", -1.0), opt_num(args, "blue", -1.0)),
        "fill-form-field" => return fill_form_edit(action, args),
        "create-form-field" => (page_number()?, object_id()?, text_arg(args, "text"), text_arg(args, "extra"), opt_num(args, "x", -1.0), opt_num(args, "y", -1.0), opt_num(args, "width", 0.0), opt_num(args, "height", 0.0), 0.0, 0.0, 0.0),
        "protect-document" | "remove-protection" => (None, String::new(), String::new(), String::new(), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "export-document" | "print-document" => {
            let (page, selection) = output_selection_arguments(args)?;
            let (format, text, resolution) = if action == "export-document" {
                let format = text_arg(args, "object");
                let resolution = if format == "png" {
                    f64::from(png_resolution(output_resolution_argument(args)?)?)
                } else {
                    0.0
                };
                (format, text_arg(args, "text"), resolution)
            } else {
                (String::new(), String::new(), 0.0)
            };
            (page, format, text, selection, resolution, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
        }
        "replace-page" | "merge-document" | "compare-document" => (page_number()?, String::new(), text_arg(args, "payload"), text_arg(args, "extra"), 0.0, 0.0, opt_num(args, "width", 0.0), opt_num(args, "height", 0.0), 0.0, 0.0, 0.0),
        "replace-page-pick" | "merge-pick" | "compare-pick" => (page_number()?, String::new(), String::new(), text_arg(args, "extra"), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "font-pick" => (None, String::new(), String::new(), text_arg(args, "extra"), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "embed-font" => (None, String::new(), text_arg(args, "payload"), text_arg(args, "extra"), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "extract-pages" => (None, String::new(), String::new(), text_arg(args, "extra"), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "apply-redactions" | "remove-hidden-information" => (None, String::new(), removal_confirmation(args), String::new(), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "optimise-copy" => (None, text_arg(args, "object"), removal_confirmation(args), String::new(), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "remove-signatures" => (None, String::new(), String::new(), String::new(), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "canvasPointerDown" | "canvasPointerMove" | "canvasPointerUp" | "canvasDoubleClick" => return Ok(PdfPageEdit { action: action.into(), payload: pointer_payload(args) }),
        "edit-outline" => (opt_page(args, "page"), text_arg(args, "object"), text_arg(args, "text"), req_text(args, "extra")?, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "edit-pages" => (None, String::new(), req_text(args, "text")?, req_text(args, "extra")?, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "attachment" => {
            let either = |key: &str, other: &str| if text_arg(args, key).is_empty() { text_arg(args, other) } else { text_arg(args, key) };
            (None, either("object", "name"), either("payload", "text"), req_text(args, "extra")?, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
        }
        "transform-objects" => (None, String::new(), req_text(args, "text")?, String::new(), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "crop-pages" => (page_number()?, String::new(), req_text(args, "text")?, text_arg(args, "extra"), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        "stamp-pages" => (None, object_id()?, req_text(args, "text")?, text_arg(args, "extra"), opt_num(args, "x", 1.0), opt_num(args, "y", 0.0), 0.0, 0.0, 0.0, 0.0, 0.0),
        "remove-stamps" => (None, text_arg(args, "object"), String::new(), String::new(), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        _ => return Err(fault(format!("unknown pdf page action '{action}'"))),
    };
    Ok(payload_edit(action, page, object, text, extra, x, y, width, height, red, green, blue))
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct FillFormFieldArgs {
    object: String,
    #[serde(default)]
    text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    widget: Option<[u32; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    membership: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    option: Option<u32>,
}

fn fill_form_edit(action: &str, args: Option<&semio_framework_value::DslValue>) -> Result<PdfPageEdit, Fault> {
    use semio_framework_value::DslValue;
    let invalid = || refuse(PdfFault::FormTargetInvalid, "the radio widget address is invalid");
    let Some(DslValue::Object(entries)) = args else { return Err(invalid()) };
    let mut widgets = entries.iter().filter(|(key, _)| key == "widget").map(|(_, value)| value);
    let widget = match widgets.next() {
        None => None,
        Some(DslValue::String(raw)) => {
            let (page, slot) = raw.strip_prefix('p').and_then(|address| address.split_once(":a")).ok_or_else(invalid)?;
            let page: u32 = page.parse().map_err(|_| invalid())?;
            let slot: u32 = slot.parse().map_err(|_| invalid())?;
            if *raw != format!("p{page}:a{slot}") || widgets.next().is_some() { return Err(invalid()); }
            Some([page, slot])
        }
        Some(_) => return Err(invalid()),
    };
    let mut members = entries.iter().filter(|(key, _)| key == "membership").map(|(_, value)| value);
    let membership = match members.next() {
        None => None,
        Some(DslValue::String(raw)) if raw == "include" => Some(true),
        Some(DslValue::String(raw)) if raw == "exclude" => Some(false),
        Some(_) => return Err(fault("the list selection change is invalid")),
    };
    let mut options = entries.iter().filter(|(key, _)| key == "option").map(|(_, value)| value);
    let invalid_option = || refuse(PdfFault::FormOptionInvalid, "the list option index is invalid");
    let option = match options.next() {
        None => None,
        Some(DslValue::String(raw)) => {
            let index: u32 = raw.parse().map_err(|_| invalid_option())?;
            if *raw != index.to_string() || options.next().is_some() { return Err(invalid_option()); }
            Some(index)
        }
        Some(_) => return Err(invalid_option()),
    };
    if members.next().is_some() || widget.is_some() && membership.is_some() || option.is_some() && membership.is_none() {
        return Err(fault("the form action has conflicting selection arguments"));
    }
    let value = FillFormFieldArgs { object: req_text(args, "object")?, text: text_arg(args, "text"), widget, membership, option };
    let payload = serde_json::to_string(&value).map_err(|error| fault(error.to_string()))?;
    Ok(PdfPageEdit { action: action.into(), payload })
}

/// 🔑️ Swaps the typed passwords (`extra` opens the file, `object` owns it) for their custody handle before anything else sees them.
fn protection_custody(args: Option<&semio_framework_value::DslValue>) -> Result<String, Fault> {
    let algorithm = text_arg(args, "text");
    if algorithm.is_empty() { Ok(String::new()) } else { hold_protection(&algorithm, &text_arg(args, "extra"), &text_arg(args, "object")) }
}

/// ☑️ The `/P` value: the denied toggles cleared from "everything allowed", or the number given as `x`.
fn requested_permissions(args: Option<&semio_framework_value::DslValue>) -> f64 {
    let entries = args.and_then(semio_framework_value::DslValue::as_object).unwrap_or_default();
    let toggled: Vec<bool> = PERMISSION_BITS.iter().filter_map(|(name, ..)| entries.iter().find(|(key, _)| key == name).map(|(_, value)| matches!(value, semio_framework_value::DslValue::Bool(true)))).collect();
    if toggled.is_empty() {
        return opt_num(args, "x", -1.0);
    }
    f64::from(PERMISSION_BITS.iter().filter(|(name, ..)| entries.iter().any(|(key, value)| key == name && matches!(value, semio_framework_value::DslValue::Bool(false)))).fold(-4i32, |permissions, (_, bit, ..)| permissions & !bit))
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

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct ReplaceMatchArgs {
    page: u32,
    object: String,
    text: String,
    extra: String,
    #[serde(default)]
    x: u8,
    y: u32,
    source_instance: u32,
    source_document: String,
    source_revision: String,
}

fn find_source_instance(args: Option<&semio_framework_value::DslValue>) -> Result<u32, Fault> {
    match find_argument(args, "sourceInstance")? {
        Some(semio_framework_value::DslValue::Number(value)) => {
            let value = value.as_f64();
            if (0.0..=f64::from(u32::MAX)).contains(&value) && value.fract() == 0.0 { return Ok(value as u32); }
        }
        _ => {}
    }
    Err(invalid_find_argument("sourceInstance"))
}

fn read_find_source_text(args: Option<&semio_framework_value::DslValue>, key: &str) -> Result<String, Fault> {
    match find_argument(args, key)? {
        Some(semio_framework_value::DslValue::String(value)) if !value.is_empty() => Ok(value.clone()),
        _ => Err(invalid_find_argument(key)),
    }
}

fn read_replace_match(payload: &str) -> Result<ReplaceMatchArgs, Fault> {
    let hit: ReplaceMatchArgs = serde_json::from_str(payload).map_err(|error| refuse(PdfFault::FindTargetInvalid, error.to_string()))?;
    validate_find_target_page(Some(u64::from(hit.page)), &hit.object)?;
    if hit.x > 1 { return Err(invalid_find_case()); }
    if hit.source_document.is_empty() || !valid_find_revision(&hit.source_revision) {
        return Err(refuse(PdfFault::FindSourceChanged, "invalid Replace Hit source authority"));
    }
    Ok(hit)
}

fn valid_find_revision(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// 🪪️ Checks that the captured Find source still addresses the admitted PDF instance and canonical base.
pub fn verify_find_replacement_source(action: &str, payload: &str, operation: Option<&semio_plugin::AppOperationContext>) -> Result<(), Fault> {
    let matches = |instance, document: &str, revision: &str| operation.is_some_and(|operation| {
        instance == operation.app_instance_id
            && document == operation.parent_document_id
            && revision.as_bytes() == revision_bytes(operation)
    });
    let accepted = match action {
        "replace-match" => {
            let hit = read_replace_match(payload)?;
            matches(hit.source_instance, &hit.source_document, &hit.source_revision)
        }
        "replace-all" => {
            let replace = ReplaceAllArgs::read(payload)?;
            matches(replace.source_instance, &replace.source_document, &replace.source_revision)
        }
        _ => false,
    };
    if accepted { return Ok(()); }
    Err(refuse(PdfFault::FindSourceChanged, "the admitted source no longer matches the rendered Find result"))
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct ReplaceAllArgs {
    text: String,
    extra: String,
    object: String,
    #[serde(default)]
    x: f64,
    #[serde(default)]
    layers: String,
    #[serde(default)]
    hidden: bool,
    source_instance: u32,
    source_document: String,
    source_revision: String,
}

impl ReplaceAllArgs {
    fn read(payload: &str) -> Result<Self, Fault> {
        let replace: Self = serde_json::from_str(payload).map_err(|error| fault(error.to_string()))?;
        if !matches!(replace.x, 0.0 | 1.0) { return Err(invalid_find_case()); }
        if !matches!(replace.object.as_str(), "en" | "de") { return Err(invalid_find_argument("object")); }
        if replace.source_document.is_empty() || !valid_find_revision(&replace.source_revision) {
            return Err(refuse(PdfFault::FindSourceChanged, "invalid Replace All source authority"));
        }
        Ok(replace)
    }
}

fn apply_replace_all(snapshot: &PdfSnapshot, replace: &ReplaceAllArgs) -> Result<Replacement, Fault> {
    replace_text(snapshot, None, &replace.extra, &replace.text, replace.x == 1.0, (!replace.hidden).then_some(replace.layers.as_str()))
}

/// 🔁️ Replays a bulk replacement with the originating visibility selection.
pub fn replace_all(snapshot: &PdfSnapshot, payload: &str) -> Result<Replacement, Fault> {
    apply_replace_all(snapshot, &ReplaceAllArgs::read(payload)?)
}

fn invalid_find_argument(key: &str) -> Fault {
    refuse(PdfFault::ArgumentMissing, format!("invalid or missing Find/Replace argument '{key}'")).with_param("argument", key)
}

fn find_argument<'a>(args: Option<&'a semio_framework_value::DslValue>, key: &str) -> Result<Option<&'a semio_framework_value::DslValue>, Fault> {
    use semio_framework_value::DslValue;
    let Some(DslValue::Object(entries)) = args else { return Ok(None) };
    let mut values = entries.iter().filter(|(name, _)| name == key).map(|(_, value)| value);
    let value = values.next();
    if values.next().is_some() { return Err(invalid_find_argument(key)); }
    Ok(value)
}

fn replacement_text_arg(args: Option<&semio_framework_value::DslValue>) -> Result<String, Fault> {
    match find_argument(args, "text")? {
        Some(semio_framework_value::DslValue::String(text)) => Ok(text.clone()),
        _ => Err(invalid_find_argument("text")),
    }
}

fn optional_find_layers(args: Option<&semio_framework_value::DslValue>) -> Result<String, Fault> {
    use semio_framework_value::DslValue;
    let layers = match find_argument(args, "layers")? {
        None => return Ok(String::new()),
        Some(DslValue::Array(layers)) => layers,
        _ => return Err(invalid_find_argument("layers")),
    };
    let mut toggled = String::new();
    for layer in layers {
        let DslValue::String(layer) = layer else { return Err(invalid_find_argument("layers")) };
        if layer.is_empty() || layer.contains(['\n', '\r']) {
            return Err(invalid_find_argument("layers"));
        }
        if !toggled.is_empty() { toggled.push('\n'); }
        toggled.push_str(layer);
    }
    Ok(toggled)
}

fn include_hidden_arg(args: Option<&semio_framework_value::DslValue>) -> Result<bool, Fault> {
    match find_argument(args, "hidden")? {
        None => Ok(false),
        Some(semio_framework_value::DslValue::Bool(hidden)) => Ok(*hidden),
        _ => Err(invalid_find_argument("hidden")),
    }
}

fn find_case_arg(args: Option<&semio_framework_value::DslValue>) -> Result<u8, Fault> {
    use semio_framework_value::DslValue;
    match find_argument(args, "x")? {
        None => Ok(0),
        Some(DslValue::Number(number)) if number.as_f64() == 0.0 => Ok(0),
        Some(DslValue::Number(number)) if number.as_f64() == 1.0 => Ok(1),
        _ => Err(invalid_find_case()),
    }
}

fn invalid_find_case() -> Fault {
    refuse(PdfFault::NumberInvalid, "match-case must be 0 or 1").with_param("argument", "x")
}

fn validate_find_target_page(number: Option<u64>, object: &str) -> Result<(), Fault> {
    let owner = object_page_index(object).and_then(|index| index.checked_add(1)).and_then(|page| u64::try_from(page).ok());
    if owner.is_some() && owner == number { return Ok(()); }
    Err(refuse(PdfFault::FindTargetInvalid, "the search hit and command name different pages"))
}

fn replace_match_offset(offset: Option<f64>) -> Result<u32, Fault> {
    offset
        .filter(|offset| (0.0..=f64::from(u32::MAX)).contains(offset) && offset.fract() == 0.0)
        .map(|offset| offset as u32)
        .ok_or_else(|| refuse(PdfFault::NumberInvalid, "the search hit offset must be a nonnegative integer").with_param("argument", "y"))
}

/// 🧮 The page slots an action may address: every page, and one past the last where the action inserts pages.
pub fn page_slots(snapshot: &PdfSnapshot, action: &str) -> usize {
    snapshot.pages.len() + usize::from(matches!(action, "insert-page" | "merge-pick" | "merge-document"))
}

/// 🧬 Applies a replayable page edit to the typed document.
pub fn apply_payload(snapshot: &PdfSnapshot, action: &str, payload: &str) -> Result<Vec<PdfMutation>, Fault> {
    if let Some(emit) = navigation_edit(snapshot, action, payload) { return emit.map(|emit| emit.artifact_mutations); }
    if action == "fill-form-field" {
        let field: FillFormFieldArgs = serde_json::from_str(payload).map_err(|error| fault(error.to_string()))?;
        let target = match (field.widget, field.membership, field.option) {
            (Some(widget), None, None) => PdfFormFillTarget::RadioWidget(widget),
            (None, Some(include), position) => PdfFormFillTarget::ChoiceMembership(include, position),
            (None, None, None) => PdfFormFillTarget::Field,
            _ => return Err(fault("the form action has conflicting selection arguments")),
        };
        return fill_field(snapshot, &field.object, &field.text, target);
    }
    if action == "replace-match" {
        let hit: ReplaceMatchArgs = read_replace_match(payload)?;
        return replace_text(snapshot, Some((&hit.object, hit.y as usize)), &hit.extra, &hit.text, hit.x == 1, None).map(|result| result.mutations);
    }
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
            Ok(with_synchronized_metadata(snapshot, vec![PdfMutation::SetInfo(SetInfo { info })]))
        }
        "insert-page" => {
            let mut mutations = vec![PdfMutation::InsertPage(InsertPage { index: page, page: PdfPage::new(width.max(1.0), height.max(1.0)) })];
            mutations.extend(retarget_pages(snapshot, PageShift::Insert { at: page, count: 1 }));
            Ok(mutations)
        }
        "remove-page" => {
            ensure_pages_remain(snapshot.pages.len(), 1)?;
            let mut mutations = vec![PdfMutation::RemovePage(RemovePage { index: page })];
            mutations.extend(retarget_pages(snapshot, PageShift::Remove { at: page }));
            Ok(mutations)
        }
        "move-page" => {
            let to = resolve_page(snapshot.pages.len(), x.max(0.0).round() as u64)?;
            let mut mutations = vec![PdfMutation::MovePage(MovePage { from: page, to })];
            mutations.extend(retarget_pages(snapshot, PageShift::Move { from: page, to }));
            Ok(mutations)
        }
        "set-page-size" => {
            let target = &snapshot.pages[page];
            let [left, bottom, ..] = target.media_box;
            let media_box = [left, bottom, left + width.max(1.0), bottom + height.max(1.0)];
            Ok(vec![PdfMutation::SetPageMediaBox(SetPageMediaBox { index: page, media_box })])
        }
        "arrange-objects" => arrange_objects(snapshot, page, &object, &text),
        "set-text-style" => set_text_style(snapshot, &object, &text, x),
        "set-text-block" => set_text_lines(snapshot, &object, &text, Some(width), true),
        "replace-all" => replace_all(snapshot, payload).map(|result| result.mutations),
        "insert-text" | "insert-rectangle" | "insert-ellipse" | "insert-line" | "insert-image" => insert_object(snapshot, action, page, x, y, width, height, red, green, blue, &text),
        "set-image" => replace_image_samples(snapshot, &object, width, height, &text),
        "set-font" => set_font_of_text(snapshot, &object, &text),
        "set-outline" => set_outline(snapshot, page, x, &text),
        "set-page-rotation" => set_page_rotation(snapshot, page, x),
        "set-page-box" => set_page_box(snapshot, page, &object, x, y, width, height),
        "set-page-user-unit" => set_page_user_unit(snapshot, page, x),
        "set-alt-text" => ElementKey::decode(&object).and_then(|key| with_alternative(snapshot, &key, text.trim()))
            .map(|(id, value)| vec![PdfMutation::SetObjectValue(SetObjectValue { id, value, index: None, admitted_stream_roles: None })])
            .ok_or_else(|| fault("the figure is no longer in the structure tree")),
        "set-language" => Ok(vec![PdfMutation::SetLanguage(SetLanguage { language: none_if_empty(&text) })]),
        "set-page-layout" => Ok(vec![PdfMutation::SetPageLayout(SetPageLayout { layout: page_layout(&text)? })]),
        "set-page-mode" => Ok(vec![PdfMutation::SetPageMode(SetPageMode { mode: page_mode(&text)? })]),
        "set-optional-content" => set_optional_content(snapshot, &object, &text, x),
        "set-embedded-file" => set_embedded_file(snapshot, &object, &text, &extra),
        "remove-embedded-file" => remove_embedded_file(snapshot, &object),
        "set-named-destination" => set_named_destination(&object, page),
        "remove-named-destination" => existing_named(snapshot.named_destinations.iter().any(|item| item.name == object), &object, "a named destination needs a name").map(|name| vec![PdfMutation::RemoveNamedDestination(RemoveNamedDestination { name })]),
        "set-page-label" => set_page_label(snapshot, page, &text, &extra, x),
        "set-mark-info" => Ok(set_mark_info(x, y, width)),
        "set-metadata" => Ok(set_metadata_and_info(snapshot, &text)),
        "set-viewer-preferences" => set_viewer_preference(snapshot, &object, &text, x),
        "set-info-field" => set_info_field(snapshot, &object, &text).map(|mutations| with_synchronized_metadata(snapshot, mutations)),
        "set-page-extra" => set_page_extra(snapshot, page, &object, &text, &extra, x, y),
        "set-annotation-style" => set_annotation_style(snapshot, page, &object, &text, &extra, red, green, blue, x),
        "set-annotation-border" => set_annotation_border(snapshot, page, &object, &text, &extra, x, y, width),
        "set-annotation-markup" => set_annotation_markup(snapshot, page, &object, &text, &extra, x),
        "set-form-settings" => set_form_settings(snapshot, &object, &text, &extra, x),
        "set-extra-entry" => set_extra_entry(snapshot, &object, &extra, &text),
        "set-annotation-kind" => set_annotation_kind(snapshot, page, &object, &text, &extra, x, y, width, height, red, green, blue),
        "set-field-data" => set_field_data(snapshot, &object, &text, &extra, x),
        "set-resource-detail" => set_resource_detail(snapshot, &object, &text, &extra, x, y, width, height, red, green, blue),
        "set-encryption" => set_encryption(&text, &object, x),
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
        "set-annotation" => edit_annotation(snapshot, page, &object, &text, x, y, width, height).and_then(|changes| with_redrawn_text(snapshot, changes)),
        "set-entry" => set_entry(snapshot, &object, &extra, &text),
        "create-annotation" => add_annotation(snapshot, page, &object, &text, &extra, x, y, width, height, [red, green, blue]),
        "create-form-field" => create_field(snapshot, page, &object, &text, &extra, x, y, width, height),
        "remove-protection" => set_encryption("", "", 0.0),
        "replace-page" => replace_page_with(snapshot, page, &text, &extra, width, height),
        "merge-document" => merge_document(snapshot, page, &text, &extra),
        "embed-font" => embed_font_file(snapshot, &extra, &text),
        "remove-signatures" => Ok(remove_signatures(snapshot)),
        "transform-objects" => apply_changes(snapshot, &text),
        "crop-pages" => crop_pages(snapshot, page, &extra, parse_margins(&text)?),
        "stamp-pages" => stamp_pages(snapshot, &object, &text, &extra, x.max(0.0).round() as u32, y),
        "remove-stamps" => remove_stamps(snapshot, &object),
        "replace-page-pick" | "merge-pick" | "compare-pick" | "compare-document" | "font-pick" | "extract-pages" | "optimise-copy" | "canvasPointerDown" | "canvasPointerMove" | "canvasPointerUp" | "canvasDoubleClick" => Ok(Vec::new()),
        _ => edit_object(snapshot, action, &object, x, y, width, height, red, green, blue, &text),
    }
}

/// ✂️ `reset`, or the four displayed margins left, top, right and bottom.
fn parse_margins(text: &str) -> Result<Option<[f64; 4]>, Fault> {
    if text.trim() == "reset" {
        return Ok(None);
    }
    let values: Vec<f64> = text.split_whitespace().filter_map(|value| value.parse().ok()).collect();
    <[f64; 4]>::try_from(values).map(Some).map_err(|_| fault("crop margins are four numbers: left, top, right, bottom"))
}

/// 🔏️ The explicit choice of an unsigned copy: every signature entry of the retained graph is removed as an ordinary, undoable edit.
fn remove_signatures(snapshot: &PdfSnapshot) -> Vec<PdfMutation> {
    use semio_s_artifact_stdio_pdf_mut_family_8::standards::v1_7::subsets::base::schema::{diff::PdfPathSegment, mutations::RemoveDictEntry};
    use semio_s_artifact_stdio_pdf_snapshot_2::standards::v1_7::subsets::base::schema::snapshot::signature::{self, SignatureStep};
    signature::unsigned_entries(&snapshot.objects).into_iter().map(|entry| PdfMutation::RemoveDictEntry(RemoveDictEntry {
        id: entry.object,
        path: entry.path.into_iter().map(|step| match step { SignatureStep::Key(key) => PdfPathSegment::DictKey { key }, SignatureStep::Index(index) => PdfPathSegment::ArrayIndex { index } }).collect(),
        key: entry.key,
    })).collect()
}

/// 📣️ What a replace-all did, in the requested language.
pub fn replacement_notice(locale: &str, replaced: usize, refused: usize, hidden: usize) -> String {
    let (mut message, skipped) = match locale {
        "de" => (format!("{replaced} Textläufe ersetzt, {refused} nicht darstellbar und unverändert."), format!(" {hidden} Treffer auf ausgeblendeten Ebenen blieben unverändert.")),
        _ => (format!("Replaced {replaced} text runs; {refused} left unchanged because the font cannot show the text."), format!(" Matches on hidden layers left unchanged: {hidden}.")),
    };
    if hidden > 0 { message.push_str(&skipped); }
    message
}

/// 🖱️ A page edit, or a canvas hit that redispatches selection and leaves the PDF unchanged.
pub fn emit_page_edit(snapshot: &PdfSnapshot, action: &str, payload: &str) -> Result<semio_plugin::Emit<PdfMutation>, Fault> {
    if let Some(emit) = navigation_edit(snapshot, action, payload) { return emit; }
    match action {
        "canvasPointerMove" | "canvasPointerUp" | "canvasDoubleClick" => Ok(semio_plugin::Emit::default()),
        "canvasPointerDown" => {
            let effects = press(snapshot, &PageSheet::arranged(snapshot, PageLayout::COLUMN), &[], &Pointer::parse(payload)?).effects;
            Ok(semio_plugin::Emit { effects, ..Default::default() })
        }
        "apply-redactions" | "remove-hidden-information" => emit_removal(snapshot, action, payload),
        "font-pick" => {
            let value: Value = serde_json::from_str(payload).map_err(|error| fault(error.to_string()))?;
            let object = value.get("extra").and_then(Value::as_str).unwrap_or("");
            Ok(semio_plugin::Emit { effects: vec![pick_font_effect(object)], ..Default::default() })
        }
        "replace-page-pick" | "merge-pick" => {
            let value: Value = serde_json::from_str(payload).map_err(|error| fault(error.to_string()))?;
            let number = value.get("page").and_then(Value::as_u64).unwrap_or(0);
            resolve_page(page_slots(snapshot, action), number)?;
            let selection = value.get("extra").and_then(Value::as_str).unwrap_or("");
            Ok(semio_plugin::Emit { effects: vec![pick_source_effect(if action == "merge-pick" { "merge-document" } else { "replace-page" }, number, selection)], ..Default::default() })
        }
        "compare-pick" => Ok(semio_plugin::Emit { effects: vec![pick_source_effect("compare-document", 1, "")], ..Default::default() }),
        "compare-document" => Err(Fault::from("pdf-compare-requires-retained-work")),
        "protect-document" => Ok(semio_plugin::Emit::effect(semio_plugin::Effect::OpenDialog { req: semio_plugin::RequestId(2), dialog_id: PROTECTION_DIALOG.to_string(), args: None })),
        "export-document" | "print-document" => {
            let (format, pages, resolution) = export_request(snapshot, payload)?;
            let effects = if action == "print-document" { print_effects(snapshot, &pages)? } else { export_effects(snapshot, &format, &pages, resolution)? };
            Ok(semio_plugin::Emit { effects, ..Default::default() })
        }
        "optimise-copy" => Ok(semio_plugin::Emit { effects: optimise_effects(snapshot, payload)?, ..Default::default() }),
        "extract-pages" => {
            let value: Value = serde_json::from_str(payload).map_err(|error| fault(error.to_string()))?;
            let selection = value.get("extra").and_then(Value::as_str).unwrap_or("");
            Ok(semio_plugin::Emit { effects: extract_effects(snapshot, selection)?, ..Default::default() })
        }
        "save-image" => {
            let value: Value = serde_json::from_str(payload).map_err(|error| fault(error.to_string()))?;
            let object = value.get("object").and_then(Value::as_str).unwrap_or("");
            Ok(semio_plugin::Emit::effect(image_download(snapshot, object)?))
        }
        "replace-all" => {
            let replace = ReplaceAllArgs::read(payload)?;
            let result = apply_replace_all(snapshot, &replace)?;
            let message = replacement_notice(&replace.object, result.replaced, result.refused, result.hidden);
            Ok(semio_plugin::Emit { artifact_mutations: result.mutations, effects: vec![semio_plugin::Effect::Notify { message }], ..Default::default() })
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
    definition.interactions.push(text_interaction());
    for window in definition.window_kinds.iter_mut() {
        if window.id == WINDOW_KIND_ID || window.id == INSPECTOR_WINDOW_KIND_ID || window.id == TEXT_LAYER_WINDOW_KIND_ID || window.id == THUMBNAILS_WINDOW_KIND_ID || window.id == COMMENTS_WINDOW_KIND_ID {
            window.interactions = vec![semio_plugin::InteractionRef::new(OBJECT_DOMAIN)];
        }
        if window.id == WINDOW_KIND_ID || window.id == TEXT_LAYER_WINDOW_KIND_ID {
            window.interactions.push(semio_plugin::InteractionRef::new(TEXT_DOMAIN));
        }
    }
    for action in semio_plugin::interaction_action_definitions(definition) {
        if !definition.actions.iter().any(|declared| declared.id == action.id) {
            definition.actions.push(action);
        }
    }
}

/// 🔤️ The character selection domain. It is flat, so no range is ever pruned; select all reaches it only while [`TEXT_GRANULARITY`] is active.
fn text_interaction() -> semio_plugin::InteractionDefinition {
    let granularity = |id: &str, label: LocalizedLabel| semio_plugin::GranularityDefinition { id: id.into(), label, icon_id: "file-text".into() };
    semio_plugin::InteractionDefinition {
        id: TEXT_DOMAIN.into(),
        label: LocalizedLabel::native("Text", "Text"),
        granularities: vec![granularity(IDLE_GRANULARITY, LocalizedLabel::native("No text", "Kein Text")), granularity(TEXT_GRANULARITY, LocalizedLabel::native("Characters", "Zeichen"))],
        hierarchy: semio_plugin::HierarchyProvider::Flat,
        hover: semio_plugin::HoverSpec::default(),
        selection: semio_plugin::SelectionSpec {
            modes: vec![semio_plugin::SelectionMode::Multiple, semio_plugin::SelectionMode::Single],
            methods: vec![semio_plugin::SelectionMethod::Pick],
            merges: vec![semio_plugin::MergeMode::Replace],
            transitive: false,
            broadcast: false,
        },
    }
}

/// 👓️ A read-only host has no objects to move, so characters are what select all takes from the start.
pub fn select_text_by_default(definition: &mut semio_plugin::AppDefinition) {
    for interaction in definition.interactions.iter_mut().filter(|interaction| interaction.id == TEXT_DOMAIN) {
        interaction.granularities.reverse();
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
    let text = vec![semio_plugin::TopologyNode { id: SELECT_ALL_ID.into(), granularity: TEXT_GRANULARITY.into(), parent: None }];
    semio_plugin::InteractionTopology { domains: std::collections::BTreeMap::from([(OBJECT_DOMAIN.to_string(), semio_plugin::DomainTopology { ordered }), (TEXT_DOMAIN.to_string(), semio_plugin::DomainTopology { ordered: text })]) }
}

/// 👆️ The canvas pointer sample a host action carries: canvas position (`worldX`/`worldY`), screen position, zoom and modifiers.
fn pointer_payload(args: Option<&semio_framework_value::DslValue>) -> String {
    let (x, y) = (opt_num(args, "x", 0.0), opt_num(args, "y", 0.0));
    json!({
        "x": opt_num(args, "worldX", x), "y": opt_num(args, "worldY", y), "screenX": x, "screenY": y,
        "zoom": opt_num(args, "zoom", 1.0), "button": opt_num(args, "button", 0.0),
        "shift": pointer_flag(args, "shift"), "toggle": pointer_flag(args, "ctrl") || pointer_flag(args, "meta"),
        "cancelled": pointer_flag(args, "cancelled"), "coarse": text_arg(args, "pointerType") == "touch", "held": pointer_flag(args, "held"), "trail": pointer_trail(args),
    }).to_string()
}

fn pointer_trail(args: Option<&semio_framework_value::DslValue>) -> Vec<[f64; 2]> {
    let samples = args.and_then(semio_framework_value::DslValue::as_object).into_iter().flatten().find(|(key, _)| key == "worldSamples").and_then(|(_, value)| value.as_array());
    samples.into_iter().flatten().filter_map(|sample| match sample.as_array()? {
        [x, y] => Some([x.as_f64()?, y.as_f64()?]),
        _ => None,
    }).collect()
}

fn pointer_flag(args: Option<&semio_framework_value::DslValue>, name: &str) -> bool {
    let Some(semio_framework_value::DslValue::Object(entries)) = args else { return false };
    entries.iter().any(|(key, value)| {
        key == name && match value {
            semio_framework_value::DslValue::Bool(flag) => *flag,
            semio_framework_value::DslValue::Number(number) => number.as_f64() >= 0.5,
            semio_framework_value::DslValue::String(text) => text == "true" || text == "1",
            _ => false,
        }
    })
}
//#endregion 🎬️Actions

/// 📥️ Asks the host for a TrueType file and re-dispatches `embed-font` with its data URL for the text `object`.
pub fn pick_font_effect(object: &str) -> semio_plugin::Effect {
    semio_plugin::Effect::RequestFileOpen {
        req: semio_plugin::RequestId(0x5044_4651),
        accept: "font/ttf,.ttf".into(),
        read_as: Some("dataUrl".into()),
        import_action: "embed-font".into(),
        args: Some(semio_framework_value::DslValue::from(json!({ "extra": object }))),
        multiple: false,
        max_file_bytes: Some(4 * 1024 * 1024),
    }
}
