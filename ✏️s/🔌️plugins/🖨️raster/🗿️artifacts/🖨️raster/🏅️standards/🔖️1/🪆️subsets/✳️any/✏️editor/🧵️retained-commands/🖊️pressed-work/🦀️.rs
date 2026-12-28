//! 🖊️ One pixel command's work wrapped so that its press is recorded when it ends, with the transaction it committed or
//! as refused. A press-carrying edit without a transaction of its own becomes one, so the history can tell later whether
//! its pixels are still in the document. A command without a press is untouched. A press that is under way or already in
//! the history runs no second time, so a host may safely send a failed one again.
//!
//! @see `🧾️press-ledger` of the editor session

use crate::app::RasterPlayApp;
use crate::config::RasterConfigMutation;
use crate::modes::edit::windows::composite::transient::RasterCompositeWindowTransientOwner;
use semio_plugin::app::{ArtifactOwnedContextHandle, ArtifactOwnedToolJobContext};
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep};
use semio_plugin::{EditorApp, Emit, Fault};
use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetirementDemand, ValueError};
use semio_s_artifact_raster_raster_editor_commands::RasterCommand;
use semio_s_artifact_raster_raster_editor_session::press_ledger::{with_presses, PressDispatch};
use semio_s_artifact_raster_raster_editor_session::RASTER_PLAY_CONTROLLER_ID;
use semio_s_artifact_raster_raster_mutations::RasterMutation;

type App = EditorApp<RasterPlayApp>;

/// 🖌️ What a command names before its work takes its fields.
struct Named {
    press: Option<String>,
    layer: String,
    phase: Option<String>,
}

/// 🔎️ The press and layer of a command that paints, `None` for any other and for one without a press; `paintStroke` is
/// always named, since it may end the stroke open in its window.
fn named(command: &RasterCommand) -> Option<Named> {
    let pressed = |press: &Option<String>, layer: &str| press.clone().map(|press| Named { press: Some(press), layer: layer.to_owned(), phase: None });
    match command {
        RasterCommand::PaintStroke(value) => Some(Named { press: value.press.clone(), layer: value.layer_id.clone(), phase: value.phase.clone() }),
        RasterCommand::PaintGradient(value) => pressed(&value.press, &value.layer_id),
        RasterCommand::RetouchStroke(value) => pressed(&value.press, &value.layer_id),
        RasterCommand::FillRegion(value) => pressed(&value.press, &value.layer_id),
        RasterCommand::MagicErase(value) => pressed(&value.press, &value.layer_id),
        RasterCommand::FillSelection(value) => pressed(&value.press, &value.layer_id),
        RasterCommand::ApplyFilter(value) => pressed(&value.press, &value.layer_id),
        RasterCommand::TransformImage(value) => pressed(&value.press, &value.layer_id),
        _ => None,
    }
}

/// 🎫️ The editor's admission hook: notes the press a command decides under the operation admitted for it, so that it
/// is named even when the operation ends before its work runs; `true` when the framework is to follow up.
pub fn admit_press(command: &RasterCommand, instance: u32, window: Option<&str>, operation: Option<u64>) -> bool {
    let (Some(Named { press: Some(press), layer, phase }), Some(window)) = (named(command), window) else { return false };
    if !matches!(phase.as_deref(), None | Some("commit")) {
        return false;
    }
    let ended = |operation| semio_plugin::operation_ended_unpublished(instance, operation);
    with_presses(|ledger| ledger.admit(instance, window, &layer, &press, operation, ended))
}

/// 🖊️ `work` with the press of its command.
pub struct PressedWork<W> {
    work: W,
    named: Option<Named>,
    begun: bool,
}

impl<W: ArtifactCommandWork<App>> PressedWork<W> {
    pub fn new(work: W) -> Self {
        Self { work, named: None, begun: false }
    }

    /// 🚦️ Before its work first runs, asks the ledger whether the press this command decides may run; `false` when it
    /// must not run again.
    fn begin(&mut self, input: &ArtifactCommandInputs<'_, App>) -> bool {
        if self.begun {
            return true;
        }
        let Some(Named { press: Some(press), layer, phase }) = self.named.as_ref() else { return true };
        if !matches!(phase.as_deref(), None | Some("commit")) {
            return true;
        }
        let Some(window) = input.context.and_then(|context| context.view_state.as_deref()).and_then(|view| view.window_id.as_deref()) else { return true };
        self.begun = true;
        let (instance, operation) = (input.operation.app_instance_id, input.operation.operation_id);
        let ended = |operation| semio_plugin::operation_ended_unpublished(instance, operation);
        let listed = |edit: &str| input.history.commands.iter().any(|row| row.transaction.as_ref().is_some_and(|transaction| transaction.id == edit));
        let runs = with_presses(|ledger| ledger.begin(instance, window, layer, press, operation, ended, listed));
        if !runs {
            self.named = None;
        }
        runs
    }

