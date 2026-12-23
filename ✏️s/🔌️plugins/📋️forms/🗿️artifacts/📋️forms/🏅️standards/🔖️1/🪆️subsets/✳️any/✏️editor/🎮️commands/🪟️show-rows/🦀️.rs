//! 🪟️ Records which rows the Design window shows; window state, never a document edit.

use crate::forms_config::{FormsConfig, FormsConfigMutation};
use crate::{op::FormMutation, FormsSnapshot};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "show-rows")]
pub struct ShowRows {
    #[value(default)]
    pub first: u64,
    #[value(default)]
    pub count: u64,
}

pub fn handle(_payload: &ShowRows, _doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    Err(crate::editor::forms::support::forms_fault("forms.window.context-required"))
}
