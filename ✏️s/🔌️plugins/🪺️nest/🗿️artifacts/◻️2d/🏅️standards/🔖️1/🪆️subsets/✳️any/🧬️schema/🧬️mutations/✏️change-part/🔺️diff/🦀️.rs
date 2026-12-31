//! 🔺️ Sparse diff builder of `change-part`.

use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{validate_part, Nest2dRefusal, part, Nest2dSnapshot};
use super::PartFieldEdit;
use crate::standards::v1::subsets::any::schema::mutations::support::{missing_part, insert_part, outcome};

/// 🔮️ The document after the mutation, or the typed refusal.
pub fn successor(payload: &super::ChangePart, base: &Nest2dSnapshot) -> Result<Nest2dSnapshot, Nest2dRefusal> {
    let current = part(base, &payload.id).ok_or_else(|| missing_part(&payload.id))?;
    let mut updated = current.clone();
    macro_rules! field {
        ($name:ident, $expected:expr, $replacement:expr) => {{
            if &current.$name != $expected { return Err(Nest2dRefusal::new("mutation.conflict", "part field changed", "Teilfeld wurde geändert", "part")); }
            updated.$name = $replacement.clone();
        }};
    }
    match &payload.edit {
        PartFieldEdit::Label { expected, replacement } => field!(label, expected, replacement),
        PartFieldEdit::Outline { expected, replacement } => field!(outline, expected, replacement),
        PartFieldEdit::Holes { expected, replacement } => field!(holes, expected, replacement),
        PartFieldEdit::Priority { expected, replacement } => field!(priority, expected, replacement),
        PartFieldEdit::Value { expected, replacement } => field!(value, expected, replacement),
        PartFieldEdit::Orientation { expected, replacement } => field!(orientation, expected, replacement),
        PartFieldEdit::Mirrorable { expected, replacement } => field!(mirrorable, expected, replacement),
        PartFieldEdit::GrainDegrees { expected, replacement } => field!(grain_degrees, expected, replacement),
        PartFieldEdit::Material { expected, replacement } => field!(material, expected, replacement),
        PartFieldEdit::Thickness { expected, replacement } => field!(thickness, expected, replacement),
        PartFieldEdit::Spacing { expected, replacement } => field!(spacing, expected, replacement),
        PartFieldEdit::AllowedStockIds { expected, replacement } => field!(allowed_stock_ids, expected, replacement),
        PartFieldEdit::Group { expected, replacement } => field!(group, expected, replacement),
        PartFieldEdit::MinimumGrade { expected, replacement } => field!(minimum_grade, expected, replacement),
    }
    validate_part(&updated)?;
    let mut next = base.clone();
    next.parts.retain(|part| part.id != payload.id);
    insert_part(&mut next, updated);
    Ok(next)
}

/// 🔺️ The delta the mutation applies.
pub fn diff(payload: &super::ChangePart, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> {
    outcome(base, successor(payload, base))
}
