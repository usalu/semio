//! 🧬️ `editFamily`: one edit of a family from the family window (its name or category, a parameter, a solid or one formula of a solid). The edit is a pure function of the family (see the window's `edit` node)
//! and becomes the `set-family`, `set-family-parameter`, `remove-family-parameter`, `create-family-solid`, `set-family-solid` or `delete-family-solid` mutation that carries exactly the change; the mutation decides
//! whether the result stands (a formula that parses, names only existing parameters and closes no circle). The command never writes a value, a mesh or an outline.

use semio_s_artifact_bim_model_entities::editor::bim::entities::id_taken;
use semio_s_artifact_bim_model_kit::editor::bim::kit::{fault, IdMint};
use semio_s_artifact_bim_model_viewer::editor::bim::modes::edit::windows::family::edit::{apply, Edit};
use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_bim_model_tests::editor::bim::config::{BimConfig, BimConfigMutation};
use value_derive::{FromValue, ToValue};

#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[dsl(keyword = "edit-family")]
pub struct EditFamily {
    pub id: String,
    pub part: String,
    pub op: String,
    pub key: String,
    pub value: String,
}

pub fn handle(payload: &EditFamily, doc: &ArtifactView<'_, ModelSnapshot>, _cfg: &ConfigView<'_, BimConfig>, _ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    let snapshot = doc.snapshot;
    let edit = Edit { part: payload.part.clone(), op: payload.op.clone(), key: payload.key.clone(), value: payload.value.clone() };
    let fresh = IdMint::new(doc.operation_optional()).mint("family-solid", |id| id_taken(snapshot, id));
    let mutations = apply(snapshot, &payload.id, &edit, &fresh).map_err(|code| fault(code, format!("the family '{}' cannot take the edit '{} {}'", payload.id, payload.part, payload.op)))?;
    Ok(Emit::mutations(mutations))
}


