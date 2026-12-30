//! 🎬️ PDF page view actions: the view tools, their en/de labels, and how an action becomes a [`ViewIntent`].
//! [Canvas camera](https://www.w3.org/TR/css-transforms-1/)

use super::*;
use semio_plugin::{ActionArgDef, ActionDefinition, ActionKind};
use semio_ui_locale::LocalizedLabel;

//#region 🎬️ViewActions
/// 🔁️ The internal view action that advances the pending Find scan.
pub const CONTINUE_FIND: &str = "continue-find";

/// 🎬️ Every view action id, in the order the window lists them.
pub const VIEW_ACTION_IDS: [&str; 54] = ["find", "print", "zoom-in", "zoom-out", "fit-page", "fit-width", "actual-size", "go-to-page", "previous-page", "next-page", "set-query", CONTINUE_FIND, "toggle-match-case", "next-hit", "previous-hit", "set-placement", "cancel-placement", "delete-selection", SHOW_PAGE_RANGE, "toggle-layer", "go-to-target", "edit-text", "commit-text-edit", "cancel-text-edit", "nudge-left", "nudge-right", "nudge-up", "nudge-down", "nudge-left-far", "nudge-right-far", "nudge-up-far", "nudge-down-far", "bring-to-front", "send-to-back", "bring-forward", "send-backward", "duplicate-selection", "set-replacement", "set-tool-option", "draw-ink", "crop-tool", "apply-crop", "reset-crop", "apply-stamp", "remove-page-stamps", "toggle-shortcuts", "toggle-spread", "toggle-cover", "toggle-presentation", "text-selection", "check-signatures", "show-comparison", "go-to-change", "set-comment-offset"];

/// ⌨️ The keyboard chords of the view tools; `mod+f` and `mod+p` take the shell's find and palette chords while the editor has the keyboard. [aria-keyshortcuts](https://www.w3.org/TR/wai-aria-1.2/#aria-keyshortcuts)
pub const VIEW_KEYBINDINGS: [(&str, &str); 31] = [("mod+f", "find"), ("mod+p", "print"), ("mod+=,mod+plus,mod+shift+plus", "zoom-in"), ("mod+-", "zoom-out"), ("mod+0", "fit-page"), ("pageup", "previous-page"), ("pagedown", "next-page"), ("mod+g", "next-hit"), ("mod+shift+g", "previous-hit"), ("escape", "cancel-placement"), ("delete,backspace", "delete-selection"), ("enter", "edit-text"), ("arrowleft", "nudge-left"), ("arrowright", "nudge-right"), ("arrowup", "nudge-up"), ("arrowdown", "nudge-down"), ("shift+arrowleft", "nudge-left-far"), ("shift+arrowright", "nudge-right-far"), ("shift+arrowup", "nudge-up-far"), ("shift+arrowdown", "nudge-down-far"), ("mod+shift+]", "bring-to-front"), ("mod+shift+[", "send-to-back"), ("mod+]", "bring-forward"), ("mod+[", "send-backward"), ("mod+d", "duplicate-selection"), ("shift+d", "draw-ink"), ("shift+c", "crop-tool"), ("f1", "toggle-shortcuts"), ("shift+t", "toggle-spread"), ("shift+o", "toggle-cover"), ("shift+p", "toggle-presentation")];

/// 👓️ The view actions that only change what is shown; a file import does not hold them back. Every other one edits, prepares an edit or, like following a target, may open an address.
const VIEW_ONLY_ACTION_IDS: [&str; 27] = ["find", "set-comment-offset", "show-comparison", "go-to-change", "toggle-spread", "toggle-cover", "toggle-presentation", "set-tool-option", "draw-ink", "crop-tool", "toggle-shortcuts", "zoom-in", "zoom-out", "fit-page", "fit-width", "actual-size", "go-to-page", "previous-page", "next-page", "set-query", CONTINUE_FIND, "toggle-match-case", "next-hit", "previous-hit", "toggle-layer", SHOW_PAGE_RANGE, "check-signatures"];

pub fn is_view_action(action: &str) -> bool {
    VIEW_ACTION_IDS.contains(&action)
}

