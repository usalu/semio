use crate::insert_uplift_action::InsertUpliftAction;
use crate::remove_uplift_action::RemoveUpliftAction;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &InsertUpliftAction, base: &En1997Snapshot) -> Option<RemoveUpliftAction> {
    let index = base.uplift_cases.iter().find(|row| row.id == payload.uplift_case_id).map_or(0, |parent| payload.index.min(parent.variable_actions.len()));
    Some(RemoveUpliftAction { uplift_case_id: payload.uplift_case_id.clone(), index })
}
