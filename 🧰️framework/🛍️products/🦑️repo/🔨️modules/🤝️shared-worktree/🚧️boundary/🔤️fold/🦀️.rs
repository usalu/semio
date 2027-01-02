//! 🧿️ Folds a file name so that names which collide on a case-insensitive file system fold to the same text: NFC, every code point through the checked-in neutral filesystem fold table, NFC again; ASCII is lower-cased directly. Twin of `foldNameV1`.
//! @see ./📜️script.ts

use crate::normalize::nfc;
use serde_json::Value;
use std::{collections::HashMap, sync::LazyLock};

static FOLD: LazyLock<HashMap<u32, String>> = LazyLock::new(|| {
    let table: Value = serde_json::from_str(include_str!("../../../../../../🔨️modules/📁️filesystem/📂️paths/🔤️fold/🔣️.json")).expect("fold table");
    table["map"].as_array().expect("map").iter().map(|row| (row[0].as_u64().expect("code point") as u32, row[1].as_str().expect("fold").to_owned())).collect()
});

/// 🧿️ The fold of one file name.
pub fn fold_name(name: &str) -> String {
    if name.is_ascii() { return name.to_ascii_lowercase(); }
    let mut folded = String::with_capacity(name.len());
    for character in nfc(name).chars() {
        match FOLD.get(&(character as u32)) {
            Some(text) => folded.push_str(text),
            None if character.is_ascii_uppercase() => folded.push(character.to_ascii_lowercase()),
            None => folded.push(character),
        }
    }
    nfc(&folded)
}
