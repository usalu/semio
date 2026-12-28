//! 📉️ Connects contour generation to the retained editor command.

pub use semio_s_artifact_gis_gisterrain_contour_commands::{ACTION, GenerateTerrainContours, action_arguments, fault_notices, handle};
use semio_s_artifact_gis_gisterrain_contour_commands::{ContourRun, unexpected_command};
use crate::editor::gis3d::{Gis3dCommand, Gis3dPlayApp};
use crate::GisTerrainSnapshot;
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep};
use semio_plugin::EditorApp;

const CHUNK_FACES: usize = 2_048;

macro_rules! previews {
    ($($percent:literal),*) => {
        [$(concat!(r#"{"en":"Generating contour lines: "#, $percent, r#" %","de":"Höhenlinien werden erzeugt: "#, $percent, r#" %"}"#).as_bytes()),*]
    };
}
const PREVIEWS: [&[u8]; 11] = previews!("0", "10", "20", "30", "40", "50", "60", "70", "80", "90", "100");

#[derive(Default)]
pub struct Work { run: Option<Box<ContourRun>> }

impl ArtifactCommandWork<EditorApp<Gis3dPlayApp>> for Work {
    fn tool_id(&self) -> &'static str { ACTION }

    fn extent(&self, command: &Gis3dCommand, _: &GisTerrainSnapshot, _: &protocol::InteractionState, _: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<Gis3dPlayApp>>>) -> Option<usize> {
        matches!(command, Gis3dCommand::GenerateTerrainContours(payload) if payload.is_valid()).then_some(1)
    }

    fn begin_close(&mut self) { self.run = None; }

    fn terminal_frame_release_bytes(&self) -> Option<usize> { Some(std::mem::size_of::<Self>()) }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<Gis3dPlayApp>>, cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<Gis3dPlayApp>>, semio_plugin::__job::OriginalTurnFailure> {
        let Gis3dCommand::GenerateTerrainContours(payload) = input.command else { return Err(unexpected_command().into()); };
        const STAGE: &str = "generate-terrain-contours";
        let preview = PREVIEWS[self.run.as_ref().map_or(0, |run| run.tenths())];
        if cx.is_cancelled() || cx.should_yield() {
            return Ok(ArtifactCommandWorkStep::Pending { stage: STAGE, preview });
        }
        let Some(run) = self.run.as_mut() else {
            let run = ContourRun::begin(payload, input.snapshot)?;
            cx.consume_fuel(run.sample_count() as u64);
            self.run = Some(Box::new(run));
            return Ok(ArtifactCommandWorkStep::Progress { stage: STAGE, preview });
        };
        if !run.is_done() {
            let spent = run.advance(CHUNK_FACES, &|| cx.is_cancelled())?;
            cx.consume_fuel(spent as u64);
            return Ok(ArtifactCommandWorkStep::Progress { stage: STAGE, preview: PREVIEWS[run.tenths()] });
        }
        let run = self.run.take().expect("contour run");
        Ok(ArtifactCommandWorkStep::Complete(run.finish(input.snapshot)))
    }
}
