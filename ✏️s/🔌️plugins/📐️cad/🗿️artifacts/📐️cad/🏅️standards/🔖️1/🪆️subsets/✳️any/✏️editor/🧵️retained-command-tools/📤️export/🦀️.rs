//! 📤️ A retained `saveCurrent` or `saveInPlay` collects its solids, then writes them turn by turn, so an export reports progress and stops on cancel.

use super::*;
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_s_artifact_cad_cad_commands::io::{save_current, save_in_play, CadExportPlan, CadStagedExport};

const PREVIEW_COLLECT: &[u8] = r#"{"en":"Collecting solids","de":"Körper werden gesammelt"}"#.as_bytes();
const PREVIEW_WRITE: &[u8] = r#"{"en":"Writing CAD file","de":"CAD-Datei wird geschrieben"}"#.as_bytes();

/// 🍰️ Writer turns one job turn drives at most before it yields to report progress.
const WRITER_TURNS: usize = 16;

/// ⛔️ The export, unless a live pane child cannot be read: a file built over a partly read document would lack content.
fn admitted(input: &ArtifactCommandInputs<'_, EditorApp<CadPlayApp>>, emit: Emit<CadMutation, CadConfigMutation, NoDraftMutation>) -> Result<Emit<CadMutation, CadConfigMutation, NoDraftMutation>, OriginalTurnFailure> {
    let (doc, _, _) = cad_retained_dispatch_context(input);
    semio_s_artifact_cad_cad_kit::cad_admit_emit(input.snapshot, &doc.children, emit).map_err(OriginalTurnFailure::from)
}

/// 🧵️ The staged work of the two geometry export commands.
pub(in super::super) struct CadExportWork {
    tool_id: &'static str,
    staged: Option<CadStagedExport>,
}

impl CadExportWork {
    pub(in super::super) fn new(tool_id: &'static str) -> Self {
        Self { tool_id, staged: None }
    }
}

impl ArtifactCommandWork<EditorApp<CadPlayApp>> for CadExportWork {
    fn work_demands(&self, _input: &ArtifactCommandInputs<'_, EditorApp<CadPlayApp>>, _maximum_copy_bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        Ok(semio_framework_value::RetirementDemand { depth: 1, ..Default::default() })
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        self.terminal_is_empty().then_some(size_of::<Self>())
    }

    fn tool_id(&self) -> &'static str {
        self.tool_id
    }

    fn extent(&self, command: &CadCommand, snapshot: &CadSnapshot, interaction: &protocol::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<CadPlayApp>>>) -> Option<usize> {
        cad_retained_extent(command, snapshot, interaction)
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<CadPlayApp>>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<CadPlayApp>>, OriginalTurnFailure> {
        if cx.is_cancelled() {
            self.staged = None;
            return Err(Fault::new(semio_framework_diagnostic::FaultOrigin::Framework, semio_framework_diagnostic::FaultCode::new("interactive-job.cancelled"), "Cad export was cancelled before the file was written").into());
        }
        let Some(staged) = self.staged.as_mut() else {
            admit_cad_snapshot(input.snapshot).map_err(|error| OriginalTurnFailure::from(Fault::from(error)))?;
            let (doc, cfg, mut ctx) = cad_retained_dispatch_context(input);
            let plan = match input.command {
                CadCommand::SaveCurrent(payload) => save_current::plan(payload, &doc, &cfg, &mut ctx),
                CadCommand::SaveInPlay(_) => save_in_play::plan(&doc, &cfg, &mut ctx),
                _ => Err(Fault::from("cad-retained-route-mismatch")),
            }
            .map_err(OriginalTurnFailure::from)?;
            cx.consume_fuel(1);
            return Ok(match plan {
                CadExportPlan::Ready(emit) => ArtifactCommandWorkStep::Complete(admitted(input, emit)?),
                CadExportPlan::Staged(staged) => {
                    self.staged = Some(staged);
                    ArtifactCommandWorkStep::Progress { stage: "cad-export-collect", preview: PREVIEW_COLLECT }
                }
            });
        };
        for _ in 0..WRITER_TURNS {
            let emit = staged.step().map_err(OriginalTurnFailure::from)?;
            cx.consume_fuel(1);
            if let Some(emit) = emit {
                self.staged = None;
                return Ok(ArtifactCommandWorkStep::Complete(admitted(input, emit)?));
            }
            if cx.should_yield() {
                break;
            }
        }
        Ok(ArtifactCommandWorkStep::Progress { stage: "cad-export-write", preview: PREVIEW_WRITE })
    }
}