    /// 🧾️ Records the command's press once its work emits or fails.
    fn record(&mut self, input: &ArtifactCommandInputs<'_, App>, mut result: Result<ArtifactCommandWorkStep<App>, OriginalTurnFailure>) -> Result<ArtifactCommandWorkStep<App>, OriginalTurnFailure> {
        let emit = match &mut result {
            Ok(ArtifactCommandWorkStep::Complete(emit)) => Some(emit),
            Ok(ArtifactCommandWorkStep::CompleteWithEphemeral { emit, .. }) => Some(emit),
            Ok(_) => return result,
            Err(_) => None,
        };
        let Some(named) = self.named.take() else { return result };
        let Some(window) = input.context.and_then(|context| context.view_state.as_deref()).and_then(|view| view.window_id.as_deref()) else { return result };
        let open = input.context.and_then(|context| context.window_transient.as_ref()).and_then(|snapshot| snapshot.get::<RasterCompositeWindowTransientOwner>()).and_then(|transient| transient.stroke.as_deref()).filter(|_| input.command.command_id() == "paintStroke");
        let edit = emit.map(|emit| {
            if emit.transaction.is_none() && !emit.artifact_mutations.is_empty() {
                let minted: Emit<RasterMutation, RasterConfigMutation> = Emit::tool_once(RASTER_PLAY_CONTROLLER_ID, self.work.tool_id(), input.operation.authoring_seed.as_str(), std::mem::take(&mut emit.artifact_mutations));
                emit.artifact_mutations = minted.artifact_mutations;
                emit.transaction = minted.transaction;
            }
            emit.transaction.as_ref().map(|transaction| transaction.id.clone())
        });
        let dispatch = PressDispatch { press: named.press.as_deref(), layer: &named.layer, open: open.map(|state| (state.gesture.as_str(), state.stroke.layer_id.as_str())), phase: named.phase.as_deref() };
        let outcome = match &edit {
            Some(edit) => Ok(edit.as_deref()),
            None => Err(()),
        };
        with_presses(|ledger| ledger.settle(input.operation.app_instance_id, window, dispatch, outcome));
        result
    }
}

impl<W: ArtifactCommandWork<App>> ArtifactCommandWork<App> for PressedWork<W> {
    fn tool_id(&self) -> &'static str {
        self.work.tool_id()
    }

    fn needs_after_publish(&self) -> bool {
        self.work.needs_after_publish()
    }

    fn after_publish(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.work.after_publish(cx)
    }

    fn receive_original_command(&mut self, command: &mut RasterCommand, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.named.is_none() {
            self.named = named(command);
        }
        self.work.receive_original_command(command, cx)
    }

    fn receive_original_context(&mut self, context: &ArtifactOwnedContextHandle<App>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.work.receive_original_context(context, cx)
    }

    fn receive_original_output_chunks(&mut self, chunks: &mut Option<semio_plugin::ArtifactOutputChunks>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.work.receive_original_output_chunks(chunks, cx)
    }

    fn original_wire_demands(&self, wire: &[u8], maximum_copy_bytes: usize) -> Result<Option<RetirementDemand>, ValueError> {
        self.work.original_wire_demands(wire, maximum_copy_bytes)
    }

    fn receive_original_wire(&mut self, wire: &[u8], cx: &mut StepContext<'_>) -> Result<Option<RasterCommand>, OriginalTurnFailure> {
        self.work.receive_original_wire(wire, cx)
    }

    fn retains_original_wire(&self) -> bool {
        self.work.retains_original_wire()
    }

    fn workspace_identity(&self) -> u64 {
        self.work.workspace_identity()
    }

    fn extent(&self, command: &RasterCommand, snapshot: &semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot, interaction: &protocol::InteractionState, context: Option<&ArtifactOwnedToolJobContext<App>>) -> Option<usize> {
        self.work.extent(command, snapshot, interaction, context)
    }

    fn work_demands(&self, input: &ArtifactCommandInputs<'_, App>, maximum_copy_bytes: usize) -> Result<RetirementDemand, ValueError> {
        self.work.work_demands(input, maximum_copy_bytes)
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, App>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<App>, OriginalTurnFailure> {
        if !self.begin(input) {
            return Ok(ArtifactCommandWorkStep::Complete(Emit::default()));
        }
        let result = self.work.step(input, cx);
        self.record(input, result)
    }

    fn step_with_instance_owner(&mut self, input: &ArtifactCommandInputs<'_, App>, owner: Option<&semio_plugin::app::ArtifactInstanceOperationOwnerHandle>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<App>, OriginalTurnFailure> {
        if !self.begin(input) {
            return Ok(ArtifactCommandWorkStep::Complete(Emit::default()));
        }
        let result = self.work.step_with_instance_owner(input, owner, cx);
        self.record(input, result)
    }

    fn checkpoint_byte(&self, index: usize) -> Option<u8> {
        self.work.checkpoint_byte(index)
    }

    fn restore(&mut self, checkpoint: &[u8]) -> Result<(), Fault> {
        self.work.restore(checkpoint)
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        self.work.terminal_frame_release_bytes().map(|_| std::mem::size_of::<Self>())
    }

    fn reports_progress(&self) -> bool {
        self.work.reports_progress()
    }

    fn begin_close(&mut self) {
        self.work.begin_close()
    }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        self.named = None;
        self.work.close_step(cx)
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> {
        self.work.next_close_copy_byte_demand()
    }

    fn next_close_capacity_byte_demand(&self, maximum_copy_bytes: usize) -> Result<usize, ValueError> {
        self.work.next_close_capacity_byte_demand(maximum_copy_bytes)
    }

    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> {
        self.work.next_close_release_byte_demand()
    }

    fn next_close_depth_demand(&self) -> Result<usize, ValueError> {
        self.work.next_close_depth_demand()
    }

    fn close_demand_without_owner(&self) -> Result<usize, ValueError> {
        self.work.close_demand_without_owner()
    }

    fn terminal_is_empty(&self) -> bool {
        self.work.terminal_is_empty()
    }
}
