//! ↩️ Inverse for `SetSlotPins` — the same mutation carrying the prior pin of every slot that moves.

use crate::schema::snapshot::Wfc3dSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::set_slot_pins::set_slot_pins;
use semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::snapshot::{pack_slot_words, slot_layout_digest, unpack_slot_words};

pub fn inverse<Op>(payload: &super::SetSlotPins, base: &Wfc3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::set_slot_pins::SetSlotPins>,
{
    let layout = slot_layout_digest(base);
    let Some(words) = unpack_slot_words(&payload.pins, base.slots.len()).filter(|_| payload.layout == layout) else {
        return Ok(Vec::new());
    };
    let index: std::collections::HashMap<&str, u16> = base.tiles.iter().zip(0..super::UNPIN).map(|(tile, index)| (tile.id.as_str(), index)).collect();
    let mut prior = vec![super::KEEP_PIN; words.len()];
    let mut moves = false;
    for ((slot, word), held) in base.slots.iter().zip(words).zip(prior.iter_mut()) {
        let pin = match word {
            super::KEEP_PIN => continue,
            super::UNPIN => None,
            tile => match base.tiles.get(usize::from(tile)) {
                Some(tile) => Some(tile.id.as_str()),
                None => return Ok(Vec::new()),
            },
        };
        if slot.pinned_tile_id.as_deref() == pin {
            continue;
        }
        *held = match &slot.pinned_tile_id {
            None => super::UNPIN,
            Some(previous) => *index.get(previous.as_str()).ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "A slot is pinned to a tile the document does not have."))?,
        };
        moves = true;
    }
    Ok(if moves { vec![set_slot_pins(layout, pack_slot_words(&prior))] } else { Vec::new() })
}
