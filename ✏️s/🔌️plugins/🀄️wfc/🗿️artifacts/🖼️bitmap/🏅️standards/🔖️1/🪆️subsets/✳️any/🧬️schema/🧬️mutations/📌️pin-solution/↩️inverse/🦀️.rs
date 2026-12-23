//! ↩️ The prior pins of exactly the pixels the solution changes.
use crate::schema::snapshot::{color_word, pack_words, pin_word, solution_rect, takes_pin, BitmapSnapshot, PIXEL_KEEP};

pub fn inverse<Op>(payload: &super::PinSolution, base: &BitmapSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::restore_pins::RestorePins>,
{
    let Some(rect) = solution_rect(&payload.pins) else { return Ok(Vec::new()) };
    let held: std::collections::BTreeMap<(u32, u32), u32> = base.pinned.iter().map(|pin| ((pin.y, pin.x), pin.color)).collect();
    let words: Vec<u16> = payload
        .pins
        .iter()
        .map(|pin| {
            let (old, new) = (pin_word(held.get(&(pin.y, pin.x)).copied()), color_word(pin.color));
            if old == new || !takes_pin(base, pin.x, pin.y, new) { PIXEL_KEEP } else { old }
        })
        .collect();
    Ok(if words.iter().all(|word| *word == PIXEL_KEEP) { Vec::new() } else { vec![crate::schema::mutations::restore_pins::restore_pins(crate::schema::mutations::restore_pins::RestorePins { x: 0, y: 0, width: rect.width, height: rect.height, pins: pack_words(&words) })] })
}
