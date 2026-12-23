//! 🔺️ Sparse diff builder for `UnpinPixel` — one id-keyed removal from `pinned`.

use crate::diff::{BitmapDiff, BitmapPinnedDelta};
use crate::schema::snapshot::{pin_index, pin_key, BitmapSnapshot};

pub fn diff(payload: &super::UnpinPixel, base: &BitmapSnapshot) -> protocol::MutationOutcome<BitmapDiff> {
    let key = pin_key(payload.x, payload.y);
    if pin_index(base, payload.x, payload.y).is_none() {
        return protocol::MutationOutcome::empty().warning("mutation.partial", format!("1 pixel(s) can no longer take this pin edit and were skipped, first at ({}, {}).", payload.x, payload.y));
    }
    protocol::MutationOutcome::new(BitmapDiff { pinned: BitmapPinnedDelta::removal(&base.pinned, base.pinned.iter().position(|row| protocol::list_delta::Keyed::key(row) == key).unwrap_or(usize::MAX)), ..Default::default() })
}
