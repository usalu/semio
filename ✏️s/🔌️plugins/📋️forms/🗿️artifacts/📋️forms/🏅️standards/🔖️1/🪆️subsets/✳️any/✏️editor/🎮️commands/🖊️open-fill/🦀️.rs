//! 🖊️ Asks the host to open the live form in its own window.
use crate::editor::forms::support::FORMS_PLAY_WINDOW_TRY;
use crate::forms_config::{FormsConfig, FormsConfigMutation};
use crate::{op::FormMutation, FormsSnapshot};
use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault};

/// 🪟️ The window request id the shell echoes back.
pub const FORMS_FILL_OPEN_REQUEST: u64 = 1_402;

#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "open-fill")]
pub struct OpenFill {}

pub fn handle(_payload: &OpenFill, _doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    Ok(Emit::effect(Effect::OpenWindow {
        req: semio_plugin::RequestId(FORMS_FILL_OPEN_REQUEST),
        kind: semio_framework::kernel::WindowKindId(FORMS_PLAY_WINDOW_TRY.to_string()),
        params: semio_framework_value::DslValue::Null,
    }))
}
