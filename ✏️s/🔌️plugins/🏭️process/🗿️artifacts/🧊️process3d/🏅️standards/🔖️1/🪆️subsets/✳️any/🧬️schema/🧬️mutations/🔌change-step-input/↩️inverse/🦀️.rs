//! ↩️ `change-step-input` inverse — restores the pre-change input from BASE state; a step
//! already absent from `base` has nothing to undo.

use semio_s_artifact_process_process3d_model::snapshot::Process3dSnapshot;

//#region 🔖️Inverse
pub fn inverse<Op: From<crate::change_step_input::ChangeStepInput>>(payload: &super::ChangeStepInput, base: &Process3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok(base.step_payloads.iter().find(|step| step.id == payload.id).map(|step| vec![Op::from(super::ChangeStepInput { id: payload.id.clone(), new_input: step.input.clone() })]).unwrap_or_default())
}
//#endregion 🔖️Inverse
