//! 📋️ `editSchedule`: one edit of a schedule definition from the schedule window (name, category, a column, sort key, filter, grouping level, itemization, a storey or a phase of the scope). The edit is a pure
//! function of the definition (see the window's `edit` node) and becomes one `set-schedule` mutation, which decides whether the result stands; the command never writes a row, a total or a cell.

use semio_s_artifact_bim_model_kit::editor::bim::kit::fault;
use semio_s_artifact_bim_model_ramp_runs::editor::bim::modes::edit::windows::schedule::edit::{apply, Edit};
use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_bim_model_tests::editor::bim::config::{BimConfig, BimConfigMutation};
use value_derive::{FromValue, ToValue};

#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[dsl(keyword = "edit-schedule")]
pub struct EditSchedule {
    pub id: String,
    pub part: String,
    pub op: String,
    pub key: String,
    pub value: String,
}

pub fn handle(payload: &EditSchedule, doc: &ArtifactView<'_, ModelSnapshot>, _cfg: &ConfigView<'_, BimConfig>, _ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    let edit = Edit { part: payload.part.clone(), op: payload.op.clone(), key: payload.key.clone(), value: payload.value.clone() };
    let mutation = apply(doc.snapshot, &payload.id, &edit).map_err(|code| fault(code, format!("the schedule '{}' cannot take the edit '{} {}'", payload.id, payload.part, payload.op)))?;
    Ok(Emit::mutations(vec![ModelMutation::SetSchedule(mutation)]))
}


