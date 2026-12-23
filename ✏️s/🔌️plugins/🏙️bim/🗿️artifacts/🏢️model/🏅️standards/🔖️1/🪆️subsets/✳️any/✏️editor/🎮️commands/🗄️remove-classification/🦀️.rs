//! 🗄️ `removeClassification`: removes the classification of the given holders, or of the selected ones, in one classification system through one `remove-element-classification` mutation each, in one gesture. A holder that
//! has none in that system is skipped; when none has it the command is refused instead of doing nothing silently.

use crate::editor::bim::commands::set_property::elements_of;
use semio_s_artifact_bim_model_kit::editor::bim::kit::fault;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_bim_model_tests::editor::bim::config::{BimConfig, BimConfigMutation};
use value_derive::{FromValue, ToValue};

#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[dsl(keyword = "remove-classification")]
pub struct RemoveClassification {
    pub ids: Vec<String>,
    pub system: String,
}

pub fn handle(payload: &RemoveClassification, doc: &ArtifactView<'_, ModelSnapshot>, _cfg: &ConfigView<'_, BimConfig>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    let snapshot = doc.snapshot;
    let system = payload.system.trim();
    let listed = ctx.named(&payload.ids)?;
    let holders: Vec<&String> = elements_of(snapshot, &listed, &ctx.selected).into_iter().filter(|id| snapshot.classifications.get(id.as_str()).is_some_and(|set| set.contains_key(system))).collect();
    if holders.is_empty() {
        return Err(fault("bim.classification.missing", "none of the targets is classified in that system"));
    }
    Ok(Emit::mutations(holders.into_iter().map(|id| ModelMutation::RemoveElementClassification(semio_s_artifact_bim_model_mut_any_88::standards::v1::subsets::any::schema::mutations::remove_element_classification::RemoveElementClassification { id: id.clone(), system: system.to_string() })).collect()))
}


