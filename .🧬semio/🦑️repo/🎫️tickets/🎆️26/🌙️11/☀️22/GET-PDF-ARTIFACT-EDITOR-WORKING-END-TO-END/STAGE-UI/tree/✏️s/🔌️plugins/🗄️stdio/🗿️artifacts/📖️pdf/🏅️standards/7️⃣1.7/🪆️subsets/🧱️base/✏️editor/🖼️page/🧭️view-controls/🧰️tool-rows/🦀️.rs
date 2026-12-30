//! 🧰️ The tool rows of the view controls: pen, crop, page stamps and the keyboard shortcut list, in English and German.
//! [WAI-ARIA toolbar](https://www.w3.org/WAI/ARIA/apg/patterns/toolbar/)

use super::*;

//#region 🧰️ToolRows
fn option_button(id: &str, label: &str, controller_id: &str, action: &str, object: &str, text: &str, disabled: bool) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    let value = |value: &str| UiText::try_from_str(value).ok_or_else(|| controls_error("pdf.view.text"));
    let mut arguments = UiMapBuilder::try_new().ok_or_else(|| controls_error("pdf.view.args"))?;
    for (key, argument) in [("object", object), ("text", text)] {
        arguments.try_insert(key.to_string(), UiValue::Text(value(argument)?)).map_err(|_| controls_error("pdf.view.args"))?;
    }
    ui::button(ui::Label(UiText::clipped(label))).disabled(disabled).try_id(id).map_err(|_| controls_error("pdf.view.button-id"))?
        .try_on_with(ui::Trigger::Activate, inspector_action(controller_id, action)?, UiValue::Map(arguments.finish())).map_err(|_| controls_error("pdf.view.button-binding"))?
        .try_build().map_err(|_| controls_error("pdf.view.button"))
}

fn option_input(id: &str, label: &str, value: &str, controller_id: &str, option: &str) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    let text = |value: &str| UiText::try_from_str(value).ok_or_else(|| controls_error("pdf.view.text"));
    let mut arguments = UiMapBuilder::try_new().ok_or_else(|| controls_error("pdf.view.args"))?;
    for (key, argument) in [("field", "text"), ("object", option)] {
        arguments.try_insert(key.to_string(), UiValue::Text(text(argument)?)).map_err(|_| controls_error("pdf.view.args"))?;
    }
    let control = ui::input(ui::InputKind::Text).value(text(value)?).commit(text("blur")?)
        .try_label(label).map_err(|_| controls_error("pdf.view.input-label"))?
        .try_id(id).map_err(|_| controls_error("pdf.view.input-id"))?
        .try_on_with(ui::Trigger::Commit, inspector_action(controller_id, "set-tool-option")?, UiValue::Map(arguments.finish())).map_err(|_| controls_error("pdf.view.input-binding"))?
        .try_build().map_err(|_| controls_error("pdf.view.input"))?;
    labelled(id, label, control)
}

fn mode_toggle(id: &str, label: &str, controller_id: &str, action: &str, on: bool) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    ui::toggle(on).text(ui::Label(UiText::clipped(label)))
        .try_id(id).map_err(|_| controls_error("pdf.view.toggle-id"))?
        .try_on(ui::Trigger::Change, inspector_action(controller_id, action)?).map_err(|_| controls_error("pdf.view.toggle-binding"))?
        .try_build().map_err(|_| controls_error("pdf.view.toggle"))
}

fn shortcut_key(token: &str, german: bool) -> String {
    let pair = match token {
        "shift" => ("Shift", "Umschalt"),
        "pageup" => ("Page Up", "Bild auf"),
        "pagedown" => ("Page Down", "Bild ab"),
        "escape" => ("Escape", "Escape"),
        "delete" => ("Delete", "Entf"),
        "backspace" => ("Backspace", "Rücktaste"),
        "enter" => ("Enter", "Eingabe"),
        "arrowleft" => ("Left arrow", "Pfeil links"),
        "arrowright" => ("Right arrow", "Pfeil rechts"),
        "arrowup" => ("Up arrow", "Pfeil oben"),
        "arrowdown" => ("Down arrow", "Pfeil unten"),
        _ => return token.to_ascii_uppercase(),
    };
    (if german { pair.1 } else { pair.0 }).into()
}

