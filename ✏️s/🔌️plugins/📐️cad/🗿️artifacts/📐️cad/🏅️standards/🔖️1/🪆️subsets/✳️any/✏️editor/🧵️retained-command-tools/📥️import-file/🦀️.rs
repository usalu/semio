//! 📥️ A retained `importCadFile` command admits its file, charges the payload in bounded slices and only then decodes it, so Open File reports progress and stops on cancel.

use super::*;
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_s_artifact_cad_cad_io::import_admission::{admit_cad_import, cad_import_slices};

const PREVIEW_ADMIT: &[u8] = r#"{"en":"Checking CAD file","de":"CAD-Datei wird geprüft"}"#.as_bytes();
const PREVIEW_READ: &[u8] = r#"{"en":"Reading CAD file","de":"CAD-Datei wird gelesen"}"#.as_bytes();

/// 🧵️ The staged work of `importCadFile`: admission, sliced payload charge, then the one decode of [`cad_retained_reduce`] inside the retained child-edit work that qualifies the imported object's model leaves.
pub(in super::super) struct CadImportFileWork {
    admitted: bool,
    slices: usize,
    charged: usize,
    edit: CadChildEditWork,
}

impl CadImportFileWork {
    pub(in super::super) fn new() -> Self {
        Self { admitted: false, slices: 0, charged: 0, edit: CadChildEditWork::new("importCadFile") }
    }
}

impl ArtifactCommandWork<EditorApp<CadPlayApp>> for CadImportFileWork {
    fn work_demands(&self, _input: &ArtifactCommandInputs<'_, EditorApp<CadPlayApp>>, _maximum_copy_bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        Ok(semio_framework_value::RetirementDemand { depth: 1, ..Default::default() })
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        self.edit.terminal_is_empty().then_some(size_of::<Self>())
    }

    fn tool_id(&self) -> &'static str {
        "importCadFile"
    }

    fn extent(&self, command: &CadCommand, snapshot: &CadSnapshot, interaction: &protocol::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<CadPlayApp>>>) -> Option<usize> {
        cad_retained_extent(command, snapshot, interaction)
    }

    fn receive_original_command(&mut self, command: &mut CadCommand, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.edit.receive_original_command(command, cx)
    }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<semio_framework_job::InteractiveJobCloseStep, OriginalTurnFailure> {
        self.edit.close_step(cx)
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> { self.edit.next_close_copy_byte_demand() }
    fn next_close_capacity_byte_demand(&self, body: usize) -> Result<usize, semio_framework_value::ValueError> { self.edit.next_close_capacity_byte_demand(body) }
    fn next_close_release_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> { self.edit.next_close_release_byte_demand() }
    fn next_close_depth_demand(&self) -> Result<usize, semio_framework_value::ValueError> { self.edit.next_close_depth_demand() }
    fn terminal_is_empty(&self) -> bool { self.edit.terminal_is_empty() }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<CadPlayApp>>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<CadPlayApp>>, OriginalTurnFailure> {
        let staged: Result<Option<ArtifactCommandWorkStep<EditorApp<CadPlayApp>>>, Fault> = (|| {
            let CadCommand::ImportCadFile(payload) = input.command else {
                return Err(Fault::from("cad-retained-route-mismatch"));
            };
            if cx.is_cancelled() {
                return Err(Fault::new(semio_framework_diagnostic::FaultOrigin::Framework, semio_framework_diagnostic::FaultCode::new("interactive-job.cancelled"), "Cad file import was cancelled before conversion"));
            }
            if !self.admitted {
                admit_cad_import(&payload.name, payload.payload.len()).map_err(|refusal| refusal.fault())?;
                self.slices = cad_import_slices(payload.payload.len());
                self.admitted = true;
                cx.consume_fuel(1);
                return Ok(Some(ArtifactCommandWorkStep::Progress { stage: "cad-import-admit", preview: PREVIEW_ADMIT }));
            }
            if self.charged < self.slices {
                let slices = (self.slices - self.charged).min(usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX).max(1));
                self.charged += slices;
                cx.consume_fuel(slices as u64);
                return Ok(Some(ArtifactCommandWorkStep::Progress { stage: "cad-import-read", preview: PREVIEW_READ }));
            }
            Ok(None)
        })();
        match staged.map_err(OriginalTurnFailure::from)? {
            Some(step) => Ok(step),
            None => self.edit.step(input, cx),
        }
    }
}
