//! 🔺️ Sparse diff builder for `PaintInputStroke` — one region entry on the `inputRegions` lane over the
//! bounding box of the painted cells, read off the BASE buffer, so the stroke replays on any base: cells a
//! smaller sample no longer holds are skipped (`mutation.partial`), and a stroke with none left is an error.

use super::{stroke_cells, stroke_extent, BITMAP_STROKE_MAXIMUM_POINTS};
use crate::diff::{BitmapDiff, BitmapInputPatch, BitmapInputWrite, BitmapPixelRegion};
use crate::schema::snapshot::{read_region, BitmapSnapshot};

pub fn diff(payload: &super::PaintInputStroke, base: &BitmapSnapshot) -> protocol::MutationOutcome<BitmapDiff> {
    if payload.points.is_empty() || payload.points.len() > BITMAP_STROKE_MAXIMUM_POINTS {
        return protocol::MutationOutcome::fatal("mutation.invariant", crate::schema::snapshot::messages::STROKE_LENGTH.with(&[&BITMAP_STROKE_MAXIMUM_POINTS, &payload.points.len()]).to_string(), ["points".to_string()]);
    }
    if payload.color as usize >= base.input.palette.len() {
        return protocol::MutationOutcome::error("mutation.target-missing", crate::schema::snapshot::messages::PALETTE_UNKNOWN.with(&[&payload.color]).to_string(), ["color".to_string()]);
    }
    let Some(buffer) = base.input.indices() else {
        return protocol::MutationOutcome::fatal("mutation.apply.invalid-base", crate::schema::snapshot::messages::BASE_UNDECODABLE.with(&[]).to_string(), ["input".to_string()]);
    };
    let Some(((x, y, width, height), inside)) = stroke_extent(&payload.points, base.input.width, base.input.height) else {
        return protocol::MutationOutcome::error("mutation.target-missing", crate::schema::snapshot::messages::STROKE_OUTSIDE.with(&[&base.input.width, &base.input.height]).to_string(), ["points".to_string()]);
    };
    let Some(prior) = read_region(&buffer, base.input.width, base.input.height, x, y, width, height) else {
        return protocol::MutationOutcome::fatal("mutation.apply.invalid-base", crate::schema::snapshot::messages::STROKE_REGION_UNREADABLE.with(&[]).to_string(), ["input".to_string()]);
    };
    let mut region = prior.clone();
    for cell in &inside {
        region[((cell.y - y) * width + (cell.x - x)) as usize] = payload.color as u8;
    }
    if region == prior {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", crate::schema::snapshot::messages::STROKE_HELD.with(&[]).to_string());
    }
    let outcome = protocol::MutationOutcome::new(BitmapDiff { input: BitmapInputPatch { writes: vec![BitmapInputWrite::Region { region: BitmapPixelRegion { x, y, width, height, pixels: region.to_vec() } }], ..Default::default() }, ..Default::default() });
    let total = stroke_cells(&payload.points).len();
    if inside.len() < total {
        return outcome.warning("mutation.partial", crate::schema::snapshot::messages::STROKE_CLIPPED.with(&[&base.input.width, &base.input.height]).to_string());
    }
    outcome
}