/// ⌨️ Shows every binding alternative in the chosen language, including both platform modifiers.
fn shortcut_description(keys: &str, german: bool) -> String {
    let mut alternatives = Vec::new();
    for chord in keys.split(',') {
        let parts: Vec<_> = chord.split('+').collect();
        let has_mod = parts.contains(&"mod");
        let platforms: &[bool] = if has_mod { &[false, true] } else { &[false] };
        for &apple in platforms {
            let modifier = if apple { "Command" } else if german { "Strg" } else { "Control" };
            let formatted = parts.iter().map(|part| {
                if *part == "mod" { modifier.to_owned() } else { shortcut_key(part, german) }
            }).collect::<Vec<_>>().join(" + ");
            if has_mod {
                let platform = if apple { "Apple" } else { "Windows/Linux" };
                alternatives.push(format!("{formatted} ({platform})"));
            } else {
                alternatives.push(formatted);
            }
        }
    }
    alternatives.join(if german { " oder " } else { " or " })
}

/// 🧰️ The tool controls of one view, by the family they belong to.
pub struct ToolRows {
    pub view: Vec<semio_ui_contract::BuiltNode>,
    pub draw: Vec<semio_ui_contract::BuiltNode>,
    pub crop: Vec<semio_ui_contract::BuiltNode>,
    pub stamps: Vec<semio_ui_contract::BuiltNode>,
    pub shortcuts: Option<semio_ui_contract::BuiltNode>,
}

