//! 🗣️ The English and German words of the ISO 16757-2 geometry tokens, one table for the scene, its diagrams and the windows; the space words are the labels of the snapshot schema.

pub use super::model::part_2::words::{medium, port_type, Word};
use super::model::part_2::SpaceKind;

/// 🧱️ The word of a body primitive kind.
pub fn shape(kind: &str) -> Option<Word> {
    match kind {
        "box" => Some(("box", "Quader")),
        "cylinder" => Some(("cylinder", "Zylinder")),
        "sphere" => Some(("sphere", "Kugel")),
        _ => None,
    }
}

/// 📦️ The word of a space classification (ISO 16757-2 §5.3).
pub fn space(kind: SpaceKind) -> Word {
    match kind {
        SpaceKind::Overall => ("Overall space", "Gesamtraum"),
        SpaceKind::Operation => ("Operating space", "Bedienraum"),
        SpaceKind::Access => ("Access space", "Zugangsraum"),
        SpaceKind::PlacementTransportation => ("Placement and transport space", "Einbring- und Transportraum"),
        SpaceKind::Installation => ("Installation space", "Montageraum"),
    }
}

/// 🔢️ `number` with its English and German noun, `one` for exactly 1.
pub fn counted(number: usize, one: Word, many: Word) -> (String, String) {
    let (en, de) = if number == 1 { one } else { many };
    (format!("{number} {en}"), format!("{number} {de}"))
}

/// 🧱️ How many body primitives.
pub fn primitives(number: usize) -> (String, String) {
    counted(number, ("body primitive", "Grundkörper"), ("body primitives", "Grundkörper"))
}

/// 📦️ How many spaces.
pub fn spaces(number: usize) -> (String, String) {
    counted(number, ("space", "Raum"), ("spaces", "Räume"))
}

/// 🔌️ How many connection ports.
pub fn ports(number: usize) -> (String, String) {
    counted(number, ("port", "Anschluss"), ("ports", "Anschlüsse"))
}

/// 🏷️ The word of `token` in both languages, the token itself where no word is listed.
pub(crate) fn both(word: Option<Word>, token: &str) -> (String, String) {
    word.map_or_else(|| (token.to_owned(), token.to_owned()), |(en, de)| (en.to_owned(), de.to_owned()))
}
