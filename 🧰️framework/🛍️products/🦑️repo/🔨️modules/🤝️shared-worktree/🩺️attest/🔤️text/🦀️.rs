//! 🔤️ Clips a text to a number of UTF-16 code units, as the `maxLength` of the schemas counts them.

/// ✂️ The longest prefix of `text` of at most `units` UTF-16 code units.
pub fn clip(text: &str, units: usize) -> String { let mut out = String::new(); let mut used = 0; for letter in text.chars() { used += letter.len_utf16(); if used > units { break; } out.push(letter); } out }
