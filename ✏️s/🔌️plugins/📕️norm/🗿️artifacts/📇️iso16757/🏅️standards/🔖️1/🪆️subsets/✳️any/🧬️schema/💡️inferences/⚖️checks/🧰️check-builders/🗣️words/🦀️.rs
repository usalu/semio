//! 🗣️ Words of the report rows: the labels of stored choices, the entered values and what a shown place number means.

use super::{copy, quoted, value_text};
use semio_s_artifact_norm_iso16757_model::CatalogueValue;
use semio_s_plugin_norm_compliance::{german_number, LocalizedCopy};

/// 📚️ Dictionary subject kinds with the labels of the properties window.
pub const SUBJECT_KIND_ROWS: &[(&str, &str, &str)] = &[
    ("productGroup", "Product group", "Produktgruppe"),
    ("productClass", "Product class", "Produktklasse"),
    ("productSpecialization", "Product specialization", "Produktspezialisierung"),
    ("catalogueMetadata", "Catalogue metadata", "Katalog-Metadaten"),
    ("manufacturerMetadata", "Manufacturer metadata", "Hersteller-Metadaten"),
    ("propertyBlock", "Property block", "Merkmalsblock"),
    ("port", "Port", "Anschluss"),
    ("inlet", "Inlet", "Eintritt"),
    ("outlet", "Outlet", "Austritt"),
    ("inOutlet", "Inlet/outlet", "Ein-/Austritt"),
];

/// 🔗️ Dictionary relationship kinds with the labels of the properties window.
pub const RELATIONSHIP_KIND_ROWS: &[(&str, &str, &str)] = &[
    ("isSubtypeOf", "Is subtype of", "Ist Untertyp von"),
    ("hasPart", "Has part", "Hat Teil"),
    ("hasBlock", "Has block", "Hat Block"),
    ("isDependentOn", "Is dependent on", "Hängt ab von"),
    ("isSubkindOf", "Is subkind of", "Ist Unterart von"),
];

/// 📏️ The word of a base dimension of a unit.
pub fn axis_word(axis: &str) -> (&str, &str) {
    match axis {
        "length" => ("length", "Länge"),
        "mass" => ("mass", "Masse"),
        "time" => ("time", "Zeit"),
        "temperature" => ("temperature", "Temperatur"),
        _ => (axis, axis),
    }
}

/// 🏷️ The label of a stored choice in quotation marks, the entry itself where the table has none.
pub fn choice(rows: &[(&str, &str, &str)], code: &str) -> LocalizedCopy {
    entry(rows.iter().find(|row| row.0 == code).map(|row| (row.1, row.2)), code)
}

/// 🏷️ A word with its German twin in quotation marks, the entry itself without a word.
pub fn entry(word: Option<(&str, &str)>, code: &str) -> LocalizedCopy {
    let (en, de) = word.unwrap_or((code, code));
    copy(format!("'{en}'"), format!("'{de}'"))
}

/// 🔤️ A catalogue value as entered: numbers in the notation of the language, texts in quotation marks.
pub fn entered(value: &CatalogueValue) -> LocalizedCopy {
    match (value, value_text(value)) {
        (CatalogueValue::Integer { .. } | CatalogueValue::Decimal { .. } | CatalogueValue::Quantity { .. }, Some(number)) => copy(number.clone(), german_number(number)),
        (CatalogueValue::Controlled { value, .. } | CatalogueValue::Reference { target_id: value }, _) => copy(quoted([value]), quoted([value])),
        (CatalogueValue::Boolean { value }, _) => if *value { copy("yes", "ja") } else { copy("no", "nein") },
        (CatalogueValue::Range { min, max, .. }, _) => copy(format!("{min} to {max}"), format!("{} bis {}", german_number(min), german_number(max))),
        (_, Some(text)) => copy(quoted([&text]), quoted([&text])),
        _ => copy("not a single value", "kein Einzelwert"),
    }
}

/// ✍️ `value` with the entry `text`, if a value of this kind can hold it.
pub fn with_text(value: &CatalogueValue, text: &str) -> Option<CatalogueValue> {
    Some(match value {
        CatalogueValue::Decimal { .. } => CatalogueValue::Decimal { value: text.parse().ok()? },
        CatalogueValue::Quantity { unit, .. } => CatalogueValue::Quantity { value: text.parse().ok()?, unit: unit.clone() },
        CatalogueValue::Integer { .. } => CatalogueValue::Integer { value: text.parse().ok()? },
        CatalogueValue::Text { .. } => CatalogueValue::Text { value: text.to_owned() },
        CatalogueValue::Identifier { .. } => CatalogueValue::Identifier { value: text.to_owned() },
        CatalogueValue::Enumeration { .. } => CatalogueValue::Enumeration { value: text.to_owned() },
        _ => return None,
    })
}

/// 🎚️ The entries of `allowed` that `value` can take on by writing its number or text alone.
pub fn same_kind_texts(allowed: &[CatalogueValue], value: &CatalogueValue) -> Vec<String> {
    allowed.iter().filter_map(|entry| value_text(entry).filter(|text| with_text(value, text).as_ref() == Some(entry))).collect()
}

/// 🔢️ What the number of a row that judges an entry of a list means: its place there, or 0 and less for an entry the list does not hold.
pub fn place_note(score: f64) -> LocalizedCopy {
    if score >= 1.0 {
        copy(" The value shown is its place in the list of known entries.", " Der gezeigte Wert ist der Platz in der Liste der bekannten Einträge.")
    } else if score <= 0.0 {
        copy(" It is not in the list of known entries, so the value shown is 0 or less.", " Der Eintrag steht nicht in der Liste der bekannten Einträge, daher ist der gezeigte Wert 0 oder kleiner.")
    } else {
        copy("", "")
    }
}

/// 🎯️ The advice to choose one of `options` for a field; without any option, to add one first.
pub fn choose((field_en, field_de): (&str, &str), (row_en, row_de): (&str, &str), options: &[String]) -> LocalizedCopy {
    if options.is_empty() {
        return copy(format!("The catalogue has no {row_en} to choose; add one first."), format!("Der Katalog enthält noch keinen Eintrag zur Auswahl ({row_de}); zuerst einen hinzufügen."));
    }
    copy(format!("Set {field_en} to one of: {}.", quoted(options)), format!("{field_de} auf einen dieser Werte setzen: {}.", quoted(options)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_choice_an_entry_and_an_empty_choice_read_as_sentences() {
        assert_eq!(choice(SUBJECT_KIND_ROWS, "productClass"), copy("'Product class'", "'Produktklasse'"));
        assert_eq!(choice(SUBJECT_KIND_ROWS, "own"), copy("'own'", "'own'"));
        assert_eq!(entered(&CatalogueValue::Decimal { value: 50.5 }), copy("50.5", "50,5"));
        assert_eq!(entered(&CatalogueValue::Text { value: "1.5".into() }), copy("'1.5'", "'1.5'"));
        assert_eq!(entered(&CatalogueValue::Boolean { value: true }), copy("yes", "ja"));
        let series = (("the class", "Die Klasse"), ("product class", "Produktklasse"));
        assert_eq!(choose(series.0, series.1, &["a".into()]), copy("Set the class to one of: 'a'.", "Die Klasse auf einen dieser Werte setzen: 'a'."));
        let decimal = |value: f64| CatalogueValue::Decimal { value };
        assert_eq!(same_kind_texts(&[decimal(50.0), CatalogueValue::Text { value: "80".into() }], &decimal(1.0)), ["50"]);
        assert!(!choose(series.0, series.1, &[]).en.contains(": ."));
    }
}
