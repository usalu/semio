//! 🔺️ Sparse diff builder of `replace-content`.

use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{validate_snapshot, Nest2dRefusal, Nest2dSnapshot};
use crate::standards::v1::subsets::any::schema::mutations::support::{outcome};

/// 🔮️ The document after the mutation, or the typed refusal.
pub fn successor(payload: &super::ReplaceContent, base: &Nest2dSnapshot) -> Result<Nest2dSnapshot, Nest2dRefusal> {
    let _ = base;
    validate_snapshot(&payload.snapshot)?;
    Ok(payload.snapshot.clone())
}

/// 🔺️ The delta the mutation applies.
pub fn diff(payload: &super::ReplaceContent, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> {
    outcome(base, successor(payload, base))
}
