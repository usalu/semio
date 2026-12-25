//! 🔺️ Sparse delta of `change-rules`.

use crate::schema::mutations::{invalid, no_op, outcome};
use crate::diff::{Nest3dDiff};
use crate::schema::snapshot::Nest3dSnapshot;

pub fn diff(payload: &super::ChangeRules, base: &Nest3dSnapshot) -> protocol::MutationOutcome<Nest3dDiff> {
    if let Err(reason) = payload.rules.validate() {
        return invalid(reason, "rules");
    }
    if base.rules == payload.rules {
        return no_op("The rules already have these values.".to_string());
    }
    outcome(Nest3dDiff { rules: Some(payload.rules.clone()), ..Default::default() })
}
