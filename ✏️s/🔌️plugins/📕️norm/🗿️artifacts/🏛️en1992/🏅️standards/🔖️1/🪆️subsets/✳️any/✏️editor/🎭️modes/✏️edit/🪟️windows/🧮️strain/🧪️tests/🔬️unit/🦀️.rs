use crate::modes::edit::windows::strain::*;
use crate::modes::edit::windows::signature::tests::{render_text, report_of};
use semio_s_artifact_norm_en1992_model::En1992Snapshot;
use semio_s_plugin_norm_compliance::AnnexChoice;
use semio_ui_locale::Locale;

#[test]
fn the_definition_declares_this_windows_body_key_and_both_names() {
    let definition = definition();
    assert_eq!((definition.id.as_str(), definition.body_key.as_str()), (WINDOW_STRAIN, BODY_STRAIN));
    assert_eq!(definition.label.resolve(semio_ui_locale::Terminology::Native, Locale::En).to_string(), "Strain and stress block");
    assert_eq!(definition.label.resolve(semio_ui_locale::Terminology::Native, Locale::De).to_string(), "Dehnungs- und Spannungsblock");
}

#[test]
fn the_body_shows_the_member_diagram_with_its_text_alternative_in_english_and_german() {
    let document = En1992Snapshot::example(AnnexChoice::De);
    let report = report_of(&document);
    for (locale, title) in [(Locale::En, "Section strains and stresses"), (Locale::De, "Querschnittsdehnungen und -spannungen")] {
        let shown = render_text(|windows, locale| render(&document, &report, None, windows, locale), locale);
        assert!(shown.contains(title), "{locale:?} must show {title}: {shown}");
        assert!(shown.to_lowercase().contains("table") || shown.contains("Tabelle") || shown.contains("rows") || shown.contains("Zeilen") || shown.contains(".table"), "{locale:?} must carry the table twin");
    }
}
