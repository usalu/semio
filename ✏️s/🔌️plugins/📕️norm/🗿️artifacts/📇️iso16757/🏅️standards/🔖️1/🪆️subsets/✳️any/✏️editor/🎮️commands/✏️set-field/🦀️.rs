//! 📜️ Norm command — `set-field`.

use crate::export_faults::drafts::{DraftCause, DraftFault};
use semio_s_artifact_norm_iso16757_mutations::{resolve_edit, Iso16757Mutation};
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
/// ✍️ What one entry writes: a value at a field, or a new selection condition.
#[derive(Debug, PartialEq)]
pub(crate) enum Entry {
    Field(String, String),
    Condition(String),
}

/// ✍️ The entry behind `payload`: a draft is read against the document and refused with its cause, any other value passes as it stands.
pub(crate) fn entry(document: &Iso16757Snapshot, payload: &SetField) -> Result<Entry, DraftFault> {
    let (path, value) = (payload.path.as_str(), payload.value_json.as_str());
    if path == crate::selection_draft::PATH {
        return crate::selection_draft::resolve(document, value).map(Entry::Condition);
    }
    if path.ends_with("].type5Draft") {
        return crate::type5_evidence::resolve_draft(document, path, value).map(|(path, value)| Entry::Field(path, value));
    }
    if path.ends_with(".symbolicDraft") {
        let path = crate::symbolic_draft::resolve_path(document, path).ok_or_else(|| DraftFault::whole(DraftCause::TargetMissing, path))?;
        return Ok(Entry::Field(path, value.to_owned()));
    }
    Ok(Entry::Field(path.to_owned(), value.to_owned()))
}

pub fn handle(payload: &SetField, doc: &ArtifactView<'_, Iso16757Snapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Iso16757Mutation, NoConfigMutation>, Fault> {
    match entry(doc.snapshot, payload)? {
        Entry::Condition(value) => semio_s_plugin_norm_app_surface::dispatch_insert_item(doc.snapshot, "selection.constraints", doc.snapshot.selection.constraints.len(), Some(&value), resolve_edit),
        Entry::Field(path, value) => semio_s_plugin_norm_app_surface::dispatch_set_field(doc.snapshot, &path, &value, resolve_edit),
    }
}
//#endregion 🔖️Handler

#[cfg(test)]
mod whole_number_law {
    use super::*;

    #[test]
    fn every_whole_number_field_takes_a_typed_whole_number() {
        let history = semio_plugin::HistoryView::empty();
        let config = NoConfig {};
        let refused = semio_s_plugin_norm_app_surface::whole_number_refusals(&Iso16757Snapshot::default(), |document, path, value_json| {
            handle(&SetField { path, value_json }, &ArtifactView::new(document, &history), &ConfigView { snapshot: &config, window: None }).map(|_| ()).map_err(|fault| fault.message)
        });
        assert!(refused.is_empty(), "{refused:#?}");
    }
}
