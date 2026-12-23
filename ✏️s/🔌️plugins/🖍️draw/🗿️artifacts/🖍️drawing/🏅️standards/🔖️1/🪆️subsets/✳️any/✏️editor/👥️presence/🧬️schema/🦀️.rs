//! 🧬️ schema leaf

use framework_schema::ArtifactSchema;

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, ArtifactSchema)]
#[value(rename_all = "camelCase", default)]
#[artifact_schema(id = "s.draw.drawing.presence")]
pub struct DrawingPresence {
    #[state(presence)]
    pub engagement_input: String,
    #[state(presence)]
    pub camera: store::Viewport2d,
    #[state(presence)]
    pub outline: Vec<f64>,
    #[state(presence)]
    pub breaks: Vec<f64>,
    #[state(presence)]
    pub transform: Vec<f64>,
}

impl Default for DrawingPresence {
    fn default() -> Self {
        Self { engagement_input: String::new(), camera: store::Viewport2d { x: 512.0, y: 512.0, zoom: 0.75 }, outline: Vec::new(), breaks: Vec::new(), transform: Vec::new() }
    }
}
