use crate::insert_uplift_action::InsertUpliftAction;
use crate::remove_uplift_action::RemoveUpliftAction;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &RemoveUpliftAction, base: &En1997Snapshot) -> Option<InsertUpliftAction> {
    let uplift_action = base.uplift_cases.iter().find(|row| row.id == payload.uplift_case_id)?.variable_actions.get(payload.index)?.clone();
    Some(InsertUpliftAction { uplift_case_id: payload.uplift_case_id.clone(), index: payload.index, uplift_action })
}
