//! 🔺️ `change-form-setting` — one diff slot for the field the event sets.
use super::mutation::{ChangeFormSetting, FormSetting};
use crate::schema::diff::{FormsOptionalResults, FormsOptionalSettings, FormsOptionalText, FormsOptionalThanks, FormsOptionalTheme, FormsOptionalWelcome};
use crate::{FormsDiff, FormsSnapshot};

pub fn diff(payload: &ChangeFormSetting, base: &FormsSnapshot) -> protocol::MutationOutcome<FormsDiff> {
    if payload.change.read(&base.definition) == payload.change {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("The form already holds that {}.", payload.change.labels().0));
    }
    if payload.expected.as_ref().is_some_and(|expected| expected.read(&base.definition) != *expected) {
        return protocol::MutationOutcome::error("mutation.target-mismatch", "It was changed elsewhere in the meantime, so nothing was overwritten.", [payload.change.name()]);
    }
    if let FormSetting::Results(Some(ranges)) = &payload.change {
        if ranges.iter().any(|range| range.min > range.max) { return protocol::MutationOutcome::error("mutation.invariant", "A result range ends before it starts.", [payload.change.name()]); }
    }
    if let FormSetting::Theme(Some(theme)) = &payload.change {
        if let Some(reason) = crate::schema::definition::theme_refusal(theme) { return protocol::MutationOutcome::error("mutation.invariant", reason, [payload.change.name()]); }
    }
    let mut next = base.definition.clone();
    payload.change.set_on(&mut next);
    let refused = match &payload.change {
        FormSetting::Thanks(Some(thanks)) => crate::schema::definition::thanks_refusal(thanks),
        FormSetting::OpensAt(Some(_)) | FormSetting::ClosesAt(Some(_)) => next.settings.as_ref().and_then(crate::schema::definition::settings_refusal),
        _ => None,
    };
    if let Some(reason) = refused { return protocol::MutationOutcome::error("mutation.invariant", reason, [payload.change.name()]); }
    let mut diff = FormsDiff::default();
    match payload.change {
        FormSetting::Description(_) => diff.description = Some(FormsOptionalText { value: next.description }),
        FormSetting::Welcome(_) => diff.welcome = Some(FormsOptionalWelcome { value: next.welcome }),
        FormSetting::Thanks(_) => diff.thanks = Some(FormsOptionalThanks { value: next.thanks }),
        FormSetting::Theme(_) => diff.theme = Some(FormsOptionalTheme { value: next.theme }),
        FormSetting::Results(_) => diff.results = Some(FormsOptionalResults { value: next.results }),
        FormSetting::SubmitLabel(_) | FormSetting::ShowProgress(_) | FormSetting::Review(_) | FormSetting::Closed(_) | FormSetting::ResponseLimit(_) | FormSetting::ShowAnswers(_) | FormSetting::OpensAt(_) | FormSetting::ClosesAt(_) | FormSetting::ShuffleQuestions(_) | FormSetting::ShuffleOptions(_) => diff.settings = Some(FormsOptionalSettings { value: next.settings }),
    }
    protocol::MutationOutcome::new(diff)
}
