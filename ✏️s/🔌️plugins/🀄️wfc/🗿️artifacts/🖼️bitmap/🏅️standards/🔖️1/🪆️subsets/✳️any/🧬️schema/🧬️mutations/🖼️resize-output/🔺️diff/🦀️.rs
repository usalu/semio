//! 🔺️ Sparse diff builder for `ResizeOutput` — the output lane plus the pin rows a shrink strands.

use crate::diff::{BitmapDiff, BitmapPinnedDelta};
use crate::schema::snapshot::{pin_key, BitmapOutputSpec, BitmapSnapshot, BITMAP_MAX_EDGE};

pub fn diff(payload: &super::ResizeOutput, base: &BitmapSnapshot) -> protocol::MutationOutcome<BitmapDiff> {
    if payload.width == 0 || payload.height == 0 {
        return protocol::MutationOutcome::fatal("mutation.invariant", "An output bitmap may not have a zero edge.".to_string(), ["output".to_string()]);
    }
    if payload.width > BITMAP_MAX_EDGE || payload.height > BITMAP_MAX_EDGE {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("An output edge may not exceed {BITMAP_MAX_EDGE}."), ["output".to_string()]);
    }
    let output = BitmapOutputSpec { width: payload.width, height: payload.height, periodic: payload.periodic };
    if base.output == output {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("The output is already {}×{}.", payload.width, payload.height));
    }
    let pinned_removed: Vec<String> = base.pinned.iter().filter(|pin| pin.x >= payload.width || pin.y >= payload.height).map(|pin| pin_key(pin.x, pin.y)).collect();
    let restricted: Vec<_> = base.restricted.iter().filter(|row| row.x < payload.width && row.y < payload.height).copied().collect();
    let released: std::collections::BTreeSet<(u32, u32)> = base.restricted.iter().filter(|row| row.x >= payload.width || row.y >= payload.height).map(|row| (row.y, row.x)).collect();
    let cascaded = pinned_removed.len() + released.len();
    let restricted = (restricted.len() != base.restricted.len()).then_some(restricted);
    let outcome = protocol::MutationOutcome::new(BitmapDiff { output: Some(output), pinned: BitmapPinnedDelta::removals(&base.pinned, &base.pinned.iter().enumerate().filter(|(_, row)| pinned_removed.contains(&protocol::list_delta::Keyed::key(*row))).map(|(index, _)| index).collect::<Vec<_>>()), restricted, ..Default::default() });
    if cascaded == 0 {
        outcome
    } else {
        outcome.info("mutation.cascade", format!("{cascaded} pinned or restricted pixel(s) fell outside the new output and were removed."))
    }
}
