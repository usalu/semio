//! 📏️ Receives the measured viewport of the addressed Draw Canvas pane.

use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin, NoConfig, NoConfigMutation};
use semio_s_artifact_draw_drawing_editor_tool::DrawingSession;
pub use semio_s_artifact_draw_drawing_editor_tool::modes::edit::windows::canvas::transient::DrawingCanvasViewportMeasurement;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(deny_unknown_fields)]
#[dsl(keyword = "canvas-viewport")]
pub struct CanvasViewport {
    pub sequence: u64,
    #[value(required)]
    #[dsl(block)]
    pub viewport: Option<DrawingCanvasViewportMeasurement>,
}

impl CanvasViewport {
    pub fn measurement(&self) -> Result<Option<DrawingCanvasViewportMeasurement>, Fault> {
        let invalid = || Fault::new(FaultOrigin::App, FaultCode::new("app.command.invalid-args"), "Draw needs a positive safe sequence and finite positive canvas viewport dimensions and display scale");
        if self.sequence == 0 || self.sequence > 9_007_199_254_740_991 { return Err(invalid()); }
        match self.viewport {
            None => Ok(None),
            Some(viewport) => DrawingCanvasViewportMeasurement::checked(viewport.css_width, viewport.css_height, viewport.dpr).map(Some).ok_or_else(invalid),
        }
    }
}

pub fn handle(payload: &CanvasViewport, _doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, _session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
    payload.measurement().map(|_| Emit::default())
}
