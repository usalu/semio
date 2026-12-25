//! 🃏️ The contract every Layout card kind implements.
//!
//! A card kind is one [`CardEntry`] row: a static descriptor and a function that opens a stepwise job. The job turns the
//! card's content into one [`CardDrawing`] in card-local units. The host places that drawing with a single affine map, so
//! moving or turning a card never redraws it, and every export format encodes the same drawing.
//!
//! @see 🧬️ `🧬️schema/🔣️.json` for the language-neutral records and 🧪️ `🧪️tests/🦀️.rs` for the laws.

#[path = "🖍️drawing/🦀️.rs"]
pub mod drawing;
#[path = "📇️descriptor/🦀️.rs"]
pub mod descriptor;
#[path = "📝️content/🦀️.rs"]
pub mod content;
#[path = "🧵️job/🦀️.rs"]
pub mod job;
#[path = "🧮️flatten/🦀️.rs"]
pub mod flatten;
#[path = "⚖️laws/🦀️.rs"]
pub mod laws;
#[path = "✒️synthesis/🦀️.rs"]
pub mod synthesis;

pub use content::{CardContent, CardContentError, CardValue};
pub use descriptor::{CardChoice, CardDescriptor, CardEntry, CardField, CardFieldKind, CardLabel, CardMedia};
pub use drawing::{CardAffine, CardCap, CardClip, CardColor, CardDrawing, CardImage, CardJoin, CardNode, CardPath, CardPoint, CardRule, CardSegment, CardStroke, IDENTITY};
pub use flatten::{flatten, CardPrimitive, PlacedClip};
pub use job::{run, CardAsset, CardBudget, CardFidelity, CardInput, CardIssue, CardJob, CardOutline, CardProgress, CardServices, CardSeverity, CardTurn};

/// 🗂️ Finds the row of `kind`.
pub fn entry_of(entries: &'static [CardEntry], kind: &str) -> Option<&'static CardEntry> {
    entries.iter().find(|entry| entry.descriptor.kind == kind)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
