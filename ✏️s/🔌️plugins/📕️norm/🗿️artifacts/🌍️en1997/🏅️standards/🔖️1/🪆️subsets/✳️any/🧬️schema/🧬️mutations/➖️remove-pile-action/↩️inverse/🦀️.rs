use crate::insert_pile_action::InsertPileAction;
use crate::remove_pile_action::RemovePileAction;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &RemovePileAction, base: &En1997Snapshot) -> Option<InsertPileAction> {
    let pile_action = base.piles.iter().find(|row| row.id == payload.pile_id)?.variable_actions.get(payload.index)?.clone();
    Some(InsertPileAction { pile_id: payload.pile_id.clone(), index: payload.index, pile_action })
}
