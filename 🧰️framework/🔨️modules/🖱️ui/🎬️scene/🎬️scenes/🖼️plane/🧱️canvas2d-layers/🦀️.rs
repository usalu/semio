//! 🎨️ Shareable wire records for the authored Canvas2d layers lane.

use serde::Deserialize;

#[path = "🧭️gumball/🦀️.rs"]
mod gumball;
pub use gumball::{GumballConfig, GumballGestureActions, GumballMeta, ModelToLayer};

/// ✏️ One `CanvasSceneNode.segments` entry in its `◻️2d` `PathSegment` wire form, read leniently: an unknown kind is
/// skipped (`pathSegmentsToSvgD` emits nothing for it) and a missing field ends the path where the SVG parser would.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, protocol::value::RetireOwned)]
#[value(crate = "::protocol::value")]
#[retire_owned(always_ready)]
#[serde(rename_all = "camelCase")]
pub struct ScenePathSegment {
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub to: Option<[f64; 2]>,
    #[serde(default)]
    pub ctrl: Option<[f64; 2]>,
    #[serde(default)]
    pub ctrl1: Option<[f64; 2]>,
    #[serde(default)]
    pub ctrl2: Option<[f64; 2]>,
    #[serde(default)]
    pub rx: Option<f64>,
    #[serde(default)]
    pub ry: Option<f64>,
    #[serde(default)]
    pub rotation: Option<f64>,
    #[serde(default)]
    pub large_arc: Option<bool>,
    #[serde(default)]
    pub sweep: Option<bool>,
}

#[derive(Deserialize, Clone, Default, protocol::value::RetireOwned)]
#[value(crate = "::protocol::value")]
#[retire_owned(always_ready)]
pub struct CanvasInkJson {
    pub role: String,
    #[serde(default)]
    pub alpha: Option<f64>,
}

#[derive(Deserialize, Clone, Default, protocol::value::RetireOwned)]
#[value(crate = "::protocol::value")]
#[retire_owned(always_ready)]
#[serde(rename_all = "camelCase")]
pub struct CanvasFillJson {
    #[serde(default)]
    pub ink: Option<CanvasInkJson>,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub color: Option<Vec<f64>>,
    #[serde(default)]
    pub x1: f64,
    #[serde(default)]
    pub y1: f64,
    #[serde(default)]
    pub x2: f64,
    #[serde(default)]
    pub y2: f64,
    #[serde(default)]
    pub cx: f64,
    #[serde(default)]
    pub cy: f64,
    #[serde(default)]
    pub r: f64,
    #[serde(default)]
    pub stops: Vec<CanvasGradientStopJson>,
}

#[derive(Deserialize, Clone, Default, protocol::value::RetireOwned)]
#[value(crate = "::protocol::value")]
#[retire_owned(always_ready)]
#[serde(rename_all = "camelCase")]
pub struct CanvasGradientStopJson {
    #[serde(default)]
    pub offset: f64,
    #[serde(default)]
    pub color: Option<Vec<f64>>,
}

#[derive(Deserialize, Clone, Default, protocol::value::RetireOwned)]
#[value(crate = "::protocol::value")]
#[retire_owned(always_ready)]
#[serde(rename_all = "camelCase")]
pub struct CanvasStrokeJson {
    #[serde(default)]
    pub ink: Option<CanvasInkJson>,
    #[serde(default)]
    pub color: Option<Vec<f64>>,
    #[serde(default)]
    pub width: Option<f64>,
    #[serde(default)]
    pub dash: Option<Vec<f64>>,
    #[serde(default)]
    pub dash_offset: Option<f64>,
    #[serde(default)]
    pub miter_limit: Option<f64>,
    #[serde(default)]
    pub cap: Option<String>,
    #[serde(default)]
    pub join: Option<String>,
    #[serde(default)]
    pub screen_space: bool,
}

