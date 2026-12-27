//! 🫧️ Forms Try exact-window transient schema.

use framework_schema::ArtifactSchema;
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[value(rename_all = "camelCase")]
pub struct FormsTryBoundNotice {
    pub question_id: String,
    pub code: String,
    pub limit: String,
}

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, ArtifactSchema)]
#[value(rename_all = "camelCase")]
#[artifact_schema(id = "s.forms.forms.try-window-transient")]
pub struct FormsTryWindowTransient {
    #[state(transient)]
    pub try_values: BTreeMap<String, Vec<String>>,
    #[state(transient)]
    pub view_values: BTreeMap<String, Vec<String>>,
    #[state(transient)]
    pub notice: Option<FormsTryBoundNotice>,
}
