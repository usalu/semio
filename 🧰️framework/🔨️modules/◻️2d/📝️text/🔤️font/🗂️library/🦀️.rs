//! 🗂️ The fonts a document may carry: admission of untrusted files, families grouped from their faces, the stand-in for a
//! missing face and the preview line of a family.
use crate::identity::{font_identity, FontEmbedding, FontIdentity, FontOutlines};

/// 📦️ Bytes all carried fonts of one document may weigh together.
pub const MAX_DOCUMENT_FONT_BYTES: usize = 64 << 20;
/// 🔢️ Faces one document may carry.
pub const MAX_DOCUMENT_FACES: usize = 64;

/// 🗣️ One sentence in English and German.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FontMessage { pub en: String, pub de: String }

/// 🚫️ The message of a refusal code of [`admit_font`] and [`font_identity`].
pub fn font_refusal(code: &str) -> FontMessage {
    let (en, de) = match code {
        "font.too-large" => ("The font file is larger than 32 MB.", "Die Schriftdatei ist größer als 32 MB."),
        "font.document-full" => ("The fonts of this document would be larger than 64 MB together.", "Die Schriften dieses Dokuments wären zusammen größer als 64 MB."),
        "font.too-many" => ("This document already carries 64 font styles.", "Dieses Dokument enthält bereits 64 Schriftschnitte."),
        "font.format" => ("Only single TrueType and OpenType files (TTF, OTF) can be added.", "Nur einzelne TrueType- und OpenType-Dateien (TTF, OTF) können hinzugefügt werden."),
        "font.restricted" => ("The licence of this font does not allow adding it to a document.", "Die Lizenz dieser Schrift erlaubt nicht, sie in ein Dokument aufzunehmen."),
        "font.preview-only" => ("The licence of this font allows viewing and printing only, not editing.", "Die Lizenz dieser Schrift erlaubt nur Ansehen und Drucken, nicht Bearbeiten."),
        "font.bitmap-only" => ("The licence of this font allows embedding its bitmaps only, not its outlines.", "Die Lizenz dieser Schrift erlaubt nur das Einbetten ihrer Bitmaps, nicht ihrer Umrisse."),
        "font.duplicate" => ("This document already has this font style.", "Dieses Dokument enthält diesen Schriftschnitt bereits."),
        _ => ("The font file is damaged or incomplete.", "Die Schriftdatei ist beschädigt oder unvollständig."),
    };
    FontMessage { en: en.to_string(), de: de.to_string() }
}

fn tables_are_bounded(bytes: &[u8], outlines: FontOutlines) -> Result<(), &'static str> {
    let count = bytes.get(4..6).map_or(0, |pair| usize::from(u16::from_be_bytes([pair[0], pair[1]])));
    let mut tags = Vec::with_capacity(count);
    for index in 0..count {
        let record = bytes.get(12 + index * 16..28 + index * 16).ok_or("font.truncated")?;
        let number = |at: usize| u32::from_be_bytes([record[at], record[at + 1], record[at + 2], record[at + 3]]) as usize;
        number(8).checked_add(number(12)).filter(|end| *end <= bytes.len()).ok_or("font.truncated")?;
        tags.push([record[0], record[1], record[2], record[3]]);
    }
    let required: &[&[u8; 4]] = match outlines { FontOutlines::TrueType => &[b"cmap", b"hhea", b"hmtx", b"glyf", b"loca"], FontOutlines::Cff => &[b"cmap", b"hhea", b"hmtx", b"CFF "] };
    if !required.iter().all(|tag| tags.contains(*tag)) { return Err("font.tables"); }
    let metrics = tags.iter().position(|tag| tag == b"OS/2").and_then(|index| bytes.get(20 + index * 16..24 + index * 16));
    let at = metrics.map(|offset| u32::from_be_bytes([offset[0], offset[1], offset[2], offset[3]]) as usize);
    if at.and_then(|at| bytes.get(at + 8..at + 10)).is_some_and(|permission| u16::from_be_bytes([permission[0], permission[1]]) & 0x200 != 0) { return Err("font.bitmap-only"); }
    Ok(())
}

/// 📜️ What the licence bits of a font let a document do with it.
pub fn permission_notice(embedding: FontEmbedding) -> FontMessage {
    let (en, de) = match embedding {
        FontEmbedding::Installable | FontEmbedding::Editable => ("This font travels with the document: collaborators can edit with it and exports may contain it.", "Diese Schrift reist mit dem Dokument: Mitwirkende können damit arbeiten und Exporte dürfen sie enthalten."),
        FontEmbedding::PreviewAndPrint => ("This font is not added: its licence allows viewing and printing only, and a document is edited.", "Diese Schrift wird nicht hinzugefügt: Ihre Lizenz erlaubt nur Ansehen und Drucken, ein Dokument wird aber bearbeitet."),
        FontEmbedding::Restricted => ("This font is not added: its licence forbids embedding.", "Diese Schrift wird nicht hinzugefügt: Ihre Lizenz verbietet das Einbetten."),
    };
    FontMessage { en: en.to_string(), de: de.to_string() }
}

