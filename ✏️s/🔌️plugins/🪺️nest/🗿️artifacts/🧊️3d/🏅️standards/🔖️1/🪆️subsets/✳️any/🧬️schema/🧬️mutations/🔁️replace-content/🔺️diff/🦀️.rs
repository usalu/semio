//! 🔺️ Sparse delta of `replace-content`.

use crate::schema::mutations::{invalid, no_op, outcome};
use crate::diff::{Nest3dDiff};
use crate::schema::snapshot::Nest3dSnapshot;

pub fn diff(payload: &super::ReplaceContent, base: &Nest3dSnapshot) -> protocol::MutationOutcome<Nest3dDiff> {
    let mut content = payload.content.clone();
    content.canonicalize();
    if let Err(reason) = content.validate() {
        return invalid(reason, "content");
    }
    if *base == content {
        return no_op("The document already has this content.".to_string());
    }
    outcome(Nest3dDiff::between(base, &content))
}
