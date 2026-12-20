//! 🔺️ `change-step-input` sparse diff construction — rebinds an id-keyed [`ProcessStep`]'s `input` in the durable
//! `step_payloads` timeline. Error `target-missing` when the step is absent, `input-consumed`/`input-unknown`/`input-producer-missing`/`input-producer-later`
//! when the new input is taken, unknown or produced at/after the step; Warning `no-op` when the input is unchanged.

use semio_s_artifact_process_process3d_model_diff::{Process3dStepPatch, Process3dStepsDelta};
use semio_s_artifact_process_process3d_model_diff::Process3dDiff;
use crate::step_input_fault;
use semio_s_artifact_process_process3d_model::snapshot::Process3dSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &super::ChangeStepInput, base: &Process3dSnapshot) -> protocol::MutationOutcome<Process3dDiff> {
    let Some(position) = base.step_payloads.iter().position(|step| step.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Step \"{}\" does not exist.", payload.id), [payload.id.clone()]);
    };
    if base.step_payloads[position].input == payload.new_input {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Step \"{}\" already consumes \"{}\".", payload.id, payload.new_input));
    }
    if let Err(message) = semio_s_artifact_process_process3d_model::snapshot::validate_routed_step(&base.stock_id, &base.stock_payload.solid, &base.stock_pose, &payload.new_input, &base.step_payloads[position].measure) {
        return protocol::MutationOutcome::error("mutation.invalid-routed-pass", message, [payload.id.clone()]);
    }
    let others: Vec<_> = base.step_payloads.iter().filter(|step| step.id != payload.id).cloned().collect();
    if let Some((code, message)) = step_input_fault(&others, &base.stock_id, &payload.id, &payload.new_input, position) {
        return protocol::MutationOutcome::error(code, message, [payload.id.clone()]);
    }
    let mut timeline = base.step_payloads.clone();
    timeline[position].input = payload.new_input.clone();
    if let Some((code, message)) = crate::step_read_fault(&timeline, &base.stock_id) {
        return protocol::MutationOutcome::error(code, message, [payload.id.clone()]);
    }
    protocol::MutationOutcome::new(Process3dDiff { step_payloads: Some(Process3dStepsDelta::modification(payload.id.clone(), Process3dStepPatch { input: Some(payload.new_input.clone()), ..Default::default() })), ..Default::default() })
}
//#endregion 🔖️Diff