/// 🎬️ The intent an action id stands for; `page` is the zero-based page and `payload` holds the query text or the reported range.
pub fn view_intent(action: &str, page: usize, payload: &Value) -> Option<ViewIntent> {
    let text = payload["text"].as_str().unwrap_or_default();
    Some(match action {
        "find" => ViewIntent::Find,
        "print" => ViewIntent::Print,
        "zoom-in" => ViewIntent::ZoomIn,
        "zoom-out" => ViewIntent::ZoomOut,
        "fit-page" => ViewIntent::FitPage,
        "fit-width" => ViewIntent::FitWidth,
        "actual-size" => ViewIntent::ActualSize,
        "go-to-page" => match payload["extra"].as_str().and_then(|zoom| zoom.parse::<f64>().ok()).filter(|zoom| zoom.is_finite()) {
            Some(zoom) => ViewIntent::ShowDestination { page, anchor: None, zoom: Some(zoom) },
            None => ViewIntent::GoToPage(page),
        },
        "previous-page" => ViewIntent::PreviousPage,
        "next-page" => ViewIntent::NextPage,
        "set-query" => ViewIntent::SetQuery(text.to_string()),
        "toggle-match-case" => ViewIntent::ToggleMatchCase,
        "next-hit" => ViewIntent::NextHit,
        "previous-hit" => ViewIntent::PreviousHit,
        "set-placement" => ViewIntent::SetPlacement(text.to_string()),
        "cancel-placement" => ViewIntent::CancelPlacement,
        "delete-selection" => ViewIntent::DeleteSelection,
        "toggle-layer" => ViewIntent::ToggleLayer(text.to_string()),
        "text-selection" => ViewIntent::TextSelection(text.to_string()),
        "check-signatures" => ViewIntent::CheckSignatures,
        "go-to-target" => ViewIntent::Follow(payload["object"].as_str().unwrap_or_default().to_string()),
        "bring-to-front" => ViewIntent::Arrange("front".into()),
        "send-to-back" => ViewIntent::Arrange("back".into()),
        "bring-forward" => ViewIntent::Arrange("forward".into()),
        "send-backward" => ViewIntent::Arrange("backward".into()),
        "duplicate-selection" => ViewIntent::Arrange("duplicate".into()),
        "set-replacement" => ViewIntent::SetReplacement(text.to_string()),
        "set-tool-option" => ViewIntent::SetToolOption(payload["object"].as_str().unwrap_or_default().to_string(), text.to_string()),
        "draw-ink" => ViewIntent::ArmTool("ink"),
        "crop-tool" => ViewIntent::ArmTool("crop"),
        "apply-crop" => ViewIntent::ApplyCrop,
        "reset-crop" => ViewIntent::ResetCrop,
        "apply-stamp" => ViewIntent::ApplyStamp(text.to_string()),
        "remove-page-stamps" => ViewIntent::RemoveStamps,
        "toggle-shortcuts" => ViewIntent::ToggleShortcuts,
        "toggle-spread" => ViewIntent::ToggleSpread,
        "toggle-cover" => ViewIntent::ToggleCover,
        "toggle-presentation" => ViewIntent::TogglePresentation,
        "show-comparison" => ViewIntent::ShowComparison(text.to_string()),
        "go-to-change" => ViewIntent::GoToChange(text.parse().ok()?),
        "set-comment-offset" => ViewIntent::SetCommentOffset(text.parse().ok()?),
        "edit-text" => ViewIntent::EditText,
        "commit-text-edit" | "cancel-text-edit" => ViewIntent::CloseTextEdit,
        "nudge-left" => ViewIntent::Nudge(-1, 0),
        "nudge-right" => ViewIntent::Nudge(1, 0),
        "nudge-up" => ViewIntent::Nudge(0, -1),
        "nudge-down" => ViewIntent::Nudge(0, 1),
        "nudge-left-far" => ViewIntent::Nudge(-10, 0),
        "nudge-right-far" => ViewIntent::Nudge(10, 0),
        "nudge-up-far" => ViewIntent::Nudge(0, -10),
        "nudge-down-far" => ViewIntent::Nudge(0, 10),
        SHOW_PAGE_RANGE => ViewIntent::ShowPageRange { y: payload["y"].as_f64()?, height: payload["height"].as_f64()?, zoom: payload["zoom"].as_f64().map(ZoomMode::Factor).or_else(|| payload["layoutZoom"].as_f64().map(ZoomMode::Automatic)), revision: payload["revision"].as_f64()? as u32 },
        _ => return None,
    })
}

