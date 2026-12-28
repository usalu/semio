//! 📥️ The retained job of a map file import: one bounded step per turn, with progress and cancel from the framework.

use super::*;

pub(in super::super) struct GisImportWork {
    run: Option<transfer::ImportRun>,
    completed: bool,
}

impl GisImportWork {
    pub(in super::super) fn new() -> Self {
        Self { run: None, completed: false }
    }
}

impl ArtifactCommandWork<EditorApp<Gis2dPlayApp>> for GisImportWork {
    fn tool_id(&self) -> &'static str {
        transfer::FILE_ACTION
    }

    fn extent(&self, command: &Gis2dCommand, _: &GisMapSnapshot, _: &protocol::InteractionState, _: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<Gis2dPlayApp>>>) -> Option<usize> {
        (!self.completed && command.command_id() == transfer::FILE_ACTION).then_some(1)
    }

    fn step(&mut self, input: &semio_plugin::retained_command::ArtifactCommandInputs<'_, EditorApp<Gis2dPlayApp>>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_plugin::retained_command::ArtifactCommandWorkStep<EditorApp<Gis2dPlayApp>>, semio_framework_job::OriginalTurnFailure> {
        use semio_plugin::retained_command::ArtifactCommandWorkStep as Step;
        const STAGE: &str = "gis-map-file-import";
        let Gis2dCommand::ImportMapFileContent(file) = input.command else { return Err(Fault::from("gis-map-file-import-command").into()) };
        if self.completed {
            return Err(Fault::from("gis-map-file-import-terminal").into());
        }
        let Some(run) = self.run.as_mut() else {
            let run = transfer::ImportRun::new(&file.name, &file.payload)?.localized(input.context.and_then(|context| context.view_state.as_deref()));
            let preview = run.preview();
            self.run = Some(run);
            return Ok(Step::Progress { stage: STAGE, preview });
        };
        if cx.is_cancelled() || cx.should_yield() {
            return Ok(Step::Pending { stage: STAGE, preview: run.preview() });
        }
        let Some(done) = run.step(input.snapshot)? else {
            return Ok(Step::Progress { stage: STAGE, preview: run.preview() });
        };
        let skipped = run.skipped();
        self.run = None;
        self.completed = true;
        Ok(Step::Complete(transfer::published(done, skipped, input.context.and_then(|context| context.view_state.as_deref()))))
    }
}
