//! ↩️ Inverse for `SetCellPins` — the same row carrying the prior pin of every cell that moves.

use crate::schema::snapshot::*;
use crate::standards::v1::subsets::any::schema::mutations::set_cell_pins::set_cell_pins;
use std::collections::BTreeMap;

pub fn inverse<Op>(payload: &super::SetCellPins, base: &Grid3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::set_cell_pins::SetCellPins>,
{
    let total = cell_count(base.width, base.height, base.depth);
    let Some(words) = super::unpack_words(&payload.pins).filter(|words| payload.layout == super::cell_layout(base) && u64::from(payload.first) + words.len() as u64 <= total) else {
        return Ok(Vec::new());
    };
    let index: BTreeMap<&str, u16> = base.tiles.iter().zip(0..super::UNPIN).map(|(tile, index)| (tile.id.as_str(), index)).collect();
    let held: BTreeMap<(u32, u32, u32), &str> = base.pinned.iter().map(|cell| ((cell.x, cell.y, cell.z), cell.tile_id.as_str())).collect();
    let stale = super::stale_pins(base);
    let (width, height) = (base.width as usize, base.height as usize);
    let mut prior = vec![super::KEEP_PIN; words.len()];
    let mut moves = false;
    for (offset, (word, before)) in words.into_iter().zip(prior.iter_mut()).enumerate() {
        if word == super::KEEP_PIN {
            continue;
        }
        let at = payload.first as usize + offset;
        let cell = ((at % width) as u32, (at / width % height) as u32, (at / (width * height)) as u32);
        let pin = (word != super::UNPIN).then(|| base.tiles.get(usize::from(word)).map(|tile| tile.id.as_str())).flatten();
        if held.get(&cell).copied() == pin || pin.is_some_and(|tile| stale(cell, tile)) {
            continue;
        }
        *before = match held.get(&cell) {
            None => super::UNPIN,
            Some(tile) => *index.get(tile).ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "A cell is pinned to a tile the document does not have. / Eine Zelle ist an eine Kachel angeheftet, die das Dokument nicht hat."))?,
        };
        moves = true;
    }
    let row = moves.then(|| set_cell_pins(payload.layout.clone(), payload.first, super::pack_words(&prior)));
    Ok(row.into_iter().collect())
}
