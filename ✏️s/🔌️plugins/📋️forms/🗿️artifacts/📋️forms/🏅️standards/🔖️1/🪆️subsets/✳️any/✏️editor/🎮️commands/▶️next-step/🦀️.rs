//! ▶️ Advance one exact Forms Try window, or mark what keeps its page from being left.

use crate::forms_config::{FormsConfig, FormsConfigMutation};
use crate::answering::Command;
use crate::editor::forms::modes::blueprint::windows::try_wizard::{acknowledged, navigate};
use crate::editor::forms::modes::blueprint::windows::try_wizard::config::FormsTryWindowConfig;
use crate::editor::forms::modes::blueprint::windows::try_wizard::transient::FormsTryWindowTransient;
use crate::{op::FormMutation, FormsSnapshot};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "next-step")]
pub struct NextStep {
    pub window_id: String,
    pub window_kind_id: String,
    /// 🔔️ Acknowledges the listed form changes instead of moving on.
    pub acknowledge: Option<bool>,
}

pub fn handle_window(payload: &NextStep, spec: &FormsSnapshot, config: &FormsTryWindowConfig, transient: &FormsTryWindowTransient, offered: &[String]) -> Result<FormsTryWindowConfig, Fault> {
    if payload.window_id.is_empty() || payload.window_kind_id != crate::editor::forms::support::FORMS_PLAY_WINDOW_TRY {
        return Err(Fault::from("forms-next-step-window-required"));
    }
    if payload.acknowledge == Some(true) { return Ok(acknowledged(&spec.definition, config)); }
    Ok(navigate(Command::Next, None, spec, config, transient, offered).unwrap_or_else(|| config.clone()))
}

pub fn handle(_payload: &NextStep, _doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    Err(Fault::from("forms-next-step-window-context-required"))
}
