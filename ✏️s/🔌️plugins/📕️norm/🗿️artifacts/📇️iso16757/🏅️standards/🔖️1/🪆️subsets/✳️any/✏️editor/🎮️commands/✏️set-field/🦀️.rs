//! 📜️ Norm command — `set-field`.

use semio_s_artifact_norm_iso16757_mutations::Iso16757Mutation;
use semio_s_artifact_norm_iso16757_model::Iso16757Snapshot;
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
pub fn handle(payload: &SetField, doc: &ArtifactView<'_, Iso16757Snapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Iso16757Mutation, NoConfigMutation>, Fault> {
    if payload.path == crate::selection_draft::PATH {
        let value = crate::selection_draft::resolve(doc.snapshot, &payload.value_json).unwrap_or_default();
        return semio_s_plugin_norm_app_surface::dispatch_insert_item(doc.snapshot, "selection.constraints", doc.snapshot.selection.constraints.len(), Some(&value), |document, edit| semio_s_artifact_norm_iso16757_mutations::resolve_edit(document, edit));
    }
    let (path, value) = if payload.path.ends_with("].type5Draft") {
        crate::type5_evidence::resolve_draft(doc.snapshot, &payload.path, &payload.value_json).unwrap_or_else(|| (payload.path.clone(), String::new()))
    } else if let Some(path) = crate::symbolic_draft::resolve_path(doc.snapshot, &payload.path) {
        (path, payload.value_json.clone())
    } else {
        (payload.path.clone(), payload.value_json.clone())
    };
    semio_s_plugin_norm_app_surface::dispatch_set_field(doc.snapshot, &path, &value, |document, edit| semio_s_artifact_norm_iso16757_mutations::resolve_edit(document, edit))
}
//#endregion 🔖️Handler
