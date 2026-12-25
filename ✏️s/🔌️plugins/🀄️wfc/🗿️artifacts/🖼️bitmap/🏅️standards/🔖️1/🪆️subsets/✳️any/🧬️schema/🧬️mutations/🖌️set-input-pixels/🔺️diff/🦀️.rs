//! 🔺️ Sparse diff builder for `SetInputPixels` — one real region entry on the `inputRegions` lane,
//! never a whole-buffer capture.

use crate::diff::{BitmapDiff, BitmapInputPatch, BitmapInputWrite, BitmapPixelRegion};
use crate::schema::snapshot::{read_region, BitmapSnapshot};

pub fn diff(payload: &super::SetInputPixels, base: &BitmapSnapshot) -> protocol::MutationOutcome<BitmapDiff> {
    let region = &payload.pixels;
    if payload.width == 0 || payload.height == 0 || (payload.width as usize).checked_mul(payload.height as usize) != Some(region.len()) {
        return protocol::MutationOutcome::fatal("mutation.invariant", crate::schema::snapshot::messages::REGION_LENGTH.with(&[&region.len(), &payload.width, &payload.height]).to_string(), ["pixels".to_string()]);
    }
    if payload.x.saturating_add(payload.width) > base.input.width || payload.y.saturating_add(payload.height) > base.input.height {
        return protocol::MutationOutcome::fatal("mutation.invariant", crate::schema::snapshot::messages::REGION_OUTSIDE.with(&[&base.input.width, &base.input.height]).to_string(), ["pixels".to_string()]);
    }
    if let Some(index) = region.iter().find(|index| usize::from(**index) >= base.input.palette.len()) {
        return protocol::MutationOutcome::error("mutation.target-missing", crate::schema::snapshot::messages::PALETTE_UNKNOWN.with(&[&index]).to_string(), ["pixels".to_string()]);
    }
    let Some(buffer) = base.input.indices() else {
        return protocol::MutationOutcome::fatal("mutation.apply.invalid-base", crate::schema::snapshot::messages::BASE_UNDECODABLE.with(&[]).to_string(), ["input".to_string()]);
    };
    if read_region(&buffer, base.input.width, base.input.height, payload.x, payload.y, payload.width, payload.height).as_deref() == Some(region.as_slice()) {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", crate::schema::snapshot::messages::REGION_HELD.with(&[]).to_string());
    }
    let entry = BitmapPixelRegion { x: payload.x, y: payload.y, width: payload.width, height: payload.height, pixels: payload.pixels.clone() };
    protocol::MutationOutcome::new(BitmapDiff { input: BitmapInputPatch { writes: vec![BitmapInputWrite::Region { region: entry }], ..Default::default() }, ..Default::default() })
}
