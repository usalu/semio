//! 🧽️ Drawing play app commands command — `erase-paths`.

use semio_s_artifact_draw_drawing_editor_tool::DrawingSession;
use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};

/// 🧽️ Erases the band of `radius` around `trail` (world coordinates) from the given or selected paths, or from every
/// shown and unlocked path when nothing is selected.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "erase-paths")]
pub struct ErasePaths {
    pub trail: Vec<[f64; 2]>,
    pub radius: f64,
    #[value(default)]
    pub ids: Vec<String>,
}

pub fn handle(_payload:&ErasePaths,_doc:&ArtifactView<'_,DrawingSnapshot>,_cfg:&ConfigView<'_,NoConfig>,_session:&mut DrawingSession)->Result<Emit<DrawingMutation,NoConfigMutation>,Fault> {
    Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "Erasing paths runs as a retained region job"))
}