/// 🪟️ The definitions of the view actions `ids`, for a window whose rows fire them: a window answers only the view actions it declares.
pub fn view_action_definitions_of(ids: &[&str]) -> Vec<ActionDefinition> {
    view_action_definitions().into_iter().filter(|definition| ids.contains(&definition.id.as_str())).collect()
}

/// 🏷️ The en and de label of every view action, in the order of [`VIEW_ACTION_IDS`].
pub const VIEW_ACTION_LABELS: [(&str, &str); 54] = [("Find in Document", "Im Dokument suchen"), ("Print Document", "Dokument drucken"), ("Zoom In", "Vergrößern"), ("Zoom Out", "Verkleinern"), ("Fit Page", "Seite einpassen"), ("Fit Width", "Breite einpassen"), ("Actual Size", "Originalgröße"), ("Go To Page", "Gehe zu Seite"), ("Previous Page", "Vorherige Seite"), ("Next Page", "Nächste Seite"), ("Search Text", "Text suchen"), ("Continue Search", "Suche fortsetzen"), ("Match Case", "Groß-/Kleinschreibung"), ("Next Match", "Nächster Treffer"), ("Previous Match", "Vorheriger Treffer"), ("Place On Page", "Auf Seite platzieren"), ("Cancel Placement", "Platzieren abbrechen"), ("Delete Selection", "Auswahl löschen"), ("Show Page Range", "Seitenbereich anzeigen"), ("Show Or Hide Layer", "Ebene ein- oder ausblenden"), ("Follow Link Or Bookmark", "Link oder Lesezeichen folgen"), ("Edit Text", "Text bearbeiten"), ("Apply Text", "Text übernehmen"), ("Discard Text", "Text verwerfen"), ("Nudge Left", "Nach links schieben"), ("Nudge Right", "Nach rechts schieben"), ("Nudge Up", "Nach oben schieben"), ("Nudge Down", "Nach unten schieben"), ("Nudge Left Far", "Weit nach links schieben"), ("Nudge Right Far", "Weit nach rechts schieben"), ("Nudge Up Far", "Weit nach oben schieben"), ("Nudge Down Far", "Weit nach unten schieben"), ("Bring To Front", "In den Vordergrund"), ("Send To Back", "In den Hintergrund"), ("Bring Forward", "Eine Ebene nach vorne"), ("Send Backward", "Eine Ebene nach hinten"), ("Duplicate", "Duplizieren"), ("Replace With", "Ersetzen durch"), ("Set Tool Option", "Werkzeugoption setzen"), ("Draw Freehand", "Freihand zeichnen"), ("Crop Pages", "Seiten zuschneiden"), ("Apply Crop", "Zuschnitt anwenden"), ("Reset Crop", "Zuschnitt zurücksetzen"), ("Add Stamp", "Stempel hinzufügen"), ("Remove Headers, Footers And Watermarks", "Kopf-, Fußzeilen und Wasserzeichen entfernen"), ("Keyboard Shortcuts", "Tastenkürzel"), ("Two Pages", "Doppelseiten"), ("Cover Page", "Deckblatt einzeln"), ("Presentation", "Präsentation"), ("Select Or Mark Text", "Text auswählen oder markieren"), ("Check Signatures", "Signaturen prüfen"), ("Show Comparison", "Vergleich anzeigen"), ("Go To Difference", "Zum Unterschied springen"), ("Show Comments", "Kommentare anzeigen")];

