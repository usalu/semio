//! 🔺️ Sparse diff builder of `change-rules`.

use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{validate_rules, Nest2dRefusal, Nest2dSnapshot};
use crate::standards::v1::subsets::any::schema::mutations::support::{outcome};

/// 🔮️ The document after the mutation, or the typed refusal.
pub fn successor(payload: &super::ChangeRules, base: &Nest2dSnapshot) -> Result<Nest2dSnapshot, Nest2dRefusal> {
    validate_rules(&payload.rules)?;
    let mut next = base.clone();
    next.rules = payload.rules;
    Ok(next)
}

/// 🔺️ The delta the mutation applies.
pub fn diff(payload: &super::ChangeRules, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> {
    outcome(base, successor(payload, base))
}
