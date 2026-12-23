//! 🔺️ Sparse diff builder for `PinPixel` — one id-keyed upsert into `pinned`, inserted at the
//! CANONICAL row-major position rather than appended, so `unpin-pixel` removes exactly what this
//! inserted (the point-invertibility law).

use crate::diff::{BitmapDiff, BitmapPinnedPatch, BitmapRow, BitmapPinnedDelta, BitmapPinnedModification};
use crate::schema::snapshot::{color_word, pin_index, pin_key, takes_pin, BitmapPinnedPixel, BitmapSnapshot};

pub fn diff(payload: &super::PinPixel, base: &BitmapSnapshot) -> protocol::MutationOutcome<BitmapDiff> {
    if !takes_pin(base, payload.x, payload.y, color_word(payload.color)) {
        return protocol::MutationOutcome::empty().warning("mutation.partial", format!("1 pixel(s) can no longer take this pin edit and were skipped, first at ({}, {}).", payload.x, payload.y));
    }
    let pin = BitmapPinnedPixel { x: payload.x, y: payload.y, color: payload.color };
    match pin_index(base, payload.x, payload.y) {
        Some(at) if base.pinned[at] == pin => protocol::MutationOutcome::empty().warning("mutation.no-op", format!("({}, {}) is already pinned to colour {}.", payload.x, payload.y, payload.color)),
        Some(_) => protocol::MutationOutcome::new(BitmapDiff { pinned: BitmapPinnedDelta { modified: vec![BitmapPinnedModification { id: pin_key(payload.x, payload.y), patch: BitmapPinnedPatch { color: Some(payload.color) } }], ..Default::default() }, ..Default::default() }),
        None => protocol::MutationOutcome::new(BitmapDiff { pinned: BitmapPinnedDelta::insertion(BitmapRow::insert_at(&base.pinned, &pin), pin), ..Default::default() }),
    }
}
