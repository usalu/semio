//! 🔺️ Sparse diff builder for `AddPaletteColor` — the new palette, plus the renumbered pixel buffer
//! and pin rows ONLY when the insert actually renumbers something (an append never does).

use crate::diff::{BitmapDiff, BitmapInputPatch, BitmapInputWrite, BitmapPaletteDelta, BitmapPinnedPatch, BitmapPixelCell, BitmapPinnedDelta, BitmapPinnedModification};
use crate::schema::snapshot::{pin_key, BitmapRestrictedPixel, BitmapSnapshot, BITMAP_MAX_PALETTE};

pub fn diff(payload: &super::AddPaletteColor, base: &BitmapSnapshot) -> protocol::MutationOutcome<BitmapDiff> {
    if [payload.color.r,payload.color.g,payload.color.b,payload.color.a].into_iter().any(|channel|channel>255) {
        return protocol::MutationOutcome::fatal("mutation.invariant",crate::schema::snapshot::messages::CHANNEL_RANGE.with(&[]).to_string(),["palette".to_string()]);
    }
    if payload.index > base.input.palette.len() {
        return protocol::MutationOutcome::fatal("mutation.invariant", crate::schema::snapshot::messages::PALETTE_PAST_END.with(&[&payload.index, &base.input.palette.len()]).to_string(), ["palette".to_string()]);
    }
    if base.input.palette.len() >= BITMAP_MAX_PALETTE {
        return protocol::MutationOutcome::fatal("mutation.invariant", crate::schema::snapshot::messages::PALETTE_FULL.with(&[&BITMAP_MAX_PALETTE]).to_string(), ["palette".to_string()]);
    }
    let Some(buffer) = base.input.indices() else {
        return protocol::MutationOutcome::fatal("mutation.apply.invalid-base", crate::schema::snapshot::messages::BASE_UNDECODABLE.with(&[]).to_string(), ["input".to_string()]);
    };
    let boundary = payload.index as u32;
    let width = base.input.width as usize;
    let cells: Vec<BitmapPixelCell> = buffer.iter().enumerate().filter(|(_, value)| u32::from(**value) >= boundary).map(|(at, value)| BitmapPixelCell { x: (at % width) as u32, y: (at / width) as u32, value: u32::from(*value) + 1 }).collect();
    let patched: Vec<BitmapPinnedModification> = base.pinned.iter().filter(|pin| pin.color >= boundary).map(|pin| BitmapPinnedModification { id: pin_key(pin.x, pin.y), patch: BitmapPinnedPatch { color: Some(pin.color + 1) } }).collect();
    let writes = if cells.is_empty() { Vec::new() } else { vec![BitmapInputWrite::Cells { cells }] };
    let restricted = base.restricted.iter().any(|row| row.color >= boundary).then(|| base.restricted.iter().map(|row| if row.color >= boundary { BitmapRestrictedPixel { color: row.color + 1, ..*row } } else { *row }).collect());
    protocol::MutationOutcome::new(BitmapDiff { restricted, input: BitmapInputPatch { writes, ..Default::default() }, palette: BitmapPaletteDelta::insertion(boundary, payload.color), pinned: BitmapPinnedDelta { modified: patched, ..Default::default() }, ..Default::default() })
}
