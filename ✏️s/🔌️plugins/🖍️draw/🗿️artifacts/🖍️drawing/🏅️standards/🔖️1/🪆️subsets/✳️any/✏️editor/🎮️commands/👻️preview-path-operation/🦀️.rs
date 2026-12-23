//! 👻️ Drawing play app commands command — `preview-path-operation`.

use semio_s_artifact_draw_drawing_editor_tool::DrawingSession;
use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "preview-path-operation")]
pub struct PreviewPathOperation {
    pub operation: String,
    pub distance: Option<f64>,
    pub join: Option<String>,
    pub ids: Vec<String>,
}

pub fn handle(_payload:&PreviewPathOperation,_doc:&ArtifactView<'_,DrawingSnapshot>,_cfg:&ConfigView<'_,NoConfig>,_session:&mut DrawingSession)->Result<Emit<DrawingMutation,NoConfigMutation>,Fault> {
    Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "Path previews run as a retained region job"))
}
