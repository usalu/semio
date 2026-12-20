//! 📤️ The Generation 2D `exportDocument` route: the retained command work that downloads the committed drawing as SVG.
//!
//! @see ../../../../../../🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️stl-export/🧵️work/🦀️.rs — the 3D route this one mirrors.

use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep};
use semio_plugin::{ArtifactInstanceOperationOwnerHandle, EditorApp, Effect, Emit, Fault};
use semio_plugin::__job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_s_artifact_procedural_2d_editor_commands::export_document::ExportDocument;
use semio_s_artifact_procedural_2d_svg_publication::pages;

use super::{command_work_step_demands, generation2d_bounded_extent, Generation2dCommand, Generation2dConfigMutation, Generation2dMutation, Generation2dPlayApp, Generation2dSnapshot, NoDraftMutation};

#[path = "📥️source/🦀️.rs"]
mod source;

#[path = "🧵️work/🦀️.rs"]
mod work;

use work::{SvgTurn, SvgWork};

/// 📤️ The one format this editor exports.
pub const GENERATION2D_SVG_FORMAT: &str = pages::FORMAT_ID;

/// 📄️ The retained download of the committed drawing: the work holds the source lease and the writer in its own custody.
pub(super) struct Generation2dDocumentIoWork {
    tool_id: &'static str,
    instance_owner: ArtifactInstanceOperationOwnerHandle,
    consumed: bool,
    closing: bool,
    svg: SvgWork,
}

impl Generation2dDocumentIoWork {
    pub(super) fn new(tool_id: &'static str, instance_owner: ArtifactInstanceOperationOwnerHandle) -> Self {
        Self { tool_id, instance_owner, consumed: false, closing: false, svg: Default::default() }
    }
}

impl ArtifactCommandWork<EditorApp<Generation2dPlayApp>> for Generation2dDocumentIoWork {
    fn tool_id(&self) -> &'static str {
        self.tool_id
    }

    fn extent(&self, command: &Generation2dCommand, snapshot: &Generation2dSnapshot, interaction: &semio_os_kernel::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<Generation2dPlayApp>>>) -> Option<usize> {
        generation2d_bounded_extent(command, snapshot, interaction)
    }

    fn work_demands(&self, _input: &ArtifactCommandInputs<'_, EditorApp<Generation2dPlayApp>>, _maximum_copy_bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        command_work_step_demands::<EditorApp<Generation2dPlayApp>>()
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(size_of::<Self>())
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<Generation2dPlayApp>>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<Generation2dPlayApp>>, OriginalTurnFailure> {
        if self.consumed || self.closing { return Err(Fault::from("generation2d-document-io-work-repeated").into()); }
        match input.command {
            Generation2dCommand::ExportDocument(ExportDocument { format }) if format == GENERATION2D_SVG_FORMAT => {}
            Generation2dCommand::ExportDocument(_) => return Err(Fault::from("generation2d-export-format-unsupported").into()),
            _ => return Err(Fault::from("generation2d-document-io-route-rejected").into()),
        }
        let before = cx.retained_progress();
        match self.svg.advance(input, &self.instance_owner, cx)? {
            SvgTurn::Pending if cx.retained_progress() == before => Ok(ArtifactCommandWorkStep::Pending { stage: "svg-source", preview: b"{}" }),
            SvgTurn::Pending => Ok(ArtifactCommandWorkStep::Progress { stage: "svg-source", preview: b"{}" }),
            SvgTurn::Output(data) => {
                self.consumed = true;
                Ok(ArtifactCommandWorkStep::Complete(Emit::<Generation2dMutation, Generation2dConfigMutation, NoDraftMutation>::effect(Effect::DownloadMediaExport {
                    filename: pages::FILENAME.into(), mime_type: pages::MIME.into(), data, encoding: None,
                })))
            }
        }
    }

    fn begin_close(&mut self) {
        self.closing = true;
        self.svg.begin_close();
    }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if cx.should_yield() { return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() }); }
        if !self.closing { return Ok(InteractiveJobCloseStep::Blocked); }
        if self.svg.terminal_is_empty() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
        let step = self.svg.close_step(cx)?;
        Ok(match step {
            InteractiveJobCloseStep::Blocked => step,
            _ if self.svg.terminal_is_empty() => InteractiveJobCloseStep::Complete { progress: step.progress() },
            _ => InteractiveJobCloseStep::Pending { progress: step.progress() },
        })
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.svg.close_demand(0)?.copy_bytes)
    }
    fn next_close_capacity_byte_demand(&self, copy: usize) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.svg.close_demand(copy)?.capacity_bytes)
    }
    fn next_close_release_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.svg.close_demand(0)?.release_bytes)
    }
    fn next_close_depth_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.svg.close_demand(0)?.depth)
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing && self.svg.terminal_is_empty()
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
