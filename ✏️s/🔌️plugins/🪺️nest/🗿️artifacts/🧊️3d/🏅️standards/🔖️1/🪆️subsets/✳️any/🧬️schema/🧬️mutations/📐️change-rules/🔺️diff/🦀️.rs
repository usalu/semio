//! 🔺️ Sparse delta of `change-rules`.

use crate::schema::mutations::{invalid, no_op, outcome};
use crate::diff::{Nest3dDiff, Rules3dPatch};
use crate::schema::snapshot::Nest3dSnapshot;

pub fn diff(payload: &super::ChangeRules, base: &Nest3dSnapshot) -> protocol::MutationOutcome<Nest3dDiff> {
    let mut rules = base.rules.clone();
    if !payload.edit.apply(&mut rules) {
        return protocol::MutationOutcome::fatal("mutation.conflict", "Packing rule changed. / Packregel wurde geändert.", ["rules"]);
    }
    if let Err(reason) = rules.validate() {
        return invalid(reason, "rules");
    }
    if rules == base.rules {
        return no_op("The rule already has this value.".to_string());
    }
    outcome(Nest3dDiff { rules: Some(Rules3dPatch { edits: vec![payload.edit] }), ..Default::default() })
}
