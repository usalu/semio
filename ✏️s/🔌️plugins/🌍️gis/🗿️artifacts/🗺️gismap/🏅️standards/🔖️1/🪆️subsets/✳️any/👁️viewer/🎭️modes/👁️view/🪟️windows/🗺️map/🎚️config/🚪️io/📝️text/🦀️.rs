//! 🚪️ Artifact text representations.
#[path = "🧬️mutations/🦀️.rs"]
pub mod mutations;

use super::super::GisMapViewerCamera;
impl GisMapViewerCamera {
    /// 🎬️ The exact `TiledMapScene::camera_json` string this camera stands for: a plain `{x,y,zoom}`, or the framing request
    /// the map host resolves against its window.
    pub fn scene_camera_json(&self) -> String {
        if !self.framed {
            return semio_framework_pack_json::to_json_string(&semio_framework_value::ToValue::to_value(self));
        }
        serde_json::json!({ "x": self.x, "y": self.y, "zoom": self.zoom, "span": [self.span_x, self.span_y], "keep": false, "focus": self.focus }).to_string()
    }
}
