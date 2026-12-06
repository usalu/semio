use crate::mutations::change_selected_check_id::ChangeSelectedCheckId;
use crate::schema::NormResultsWindowConfig;
use crate::mutations::NormResultsWindowConfigMutation;

pub fn inverse(_payload: &ChangeSelectedCheckId, base: &NormResultsWindowConfig) -> Result<Vec<NormResultsWindowConfigMutation>, semio_framework_value::ValueError> {
    Ok(vec![ChangeSelectedCheckId { id: base.selected_check_id.clone() }.into()])
}
