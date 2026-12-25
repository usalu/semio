//! 🔺️ Replaces the allowed colours of the named pixels and releases the pins the new sets exclude. A pixel that is gone, or whose
//! colours all are, is skipped, a set that lost some colours is narrowed to the rest, and both are counted.
use crate::diff::{BitmapDiff, BitmapPinnedDelta};
use crate::schema::snapshot::{
    packed_bytes, packed_colors, packed_stride, packed_word, releases_pin, restricted_with, surviving_colors, takes_set, BitmapPixel, BitmapRestrictedPixel, BitmapSnapshot, PIXEL_KEEP,
};

pub fn diff(payload: &super::RestrictPixels, base: &BitmapSnapshot) -> protocol::MutationOutcome<BitmapDiff> {
    let rect = payload.rect();
    if !rect.well_formed() || packed_stride(&payload.cells, rect.area()).is_none() {
        return protocol::MutationOutcome::fatal("mutation.invariant", crate::schema::snapshot::messages::RESTRICTION_SHAPE.with(&[]).to_string(), ["restricted".to_string()]);
    }
    let ascending = |set: &String| packed_bytes(set).is_some() && packed_colors(set).try_fold(None, |last, color| last.is_none_or(|last| last < color).then_some(Some(color))).is_some();
    if !payload.sets.iter().all(ascending) {
        return protocol::MutationOutcome::fatal("mutation.invariant", crate::schema::snapshot::messages::COLOUR_ORDER.with(&[]).to_string(), ["restricted".to_string()]);
    }
    let palette = base.input.palette.len();
    let (mut cells, mut allowed) = (Vec::new(), Vec::new());
    let (mut skipped, mut first) = (0usize, (0, 0));
    for at in 0..rect.area() {
        let (x, y) = rect.pixel(at);
        let Some(word) = packed_word(&payload.cells, at, rect.area()).filter(|word| *word != PIXEL_KEEP) else { continue };
        let Some(set) = payload.sets.get(usize::from(word)) else {
            return protocol::MutationOutcome::fatal("mutation.invariant", crate::schema::snapshot::messages::COLOUR_SET_MISSING.with(&[]).to_string(), [crate::schema::snapshot::pin_key(x, y)]);
        };
        let taken = takes_set(base, x, y, set);
        if !taken || surviving_colors(set, palette).count() != packed_colors(set).count() {
            if skipped == 0 {
                first = (x, y);
            }
            skipped += 1;
        }
        if taken {
            cells.push(BitmapPixel { x, y });
            allowed.extend(surviving_colors(set, palette).map(|color| BitmapRestrictedPixel { x, y, color }));
        }
    }
    let released: Vec<usize> = base
        .pinned
        .iter()
        .enumerate()
        .filter(|(_, pin)| {
            let inside = pin.x >= rect.x && pin.y >= rect.y && pin.x - rect.x < rect.width && pin.y - rect.y < rect.height;
            inside
                && packed_word(&payload.cells, (pin.y - rect.y) as usize * rect.width as usize + (pin.x - rect.x) as usize, rect.area())
                    .filter(|word| *word != PIXEL_KEEP)
                    .and_then(|word| payload.sets.get(usize::from(word)))
                    .is_some_and(|set| releases_pin(base, pin.x, pin.y, set, pin.color))
        })
        .map(|(index, _)| index)
        .collect();
    let restricted = restricted_with(&base.restricted, &cells, &allowed);
    let restricted = (restricted != base.restricted).then_some(restricted);
    if restricted.is_none() && released.is_empty() && skipped == 0 {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", crate::schema::snapshot::messages::RESTRICTIONS_HELD.with(&[]).to_string());
    }
    let mut outcome = protocol::MutationOutcome::new(BitmapDiff { restricted, pinned: BitmapPinnedDelta::removals(&base.pinned, &released), ..Default::default() });
    if skipped > 0 {
        outcome = outcome.warning("mutation.partial", crate::schema::snapshot::messages::RESTRICTION_SKIPPED.with(&[&skipped, &first.0, &first.1]).to_string());
    }
    if let Some(pin) = released.first().map(|index| base.pinned[*index]) {
        outcome = outcome.info("mutation.cascade", crate::schema::snapshot::messages::PINS_RELEASED.with(&[&released.len(), &pin.x, &pin.y]).to_string());
    }
    outcome
}
