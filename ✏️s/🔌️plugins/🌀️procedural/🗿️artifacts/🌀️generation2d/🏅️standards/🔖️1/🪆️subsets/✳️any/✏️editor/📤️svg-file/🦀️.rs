//! 📤️ The Generation 2D `exportDocument` route: the retained command work that downloads the committed drawing in an offered format.
//!
//! @see ../../../../../../🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️stl-export/🧵️work/🦀️.rs — the 3D route this one mirrors.

use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep};
use semio_plugin::{ActionArgOption, ArtifactInstanceOperationOwnerHandle, EditorApp, Effect, Emit, Fault, FaultCode, FaultOrigin};
use semio_plugin::__job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_s_artifact_procedural_2d_editor_commands::export_document::ExportDocument;
use semio_s_artifact_procedural_2d_model::GENERATION2D_IO_EXPORT;
use semio_s_artifact_procedural_2d_svg_publication::formats::{bilingual_line, ExportFormat, ExportSource, ExportedFile, Noticed, EXPORT_FORMATS, SVG_EXPORT};
use semio_ui_locale::LocalizedLabel;
use semio_s_artifact_procedural_2d_preview_eval::{scene_read_deadlines, scene_read_invocation, PreviewEvalTarget};

use super::{command_work_step_demands, generation2d_bounded_extent, Generation2dCommand, Generation2dConfigMutation, Generation2dMutation, Generation2dPlayApp, Generation2dSnapshot, NoDraftMutation};

#[path = "📥️source/🦀️.rs"]
mod source;

#[path = "🧵️work/🦀️.rs"]
mod work;

use work::{ExportTurn, ExportWork};

/// 📤️ The default export format.
pub const GENERATION2D_SVG_FORMAT: &str = SVG_EXPORT.id;

/// 🗂️ The `format` argument's options, one per offered format.
pub(super) fn export_format_options() -> Vec<ActionArgOption> {
    EXPORT_FORMATS.iter().map(|format| ActionArgOption::new(format.id, LocalizedLabel::native(format.label[0], format.label[1]))).collect()
}

/// 💾️ The download of one written file with its adjustments.
fn download(format: &ExportFormat, file: Noticed<ExportedFile>) -> Emit<Generation2dMutation, Generation2dConfigMutation, NoDraftMutation> {
    let mut emit = Emit::effect(Effect::DownloadMediaExport { filename: format.filename.into(), mime_type: format.mime.into(), data: file.value.data, encoding: file.value.encoding.map(Into::into) });
    emit.effects.extend(bilingual_line(&file.notices).map(|message| Effect::Notify { message }));
    emit
}

/// 📄️ The retained download of the committed drawing: the work holds the source lease and the writer in its own custody.
pub(super) struct Generation2dDocumentIoWork {
    tool_id: &'static str,
    instance_owner: ArtifactInstanceOperationOwnerHandle,
    consumed: bool,
    closing: bool,
    export: ExportWork,
}

impl Generation2dDocumentIoWork {
    pub(super) fn new(tool_id: &'static str, instance_owner: ArtifactInstanceOperationOwnerHandle) -> Self {
        Self { tool_id, instance_owner, consumed: false, closing: false, export: Default::default() }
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
        let format = match input.command {
            Generation2dCommand::ExportDocument(ExportDocument { format }) => EXPORT_FORMATS.iter().find(|row| row.id == format.as_str()).ok_or_else(|| Fault::from("generation2d-export-format-unsupported"))?,
            _ => return Err(Fault::from("generation2d-document-io-route-rejected").into()),
        };
        if let ExportSource::Document(write) = format.source {
            if cx.is_cancelled() || cx.should_yield() {
                return Ok(ArtifactCommandWorkStep::Pending { stage: "export-write", preview: br#"{"en":"Writing the file","de":"Datei wird geschrieben"}"# });
            }
            let file = write(input.snapshot).map_err(|error| Fault::new(FaultOrigin::App, FaultCode::new(GENERATION2D_IO_EXPORT), error))?;
            self.consumed = true;
            return Ok(ArtifactCommandWorkStep::Complete(download(format, file)));
        }
        match self.export.advance(format, input, &self.instance_owner, cx)? {
            ExportTurn::Pending { stage, preview } => Ok(ArtifactCommandWorkStep::Progress { stage, preview }),
            ExportTurn::Read { handle, from } => {
                let windows = super::generation2d_preview_windows(input.context.and_then(|context| context.view_state.as_deref()));
                let (window_id, window_kind_id, _) = windows.iter().find(|(_, _, target)| *target == PreviewEvalTarget::Document).copied().ok_or_else(|| Fault::from("open the preview to export the drawing / Vorschau öffnen, um die Zeichnung zu exportieren"))?;
                self.consumed = true;
                semio_os_flow::begin_drawing_scene_read(&handle);
                let mut emit = Emit::<Generation2dMutation, Generation2dConfigMutation, NoDraftMutation>::effect(Effect::Notify { message: "Reading the drawing, the download follows / Zeichnung wird gelesen, der Download folgt".into() });
                semio_os_flow::await_drawing_export(&handle, format.id);
                emit.extension_invocations.push(scene_read_invocation(window_id, window_kind_id, &handle, from));
                emit.effects.extend(scene_read_deadlines(&emit.extension_invocations));
                Ok(ArtifactCommandWorkStep::Complete(emit))
            }
            ExportTurn::Output(file) => {
                self.consumed = true;
                let mut emit = download(format, file);
                let omitted = self.export.omitted();
                emit.effects.extend((omitted > 0).then(|| Effect::Notify { message: format!("{omitted} shapes are missing: the drawing is too large / {omitted} Formen fehlen: die Zeichnung ist zu groß") }));
                Ok(ArtifactCommandWorkStep::Complete(emit))
            }
        }
    }

    fn begin_close(&mut self) {
        self.closing = true;
        self.export.begin_close();
    }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if cx.should_yield() { return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() }); }
        if !self.closing { return Ok(InteractiveJobCloseStep::Blocked); }
        if self.export.terminal_is_empty() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
        let step = self.export.close_step(cx)?;
        Ok(match step {
            InteractiveJobCloseStep::Blocked => step,
            _ if self.export.terminal_is_empty() => InteractiveJobCloseStep::Complete { progress: step.progress() },
            _ => InteractiveJobCloseStep::Pending { progress: step.progress() },
        })
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.export.close_demand(0)?.copy_bytes)
    }
    fn next_close_capacity_byte_demand(&self, copy: usize) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.export.close_demand(copy)?.capacity_bytes)
    }
    fn next_close_release_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.export.close_demand(0)?.release_bytes)
    }
    fn next_close_depth_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.export.close_demand(0)?.depth)
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing && self.export.terminal_is_empty()
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
