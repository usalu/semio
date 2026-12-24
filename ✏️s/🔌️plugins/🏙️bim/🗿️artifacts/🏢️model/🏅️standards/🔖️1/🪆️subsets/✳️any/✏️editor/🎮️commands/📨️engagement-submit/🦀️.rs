//! 📨️ `engagementSubmit` (Enter in the entry field): gives the typed line to the armed utility of the addressed window as a click at the point it names, so every placement tool can be
//! driven from the keyboard alone. `x, y` is absolute, `@dx, dy` and `length<angle` are measured from the point the gesture hangs on, a bare length goes towards where the pointer
//! last was, and an empty line finishes the gesture. A line that names no point is refused and stays in the field; an accepted one empties it.

use crate::editor::bim::gestures::{keep_entry, run_typed};
use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_bim_model_tests::editor::bim::config::{BimConfig, BimConfigMutation};
use value_derive::{FromValue, ToValue};

#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[dsl(keyword = "engagement-submit")]
pub struct EngagementSubmit {
    pub value: String,
}

pub fn handle(payload: &EngagementSubmit, doc: &ArtifactView<'_, ModelSnapshot>, _cfg: &ConfigView<'_, BimConfig>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    let emit = run_typed(ctx, doc, &payload.value)?;
    keep_entry(ctx, "");
    ctx.end_entry();
    Ok(emit)
}


