//! 🧪️ Unit tests of the handcrafted panel rows; the oracle is the address format and the words written out by hand.

use super::*;

#[test]
fn a_selection_resolves_to_the_entity_ids_of_its_addresses() {
    let address = crate::protocol::wire::encode_scoped_identity(&["products", "p1"]).expect("address");
    assert_eq!(picked_ids(&[address, "plain".to_owned()]), vec!["p1".to_owned(), "plain".to_owned()]);
}

#[test]
fn a_status_is_a_glyph_and_a_word_in_both_languages() {
    assert_eq!(status_word(CheckStatus::Fail, Locale::En), "✖ Fail");
    assert_eq!(status_word(CheckStatus::Fail, Locale::De), "✖ Nicht erfüllt");
    assert_eq!(status_word(CheckStatus::Pass, Locale::De), "✔ Erfüllt");
}

#[test]
fn numbers_use_the_decimal_mark_of_the_language() {
    assert_eq!(number_text(2.5, Locale::En), "2.5");
    assert_eq!(number_text(2.5, Locale::De), "2,5");
    assert_eq!(number_text(50.0, Locale::De), "50");
    assert_eq!(number_text(-0.00001, Locale::En), "0");
}

#[test]
fn a_pick_row_carries_the_address_the_outliner_uses() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let row = pick_row("products", "p1", "CV-50", None, true).expect("row");
    let address = crate::protocol::wire::encode_scoped_identity(&["products", "p1"]).expect("address");
    assert_eq!(row.key.as_str(), address);
}

#[test]
fn a_signature_window_is_bound_to_the_interaction_domain_of_its_artifact() {
    let window = work_window_definition("iso16757", "classes", LocalizedLabel::native("Classes", "Klassen"), "norm.iso16757.play.classes", "folder-tree");
    assert!(window.id == "norm-iso16757-classes");
    assert_eq!(window.interactions.len(), 1);
}

#[test]
fn the_panel_and_the_check_chip_say_the_same_word_for_every_status() {
    for status in [CheckStatus::Pass, CheckStatus::Warning, CheckStatus::Fail, CheckStatus::NotApplicable, CheckStatus::UnverifiedBasis, CheckStatus::Info] {
        for (locale, word) in [(Locale::En, status.words().0), (Locale::De, status.words().1)] {
            assert_eq!(crate::status_label(status, locale), word);
            assert!(status_word(status, locale).ends_with(&format!(" {word}")), "{status:?} {word}");
        }
    }
}
