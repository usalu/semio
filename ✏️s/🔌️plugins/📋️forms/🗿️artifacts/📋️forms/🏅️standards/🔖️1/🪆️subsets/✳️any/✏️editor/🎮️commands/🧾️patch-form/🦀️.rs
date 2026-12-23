//! 🧾️ Changes one form-wide text or setting as one event.

use crate::forms_config::{FormsConfig, FormsConfigMutation};
use crate::{op::FormMutation, FormsSnapshot};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};
use crate::editor::forms::support::forms_fault;
use crate::mutations::change_form_setting::mutation::{ChangeFormSetting, FormSetting};
use crate::schema::definition::FormsDefinition;

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "patch-form")]
pub struct PatchForm {
    #[value(default)]
    pub field: String,
    #[value(default)]
    pub value: String,
}

pub fn handle(payload: &PatchForm, doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    let change = setting(&doc.snapshot.definition, &payload.field, &payload.value)?;
    Ok(Emit::mutations(vec![FormMutation::ChangeFormSetting(ChangeFormSetting { change, expected: None })]))
}

/// ⚙️ The setting one edit leaves behind; an empty record is absent.
pub fn setting(definition: &FormsDefinition, field: &str, value: &str) -> Result<FormSetting, Fault> {
    let text = || Some(value.to_owned()).filter(|value| !value.is_empty());
    let flag = || match value { "true" => Ok(Some(true)), "false" => Ok(Some(false)), "" => Ok(None), _ => Err(forms_fault("forms.form.invalid-value")) };
    Ok(match field {
        "description" => FormSetting::Description(text()),
        "welcome.title" | "welcome.text" | "welcome.button" => {
            let mut welcome = definition.welcome.clone().unwrap_or_default();
            match field { "welcome.title" => welcome.title = text(), "welcome.text" => welcome.text = text(), _ => welcome.button = text() }
            FormSetting::Welcome(Some(welcome).filter(|welcome| welcome.title.is_some() || welcome.text.is_some() || welcome.button.is_some()))
        }
        "thanks.title" | "thanks.text" => {
            let mut thanks = definition.thanks.clone().unwrap_or_default();
            if field == "thanks.title" { thanks.title = text(); } else { thanks.text = text(); }
            FormSetting::Thanks(Some(thanks).filter(|thanks| thanks.title.is_some() || thanks.text.is_some()))
        }
        "submitLabel" => FormSetting::SubmitLabel(text()),
        "showProgress" => FormSetting::ShowProgress(flag()?),
        "review" => FormSetting::Review(flag()?),
        "closed" => FormSetting::Closed(flag()?),
        "responseLimit" => FormSetting::ResponseLimit(match value.trim() {
            "" => None,
            limit => Some(limit.parse::<f64>().ok().filter(|limit| limit.fract() == 0.0 && (1.0..=f64::from(u32::MAX)).contains(limit)).ok_or_else(|| forms_fault("forms.form.invalid-value"))? as u32),
        }),
        _ => return Err(forms_fault("forms.form.unknown-field")),
    })
}
