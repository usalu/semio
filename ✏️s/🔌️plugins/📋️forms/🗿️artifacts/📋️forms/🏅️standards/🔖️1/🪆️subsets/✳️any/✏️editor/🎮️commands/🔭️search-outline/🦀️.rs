//! 🔭️ Filters the document tree; a local preference, never a document edit.

use crate::forms_config::{FormsConfig, FormsConfigMutation};
use crate::{op::FormMutation, FormsSnapshot};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};
use crate::forms_config::SetOutlineSearch;

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "search-outline")]
pub struct SearchOutline {
    #[value(default)]
    pub value: String,
}

pub fn handle(payload: &SearchOutline, _doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    Ok(Emit { config_mutations: vec![FormsConfigMutation::SetOutlineSearch(SetOutlineSearch { query: payload.value.chars().take(200).collect() })], ..Default::default() })
}
