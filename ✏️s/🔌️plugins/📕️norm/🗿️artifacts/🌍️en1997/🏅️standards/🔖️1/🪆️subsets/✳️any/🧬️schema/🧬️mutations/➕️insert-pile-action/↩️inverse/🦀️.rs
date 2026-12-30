use crate::insert_pile_action::InsertPileAction;
use crate::remove_pile_action::RemovePileAction;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &InsertPileAction, base: &En1997Snapshot) -> Option<RemovePileAction> {
    let index = base.piles.iter().find(|row| row.id == payload.pile_id).map_or(0, |parent| payload.index.min(parent.variable_actions.len()));
    Some(RemovePileAction { pile_id: payload.pile_id.clone(), index })
}
