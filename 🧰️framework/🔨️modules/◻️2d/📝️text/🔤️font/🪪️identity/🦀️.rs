//! 🪪️ Family, style, weight and embedding permission an untrusted TrueType or OpenType file states about itself.

/// 📦️ Largest font file a document takes in.
pub const MAX_FONT_FILE_BYTES: usize = 32 << 20;
const MAX_TABLES: usize = 128;
const MAX_NAME_RECORDS: usize = 4096;
const MAX_NAME_BYTES: usize = 512;

/// ✏️ The outline technology of a font file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontOutlines { TrueType, Cff }

/// 🔏️ What the file's `OS/2.fsType` permits a document carrying it to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontEmbedding { Installable, Editable, PreviewAndPrint, Restricted }

/// 🪪️ The identity of one font face.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FontIdentity {
    pub family: String,
    pub style: String,
    pub weight: u16,
    pub italic: bool,
    pub outlines: FontOutlines,
    pub embedding: FontEmbedding,
    pub glyphs: u16,
}

fn word(bytes: &[u8], at: usize) -> Result<u16, &'static str> {
    bytes.get(at..at.saturating_add(2)).and_then(|pair| pair.try_into().ok()).map(u16::from_be_bytes).ok_or("font.truncated")
}

fn long(bytes: &[u8], at: usize) -> Result<usize, &'static str> {
    Ok((usize::from(word(bytes, at)?) << 16) | usize::from(word(bytes, at.saturating_add(2))?))
}

fn name_text(platform: u16, encoded: &[u8]) -> String {
    let decoded: String = if platform == 1 {
        encoded.iter().map(|byte| if byte.is_ascii() { char::from(*byte) } else { char::REPLACEMENT_CHARACTER }).collect()
    } else {
        char::decode_utf16(encoded.chunks_exact(2).map(|pair| u16::from_be_bytes([pair[0], pair[1]]))).map(|unit| unit.unwrap_or(char::REPLACEMENT_CHARACTER)).collect()
    };
    decoded.chars().filter(|scalar| !scalar.is_control()).collect::<String>().trim().to_string()
}

/// 🔎️ Reads the identity of a single-face SFNT file, refusing collections, web containers and anything out of bounds.
pub fn font_identity(bytes: &[u8]) -> Result<FontIdentity, &'static str> {
    if bytes.len() > MAX_FONT_FILE_BYTES { return Err("font.too-large"); }
    let outlines = match long(bytes, 0)? {
        0x0001_0000 | 0x7472_7565 => FontOutlines::TrueType,
        0x4f54_544f => FontOutlines::Cff,
        _ => return Err("font.format"),
    };
    let count = usize::from(word(bytes, 4)?);
    if count == 0 || count > MAX_TABLES { return Err("font.tables"); }
    let table = |tag: &[u8; 4]| -> Result<Option<&[u8]>, &'static str> {
        for index in 0..count {
            let record = 12 + index * 16;
            if bytes.get(record..record + 4).ok_or("font.truncated")? == tag {
                let (offset, length) = (long(bytes, record + 8)?, long(bytes, record + 12)?);
                return offset.checked_add(length).and_then(|end| bytes.get(offset..end)).map(Some).ok_or("font.truncated");
            }
        }
        Ok(None)
    };
    let names = table(b"name")?.ok_or("font.tables")?;
    let head = table(b"head")?.ok_or("font.tables")?;
    let glyphs = word(table(b"maxp")?.ok_or("font.tables")?, 4)?;
    let records = usize::from(word(names, 2)?);
    let storage = usize::from(word(names, 4)?);
    if records > MAX_NAME_RECORDS { return Err("font.tables"); }
    let mut chosen: [Option<(u8, String)>; 4] = [None, None, None, None];
    for index in 0..records {
        let record = 6 + index * 12;
        let (platform, encoding, language, id) = (word(names, record)?, word(names, record + 2)?, word(names, record + 4)?, word(names, record + 6)?);
        let slot = match id { 16 => 0, 1 => 1, 17 => 2, 2 => 3, _ => continue };
        let rank = match (platform, encoding) {
            (3, 0 | 1 | 10) => u8::from(language != 0x409),
            (0, _) => 2,
            (1, 0) => 3,
            _ => continue,
        };
        if chosen[slot].as_ref().is_some_and(|(held, _)| *held <= rank) { continue; }
        let (length, offset) = (usize::from(word(names, record + 8)?), usize::from(word(names, record + 10)?));
        if length > MAX_NAME_BYTES { continue; }
        let text = name_text(platform, names.get(storage + offset..storage + offset + length).ok_or("font.truncated")?);
        if !text.is_empty() { chosen[slot] = Some((rank, text)); }
    }
    let [typographic_family, family, typographic_style, style] = chosen.map(|entry| entry.map(|(_, text)| text));
    let family = typographic_family.or(family).ok_or("font.name-missing")?;
    let style = typographic_style.or(style).unwrap_or_else(|| "Regular".to_string());
    let mut italic = word(head, 44)? & 2 != 0;
    let (mut weight, mut permission) = (400, 0);
    if let Some(metrics) = table(b"OS/2")? {
        weight = match word(metrics, 4)? { 0 => 400, stated => stated.min(1000) };
        permission = word(metrics, 8)?;
        italic |= word(metrics, 62)? & 1 != 0;
    }
    let embedding = if permission & 8 != 0 { FontEmbedding::Editable } else if permission & 4 != 0 { FontEmbedding::PreviewAndPrint } else if permission & 2 != 0 { FontEmbedding::Restricted } else { FontEmbedding::Installable };
    Ok(FontIdentity { family, style, weight, italic, outlines, embedding, glyphs })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
