//! 🔺️ Sparse diff builder for `ChangeSeed` — a single-field scalar delta.

use crate::diff::BitmapDiff;
use crate::schema::snapshot::BitmapSnapshot;

pub fn diff(payload: &super::ChangeSeed, base: &BitmapSnapshot) -> protocol::MutationOutcome<BitmapDiff> {
    if base.seed == payload.seed {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", crate::schema::snapshot::messages::SEED_HELD.with(&[&payload.seed]).to_string());
    }
    protocol::MutationOutcome::new(BitmapDiff { seed: Some(payload.seed), ..Default::default() })
}
