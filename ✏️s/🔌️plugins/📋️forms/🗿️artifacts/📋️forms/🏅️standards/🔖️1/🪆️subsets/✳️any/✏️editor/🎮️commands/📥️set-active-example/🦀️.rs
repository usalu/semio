//! 📥️ Replaces the form design with a bundled template, the demo example or a blank form, as one undo step.

use crate::standards::v1::subsets::any::io::text::snapshot as forms_dsl;
use crate::forms_config::{FormsConfig, FormsConfigMutation};
use crate::schema::empty_forms_snapshot;
use crate::{op::FormMutation, FormsSnapshot};
use super::set_spec_json::replace_design_operations;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_forms_forms_diff::templates::{forms_template, TEMPLATE_SOURCES};
use semio_ui_locale::Locale;

/// 📚️ `language` chooses the texts of a template; `replace` confirms that a form with questions may be replaced.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "active-example")]
pub struct SetActiveExample {
    pub example_id: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub replace: Option<bool>,
}

fn template_snapshot(payload: &SetActiveExample, current: &FormsSnapshot) -> Result<FormsSnapshot, Fault> {
    let id = payload.example_id.as_str();
    if !TEMPLATE_SOURCES.iter().any(|(candidate, _)| *candidate == id) { return Err(Fault::from("forms.template.unknown")); }
    let locale = payload.language.as_deref().and_then(Locale::parse).ok_or_else(|| Fault::from("forms.template.language"))?;
    if payload.replace != Some(true) && current.definition.steps.iter().any(|step| !step.blocks.is_empty()) {
        let message = match locale {
            Locale::En => "This form already has questions. Open the template in the catalogue, look at what it contains and choose to replace.",
            Locale::De => "Dieses Formular enthält bereits Fragen. Öffnen Sie die Vorlage im Katalog, sehen Sie sich ihren Inhalt an und wählen Sie Ersetzen.",
        };
        return Err(Fault::new(FaultOrigin::App, FaultCode::new("forms.template.review"), message));
    }
    let template = forms_template(id, locale).ok_or_else(|| Fault::from("forms.template.unknown"))?;
    let mut next = empty_forms_snapshot();
    next.title = Some(template.title.clone());
    next.definition = template.definition.clone();
    Ok(next)
}

pub fn handle(payload: &SetActiveExample, doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    let next = match payload.example_id.as_str() {
        "" => empty_forms_snapshot(),
        crate::examples::demo::ID => forms_dsl::parse_dsl(crate::examples::demo::PRIMARY_TEXT).map_err(|error| Fault::from(format!("forms.template.invalid: {error}")))?,
        crate::examples::demo::ID_DE => forms_dsl::parse_dsl(crate::examples::demo::PRIMARY_TEXT_DE).map_err(|error| Fault::from(format!("forms.template.invalid: {error}")))?,
        crate::examples::column::ID => forms_dsl::parse_dsl(crate::examples::column::PRIMARY_TEXT).map_err(|error| Fault::from(format!("forms.template.invalid: {error}")))?,
        _ => template_snapshot(payload, doc.snapshot)?,
    };
    Ok(Emit { artifact_mutations: replace_design_operations(doc.snapshot, &next), ..Default::default() })
}
