//! 🗣️ Names of stored keywords as the input forms show them, in both languages: no text a user reads prints the keyword itself.

use super::{CaseCatalogue, En1991Cases};

/// 🏷️ The names of the document form by field, keyword, English and German; the editor compares them with its field labels.
pub const FORM_WORDS: [(&str, &str, &str, &str); WORDS] = [
    ("fireOccupancy", "dwelling", "Dwelling", "Wohnen"),
    ("fireOccupancy", "office", "Office", "Büro"),
    ("fireOccupancy", "hospital", "Hospital", "Krankenhaus"),
    ("fireOccupancy", "school", "School", "Schule"),
    ("fireOccupancy", "hotel", "Hotel", "Hotel"),
    ("fireOccupancy", "library", "Library", "Bibliothek"),
    ("fireOccupancy", "shopping", "Shopping", "Einkauf"),
    ("fireOccupancy", "theatre", "Theatre", "Theater"),
    ("fireOccupancy", "transport", "Transport", "Verkehr"),
    ("material", "reinforced_concrete", "Reinforced concrete", "Stahlbeton"),
    ("material", "concrete", "Concrete", "Beton"),
    ("material", "lightweight_concrete", "Lightweight concrete", "Leichtbeton"),
    ("material", "steel", "Steel", "Stahl"),
    ("material", "aluminium", "Aluminium", "Aluminium"),
    ("material", "timber", "Timber / softwood", "Holz / Nadelholz"),
    ("material", "hardwood", "Hardwood", "Laubholz"),
    ("material", "glulam", "Glulam", "Brettschichtholz"),
    ("material", "plywood", "Plywood", "Sperrholz"),
    ("material", "masonry", "Masonry", "Mauerwerk"),
    ("material", "calcium_silicate", "Calcium silicate masonry", "Kalksandsteinmauerwerk"),
    ("material", "aerated_concrete", "Aerated concrete", "Porenbeton"),
    ("material", "natural_stone", "Natural stone", "Naturstein"),
    ("material", "mortar", "Mortar", "Mörtel"),
    ("material", "cement_screed", "Cement screed", "Zementestrich"),
    ("material", "screed", "Cement screed", "Zementestrich"),
    ("material", "asphalt", "Asphalt", "Asphalt"),
    ("material", "plaster", "Plaster", "Putz"),
    ("material", "glass", "Glass", "Glas"),
    ("material", "water", "Water", "Wasser"),
    ("material", "sand", "Sand", "Sand"),
    ("material", "loose_sand", "Loose sand", "Lockerer Sand"),
    ("material", "gravel", "Gravel", "Kies"),
    ("material", "clay", "Clay", "Ton"),
    ("material", "soil_fill", "Soil fill", "Bodenauffüllung"),
    ("roofType", "monopitch", "Monopitch roof", "Pultdach"),
    ("roofType", "duopitch", "Duopitch roof", "Satteldach"),
    ("roofType", "flat", "Flat roof", "Flachdach"),
    ("roofType", "hipped", "Hipped roof", "Walmdach"),
    ("roofType", "cylindrical", "Cylindrical roof", "Zylindrisches Dach"),
    ("constructionActivity", "scaffolding", "Scaffolding", "Gerüstbau"),
    ("constructionActivity", "formwork", "Formwork", "Schalung"),
    ("constructionActivity", "personnel", "Personnel and hand tools", "Personal und Handwerkzeug"),
    ("constructionActivity", "storage", "Storage of movable items", "Lagerung beweglicher Gegenstände"),
    ("constructionActivity", "machinery", "Machinery", "Maschinen"),
    ("constructionActivity", "concreting", "Concreting", "Betonieren"),
    ("thermalElementType", "building", "Building element", "Gebäudebauteil"),
    ("thermalElementType", "bridge", "Bridge deck", "Brückenüberbau"),
    ("releaseDevice", "grab", "Grab or similar", "Greifer o. ä."),
    ("releaseDevice", "magnet", "Magnet or spreader with active release", "Magnet oder Traverse mit aktivem Abwurf"),
    ("maintenance", "careful", "Careful maintenance", "Sorgfältige Unterhaltung"),
    ("maintenance", "standard", "Standard maintenance", "Normale Unterhaltung"),
    ("location", "deck", "Deck level", "Deckebene"),
    ("location", "soffit", "Soffit", "Unterseite"),
];
const WORDS: usize = 53;

/// 🗂️ The name of the keyword `value` of the case input `key`; a value the form does not offer, such as a material of the user, reads as entered.
pub fn case_word<'a>(key: &str, value: &'a str, german: bool) -> &'a str {
    En1991Cases::vocabulary().iter().filter(|row| row.key == key).flat_map(|row| row.choices).find(|choice| choice.value == value).map_or(value, |choice| if german { choice.de } else { choice.en })
}

/// 📝️ The name of the keyword `value` of the document field `field`, read without regard to case and outer spaces; a value the form does not offer takes the name of the case form or reads as entered.
pub fn form_word<'a>(field: &str, value: &'a str, german: bool) -> &'a str {
    let keyword = value.trim();
    let named = FORM_WORDS.iter().find(|(of, word, _, _)| *of == field && word.eq_ignore_ascii_case(keyword)).map(|(_, _, en, de)| if german { *de } else { *en });
    named.unwrap_or_else(|| case_word(if field == "roofType" { "roof_type" } else { field }, keyword, german))
}

fn is_stored(word: &str, german: bool) -> bool {
    let joined = word.as_bytes().windows(3).any(|part| part[0].is_ascii_lowercase() && part[1].is_ascii_lowercase() && part[2].is_ascii_uppercase());
    let snake = word.contains('_') && (FORM_WORDS.iter().any(|(_, value, _, _)| *value == word) || En1991Cases::vocabulary().iter().any(|row| row.choices.iter().any(|choice| choice.value == word)));
    joined || snake || (german && FORM_WORDS.iter().any(|(_, value, _, _)| *value == word))
}

/// 🔎️ The stored names inside a text: a CamelCase word, a keyword with an underscore and, in German, every keyword of the document form. The identifiers a user gave to rows are words of the user and belong into `own`; the id of a registry value (`ndp.…`) is a reference and no word.
pub fn stored_names<'a>(text: &'a str, german: bool, own: &[String]) -> Vec<&'a str> {
    let words = text.split_whitespace().filter(|part| !part.trim_start_matches(|sign: char| !sign.is_alphanumeric()).starts_with("ndp."));
    words.flat_map(|part| part.split(|sign: char| !(sign.is_alphanumeric() || matches!(sign, '_' | '-')))).filter(|word| is_stored(word, german) && !own.iter().any(|id| id == word)).collect()
}