#[derive(Deserialize, Clone, Default, protocol::value::RetireOwned)]
#[value(crate = "::protocol::value")]
#[retire_owned(always_ready)]
#[serde(rename_all = "camelCase")]
pub struct CanvasImageFieldJson {
    #[serde(default)]
    pub asset_id: Option<String>,
    #[serde(default)]
    pub src: Option<String>,
    #[serde(default)]
    pub width: Option<f64>,
    #[serde(default)]
    pub height: Option<f64>,
}

#[derive(Deserialize, Clone, Default, protocol::value::RetireOwned)]
#[value(crate = "::protocol::value")]
#[retire_owned(always_ready)]
#[serde(rename_all = "camelCase")]
pub struct CanvasTextFieldJson<Face> {
    #[serde(default)]
    pub content: Option<String>,
    #[serde(default)]
    pub size: Option<f64>,
    pub font_family: Face,
}

/// 🌿 One compound clip in canvas coordinates.
#[derive(Clone, Debug, Deserialize, protocol::value::RetireOwned)]
#[value(crate = "::protocol::value")]
#[retire_owned(always_ready)]
pub struct CanvasClipPathJson {
    pub segments: Vec<ScenePathSegment>,
    #[serde(default, rename = "fillRule")]
    pub fill_rule: Option<String>,
}

#[derive(Deserialize, protocol::value::RetireOwned)]
#[value(crate = "::protocol::value")]
#[retire_owned(always_ready)]
#[serde(rename_all="camelCase")]
pub struct CanvasDocumentOriginal {pub link_id:String,pub hash:String}

#[derive(Deserialize, protocol::value::RetireOwned)]
#[value(crate = "::protocol::value")]
#[retire_owned(always_ready)]
pub struct CanvasLayer<Face> {
    #[serde(default, rename="documentOriginal")]
    pub document_original:Option<CanvasDocumentOriginal>,
    #[serde(default)]
    pub rotation:f64,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub y: f64,
    #[serde(default)]
    pub width: f64,
    #[serde(default)]
    pub height: f64,
    #[serde(default)]
    pub x0: Option<f64>,
    #[serde(default)]
    pub y0: Option<f64>,
    #[serde(default)]
    pub x1: Option<f64>,
    #[serde(default)]
    pub y1: Option<f64>,
    #[serde(default, rename = "dataUrl")]
    pub data_url: Option<String>,
    #[serde(default)]
    pub points: Option<Vec<[f64; 2]>>,
    #[serde(default)]
    pub seams: Option<Vec<u8>>,
    /** 🗒️ `role === "meta"` marks a non-visual bookkeeping record (e.g. carries the host's active
     * pointer-tool id) — filtered from rendering, matches `JsonLayersCanvasSession.renderFrame`'s
     * `records.find(role === "meta")` / `layers.filter(role !== "meta")` split. */
    #[serde(default)]
    pub role: Option<String>,
    #[serde(default)]
    pub utility: Option<String>,
    #[serde(default)]
    pub gumball: Option<GumballMeta>,
    #[serde(default)]
    pub visible: Option<bool>,
    #[serde(default)]
    pub opacity: Option<f32>,
    #[serde(default, rename = "blendMode")]
    pub blend_mode: Option<String>,
    #[serde(default)]
    pub selected: Option<bool>,
    #[serde(default)]
    pub fill: Option<CanvasFillJson>,
    #[serde(default)]
    pub stroke: Option<CanvasStrokeJson>,
    #[serde(default)]
    pub image: Option<CanvasImageFieldJson>,
    #[serde(default)]
    pub text: Option<CanvasTextFieldJson<Face>>,
    #[serde(default)]
    pub segments: Option<Vec<ScenePathSegment>>,
    #[serde(default)]
    pub transform: Option<Vec<f64>>,
    #[serde(default, rename = "clipRect")]
    pub clip_rect: Option<[f64; 4]>,
    #[serde(default, rename = "clipPolygons")]
    pub clip_polygons: Option<Vec<[[f64; 2]; 4]>>,
    #[serde(default, rename = "clipPaths")]
    pub clip_paths: Option<Vec<CanvasClipPathJson>>,
    #[serde(default, rename = "fillRule")]
    pub fill_rule: Option<String>,
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
