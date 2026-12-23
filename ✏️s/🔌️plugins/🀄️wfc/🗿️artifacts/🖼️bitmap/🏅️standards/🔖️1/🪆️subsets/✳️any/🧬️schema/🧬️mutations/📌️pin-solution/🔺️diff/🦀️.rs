//! 🔺️ Merges a complete solution into the document's pins through the packed pin edit's merge, skipping what can no longer take its
//! word; only a payload that is not a solution is refused.
use crate::diff::BitmapDiff;
use crate::schema::mutations::restore_pins::diff::merged_diff;
use crate::schema::snapshot::{color_word, solution_rect, BitmapSnapshot};

pub fn diff(payload: &super::PinSolution, base: &BitmapSnapshot) -> protocol::MutationOutcome<BitmapDiff> {
    let ordered = solution_rect(&payload.pins).is_some_and(|rect| payload.pins.iter().enumerate().all(|(at, pin)| (pin.x, pin.y) == rect.pixel(at)));
    if !ordered {
        return protocol::MutationOutcome::fatal("mutation.invariant", "A pinned solution must list a rectangle from the origin in row-major order.", ["pinned".to_string()]);
    }
    merged_diff(payload.pins.iter().map(|pin| (pin.x, pin.y, color_word(pin.color))), base)
}
