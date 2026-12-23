//! 🔎️ Changes what one Responses window shows; statistics for large response sets are computed step by step.

use crate::forms_config::{FormsConfig, FormsConfigMutation};
use crate::{op::FormMutation, FormsSnapshot};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "show-responses")]
pub struct ShowResponses {
    pub window_id: String,
    pub window_kind_id: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
}

pub fn handle(_payload: &ShowResponses, _doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    Err(Fault::from("forms-results-window-context-required"))
}
