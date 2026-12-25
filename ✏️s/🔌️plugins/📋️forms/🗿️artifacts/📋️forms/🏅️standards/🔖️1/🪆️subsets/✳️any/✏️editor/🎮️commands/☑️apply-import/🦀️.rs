//! ☑️ Apply the previewed import as one undo step.

use super::import_form::{holding, picker, plan};
use crate::forms_config::{FormsConfig, FormsConfigMutation};
use crate::{op::FormMutation, FormsSnapshot};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "apply-import")]
pub struct ApplyImport {}

pub fn handle(_payload: &ApplyImport, doc: &ArtifactView<'_, FormsSnapshot>, cfg: &ConfigView<'_, FormsConfig>) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    let preview: plan::ImportPreview = plan::decode(&cfg.snapshot.import_preview).filter(|preview: &plan::ImportPreview| preview.summary.is_some()).ok_or_else(|| Fault::from("forms-import-nothing"))?;
    if cfg.snapshot.import_document.is_empty() { return Ok(Emit::effect(picker(&preview.digest))); }
    let incoming: plan::ImportedForm = plan::decode(&cfg.snapshot.import_document).ok_or_else(|| Fault::from("forms-import-nothing"))?;
    Ok(Emit { artifact_mutations: plan::import_operations(doc.snapshot, &incoming), config_mutations: vec![holding(cfg.snapshot, String::new(), String::new())], ..Default::default() })
}
