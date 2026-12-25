//! ◀️ Move one exact Forms Try window back, or to the step a review names.

use crate::forms_config::{FormsConfig, FormsConfigMutation};
use crate::answering::Command;
use crate::editor::forms::modes::blueprint::windows::try_wizard::navigate;
use crate::editor::forms::modes::blueprint::windows::try_wizard::config::FormsTryWindowConfig;
use crate::editor::forms::modes::blueprint::windows::try_wizard::transient::FormsTryWindowTransient;
use crate::{op::FormMutation, FormsSnapshot};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "previous-step")]
pub struct PreviousStep {
    pub window_id: String,
    pub window_kind_id: String,
    pub step_id: Option<String>,
}

pub fn handle_window(payload: &PreviousStep, spec: &FormsSnapshot, config: &FormsTryWindowConfig, transient: &FormsTryWindowTransient, offered: &[String]) -> Result<FormsTryWindowConfig, Fault> {
    if payload.window_id.is_empty() || payload.window_kind_id != crate::editor::forms::support::FORMS_PLAY_WINDOW_TRY {
        return Err(Fault::from("forms-previous-step-window-required"));
    }
    Ok(navigate(Command::Previous, payload.step_id.as_deref(), spec, config, transient, offered).unwrap_or_else(|| config.clone()))
}

pub fn handle(_payload: &PreviousStep, _doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    Err(Fault::from("forms-previous-step-window-context-required"))
}
