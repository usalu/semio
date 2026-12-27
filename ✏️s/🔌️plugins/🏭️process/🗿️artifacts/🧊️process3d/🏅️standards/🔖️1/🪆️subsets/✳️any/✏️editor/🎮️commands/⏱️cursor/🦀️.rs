//! ⏱️ Process 3d play app commands — the replay cursor (`Process3dConfig.resolved_up_to`). The cursor is VIEW
//! state: stepping through the process timeline moves the viewer's config cursor, never the document and never
//! history, so a time-travel session can step through a process while the document is frozen. A cursor move is a seek
//! that ends at once (a stepper press, a typed step): ONE plain config edit, never an amend (design §20.1). Every move
//! clamps to the timeline: `0` shows the bare stock, the step count (or `None`) every step.

use semio_s_artifact_process_process3d_config::{Process3dConfig, Process3dConfigMutation, Process3dConfigSetCursor};
use semio_s_artifact_process_process3d_mutations::Process3dMutation;
use semio_s_artifact_process_process3d_model::snapshot::Process3dSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

/// 📍️ The resolved step count the viewer shows on `snapshot`: its cursor clamped to the timeline, every step when unset.
pub fn process3d_cursor(snapshot: &Process3dSnapshot, config: &Process3dConfig) -> usize {
    config.resolved_up_to.unwrap_or(snapshot.step_payloads.len()).min(snapshot.step_payloads.len())
}

/// 🎚️ The config writes that move the viewer's cursor to `next` (clamped to the timeline) — none when it already
/// sits there.
pub fn process3d_cursor_moves(snapshot: &Process3dSnapshot, config: &Process3dConfig, next: Option<usize>) -> Vec<Process3dConfigMutation> {
    let next = next.map(|value| value.min(snapshot.step_payloads.len()));
    if next == config.resolved_up_to {
        return Vec::new();
    }
    vec![Process3dConfigMutation::SetCursor(Process3dConfigSetCursor{ value: next })]
}

/// ⏭️ Step within the timeline without changing follow-all when the cursor cannot move.
pub fn process3d_cursor_step(snapshot: &Process3dSnapshot, config: &Process3dConfig, delta: i64) -> Vec<Process3dConfigMutation> {
    let current = process3d_cursor(snapshot, config);
    let distance = usize::try_from(delta.unsigned_abs()).unwrap_or(usize::MAX);
    let next = if delta < 0 { current.saturating_sub(distance) } else { current.saturating_add(distance).min(snapshot.step_payloads.len()) };
    if next == current { Vec::new() } else { process3d_cursor_moves(snapshot, config, Some(next)) }
}

/// ⏩️ The view emit of one cursor move: one config edit, nothing on the document.
fn cursor_emit(doc: &ArtifactView<'_, Process3dSnapshot>, cfg: &ConfigView<'_, Process3dConfig>, next: Option<usize>) -> Emit<Process3dMutation, Process3dConfigMutation> {
    Emit::config(process3d_cursor_moves(doc.snapshot, cfg.snapshot, next))
}

//#region 🔖️SetCursor
pub mod set_cursor {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "cursor")]
    pub struct SetCursor {
        pub value: Option<u64>,
    }

    pub fn handle(payload: &SetCursor, doc: &ArtifactView<'_, Process3dSnapshot>, cfg: &ConfigView<'_, Process3dConfig>, _ctx: &mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, Fault> {
        Ok(cursor_emit(doc, cfg, payload.value.map(|value| usize::try_from(value).unwrap_or(usize::MAX))))
    }
}
//#endregion 🔖️SetCursor

//#region 🔖️StepCursor
pub mod step_cursor {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "step-cursor")]
    pub struct StepCursor {
        pub delta: i64,
    }

    pub fn handle(payload: &StepCursor, doc: &ArtifactView<'_, Process3dSnapshot>, cfg: &ConfigView<'_, Process3dConfig>, _ctx: &mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, Fault> {
        Ok(Emit::config(process3d_cursor_step(doc.snapshot, cfg.snapshot, payload.delta)))
    }
}
//#endregion 🔖️StepCursor

//#region 🔖️StepCursorBack
pub mod step_cursor_back {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "step-cursor-back")]
    pub struct StepCursorBack {}

    pub fn handle(
        _payload: &StepCursorBack,
        doc: &ArtifactView<'_, Process3dSnapshot>,
        cfg: &ConfigView<'_, Process3dConfig>,
        _ctx: &mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx,
    ) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, Fault> {
        Ok(Emit::config(process3d_cursor_step(doc.snapshot, cfg.snapshot, -1)))
    }
}
//#endregion 🔖️StepCursorBack

//#region 🔖️StepCursorForward
pub mod step_cursor_forward {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "step-cursor-forward")]
    pub struct StepCursorForward {}

    pub fn handle(
        _payload: &StepCursorForward,
        doc: &ArtifactView<'_, Process3dSnapshot>,
        cfg: &ConfigView<'_, Process3dConfig>,
        _ctx: &mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx,
    ) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, Fault> {
        Ok(Emit::config(process3d_cursor_step(doc.snapshot, cfg.snapshot, 1)))
    }
}
//#endregion 🔖️StepCursorForward

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
