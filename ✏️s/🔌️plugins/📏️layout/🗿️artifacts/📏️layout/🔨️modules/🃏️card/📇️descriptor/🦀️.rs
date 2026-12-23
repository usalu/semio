//! 📇️ What the host knows about a card kind without running it: names, defaults, editable fields and accepted media.

use crate::job::{CardInput, CardJob};

/// 🗣️ One label in every supported language; no language is a default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CardLabel {
    pub en: &'static str,
    pub de: &'static str,
}

/// 🔘️ One option of a choice field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CardChoice {
    pub value: &'static str,
    pub label: CardLabel,
}

/// 🎛️ The value a field holds and the control that edits it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CardFieldKind {
    Text { multiline: bool, maximum_bytes: usize },
    Number { minimum: f64, maximum: f64, step: f64 },
    Flag,
    Color,
    Choice { options: &'static [CardChoice] },
}

/// 🏷️ One editable field; `default` is spelled as canonical JSON.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CardField {
    pub key: &'static str,
    pub label: CardLabel,
    pub kind: CardFieldKind,
    pub default: &'static str,
}

/// 📎️ One media type the card reads from its linked asset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CardMedia {
    pub mime: &'static str,
    pub extensions: &'static [&'static str],
}

/// 📇️ The static description of a card kind.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CardDescriptor {
    pub kind: &'static str,
    pub label: CardLabel,
    pub description: CardLabel,
    pub icon: &'static str,
    pub default_size: [f64; 2],
    pub fields: &'static [CardField],
    pub media: &'static [CardMedia],
}

impl CardDescriptor {
    /// 🔎️ The field named `key`.
    pub fn field(&self, key: &str) -> Option<&'static CardField> {
        self.fields.iter().find(|field| field.key == key)
    }
}

/// 🧩️ The one row a card extension contributes.
#[derive(Clone, Copy)]
pub struct CardEntry {
    pub descriptor: &'static CardDescriptor,
    pub open: fn(CardInput) -> Box<dyn CardJob>,
}

impl std::fmt::Debug for CardEntry {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_tuple("CardEntry").field(&self.descriptor.kind).finish()
    }
}
