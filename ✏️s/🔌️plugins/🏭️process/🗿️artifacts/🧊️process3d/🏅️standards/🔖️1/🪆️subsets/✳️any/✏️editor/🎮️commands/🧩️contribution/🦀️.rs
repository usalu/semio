//! 🧩️ Process 3d play app commands — host-pushed plugin contributions (machine catalogs).

use semio_s_artifact_process_process3d_config::{Process3dConfig, Process3dConfigAddContributions, Process3dConfigMutation, Process3dConfigSetContributions};
use semio_s_artifact_process_process3d_mutations::Process3dMutation;
use semio_s_artifact_process_process3d_model::snapshot::Process3dSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️SetContributions
pub mod set_contributions {
    use super::*;

    #[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "contributions")]
    pub struct SetContributions {
        pub json: String,
        pub unit: u64,
        pub unit_count: u64,
    }

    /// 🧱️ The config event of one delivery unit: unit `0` opens a run and replaces the roster, every later unit extends it.
    pub fn mutation(json: String, unit: u64) -> Process3dConfigMutation {
        if unit == 0 { Process3dConfigMutation::SetContributions(Process3dConfigSetContributions { json }) } else { Process3dConfigMutation::AddContributions(Process3dConfigAddContributions { json }) }
    }

    pub fn handle(
        payload: &SetContributions,
        _doc: &ArtifactView<'_, Process3dSnapshot>,
        _cfg: &ConfigView<'_, Process3dConfig>,
        _ctx: &mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx,
    ) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, Fault> {
        use semio_s_artifact_process_process3d_kit::{contribution_refusal_fault, contribution_refusals, installable_contributions, PROCESS3D_CONFIG_CONTRIBUTIONS_UNIT_BYTES};
        if let Some(refusal) = contribution_refusals(&payload.json, PROCESS3D_CONFIG_CONTRIBUTIONS_UNIT_BYTES).first() {
            return Err(contribution_refusal_fault(refusal, PROCESS3D_CONFIG_CONTRIBUTIONS_UNIT_BYTES));
        }
        Ok(Emit::config(vec![mutation(installable_contributions(&payload.json, PROCESS3D_CONFIG_CONTRIBUTIONS_UNIT_BYTES), payload.unit)]))
    }
}
//#endregion 🔖️SetContributions
