//! 🧾️ Changes one form-wide text or setting as one event.

use crate::forms_config::{FormsConfig, FormsConfigMutation};
use crate::{op::FormMutation, FormsSnapshot};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};
use crate::editor::forms::support::forms_fault;
use crate::mutations::change_form_setting::mutation::{ChangeFormSetting, FormSetting};
use crate::schema::definition::{is_thanks_link, schedule_instant, settings_refusal, theme_refusal, FormsDefinition, FormsPicture, FormsTheme};

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "patch-form")]
pub struct PatchForm {
    #[value(default)]
    pub field: String,
    #[value(default)]
    pub value: String,
    /// 🖼️ The picked file of a theme picture as base64; empty removes the picture.
    #[value(default)]
    pub payload: Option<String>,
    #[value(default)]
    pub media_type: Option<String>,
    #[value(default)]
    pub name: Option<String>,
}

pub fn handle(payload: &PatchForm, doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    let change = match payload.field.as_str() {
        "theme.cover" | "theme.logo" => picture(&doc.snapshot.definition, &payload.field, payload)?,
        _ => setting(&doc.snapshot.definition, &payload.field, &payload.value)?,
    };
    Ok(Emit::mutations(vec![FormMutation::ChangeFormSetting(ChangeFormSetting { change, expected: None })]))
}

/// 🛡️ A theme with nothing chosen is absent; one the form would refuse is refused here, with a reason.
fn themed(theme: FormsTheme) -> Result<FormSetting, Fault> {
    if theme_refusal(&theme).is_some() { return Err(forms_fault("forms.theme.invalid")); }
    Ok(FormSetting::Theme((theme != FormsTheme::default()).then_some(theme)))
}

/// 🖼️ Takes the picked file into the theme, keeping the description already written.
fn picture(definition: &FormsDefinition, field: &str, payload: &PatchForm) -> Result<FormSetting, Fault> {
    let mut theme = definition.theme.clone().unwrap_or_default();
    let slot = if field == "theme.cover" { &mut theme.cover } else { &mut theme.logo };
    let data = payload.payload.as_deref().unwrap_or_default();
    let next = (!data.is_empty()).then(|| {
        let name = payload.name.as_deref().unwrap_or_default();
        let alt = slot.as_ref().map_or_else(|| name.rsplit_once('.').map_or(name, |(stem, _)| stem).chars().take(256).collect(), |held| held.alt.clone());
        FormsPicture { src: format!("data:{};base64,{data}", payload.media_type.as_deref().unwrap_or_default()), alt }
    });
    *slot = next;
    themed(theme)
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
        "thanks.title" | "thanks.text" | "thanks.linkLabel" | "thanks.linkUrl" => {
            let mut thanks = definition.thanks.clone().unwrap_or_default();
            match field {
                "thanks.title" => thanks.title = text(),
                "thanks.text" => thanks.text = text(),
                "thanks.linkLabel" => thanks.link_label = text(),
                _ => {
                    thanks.link_url = Some(value.trim().to_owned()).filter(|address| !address.is_empty());
                    if thanks.link_url.as_deref().is_some_and(|address| !is_thanks_link(address)) { return Err(forms_fault("forms.form.link")); }
                }
            }
            FormSetting::Thanks(Some(thanks).filter(|thanks| thanks != &Default::default()))
        }
        "opensAt" | "closesAt" => {
            let time = text();
            if time.as_deref().is_some_and(|time| schedule_instant(time).is_none()) { return Err(forms_fault("forms.form.invalid-value")); }
            let mut settings = definition.settings.clone().unwrap_or_default();
            let change = if field == "opensAt" { settings.opens_at = time.clone(); FormSetting::OpensAt(time) } else { settings.closes_at = time.clone(); FormSetting::ClosesAt(time) };
            if settings_refusal(&settings).is_some() { return Err(forms_fault("forms.form.schedule-order")); }
            change
        }
        "shuffleQuestions" => FormSetting::ShuffleQuestions(flag()?),
        "shuffleOptions" => FormSetting::ShuffleOptions(flag()?),
        "submitLabel" => FormSetting::SubmitLabel(text()),
        "showProgress" => FormSetting::ShowProgress(flag()?),
        "showAnswers" => FormSetting::ShowAnswers(flag()?),
        "review" => FormSetting::Review(flag()?),
        "closed" => FormSetting::Closed(flag()?),
        "responseLimit" => FormSetting::ResponseLimit(match value.trim() {
            "" => None,
            limit => Some(limit.parse::<f64>().ok().filter(|limit| limit.fract() == 0.0 && (1.0..=f64::from(u32::MAX)).contains(limit)).ok_or_else(|| forms_fault("forms.form.invalid-value"))? as u32),
        }),
        "results" => {
            let ranges = crate::schema::definition::parse_result_ranges(value).ok_or_else(|| forms_fault("forms.form.invalid-value"))?;
            FormSetting::Results(Some(ranges).filter(|ranges| !ranges.is_empty()))
        }
        "theme.accent" | "theme.scheme" | "theme.font" | "theme.corners" | "theme.cover.alt" | "theme.logo.alt" => {
            let mut theme = definition.theme.clone().unwrap_or_default();
            match field {
                "theme.accent" => theme.accent = text().map(|accent| accent.to_ascii_lowercase()),
                "theme.scheme" => theme.scheme = text(),
                "theme.font" => theme.font = text(),
                "theme.corners" => theme.corners = text(),
                "theme.cover.alt" => { if let Some(picture) = &mut theme.cover { picture.alt = value.to_owned(); } }
                _ => { if let Some(picture) = &mut theme.logo { picture.alt = value.to_owned(); } }
            }
            return themed(theme);
        }
        _ => return Err(forms_fault("forms.form.unknown-field")),
    })
}
