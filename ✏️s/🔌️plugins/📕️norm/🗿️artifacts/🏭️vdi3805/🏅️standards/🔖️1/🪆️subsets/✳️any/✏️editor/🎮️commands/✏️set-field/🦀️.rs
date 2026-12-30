//! 📜️ Norm command — `set-field`.

use semio_s_artifact_norm_vdi3805_mutations::Vdi3805Mutation;
use semio_s_artifact_norm_vdi3805_model::Vdi3805Snapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️Payload
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "set-field")]
pub struct SetField {
    pub path: String,
    pub value_json: String,
}
//#endregion 🔖️Payload

//#region 🔖️Handler
pub fn handle(payload: &SetField, doc: &ArtifactView<'_, Vdi3805Snapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Vdi3805Mutation, NoConfigMutation>, Fault> {
    semio_s_plugin_norm_app_surface::dispatch_set_field(doc.snapshot, &payload.path, &payload.value_json, |document, edit| semio_s_artifact_norm_vdi3805_mutations::resolve_edit(document, edit))
}
//#endregion 🔖️Handler

#[cfg(test)]
mod whole_number_law {
    use super::*;

    #[test]
    fn every_whole_number_field_takes_a_typed_whole_number() {
        let history = semio_plugin::HistoryView::empty();
        let config = NoConfig {};
        let refused = semio_s_plugin_norm_app_surface::whole_number_refusals(&Vdi3805Snapshot::default(), |document, path, value_json| {
            handle(&SetField { path, value_json }, &ArtifactView::new(document, &history), &ConfigView { snapshot: &config, window: None }).map(|_| ()).map_err(|fault| fault.message)
        });
        assert!(refused.is_empty(), "{refused:#?}");
    }
}
