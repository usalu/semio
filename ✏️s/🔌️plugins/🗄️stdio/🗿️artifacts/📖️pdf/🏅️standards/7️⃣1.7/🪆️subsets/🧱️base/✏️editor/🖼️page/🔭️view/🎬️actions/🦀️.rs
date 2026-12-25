//! 🎬️ PDF page view actions: the ten view tools, their en/de labels, and how an action becomes a [`ViewIntent`].
//! [Canvas camera](https://www.w3.org/TR/css-transforms-1/)

use super::*;
use semio_plugin::{ActionArgDef, ActionDefinition, ActionKind};
use semio_ui_locale::LocalizedLabel;

//#region 🎬️ViewActions
/// 🎬️ Every view action id, in the order the window lists them.
pub const VIEW_ACTION_IDS: [&str; 10] = ["zoom-in", "zoom-out", "fit-page", "fit-width", "actual-size", "go-to-page", "set-query", "toggle-match-case", "next-hit", "previous-hit"];

pub fn is_view_action(action: &str) -> bool {
    VIEW_ACTION_IDS.contains(&action)
}

/// 🎬️ The intent an action id stands for; `text` is the query and `page` the zero-based page.
pub fn view_intent(action: &str, text: &str, page: usize) -> Option<ViewIntent> {
    Some(match action {
        "zoom-in" => ViewIntent::ZoomIn,
        "zoom-out" => ViewIntent::ZoomOut,
        "fit-page" => ViewIntent::FitPage,
        "fit-width" => ViewIntent::FitWidth,
        "actual-size" => ViewIntent::ActualSize,
        "go-to-page" => ViewIntent::GoToPage(page),
        "set-query" => ViewIntent::SetQuery(text.to_string()),
        "toggle-match-case" => ViewIntent::ToggleMatchCase,
        "next-hit" => ViewIntent::NextHit,
        "previous-hit" => ViewIntent::PreviousHit,
        _ => return None,
    })
}

/// 🪟 The view action definitions for the page window, with en and de labels.
pub fn view_action_definitions() -> Vec<ActionDefinition> {
    let labels = [("Zoom In", "Vergrößern"), ("Zoom Out", "Verkleinern"), ("Fit Page", "Seite einpassen"), ("Fit Width", "Breite einpassen"), ("Actual Size", "Originalgröße"), ("Go To Page", "Gehe zu Seite"), ("Search Text", "Text suchen"), ("Match Case", "Groß-/Kleinschreibung"), ("Next Match", "Nächster Treffer"), ("Previous Match", "Vorheriger Treffer")];
    let descriptions = [
        ("Enlarges the page view by one zoom step from the current zoom level.", "Vergrößert die Seitenansicht um eine Zoomstufe, ausgehend von der aktuellen Vergrößerung."),
        ("Reduces the page view by one zoom step from the current zoom level.", "Verkleinert die Seitenansicht um eine Zoomstufe, ausgehend von der aktuellen Vergrößerung."),
        ("Scales the page so that the whole page fits into the visible area of the window.", "Skaliert die Seite so, dass die ganze Seite in den sichtbaren Bereich des Fensters passt."),
        ("Scales the page so that its width fills the visible width of the window.", "Skaliert die Seite so, dass ihre Breite die sichtbare Breite des Fensters ausfüllt."),
        ("Shows the page at its actual size, which is a zoom factor of one hundred percent.", "Zeigt die Seite in Originalgröße, also mit einem Zoomfaktor von einhundert Prozent."),
        ("Scrolls the view to the page with the given number, and a number past the last page shows the last page.", "Scrollt die Ansicht zur Seite mit der angegebenen Nummer; liegt die Nummer hinter der letzten Seite, wird die letzte Seite gezeigt."),
        ("Sets the text to search for in the document and clears the active hit, so an empty text leaves no hits to step through.", "Setzt den Suchtext für das Dokument und hebt den aktiven Treffer auf; bei leerem Text gibt es keine Treffer, die man durchlaufen könnte."),
        ("Switches case-sensitive matching for the search on or off and clears the active hit.", "Schaltet die Unterscheidung von Groß- und Kleinschreibung bei der Suche ein oder aus und hebt den aktiven Treffer auf."),
        ("Moves the active highlight to the next search hit and wraps around to the first hit after the last one.", "Verschiebt die aktive Markierung auf den nächsten Suchtreffer und springt hinter dem letzten Treffer wieder zum ersten."),
        ("Moves the active highlight to the previous search hit and wraps around to the last hit before the first one.", "Verschiebt die aktive Markierung auf den vorherigen Suchtreffer und springt vor dem ersten Treffer wieder zum letzten."),
    ];
    VIEW_ACTION_IDS.iter().zip(labels).zip(descriptions).map(|((id, (en, de)), (describe_en, describe_de))| {
        let args = match *id {
            "go-to-page" => vec![ActionArgDef::number("page", LocalizedLabel::native("Page number", "Seitenzahl")).required()],
            "set-query" => vec![ActionArgDef::text("text", LocalizedLabel::native("Query", "Suchbegriff")).min_length(0).required()],
            _ => Vec::new(),
        };
        let mut definition = ActionDefinition::bounded_catalog(*id, LocalizedLabel::native(en, de), ActionKind::View).with_args(args).describe(LocalizedLabel::native(describe_en, describe_de));
        definition.semantics.execution.interactive_job = semio_plugin::InteractiveJobClassification::Migrated;
        definition
    }).collect()
}
//#endregion 🎬️ViewActions