/// 🧰️ The pen, crop, stamp and help controls of `view`; `stamped` counts the pages that carry a stamp.
pub fn tool_rows(controller_id: &str, view: &ViewState, stamped: usize, locale: Locale) -> UiAssemblyResult<ToolRows> {
    let label = |en: &'static str, de: &'static str| pick_label(locale, en, de);
    let settings = ToolSettings::decode(&view.tools);
    let (drawing, cropping) = (view.placement == "ink", view.placement == "crop");
    let mut draw = vec![mode_toggle("pdf-view-draw", label("Draw freehand", "Freihand zeichnen"), controller_id, "draw-ink", drawing)?];
    let mut crop = vec![mode_toggle("pdf-view-crop", label("Crop pages", "Seiten zuschneiden"), controller_id, "crop-tool", cropping)?];
    let layout = vec![
        mode_toggle("pdf-view-two-pages", label("Two pages", "Doppelseiten"), controller_id, "toggle-spread", settings.spread)?,
        mode_toggle("pdf-view-cover", label("Cover page", "Deckblatt einzeln"), controller_id, "toggle-cover", settings.cover)?,
        mode_toggle("pdf-view-presentation", label("Presentation", "Präsentation"), controller_id, "toggle-presentation", settings.presenting)?,
        mode_toggle("pdf-view-shortcuts", label("Keyboard shortcuts", "Tastenkürzel"), controller_id, "toggle-shortcuts", settings.help)?,
    ];
    if drawing || view.placement == "signature" {
        for (color, _) in INK_COLORS {
            let name = match color {
                "black" => label("Black pen", "Schwarzer Stift"),
                "red" => label("Red pen", "Roter Stift"),
                "blue" => label("Blue pen", "Blauer Stift"),
                "green" => label("Green pen", "Grüner Stift"),
                _ => label("Yellow pen", "Gelber Stift"),
            };
            let chosen = if settings.ink_color == color { format!("{name} ✓") } else { name.to_string() };
            draw.push(option_button(&format!("pdf-view-pen-{color}"), &chosen, controller_id, "set-tool-option", "ink-color", color, false)?);
        }
        draw.push(option_input("pdf-view-pen-width", label("Pen width (points)", "Stiftbreite (Punkt)"), &settings.ink_width.to_string(), controller_id, "ink-width")?);
        if drawing {
            draw.push(line("pdf-view-pen-hint", label("Draw on a page with pointer, pen or finger. Escape ends drawing.", "Mit Zeiger, Stift oder Finger auf einer Seite zeichnen. Escape beendet das Zeichnen."), true)?);
        }
    }
    if cropping {
        crop.push(option_input("pdf-view-crop-pages", label("Pages to crop (empty: this page)", "Zuzuschneidende Seiten (leer: diese Seite)"), &settings.crop_pages, controller_id, "crop-pages")?);
        crop.push(button("pdf-view-crop-apply", label("Apply crop", "Zuschnitt anwenden"), controller_id, "apply-crop", settings.crop.is_none())?);
        crop.push(button("pdf-view-crop-reset", label("Reset crop", "Zuschnitt zurücksetzen"), controller_id, "reset-crop", false)?);
        crop.push(line("pdf-view-crop-hint", label("Drag on a page. Enter starts or applies, arrows move the bottom right corner, Shift and arrows the top left corner, Escape cancels.", "Auf einer Seite ziehen. Eingabe beginnt oder wendet an, Pfeile verschieben die Ecke unten rechts, Umschalt und Pfeile die Ecke oben links, Escape bricht ab."), true)?);
    }
    let blank = settings.stamp_text.trim().is_empty();
    let stamps = vec![
        option_input("pdf-view-stamp-text", label("Text ({page}, {pages}, {bates})", "Text ({page}, {pages}, {bates})"), &settings.stamp_text, controller_id, "stamp-text")?,
        option_input("pdf-view-stamp-pages", label("Pages (empty: all)", "Seiten (leer: alle)"), &settings.stamp_pages, controller_id, "stamp-pages")?,
        option_input("pdf-view-stamp-start", label("First number", "Erste Nummer"), &settings.stamp_start.to_string(), controller_id, "stamp-start")?,
        option_button("pdf-view-stamp-header", label("Add header", "Kopfzeile hinzufügen"), controller_id, "apply-stamp", "", "header", blank)?,
        option_button("pdf-view-stamp-footer", label("Add footer", "Fußzeile hinzufügen"), controller_id, "apply-stamp", "", "footer", blank)?,
        option_button("pdf-view-stamp-numbers", label("Add page numbers", "Seitenzahlen hinzufügen"), controller_id, "apply-stamp", "", "page-number", false)?,
        option_button("pdf-view-stamp-watermark", label("Add watermark", "Wasserzeichen hinzufügen"), controller_id, "apply-stamp", "", "watermark", blank)?,
        button("pdf-view-stamp-remove", label("Remove headers, footers and watermarks", "Kopf-, Fußzeilen und Wasserzeichen entfernen"), controller_id, "remove-page-stamps", stamped == 0)?,
        line("pdf-view-stamp-count", &format!("{} {stamped}", label("Stamped pages:", "Gestempelte Seiten:")), true)?,
    ];
    let mut shortcuts = None;
    if settings.help {
        let mut keys = Vec::new();
        let german = matches!(locale, Locale::De);
        for (index, (chord, action)) in VIEW_KEYBINDINGS.iter().enumerate() {
            let Some(position) = VIEW_ACTION_IDS.iter().position(|id| id == action) else { continue };
            let (en, de) = VIEW_ACTION_LABELS[position];
            let binding = shortcut_description(chord, german);
            keys.push(line(&format!("pdf-view-shortcut-{index}"), &format!("{binding}: {}", label(en, de)), false)?);
        }
        let mut list = ui::column().try_id("pdf-view-shortcut-list").map_err(|_| controls_error("pdf.view.group-id"))?.try_label(label("Keyboard shortcuts", "Tastenkürzel")).map_err(|_| controls_error("pdf.view.group-label"))?;
        for key in keys {
            list = list.try_child(key).map_err(|_| controls_error("pdf.view.group-child"))?;
        }
        shortcuts = Some(list.try_build().map_err(|_| controls_error("pdf.view.group"))?);
    }
    Ok(ToolRows { view: layout, draw, crop, stamps, shortcuts })
}
//#endregion 🧰️ToolRows
