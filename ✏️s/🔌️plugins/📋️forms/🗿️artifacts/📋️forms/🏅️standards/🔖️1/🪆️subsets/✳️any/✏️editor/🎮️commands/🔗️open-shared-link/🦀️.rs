//! 🔗️ Open the form a launch link carries, as one undo step; answers already saved here stay.

use super::import_form::plan::design_operations;
use crate::forms_config::{FormsConfig, FormsConfigMutation};
use crate::{op::FormMutation, FormsSnapshot};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};

#[path = "../../../🔗️sharing/🦀️.rs"]
pub mod sharing;

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "open-shared-link")]
pub struct OpenSharedLink {
    pub payload: String,
    /// ✍️ The prefill of the link's fragment as one JSON object of texts.
    #[value(default)]
    pub parameters: String,
}

pub fn handle(payload: &OpenSharedLink, doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    let form = sharing::open(&payload.payload, &payload.parameters).ok_or_else(|| Fault::from("forms-link-invalid"))?;
    Ok(Emit { artifact_mutations: design_operations(doc.snapshot, &form.title, &form.definition), ..Default::default() })
}
