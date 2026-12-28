//! 📥️ Reads one elevation file in bounded steps, sampling it if it is too large, into one cancellable Terrain mutation.

use super::{MAX_PAYLOAD_BYTES, import_fault, publication};
use semio_s_artifact_gis_gisterrain_inferences::standards::v1::subsets::any::io::elevation_raster::ElevationImport;
use crate::editor::gis3d::{Gis3dCommand, Gis3dPlayApp};
use crate::schema::snapshot::GisTerrainSnapshot;
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::ValueError;
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep};
use semio_plugin::EditorApp;

type App = EditorApp<Gis3dPlayApp>;
type Step = ArtifactCommandWorkStep<App>;
const STAGE: &str = "terrain-elevation-import";

macro_rules! previews {
    ($($percent:literal),*) => {
        [$(concat!(r#"{"en":"Reading the elevation grid: "#, $percent, r#" %","de":"Das Höhenraster wird gelesen: "#, $percent, r#" %"}"#).as_bytes()),*]
    };
}
const PREVIEWS: [&[u8]; 11] = previews!("0", "10", "20", "30", "40", "50", "60", "70", "80", "90", "100");

#[derive(Default)]
pub struct Work {
    import: Option<Box<ElevationImport>>,
}

impl ArtifactCommandWork<App> for Work {
    fn tool_id(&self) -> &'static str { super::FILE_ACTION }

    fn extent(&self, command: &Gis3dCommand, _: &GisTerrainSnapshot, _: &protocol::InteractionState, _: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<App>>) -> Option<usize> {
        matches!(command, Gis3dCommand::ImportElevationGridFile(file) if !file.payload.is_empty() && file.payload.len() <= MAX_PAYLOAD_BYTES).then_some(1)
    }

    fn begin_close(&mut self) {
        self.import = None;
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(size_of::<Self>())
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, App>, cx: &mut StepContext<'_>) -> Result<Step, OriginalTurnFailure> {
        let Gis3dCommand::ImportElevationGridFile(file) = input.command else {
            return Err(ValueError::invariant("elevation import received another command").into());
        };
        let percent = self.import.as_ref().map_or(0, |import| import.percent());
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 {
            return Ok(Step::Pending { stage: STAGE, preview: PREVIEWS[percent / 10] });
        }
        let Some(import) = self.import.as_mut() else {
            self.import = Some(Box::new(ElevationImport::new(&file.payload, file.options()?, input.snapshot).map_err(import_fault)?));
            cx.consume_fuel(1);
            return Ok(Step::Progress { stage: STAGE, preview: PREVIEWS[0] });
        };
        let budget = cx.fuel_remaining();
        let mut spent = 0;
        while !import.is_done() && spent < budget && !cx.should_yield() && !cx.is_cancelled() {
            spent += import.step(&file.payload).map_err(import_fault)? as u64;
        }
        cx.consume_fuel(spent.min(budget));
        if !import.is_done() {
            return Ok(Step::Progress { stage: STAGE, preview: PREVIEWS[import.percent() / 10] });
        }
        let import = self.import.take().ok_or_else(|| ValueError::invariant("elevation import lost its state"))?;
        let (source, notices) = import.finish().map_err(import_fault)?;
        let view = input.context.and_then(|context| context.view_state.as_deref());
        Ok(Step::Complete(publication(input.snapshot, source, &notices, view)))
    }
}
