//! 🃏️ What the editor needs from the card registry: catalogue ids, placement, media matching and field edits, generic over every row.

use crate::faults::{CARD_VALUE_INVALID, KIND_UNKNOWN};
use crate::patch_document::text_chunks;
use semio_plugin::Fault;
use semio_s_artifact_layout_layout_model::{Frame, LayoutBounds};

pub use semio_s_artifact_layout_card_registry::contract::{content::format_color, content::parse_color, CardContent, CardContentError, CardDescriptor, CardEntry, CardFieldKind, CardLabel, CardValue};
pub use semio_s_artifact_layout_card_registry::{entries, entry};

/// 🏷️ Prefix that keeps a card's catalogue id apart from the built-in frame tools.
pub const CATALOGUE_PREFIX: &str = "card-";

/// 🆔️ The catalogue and `addFrame` id of a card row.
pub fn catalogue_id(card: &CardEntry) -> String {
    format!("{CATALOGUE_PREFIX}{}", card.descriptor.kind)
}

/// 🔎️ The row a catalogue id names.
pub fn from_catalogue_id(id: &str) -> Option<&'static CardEntry> {
    entry(id.strip_prefix(CATALOGUE_PREFIX)?)
}

/// 🆕️ A freshly placed card: the descriptor's size, no authored field.
pub fn frame(card: &CardEntry, id: String, layer_id: String, x: f64, y: f64, link_id: Option<String>) -> Frame {
    let [width, height] = card.descriptor.default_size;
    Frame::Card { id, layer_id, bounds: LayoutBounds { x, y, width, height, rotation: 0.0 }, locked: None, visible: None, card_kind: card.descriptor.kind.into(), content: CardContent::default().canonical(), link_id }
}

/// 📎️ The media type a `data:` URL declares.
pub fn data_url_mime(url: &str) -> &str {
    url.strip_prefix("data:").and_then(|rest| rest.split([';', ',']).next()).unwrap_or_default()
}

/// 🔍️ The first row that reads a file of this media type, or else of this file name's extension.
pub fn for_media(mime: &str, name: &str) -> Option<&'static CardEntry> {
    for_media_in(entries(), mime, name)
}

/// 🔍️ [`for_media`] over an explicit roster.
pub fn for_media_in(rows: &'static [CardEntry], mime: &str, name: &str) -> Option<&'static CardEntry> {
    let extension = name.rsplit_once('.').map(|(_, extension)| extension).unwrap_or_default();
    rows.iter()
        .find(|row| row.descriptor.media.iter().any(|media| media.mime.eq_ignore_ascii_case(mime)))
        .or_else(|| rows.iter().find(|row| row.descriptor.media.iter().any(|media| media.extensions.iter().any(|candidate| candidate.eq_ignore_ascii_case(extension)))))
}

/// ✍️ The canonical content after writing `value` at `path` (`key`, `key.alpha` or `key.chunk.start.end.stamp`); `None` when nothing changes.
pub fn edit(card_kind: &str, content: &str, path: &str, value: &str) -> Result<Option<String>, Fault> {
    let descriptor = entry(card_kind).ok_or_else(|| KIND_UNKNOWN.fault())?.descriptor;
    edit_with(descriptor, content, path, value)
}

/// ✍️ [`edit`] against an explicit descriptor.
pub fn edit_with(descriptor: &CardDescriptor, content: &str, path: &str, value: &str) -> Result<Option<String>, Fault> {
    let invalid = || CARD_VALUE_INVALID.fault();
    let record = CardContent::parse(content).map_err(|_| invalid())?;
    let (key, part) = path.split_once('.').map_or((path, ""), |(key, part)| (key, part));
    let field = descriptor.field(key).ok_or_else(invalid)?;
    let number = |text: &str| text.trim().parse::<f64>().ok().filter(|number| number.is_finite()).ok_or_else(invalid);
    let (previous, next) = match field.kind {
        CardFieldKind::Text { .. } => {
            let previous = record.text(descriptor, key);
            let next = if part.is_empty() {
                value.to_owned()
            } else {
                let span = text_chunks::guarded_range(part, "chunk", &text_chunks::fingerprint(previous.as_bytes()), previous.len())?;
                if !previous.is_char_boundary(span.start) || !previous.is_char_boundary(span.end) {
                    return Err(invalid());
                }
                let mut next = previous.clone();
                next.replace_range(span, value);
                next
            };
            (CardValue::Text(previous), CardValue::Text(next))
        }
        CardFieldKind::Number { .. } => (CardValue::Number(record.number(descriptor, key)), CardValue::Number(number(value)?)),
        CardFieldKind::Flag => (CardValue::Flag(record.flag(descriptor, key)), CardValue::Flag(match value { "true" | "1" => true, "false" | "0" => false, _ => return Err(invalid()) })),
        CardFieldKind::Color => {
            let previous = record.color(descriptor, key);
            let next = if part == "alpha" {
                [previous[0], previous[1], previous[2], number(value)?.clamp(0.0, 1.0) as f32]
            } else {
                let text = value.trim();
                let opaque = text.len() == 7;
                let mut color = parse_color(&if opaque { format!("{text}ff") } else { text.to_owned() }).ok_or_else(invalid)?;
                if opaque {
                    color[3] = previous[3];
                }
                color
            };
            (CardValue::Text(format_color(previous)), CardValue::Text(format_color(next)))
        }
        CardFieldKind::Choice { .. } => (CardValue::Text(record.text(descriptor, key)), CardValue::Text(value.to_owned())),
    };
    if !semio_s_artifact_layout_card_registry::contract::content::admits(field, &next) {
        return Err(invalid());
    }
    Ok((previous != next).then(|| record.with(key, next).canonical()))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
