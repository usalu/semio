//! 🔺️ `change-form-setting` — one diff slot for the field the event sets.
use super::mutation::{ChangeFormSetting, FormSetting};
use crate::schema::diff::{FormsOptionalSettings, FormsOptionalText, FormsOptionalThanks, FormsOptionalWelcome};
use crate::{FormsDiff, FormsSnapshot};

pub fn diff(payload: &ChangeFormSetting, base: &FormsSnapshot) -> protocol::MutationOutcome<FormsDiff> {
    if payload.change.read(&base.definition) == payload.change {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("The form already holds that {}.", payload.change.labels().0));
    }
    if payload.expected.as_ref().is_some_and(|expected| expected.read(&base.definition) != *expected) {
        return protocol::MutationOutcome::error("mutation.target-mismatch", "It was changed elsewhere in the meantime, so nothing was overwritten.", [payload.change.name()]);
    }
    let mut next = base.definition.clone();
    payload.change.set_on(&mut next);
    let mut diff = FormsDiff::default();
    match payload.change {
        FormSetting::Description(_) => diff.description = Some(FormsOptionalText { value: next.description }),
        FormSetting::Welcome(_) => diff.welcome = Some(FormsOptionalWelcome { value: next.welcome }),
        FormSetting::Thanks(_) => diff.thanks = Some(FormsOptionalThanks { value: next.thanks }),
        FormSetting::SubmitLabel(_) | FormSetting::ShowProgress(_) | FormSetting::Review(_) | FormSetting::Closed(_) | FormSetting::ResponseLimit(_) => diff.settings = Some(FormsOptionalSettings { value: next.settings }),
    }
    protocol::MutationOutcome::new(diff)
}
