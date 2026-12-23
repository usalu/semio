//! 🔺️ The named pixels of the packed rectangle, merged into the document's pins; only a payload that does not decode is refused.
use crate::diff::{BitmapDiff, BitmapPinnedDelta, BitmapPinnedInsertion};
use crate::schema::snapshot::{packed_stride, packed_word, takes_pin, BitmapPinnedPixel, BitmapSnapshot, PIXEL_KEEP, PIXEL_UNPIN};

/// 🧩️ Gives every named pixel that can still take it its word, over the document's pins; the others are skipped and counted.
pub fn merged_diff(words: impl Iterator<Item = (u32, u32, u16)>, base: &BitmapSnapshot) -> protocol::MutationOutcome<BitmapDiff> {
    let mut pins: std::collections::BTreeMap<(u32, u32), u32> = base.pinned.iter().map(|pin| ((pin.y, pin.x), pin.color)).collect();
    let (mut skipped, mut first) = (0usize, (0, 0));
    for (x, y, word) in words {
        if word == PIXEL_KEEP {
            continue;
        }
        if !takes_pin(base, x, y, word) {
            if skipped == 0 {
                first = (x, y);
            }
            skipped += 1;
        } else if word == PIXEL_UNPIN {
            pins.remove(&(y, x));
        } else {
            pins.insert((y, x), u32::from(word));
        }
    }
    let pins: Vec<BitmapPinnedPixel> = pins.into_iter().map(|((y, x), color)| BitmapPinnedPixel { x, y, color }).collect();
    let outcome = match pins == base.pinned {
        true if skipped == 0 => return protocol::MutationOutcome::empty().warning("mutation.no-op", "The output already carries this pin assignment."),
        true => protocol::MutationOutcome::empty(),
        false => {
            let mut pinned = BitmapPinnedDelta::removals(&base.pinned, &(0..base.pinned.len()).collect::<Vec<_>>());
            pinned.inserted = pins.iter().enumerate().map(|(index, pin)| BitmapPinnedInsertion { index: index.try_into().expect("bitmap pin count fits its index"), row: *pin }).collect();
            protocol::MutationOutcome::new(BitmapDiff { pinned, ..Default::default() })
        }
    };
    match skipped {
        0 => outcome,
        _ => outcome.warning("mutation.partial", format!("{skipped} pixel(s) can no longer take this pin edit and were skipped, first at ({}, {}).", first.0, first.1)),
    }
}

pub fn diff(payload: &super::RestorePins, base: &BitmapSnapshot) -> protocol::MutationOutcome<BitmapDiff> {
    let rect = payload.rect();
    if !rect.well_formed() || packed_stride(&payload.pins, rect.area()).is_none() {
        return protocol::MutationOutcome::fatal("mutation.invariant", "A pin edit must name a rectangle with one word per pixel.", ["pinned".to_string()]);
    }
    let words = (0..rect.area()).map(|at| {
        let (x, y) = rect.pixel(at);
        (x, y, packed_word(&payload.pins, at, rect.area()).unwrap_or(PIXEL_KEEP))
    });
    merged_diff(words, base)
}
