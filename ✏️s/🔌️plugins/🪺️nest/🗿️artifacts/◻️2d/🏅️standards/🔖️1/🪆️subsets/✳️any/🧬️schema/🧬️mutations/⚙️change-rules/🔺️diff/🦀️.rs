//! 🔺️ Sparse diff builder of `change-rules`.

use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{validate_rules, validate_snapshot, Nest2dRefusal, Nest2dSnapshot};
use super::RuleFieldEdit;
use crate::standards::v1::subsets::any::schema::mutations::support::{outcome};

/// 🔮️ The document after the mutation, or the typed refusal.
pub fn successor(payload: &super::ChangeRules, base: &Nest2dSnapshot) -> Result<Nest2dSnapshot, Nest2dRefusal> {
    let mut next = base.clone();
    macro_rules! field { ($name:ident, $expected:expr, $replacement:expr) => {{
        if &base.rules.$name != $expected { return Err(Nest2dRefusal::new("mutation.conflict", "rule field changed", "Regelfeld wurde geändert", "rules")); }
        next.rules.$name = $replacement.clone();
    }}; }
    match &payload.edit {
        RuleFieldEdit::Spacing { expected, replacement } => field!(spacing, expected, replacement),
        RuleFieldEdit::Kerf { expected, replacement } => field!(kerf, expected, replacement),
        RuleFieldEdit::Objective { expected, replacement } => field!(objective, expected, replacement),
        RuleFieldEdit::PartInHole { expected, replacement } => field!(part_in_hole, expected, replacement),
        RuleFieldEdit::CommonLine { expected, replacement } => field!(common_line, expected, replacement),
        RuleFieldEdit::Guillotine { expected, replacement } => field!(guillotine, expected, replacement),
        RuleFieldEdit::StartCorner { expected, replacement } => field!(start_corner, expected, replacement),
        RuleFieldEdit::WorkLimit { expected, replacement } => field!(work_limit, expected, replacement),
        RuleFieldEdit::Seed { expected, replacement } => field!(seed, expected, replacement),
        RuleFieldEdit::SearchLanes { expected, replacement } => field!(search_lanes, expected, replacement),
        RuleFieldEdit::CurveTolerance { expected, replacement } => field!(curve_tolerance, expected, replacement),
        RuleFieldEdit::Linear { expected, replacement } => field!(linear, expected, replacement),
    }
    validate_rules(&next.rules)?;
    validate_snapshot(&next)?;
    Ok(next)
}

/// 🔺️ The delta the mutation applies.
pub fn diff(payload: &super::ChangeRules, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> {
    outcome(base, successor(payload, base))
}