/// 🪟 The view action definitions for the page window, with en and de labels.
pub fn view_action_definitions() -> Vec<ActionDefinition> {
    let labels = VIEW_ACTION_LABELS;
    VIEW_ACTION_IDS.iter().zip(labels).map(|(id, (en, de))| {
        let args = match *id {
            "commit-text-edit" => vec![ActionArgDef::text("object", LocalizedLabel::native("Object", "Objekt")).min_length(1).required(), ActionArgDef::text("text", LocalizedLabel::native("Text", "Text")).min_length(0).required()],
            "go-to-page" => vec![ActionArgDef::number("page", LocalizedLabel::native("Page number", "Seitenzahl")).required(), ActionArgDef::text("extra", LocalizedLabel::native("Zoom factor", "Zoomfaktor"))],
            "set-query" => vec![ActionArgDef::text("text", LocalizedLabel::native("Query", "Suchbegriff")).min_length(0).required()],
            CONTINUE_FIND => vec![ActionArgDef::text("text", LocalizedLabel::native("Search cursor", "Suchposition")).min_length(3).required()],
            "text-selection" => vec![ActionArgDef::text("text", LocalizedLabel::native("Operation", "Vorgang")).required()],
            "show-comparison" => vec![ActionArgDef::text("text", LocalizedLabel::native("Report", "Bericht")).min_length(0).required()],
            "go-to-change" => vec![
                ActionArgDef::text("text", LocalizedLabel::native("Difference", "Unterschied")).min_length(1).required(),
                ActionArgDef::text("extra", LocalizedLabel::native("Comparison report", "Vergleichsbericht")).min_length(33).required(),
            ],
            "set-comment-offset" => vec![ActionArgDef::text("text", LocalizedLabel::native("Comment offset", "Kommentarposition")).min_length(1).required()],
            "toggle-layer" => vec![ActionArgDef::text("text", LocalizedLabel::native("Layer", "Ebene")).required()],
            "go-to-target" => vec![ActionArgDef::text("object", LocalizedLabel::native("Link or bookmark", "Link oder Lesezeichen")).required()],
            "set-placement" => vec![ActionArgDef::text("text", LocalizedLabel::native("Object kind", "Objektart")).min_length(0).required()],
            SHOW_PAGE_RANGE => vec![
                ActionArgDef::number("y", LocalizedLabel::native("Top edge", "Oberkante")).required(),
                ActionArgDef::number("height", LocalizedLabel::native("Height", "Höhe")).required(),
                ActionArgDef::number("zoom", LocalizedLabel::native("Zoom", "Zoom")),
                ActionArgDef::number("layoutZoom", LocalizedLabel::native("Layout zoom", "Ansichtszoom")),
                ActionArgDef::number("revision", LocalizedLabel::native("Camera revision", "Kamerarevision")).required(),
            ],
            "check-signatures" => vec![ActionArgDef::text("text", LocalizedLabel::native("Operation", "Vorgang")).min_length(0)],
            "set-replacement" => vec![ActionArgDef::text("text", LocalizedLabel::native("Replacement", "Ersatz")).min_length(0).required()],
            "set-tool-option" => vec![ActionArgDef::text("object", LocalizedLabel::native("Option", "Option")).required(), ActionArgDef::text("text", LocalizedLabel::native("Value", "Wert")).min_length(0).required()],
            "apply-stamp" => vec![ActionArgDef::text("text", LocalizedLabel::native("Stamp (header, footer, page-number, watermark)", "Stempel (header, footer, page-number, watermark)")).required()],
            _ => Vec::new(),
        };
        let mut definition = ActionDefinition::bounded_catalog(*id, LocalizedLabel::native(en, de), ActionKind::View).with_args(args);
        definition.semantics.execution.interactive_job = semio_plugin::InteractiveJobClassification::Migrated;
        definition.semantics.execution.view_only = VIEW_ONLY_ACTION_IDS.contains(id);
        definition.in_palette = ![SHOW_PAGE_RANGE, CONTINUE_FIND, "commit-text-edit", "cancel-text-edit", "show-comparison", "go-to-change", "set-comment-offset"].contains(id);
        definition.keys = VIEW_KEYBINDINGS.iter().find(|(_, action)| action == id).map(|(keys, _)| (*keys).to_string());
        definition
    }).collect()
}
//#endregion 🎬️ViewActions
