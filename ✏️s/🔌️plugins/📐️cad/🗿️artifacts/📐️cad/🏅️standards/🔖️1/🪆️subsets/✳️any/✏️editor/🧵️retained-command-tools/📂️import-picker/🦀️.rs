//! 📂️ The retained `loadRawRequest` command issues the paged original-media picker: the shell reads the picked file in pages straight to the guest, so no file byte ever rides in a command.

use super::*;
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::RetainedCloneProgress;
use semio_plugin::original_media::{issue::issue_args, OriginalMediaLoan, RawMediaIntent, ORIGINAL_MEDIA_COMMAND_KIND};
use semio_s_artifact_cad_cad_io::import_admission::{cad_import_accept, cad_import_target_words, CAD_IMPORT_MAXIMUM_BYTES};
use semio_s_artifact_cad_cad_model::snapshot::CadPaneId;

/// ⛽️ The work one picker step needs: the intent's birth ([`RawMediaIntent::ISSUE_WORK`]) plus the route payment, the arguments, the completion and one unit of headroom. The retained cad contract funds exactly this per step (fixture `contract.workUnitsPerStep`).
pub const CAD_PICKER_STEP_WORK: u64 = RawMediaIntent::ISSUE_WORK + 5;

/// 🔖️ The request id of the Import CAD File chooser.
const CAD_IMPORT_PICKER_REQUEST: u64 = 116;

/// 📂️ Issues the picker from the command's own document identity under a funded original turn; the pages that follow are read by `CadPickedImportWork`.
#[derive(Default)]
pub(in super::super) struct CadImportPickerWork;

impl ArtifactCommandWork<EditorApp<CadPlayApp>> for CadImportPickerWork {
    fn tool_id(&self) -> &'static str {
        "loadRawRequest"
    }

    fn extent(&self, command: &CadCommand, snapshot: &CadSnapshot, interaction: &protocol::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<CadPlayApp>>>) -> Option<usize> {
        cad_retained_extent(command, snapshot, interaction)
    }

    fn reports_progress(&self) -> bool {
        false
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(size_of::<Self>())
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<CadPlayApp>>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<CadPlayApp>>, OriginalTurnFailure> {
        let CadCommand::LoadRawRequest(_) = input.command else {
            return Err(Fault::from("cad-retained-route-mismatch").into());
        };
        let operation = input.operation;
        let pane = input.context.and_then(|context| context.view_state.as_deref()).and_then(|view| semio_s_artifact_cad_cad_modes::windows::config::cad_pane_from_view(view).ok()).unwrap_or(CadPaneId::Shape);
        let loan = OriginalMediaLoan { operation_id: operation.operation_id, generation: operation.generation, instance_id: operation.app_instance_id, document_id: &operation.parent_document_id, base_revision: &operation.canonical_base_revision };
        let charge = RetainedCloneProgress { copied_items: 4, copied_bytes: 8_192, retained_capacity_bytes: 4_096, ..Default::default() };
        if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() < CAD_PICKER_STEP_WORK || cx.retained_grant().maximum_depth < 2 || !charge.fits(cx.retained_grant()) {
            return Ok(ArtifactCommandWorkStep::Pending { stage: "picker-admission", preview: b"" });
        }
        let mut original = None;
        if !RawMediaIntent::issue(loan, cad_import_target_words(pane), ORIGINAL_MEDIA_COMMAND_KIND, CAD_IMPORT_MAXIMUM_BYTES, &mut original, cx)? {
            return Ok(ArtifactCommandWorkStep::Pending { stage: "picker-admission", preview: b"" });
        }
        let Some(args) = issue_args(original.as_ref().expect("an admitted CAD picker has a typed intent"), cx)? else {
            return Ok(ArtifactCommandWorkStep::Pending { stage: "picker-admission", preview: b"" });
        };
        let accept = cad_import_accept();
        let import_action = "import-media".to_owned();
        let lexical = accept.capacity() + import_action.capacity();
        let emit = Emit::effect(Effect::RequestFileOpen {
            req: semio_plugin::RequestId(CAD_IMPORT_PICKER_REQUEST),
            accept,
            read_as: None,
            import_action,
            multiple: false,
            args: Some(args),
            max_file_bytes: Some(u32::try_from(CAD_IMPORT_MAXIMUM_BYTES).map_err(|_| Fault::from("the CAD import ceiling exceeds the picker's u32 extent"))?),
        });
        let emission = lexical + emit.effects.capacity() * size_of::<Effect>();
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: emission, retained_capacity_bytes: emission, ..Default::default() })?;
        cx.consume_fuel(1);
        Ok(ArtifactCommandWorkStep::Complete(emit))
    }
}
