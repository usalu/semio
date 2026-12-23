use super::*;

/// ⚖️ LAW: a palette row names its channels in the interface language and a section takes its operators' shared group name.
#[test]
fn palette_rows_and_sections_read_the_extension_texts() {
    let channels = BTreeMap::from([("text".to_string(), flow::FlowText { en: "Text".into(), de: "Zeichenkette".into() })]);
    assert_eq!(operator_signature(["text"].into_iter(), ["result"].into_iter(), Some(&channels), Locale::De), "Zeichenkette → result");
    assert_eq!(operator_signature(["*"].into_iter(), [].into_iter(), None, Locale::En), "… → ");
    assert_eq!(shared_title(["Texte", "Texte"].into_iter(), "Text"), "Texte");
    assert_eq!(shared_title(["Texte", "Listen"].into_iter(), "Text"), "Text");
    assert_eq!(shared_title([].into_iter(), "Text"), "Text");
}
