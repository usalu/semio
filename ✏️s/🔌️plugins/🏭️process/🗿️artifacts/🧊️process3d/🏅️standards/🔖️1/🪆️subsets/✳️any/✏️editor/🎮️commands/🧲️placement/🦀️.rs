//! 🧲️ Process 3d play app commands — placement and step authoring: arming a capability, adding steps (generic and per capability), and the step-insert emit they share.

extern crate semio_os_kernel as protocol;

use semio_s_artifact_process_process3d_config::{Process3dConfig, Process3dConfigMutation, Process3dConfigSetCursor};
use semio_s_artifact_process_process3d_modes::windows::workpiece::{placement, set_active_utility_effect};
use semio_s_artifact_process_process3d_model::{snapshot::Process3dSnapshot, snapshot::ProcessStep};
use semio_s_artifact_process_process3d_mutations::{insert_step_index, insert_step_mutations, Process3dMutation};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🧩️Modules
#[path = "➕️add-step/🦀️.rs"]
mod add_step_commands;
#[path = "🛠️tool-steps/🦀️.rs"]
mod tool_step_commands;
pub use add_step_commands::*;
pub use tool_step_commands::*;
//#endregion 🧩️Modules

/// 🧲️ Arms the exact installed capability in the addressed Workpiece.
pub mod place_capability {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "place-capability")]
    pub struct PlaceCapability {
        pub machine_id: String,
        pub capability_id: String,
        pub piece_id: Option<String>,
    }

    pub fn handle(payload: &PlaceCapability, doc: &ArtifactView<'_, Process3dSnapshot>, _cfg: &ConfigView<'_, Process3dConfig>, ctx: &mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, Fault> {
        if payload.piece_id.as_deref().is_some_and(|id| !semio_s_artifact_process_process3d_kit::piece_actions::is_available_piece(doc.snapshot, id)) {
            return Ok(Emit::default());
        }
        let utility = placement::PLACE_CAPABILITY_UTILITY;
        let effects: Vec<_> = set_active_utility_effect(ctx.view_state().ok(), utility)
            .filter(|_| placement::can_arm_placement(doc.snapshot, &payload.machine_id, &payload.capability_id))
            .into_iter().collect();
        let interaction_writes = payload.piece_id.as_deref().filter(|_| !effects.is_empty()).map(|id| semio_plugin::InteractionWrite::replace(semio_s_artifact_process_process3d_kit::PROCESS3D_INTERACTION_DOMAIN, semio_s_artifact_process_process3d_kit::PROCESS3D_GRANULARITY_OBJECT, [id.to_owned()])).into_iter().collect();
        Ok(Emit { effects, interaction_writes, ..Default::default() })
    }
}

/// 📍️ Refuses a world position that is not three finite coordinates.
pub fn validate_position(action: &str, position: [f64; 3]) -> Result<(), Fault> {
    if position.into_iter().all(f64::is_finite) {
        Ok(())
    } else {
        Err(semio_s_artifact_process_process3d_kit::process3d_action_fault(action, "requires three finite position coordinates"))
    }
}

/// ➕️ The emit that inserts `step` at the viewer's replay cursor and moves that cursor past it on the config lane.
pub fn insert_step_emit(fixture: &Process3dSnapshot, config: &Process3dConfig, step: ProcessStep) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, Fault> {
    if matches!(fixture.stock_payload.solid, semio_s_artifact_process_process3d_model::snapshot::WorkingSolid::ImportedMesh { .. }) {
        return Err(semio_s_artifact_process_process3d_kit::process3d_notice_fault("process3d.stock.display-only", &[]));
    }
    let index = insert_step_index(fixture, &step, config.resolved_up_to);
    let cursor = config.resolved_up_to;
    let next = cursor.map(|_| index + 1);
    let config_mutations = if next == cursor { Vec::new() } else { vec![Process3dConfigMutation::SetCursor(Process3dConfigSetCursor{ value: next })] };
    Ok(Emit { artifact_mutations: insert_step_mutations(fixture, step, Some(index)), config_mutations, ..Default::default() })
}

