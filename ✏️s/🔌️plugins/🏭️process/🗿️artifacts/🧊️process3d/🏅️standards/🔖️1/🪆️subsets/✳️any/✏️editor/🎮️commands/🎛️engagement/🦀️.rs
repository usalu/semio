//! 🎛️ Process 3d play app commands — the engagement command-line input (a separate system from the
//! utility bar switcher): submit / edit / abort.

use semio_s_artifact_process_process3d_config::{Process3dConfig, Process3dConfigMutation, Process3dConfigSetEngagementInput};
use semio_s_artifact_process_process3d_modes::windows::workpiece::set_active_utility_effect;
use crate::{cursor::process3d_cursor_moves, cursor::process3d_cursor_step};
use semio_s_artifact_process_process3d_mutations::Process3dMutation;
use semio_s_artifact_process_process3d_model::snapshot::Process3dSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

fn parse_engagement_command(input: &str) -> Option<&'static str> {
    match input.to_lowercase().split_whitespace().next() {
        Some("back" | "zurück") => Some("back"),
        Some("forward" | "vorwärts") => Some("forward"),
        Some("all" | "alle") => Some("all"),
        Some("cut" | "schnitt") => Some("cut"),
        Some("drill" | "bohrung") => Some("drill"),
        Some("attach" | "anbau") => Some("attach"),
        _ => None,
    }
}

//#region 🔖️EngagementSubmit
pub mod engagement_submit {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "engagement-submit")]
    pub struct EngagementSubmit {}

    pub fn handle(
        _payload: &EngagementSubmit,
        doc: &ArtifactView<'_, Process3dSnapshot>,
        cfg: &ConfigView<'_, Process3dConfig>,
        ctx: &mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx,
    ) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, Fault> {
        let fixture = doc.snapshot;
        let config = cfg.snapshot;
        let command_word = parse_engagement_command(&config.engagement_input);
        let clear_input = Process3dConfigMutation::SetEngagementInput(Process3dConfigSetEngagementInput{ value: String::new() });
        let replay = |next: Option<usize>| Emit::config(std::iter::once(clear_input.clone()).chain(process3d_cursor_moves(fixture, config, next)).collect());
        let step = |delta| Emit::config(std::iter::once(clear_input.clone()).chain(process3d_cursor_step(fixture, config, delta)).collect());
        match command_word {
            Some(utility @ ("cut" | "drill" | "attach")) => {
                let effects = set_active_utility_effect(ctx.view_state().ok(), utility).into_iter().collect();
                Ok(Emit { config_mutations: vec![clear_input], effects, ..Default::default() })
            }
            Some("back") => Ok(step(-1)),
            Some("forward") => Ok(step(1)),
            Some("all") => Ok(replay(None)),
            _ => Ok(Emit::config(vec![clear_input])),
        }
    }
}
//#endregion 🔖️EngagementSubmit

//#region 🔖️EngagementInput
pub mod engagement_input {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "engagement-input")]
    pub struct EngagementInput {
        pub value: String,
    }

    pub fn handle(
        payload: &EngagementInput,
        _doc: &ArtifactView<'_, Process3dSnapshot>,
        _cfg: &ConfigView<'_, Process3dConfig>,
        _ctx: &mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx,
    ) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, Fault> {
        Ok(Emit::config(vec![Process3dConfigMutation::SetEngagementInput(Process3dConfigSetEngagementInput{ value: payload.value.clone() })]))
    }
}
//#endregion 🔖️EngagementInput

//#region 🔖️EngagementAbort
pub mod engagement_abort {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "engagement-abort")]
    pub struct EngagementAbort {}

    pub fn handle(
        _payload: &EngagementAbort,
        _doc: &ArtifactView<'_, Process3dSnapshot>,
        _cfg: &ConfigView<'_, Process3dConfig>,
        ctx: &mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx,
    ) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, Fault> {
        let effects = set_active_utility_effect(ctx.view_state().ok(), "select").into_iter().collect();
        Ok(Emit { config_mutations: vec![Process3dConfigMutation::SetEngagementInput(Process3dConfigSetEngagementInput{ value: String::new() })], effects, ..Default::default() })
    }
}
//#endregion 🔖️EngagementAbort
