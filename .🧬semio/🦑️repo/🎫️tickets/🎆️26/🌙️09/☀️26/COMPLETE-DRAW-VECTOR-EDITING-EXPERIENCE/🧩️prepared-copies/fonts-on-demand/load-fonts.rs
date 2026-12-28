//! ⏬️ The hidden command that fetches the on-demand fonts the drawing needs; `retry` asks again after a failure.
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin, NoConfig, NoConfigMutation};

#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "load-fonts")]
pub struct LoadFonts {
    pub retry: Option<bool>,
}

pub fn handle(_payload: &LoadFonts, _doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, _session: &mut semio_s_artifact_draw_drawing_editor_tool::DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
    Err(Fault::new(FaultOrigin::App, FaultCode::new("drawing.fonts.owned-route-required"), "Drawing font loading requires its registered owned command factory"))
}
