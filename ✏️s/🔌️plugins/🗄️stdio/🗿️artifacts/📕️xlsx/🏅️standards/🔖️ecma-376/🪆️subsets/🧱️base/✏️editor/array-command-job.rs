//! 🧰 Connects the retained XLSX creation owner to the artifact command work contract.

use super::{array_creation_wire::ArrayCreationWire, array_creation_work::{ArrayCreationStep, ArrayCreationWork}, edit_rules, xlsx_array_fault};
use semio_framework_value::{RetirementDemand, ValueError};
use semio_plugin::{
    app::ArtifactOwnedToolJobContext, EditorApp, Emit, NoConfigMutation, NoDraftMutation,
    retained_command::{
        ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep,
        __job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext},
    },
};
use semio_s_artifact_stdio_contract::editing::{BoundedNativeEditingEditor, SnapshotEditingCommand};
use semio_s_artifact_stdio_xlsx_base_commands::XlsxEditorCommand;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::XlsxMutation;
use std::{marker::PhantomData, mem::size_of};

type Command = SnapshotEditingCommand<XlsxEditorCommand>;

const STAGE: &str = "xlsx-create-array-formula";


/// 🧮 Adapts the original array-creation owner and its paid resources to retained command turns.
#[derive(Default)]
pub struct XlsxArrayCreationCommandWork<E> {
    _editor: PhantomData<fn() -> E>,
    creation: ArrayCreationWork,
    wire: ArrayCreationWire,
}

impl<E> ArtifactCommandWork<EditorApp<E>> for XlsxArrayCreationCommandWork<E>
where
    E: BoundedNativeEditingEditor<
        Command = Command, Snapshot = XlsxSnapshot, Mutation = XlsxMutation,
        ConfigMutation = NoConfigMutation, DraftMutation = NoDraftMutation,
    >,
{
    fn tool_id(&self) -> &'static str { "create-array-formula" }

    fn publishes_checkpoints(&self) -> bool { false }

    fn extent(
        &self,
        command: &Command,
        snapshot: &XlsxSnapshot,
        interaction: &protocol::InteractionState,
        _: Option<&ArtifactOwnedToolJobContext<EditorApp<E>>>,
    ) -> Option<usize> {
        if !matches!(command, SnapshotEditingCommand::Native(XlsxEditorCommand::CreateArrayFormula { .. })) {
            return None;
        }
        E::native_edit_extent(command, snapshot, interaction)
    }

    fn original_wire_demands(&self, wire: &[u8], _: usize) -> Result<Option<RetirementDemand>, ValueError> {
        if wire.len() > E::NATIVE_MAXIMUM_RAW_BYTES {
            return Err(ValueError::invariant("array creation wire exceeds the registered raw limit"));
        }
        self.wire.demand(wire).map(Some)
    }

    fn retains_original_wire(&self) -> bool { self.wire.retains_source() }

    fn receive_original_wire(&mut self, wire: &[u8], cx: &mut StepContext<'_>) -> Result<Option<Command>, OriginalTurnFailure> {
        self.wire.receive(wire, E::NATIVE_MAXIMUM_RAW_BYTES, cx)
    }

    fn receive_original_command(&mut self, command: &mut Command, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.creation.receive(command, cx)
    }

    fn work_demands(&self, _: &ArtifactCommandInputs<'_, EditorApp<E>>, maximum_copy_bytes: usize) -> Result<RetirementDemand, ValueError> {
        self.creation.demand(maximum_copy_bytes)
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<E>>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<E>>, OriginalTurnFailure> {
        let snapshot = input.snapshot_owner.ok_or_else(|| ValueError::invariant("array creation requires its original workbook"))?;
        let mut output: Option<Emit<XlsxMutation>> = None;
        let before = cx.retained_progress();
        let step = self.creation.advance(&input.snapshot_read, snapshot, &mut output, cx)?;
        Ok(match step {
            ArrayCreationStep::Pending if cx.retained_progress() == before => ArtifactCommandWorkStep::Pending { stage: STAGE, preview: self.creation.progress_preview() },
            ArrayCreationStep::Pending => ArtifactCommandWorkStep::Progress { stage: STAGE, preview: self.creation.progress_preview() },
            ArrayCreationStep::Emitted => ArtifactCommandWorkStep::Complete(output.ok_or_else(|| ValueError::invariant("array creation emitted no mutation pages"))?),
            ArrayCreationStep::InvalidRange => return Err(xlsx_array_fault(None, edit_rules::ARRAY_CREATE_RANGE).into()),
            ArrayCreationStep::InvalidFormula => return Err(xlsx_array_fault(None, edit_rules::ARRAY_CREATE_FORMULA).into()),
            ArrayCreationStep::Unavailable => return Err(xlsx_array_fault(None, edit_rules::ARRAY_CREATE_UNAVAILABLE).into()),
            ArrayCreationStep::Refused(reason) => return Err(ValueError::invariant(reason).into()),
            ArrayCreationStep::CloseRequired => return Err(ValueError::invariant("array creation requires original retirement").into()),
        })
    }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let before = cx.retained_progress();
        let reserved = cx.reserved_return_progress();
        let closed = cx.with_original_retirement(|cx| {
            if self.wire.is_empty() { return self.creation.close(cx); }
            self.wire.close(cx)?;
            Ok(self.terminal_is_empty())
        })?;
        let progress = cx.fresh_retained_progress_since(before, reserved)?;
        Ok(if closed {
            InteractiveJobCloseStep::Complete { progress }
        } else {
            InteractiveJobCloseStep::Pending { progress }
        })
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> {
        Ok(self.close_demands(usize::MAX)?.copy_bytes)
    }

    fn next_close_capacity_byte_demand(&self, maximum_copy_bytes: usize) -> Result<usize, ValueError> {
        Ok(self.close_demands(maximum_copy_bytes)?.capacity_bytes)
    }

    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> {
        Ok(self.close_demands(usize::MAX)?.release_bytes)
    }

    fn next_close_depth_demand(&self) -> Result<usize, ValueError> {
        Ok(self.close_demands(usize::MAX)?.depth)
    }

    fn terminal_is_empty(&self) -> bool { self.wire.is_empty() && self.creation.terminal_is_empty() }

    fn terminal_frame_release_bytes(&self) -> Option<usize> { Some(size_of::<Self>()) }
}


impl<E> XlsxArrayCreationCommandWork<E> {
    fn close_demands(&self, copy: usize) -> Result<RetirementDemand, ValueError> {
        if self.wire.is_empty() { self.creation.close_demand(copy) } else { self.wire.close_demand(copy) }
    }
}
