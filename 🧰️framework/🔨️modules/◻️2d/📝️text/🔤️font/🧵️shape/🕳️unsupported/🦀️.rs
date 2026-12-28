//! 🕳️ The default features of a font whose lookups the shaper leaves out, read from its layout tables so the interface can name them.

/// 🗣️ What to tell the user, in English and German, before the feature tags.
pub const UNSUPPORTED_FONT_FEATURES: [&str; 2] = ["This font uses features that are not supported yet", "Diese Schrift nutzt Funktionen, die noch nicht unterstützt werden"];

fn word(bytes: &[u8], at: usize) -> Option<usize> {
    bytes.get(at..at.checked_add(2)?).map(|pair| usize::from(u16::from_be_bytes([pair[0], pair[1]])))
}

fn read(bytes: &[u8], found: &mut std::collections::BTreeSet<String>) -> Option<()> {
    for index in 0..word(bytes, 4)?.min(128) {
        let record = 12 + index * 16;
        let (defaults, applied, extension): (&[&[u8]], &[usize], usize) = match bytes.get(record..record + 4)? {
            b"GSUB" => (&[b"ccmp", b"rlig", b"liga", b"clig", b"calt"], &[1, 2, 4, 5, 6], 7),
            b"GPOS" => (&[b"kern", b"mark", b"mkmk"], &[2, 4], 9),
            _ => continue,
        };
        let start = (word(bytes, record + 8)? << 16) | word(bytes, record + 10)?;
        let (features, lookups) = (start.checked_add(word(bytes, start.checked_add(6)?)?)?, start.checked_add(word(bytes, start.checked_add(8)?)?)?);
        for feature in 0..word(bytes, features)?.min(512) {
            let entry = features + 2 + feature * 6;
            let name = bytes.get(entry..entry + 4)?;
            if !defaults.contains(&name) { continue; }
            let body = features + word(bytes, entry + 4)?;
            for at in 0..word(bytes, body + 2)?.min(128) {
                let lookup = word(bytes, body + 4 + at * 2)?;
                if lookup >= word(bytes, lookups)? { continue; }
                let offset = lookups + word(bytes, lookups + 2 + lookup * 2)?;
                let mut kind = word(bytes, offset)?;
                if kind == extension && word(bytes, offset + 4)? > 0 { kind = word(bytes, offset + word(bytes, offset + 6)? + 2)?; }
                if !applied.contains(&kind) { found.insert(String::from_utf8_lossy(name).into_owned()); }
            }
        }
    }
    Some(())
}

/// 🔎️ Feature tags, sorted, with at least one unapplied lookup; a table out of bounds ends its reading.
pub fn unsupported_font_features(bytes: &[u8]) -> Vec<String> {
    let mut found = std::collections::BTreeSet::new();
    let _ = read(bytes, &mut found);
    found.into_iter().collect()
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
