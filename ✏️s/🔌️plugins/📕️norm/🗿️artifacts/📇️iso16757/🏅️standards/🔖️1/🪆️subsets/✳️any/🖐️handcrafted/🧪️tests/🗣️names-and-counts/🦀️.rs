//! 🗣️ The windows edit the name they show, and count in the singular and the plural.

use super::*;

#[test]
fn a_rename_reaches_the_name_the_reader_sees() {
    let mut names = Iso16757Snapshot::default().catalogue.product_classes[0].names.clone();
    for (locale, text, path) in [(Locale::En, "Control valve", "preferred.text"), (Locale::De, "Regelventil", "alternatives[0].text")] {
        assert_eq!(shown_name(&names, locale), (text, path.to_owned()));
        assert_eq!(name_of(&names, locale), text);
    }
    names.alternatives.clear();
    assert_eq!(shown_name(&names, Locale::De), ("Control valve", "preferred.text".to_owned()));
}

#[test]
fn one_and_several_are_counted_with_their_own_noun() {
    let mut document = Iso16757Snapshot::default();
    let details = |document: &Iso16757Snapshot, locale| hierarchy(document, locale).into_iter().map(|entry| entry.detail).collect::<Vec<_>>();
    assert_eq!(details(&document, Locale::En), ["1 root class", "1 required property, 1 series", "1 product", "1 variant"]);
    assert_eq!(details(&document, Locale::De), ["1 Wurzelklasse", "1 Pflichtmerkmal, 1 Serie", "1 Produkt", "1 Variante"]);
    let mut second = document.catalogue.products[0].clone();
    second.id = "product-second".into();
    second.variants.clear();
    document.catalogue.products.push(second);
    assert_eq!(details(&document, Locale::En)[2..], ["2 products", "1 variant", "0 variants"]);
    assert_eq!(details(&document, Locale::De)[2..], ["2 Produkte", "1 Variante", "0 Varianten"]);
}
