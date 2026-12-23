//! ↩️ Inverse for `SetSlotRestrictions` — the same mutation carrying the prior restriction of every slot that moves.

use crate::schema::snapshot::Wfc3dSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::set_slot_restrictions::set_slot_restrictions;
use semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::snapshot::{pack_slot_words, slot_layout_digest, unpack_slot_words};
use std::collections::HashMap;

/// 🧾️ The prior restrictions of the slots `held` accepts, as one operation; nothing when it accepts none.
pub(crate) fn restoring<Op>(base: &Wfc3dSnapshot, held: impl Fn(usize) -> bool) -> Result<Option<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::set_slot_restrictions::SetSlotRestrictions>,
{
    let refused = || semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "A slot restriction cannot be packed for this document.");
    let index: HashMap<&str, u16> = base.tiles.iter().zip(0..u16::MAX).map(|(tile, index)| (tile.id.as_str(), index)).collect();
    let mut palette: HashMap<&[String], u16> = HashMap::new();
    let mut sets = Vec::new();
    let mut words = vec![super::KEEP_RESTRICTION; base.slots.len()];
    for (at, slot) in base.slots.iter().enumerate().filter(|(at, _)| held(*at)) {
        words[at] = match palette.get(slot.restricted_tile_ids.as_slice()) {
            Some(known) => *known,
            None => {
                let known = u16::try_from(sets.len()).ok().filter(|known| *known != super::KEEP_RESTRICTION).ok_or_else(refused)?;
                sets.push(slot.restricted_tile_ids.iter().map(|id| index.get(id.as_str()).copied().ok_or_else(refused)).collect::<Result<Vec<u16>, _>>()?);
                palette.insert(slot.restricted_tile_ids.as_slice(), known);
                known
            }
        };
    }
    Ok((!sets.is_empty()).then(|| set_slot_restrictions(slot_layout_digest(base), super::pack_tile_sets(&sets), pack_slot_words(&words))))
}

pub fn inverse<Op>(payload: &super::SetSlotRestrictions, base: &Wfc3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::set_slot_restrictions::SetSlotRestrictions>,
{
    let (Some(words), Some(sets)) = (unpack_slot_words(&payload.slots, base.slots.len()).filter(|_| payload.layout == slot_layout_digest(base)), super::unpack_tile_sets(&payload.tile_sets)) else {
        return Ok(Vec::new());
    };
    let mut listed = Vec::with_capacity(sets.len());
    for set in &sets {
        let Some(ids) = set.iter().map(|index| base.tiles.get(usize::from(*index)).map(|tile| tile.id.clone())).collect::<Option<Vec<_>>>() else {
            return Ok(Vec::new());
        };
        listed.push(crate::standards::v1::subsets::any::schema::mutations::restrict_slot::canonical_tile_ids(ids));
    }
    let moves: Vec<bool> = base.slots.iter().zip(&words).map(|(slot, word)| listed.get(usize::from(*word)).is_some_and(|tile_ids| &slot.restricted_tile_ids != tile_ids)).collect();
    Ok(restoring(base, |at| moves[at])?.into_iter().collect())
}
