//! 📐️ The retained job of the geometry commands: one bounded step per turn, with progress and cancel from the framework.

use super::*;
use crate::editor::gis2d::geometry::operations::Operation;
use features::geometry_operations::GeometryJob;

/// 🧰️ The tools this job runs.
pub(in super::super) const GEOMETRY_TOOL_IDS: [&str; 7] = ["bufferSelection", "simplifySelection", "hullSelection", "centroidSelection", "uniteSelection", "intersectSelection", "subtractSelection"];
/// 📦️ The edges one turn works through.
const STEP_EDGES: usize = 1_000;
const STAGE: &str = "gis-map-geometry";
const PREVIEW: &[u8] = "{\"en\":\"Computing geometry\",\"de\":\"Geometrie wird berechnet\"}".as_bytes();

/// 🗺️ The computation a geometry command asks for.
pub(in super::super) fn geometry_operation(command: &Gis2dCommand) -> Option<Operation> {
    match command {
        Gis2dCommand::BufferSelection(payload) => Some(Operation::Buffer(payload.distance)),
        Gis2dCommand::SimplifySelection(payload) => Some(Operation::Simplify(payload.tolerance)),
        Gis2dCommand::HullSelection(_) => Some(Operation::Hull),
        Gis2dCommand::CentroidSelection(_) => Some(Operation::Centroid),
        Gis2dCommand::UniteSelection(_) => Some(Operation::Union),
        Gis2dCommand::IntersectSelection(_) => Some(Operation::Intersection),
        Gis2dCommand::SubtractSelection(_) => Some(Operation::Difference),
        _ => None,
    }
}

pub(in super::super) struct GisGeometryWork {
    tool_id: &'static str,
    job: Option<GeometryJob>,
    completed: bool,
}

impl GisGeometryWork {
    pub(in super::super) fn new(tool_id: &'static str) -> Self {
        Self { tool_id, job: None, completed: false }
    }
}

impl ArtifactCommandWork<EditorApp<Gis2dPlayApp>> for GisGeometryWork {
    fn tool_id(&self) -> &'static str {
        self.tool_id
    }

    fn extent(&self, command: &Gis2dCommand, _: &GisMapSnapshot, _: &protocol::InteractionState, _: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<Gis2dPlayApp>>>) -> Option<usize> {
        (!self.completed && command.command_id() == self.tool_id).then_some(1)
    }

    fn step(&mut self, input: &semio_plugin::retained_command::ArtifactCommandInputs<'_, EditorApp<Gis2dPlayApp>>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_plugin::retained_command::ArtifactCommandWorkStep<EditorApp<Gis2dPlayApp>>, semio_framework_job::OriginalTurnFailure> {
        use semio_plugin::retained_command::ArtifactCommandWorkStep as Step;
        let Some(operation) = geometry_operation(input.command).filter(|_| !self.completed && input.command.command_id() == self.tool_id) else {
            return Err(Fault::from("gis-map-geometry-work-terminal").into());
        };
        if cx.is_cancelled() || cx.should_yield() {
            return Ok(Step::Pending { stage: STAGE, preview: PREVIEW });
        }
        let Some(job) = self.job.as_mut() else {
            let selected = input.interaction.selection.get(GIS2D_INTERACTION_DOMAIN).map(|domain| domain.ids.clone()).unwrap_or_default();
            self.job = Some(GeometryJob::prepare(input.snapshot, operation, &selected)?);
            return Ok(Step::Progress { stage: STAGE, preview: PREVIEW });
        };
        let Some(emit) = job.step(input.snapshot, STEP_EDGES)? else {
            return Ok(Step::Progress { stage: STAGE, preview: PREVIEW });
        };
        self.job = None;
        self.completed = true;
        Ok(Step::Complete(emit))
    }
}
