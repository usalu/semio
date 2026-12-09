use crate::modes::edit::windows::profile::*;
use crate::modes::edit::windows::signature::tests::{document, render_text, report_of};
use semio_ui_locale::{Locale, Terminology};

#[test]
fn the_definition_declares_this_windows_body_key_and_both_names() {
    let definition = definition();
    assert_eq!((definition.id.as_str(), definition.body_key.as_str()), (WINDOW_PROFILE, BODY_PROFILE));
    assert_eq!(definition.label.resolve(Terminology::Native, Locale::En).to_string(), "Profile and section class");
    assert_eq!(definition.label.resolve(Terminology::Native, Locale::De).to_string(), "Profil und Querschnittsklasse");
}

#[test]
fn the_body_shows_the_lead_and_the_diagram_in_english_and_german_and_emits_set_field() {
    let document = document();
    let report = report_of(&document);
    for (locale, title, drawing) in [(Locale::En, "Catalogue", "Profile and section class"), (Locale::De, "Katalog", "Profil und Querschnittsklasse")] {
        let shown = render_text(|windows, locale| render(&document, &report, None, windows, locale), locale);
        assert!(shown.contains(title), "{locale:?} must show {title}: {shown}");
        assert!(shown.contains("setField"), "{locale:?} must emit setField: {shown}");
        assert!(shown.contains(drawing), "{locale:?} must carry the diagram {drawing}: {shown}");
    }
}