/// 🛂️ Admits an untrusted font file into a document that already carries `held` faces weighing `held_bytes`.
pub fn admit_font(bytes: &[u8], held: &[FontIdentity], held_bytes: usize) -> Result<FontIdentity, &'static str> {
    let identity = font_identity(bytes)?;
    tables_are_bounded(bytes, identity.outlines)?;
    if identity.glyphs == 0 { return Err("font.tables"); }
    match identity.embedding {
        FontEmbedding::Restricted => return Err("font.restricted"),
        FontEmbedding::PreviewAndPrint => return Err("font.preview-only"),
        FontEmbedding::Installable | FontEmbedding::Editable => {}
    }
    if held.len() >= MAX_DOCUMENT_FACES { return Err("font.too-many"); }
    if held_bytes.saturating_add(bytes.len()) > MAX_DOCUMENT_FONT_BYTES { return Err("font.document-full"); }
    if held.iter().any(|face| face.family == identity.family && face.weight == identity.weight && face.italic == identity.italic) { return Err("font.duplicate"); }
    Ok(identity)
}

/// 🔤️ One face as a family lists it; `face` is its index in the grouped list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FamilyFace { pub face: usize, pub style: String, pub weight: u16, pub italic: bool }

/// 👪️ One family with its faces by weight, upright before italic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FontFamily { pub name: String, pub faces: Vec<FamilyFace> }

/// 🗂️ The families of `faces`, ordered by name.
pub fn font_families(faces: &[FontIdentity]) -> Vec<FontFamily> {
    let mut families = std::collections::BTreeMap::<&str, Vec<FamilyFace>>::new();
    for (face, identity) in faces.iter().enumerate() {
        families.entry(&identity.family).or_default().push(FamilyFace { face, style: identity.style.clone(), weight: identity.weight, italic: identity.italic });
    }
    families.into_iter().map(|(name, mut faces)| { faces.sort_by_key(|face| (face.weight, face.italic, face.face)); FontFamily { name: name.to_string(), faces } }).collect()
}

/// ⚖️ The CSS `font-weight` matching order: the smaller key wins.
fn weight_rank(wanted: u16, weight: u16) -> (u8, u16) {
    let distance = wanted.abs_diff(weight);
    if (400..=500).contains(&wanted) {
        if weight >= wanted && weight <= 500 { (0, distance) } else if weight < wanted { (1, distance) } else { (2, distance) }
    } else if (wanted < 400) == (weight <= wanted) || weight == wanted { (0, distance) } else { (1, distance) }
}

/// 🔁️ The face that stands for `wanted`, and what to tell the user when it is not the wanted one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FontChoice { pub face: usize, pub notice: Option<FontMessage> }

/// 🔎️ The face of `family` closest to `weight` and `italic`, else of `fallback`; `None` when neither family has a face.
pub fn choose_face(families: &[FontFamily], family: &str, weight: u16, italic: bool, fallback: &str) -> Option<FontChoice> {
    let closest = |name: &str| families.iter().find(|known| known.name == name).and_then(|known| known.faces.iter().min_by_key(|face| (face.italic != italic, weight_rank(weight, face.weight))));
    if let Some(found) = closest(family) {
        let notice = (found.weight != weight || found.italic != italic).then(|| FontMessage {
            en: format!("{family} has no such style; showing {} instead.", found.style),
            de: format!("{family} hat diesen Schnitt nicht; stattdessen wird {} angezeigt.", found.style),
        });
        return Some(FontChoice { face: found.face, notice });
    }
    closest(fallback).map(|found| FontChoice { face: found.face, notice: Some(FontMessage {
        en: format!("The font {family} is missing; showing {fallback} instead. The text keeps its font until you replace it."),
        de: format!("Die Schrift {family} fehlt; stattdessen wird {fallback} angezeigt. Der Text behält seine Schrift, bis du sie ersetzt."),
    }) })
}

/// 👀️ The line a family list shows: the family's own name in its upright face closest to regular.
pub fn preview_line(family: &FontFamily) -> Option<(usize, &str)> {
    family.faces.iter().min_by_key(|face| (face.italic, weight_rank(400, face.weight))).map(|face| (face.face, family.name.as_str()))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
