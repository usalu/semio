//! ↩️ The prior pins of exactly the pixels the edit changes.
use crate::schema::snapshot::{pack_words, pin_word, BitmapSnapshot, PIXEL_KEEP};

pub fn inverse<Op>(payload: &super::RestorePins, base: &BitmapSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::restore_pins::RestorePins>,
{
    let rect = payload.rect();
    if !rect.well_formed() {
        return Ok(Vec::new());
    }
    let held: std::collections::BTreeMap<(u32, u32), u32> = base.pinned.iter().map(|pin| ((pin.y, pin.x), pin.color)).collect();
    let words: Vec<u16> = (0..rect.area())
        .map(|at| {
            let (x, y) = rect.pixel(at);
            let old = pin_word(held.get(&(y, x)).copied());
            match crate::schema::snapshot::packed_word(&payload.pins, at, rect.area()) {
                Some(PIXEL_KEEP) | None => PIXEL_KEEP,
                Some(new) if new == old || !crate::schema::snapshot::takes_pin(base, x, y, new) => PIXEL_KEEP,
                Some(_) => old,
            }
        })
        .collect();
    Ok(if words.iter().all(|word| *word == PIXEL_KEEP) { Vec::new() } else { vec![crate::schema::mutations::restore_pins::restore_pins(super::RestorePins { pins: pack_words(&words), ..payload.clone() })] })
}
