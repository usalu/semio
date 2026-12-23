use super::*;

#[semio_framework_async_macros::async_test]
async fn labels_resolve_native_english_and_german_from_the_config_locale() {
    assert_eq!(layout_labels(&semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)).frames.as_str(), "Frames");
    assert_eq!(layout_labels(&semio_plugin::ViewModel { locale: semio_ui_locale::Locale::De, ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::De, semio_ui_locale::Terminology::Native) }).frames.as_str(), "Rahmen");
}

#[semio_framework_async_macros::async_test]
async fn every_registered_card_is_named_in_both_languages() {
    for locale in [semio_ui_locale::Locale::En, semio_ui_locale::Locale::De] {
        let labels = layout_labels(&semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native));
        for card in cards::entries() {
            let expected = if locale == semio_ui_locale::Locale::De { card.descriptor.label.de } else { card.descriptor.label.en };
            assert_eq!(card_name(card.descriptor.kind, labels), expected);
        }
        assert_eq!(card_name("bogus", labels), "bogus");
        assert_eq!(frame_word("card", labels), labels.kind_card.as_str());
    }
}

#[semio_framework_async_macros::async_test]
async fn preflight_msg_fills_positional_placeholders_in_order() {
    let labels = layout_labels(&semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native));
    assert_eq!(preflight_msg(labels.preflight_font_missing, &["Comic Sans", "frame-1"]), "Font Comic Sans used by frame-1 is not available");
}
