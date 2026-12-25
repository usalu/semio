//! ↩️ The pins the edit releases, then the prior allowed colours of exactly the pixels it changes: an inverse list is applied
//! back to front, so the restrictions are back before the pins.
use crate::schema::snapshot::{pack_words, packed_word, pin_word, releases_pin, restricted_colors, set_word, surviving_colors, takes_set, BitmapSnapshot, PIXEL_KEEP};

pub fn inverse<Op>(payload: &super::RestrictPixels, base: &BitmapSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::restrict_pixels::RestrictPixels> + From<crate::standards::v1::subsets::any::schema::mutations::restore_pins::RestorePins>,
{
    let rect = payload.rect();
    if !rect.well_formed() {
        return Ok(Vec::new());
    }
    let held: std::collections::BTreeMap<(u32, u32), u32> = base.pinned.iter().map(|pin| ((pin.y, pin.x), pin.color)).collect();
    let mut sets = Vec::new();
    let (mut cells, mut pins) = (Vec::with_capacity(rect.area()), Vec::with_capacity(rect.area()));
    for at in 0..rect.area() {
        let (x, y) = rect.pixel(at);
        let new = packed_word(&payload.cells, at, rect.area()).filter(|word| *word != PIXEL_KEEP).and_then(|word| payload.sets.get(usize::from(word)));
        cells.push(match new {
            Some(new) if takes_set(base, x, y, new) && !restricted_colors(&base.restricted, x, y).eq(surviving_colors(new, base.input.palette.len())) => set_word(&mut sets, restricted_colors(&base.restricted, x, y)),
            _ => PIXEL_KEEP,
        });
        pins.push(match (new, held.get(&(y, x))) {
            (Some(new), Some(color)) if releases_pin(base, x, y, new, *color) => pin_word(Some(*color)),
            _ => PIXEL_KEEP,
        });
    }
    let mut steps = Vec::new();
    if pins.iter().any(|word| *word != PIXEL_KEEP) {
        steps.push(crate::schema::mutations::restore_pins::restore_pins(crate::schema::mutations::restore_pins::RestorePins { x: rect.x, y: rect.y, width: rect.width, height: rect.height, pins: pack_words(&pins) }));
    }
    if !sets.is_empty() {
        steps.push(crate::schema::mutations::restrict_pixels::restrict_pixels(super::RestrictPixels { sets, cells: pack_words(&cells), ..payload.clone() }));
    }
    Ok(steps)
}
