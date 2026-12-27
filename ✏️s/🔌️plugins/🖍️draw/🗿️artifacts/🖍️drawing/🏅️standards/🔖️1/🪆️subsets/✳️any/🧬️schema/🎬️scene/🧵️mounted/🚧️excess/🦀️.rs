//! 🚧️ What the scene pipeline cannot prepare yet, so that a canvas says so instead of showing nothing.

use semio_framework_value::DslValue;
use semio_plugin::Canvas2dScene;
use semio_s_artifact_draw_drawing_model::font_family::DrawingFontFamily;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::DrawingLayerNode;

/// 🔢️ The most layers, nested ones included, one prepared scene holds.
pub const SCENE_MAX_NODES: usize = semio_s_artifact_draw_drawing_model::limits::SHOWN_LAYERS;
/// 🖼️ The most assets one prepared scene holds.
pub const SCENE_MAX_ASSETS: usize = semio_s_artifact_draw_drawing_model::limits::SHOWN_ASSETS;
/// 〰️ The most authored path segments one prepared scene holds.
pub const SCENE_MAX_SEGMENTS: usize = semio_s_artifact_draw_drawing_model::limits::SHOWN_SEGMENTS;
/// 📍️ The most outline points one prepared scene holds, curves flattened.
pub const SCENE_MAX_POINTS: usize = 262_144;

/// 🚨️ The first limit a drawing exceeds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SceneExcess {
    Layers,
    Assets,
    Segments,
    Points,
}

impl SceneExcess {
    /// 💬️ The message to show, English then German.
    pub fn messages(self) -> [String; 2] {
        let (limit, en, de) = match self {
            Self::Layers => (SCENE_MAX_NODES, "layers", "Ebenen"),
            Self::Assets => (SCENE_MAX_ASSETS, "assets", "Medien"),
            Self::Segments => (SCENE_MAX_SEGMENTS, "path segments", "Pfadsegmente"),
            Self::Points => (SCENE_MAX_POINTS, "outline points", "Umrisspunkte"),
        };
        [
            format!("This drawing is too large to display: more than {limit} {en}. Nothing was changed or lost."),
            format!("Diese Zeichnung ist zu groß für die Anzeige: mehr als {limit} {de}. Nichts wurde geändert oder gelöscht."),
        ]
    }
}

/// 🖼️ The canvas of a drawing that cannot be prepared: the reason, centred on the viewport.
pub fn excess_scene(message: &str, [x, y, zoom]: [f64; 3]) -> Canvas2dScene {
    let size = 14.0 / zoom.max(1e-6);
    let record = DslValue::object([
        ("id".to_string(), DslValue::String("overlay:excess".to_string())),
        ("role".to_string(), DslValue::String("overlay".to_string())),
        ("transform".to_string(), semio_framework_value::ToValue::to_value(&vec![1.0, 0.0, 0.0, 1.0, x - message.chars().count() as f64 * size * 0.28, y])),
        ("segments".to_string(), DslValue::Array(Vec::new())),
        ("fill".to_string(), DslValue::object([("kind".to_string(), DslValue::String("solid".to_string())), ("color".to_string(), semio_framework_value::ToValue::to_value(&vec![0.198, 0.223, 0.205, 0.92]))])),
        ("opacity".to_string(), DslValue::float(1.0)),
        ("blendMode".to_string(), DslValue::String("normal".to_string())),
        ("visible".to_string(), DslValue::Bool(true)),
        ("text".to_string(), DslValue::object([("content".to_string(), DslValue::String(message.to_string())), ("size".to_string(), DslValue::float(size)), ("fontFamily".to_string(), DslValue::String(DrawingFontFamily::Anta.catalog_family().to_string()))])),
    ]);
    Canvas2dScene::base(x, y, zoom, semio_framework_pack_json::to_json_string(&vec![record]))
}

/// 🔎️ Walks the layers until the first limit is exceeded, so the work is bounded by the limits and not by the drawing.
pub fn scene_excess(document: &DrawingSnapshot) -> Option<SceneExcess> {
    if document.assets.len() > SCENE_MAX_ASSETS {
        return Some(SceneExcess::Assets);
    }
    if document.layers.len() > SCENE_MAX_NODES {
        return Some(SceneExcess::Layers);
    }
    let (mut nodes, mut segments) = (0, 0);
    let mut pending: Vec<&DrawingLayerNode> = document.layers.iter().collect();
    while let Some(layer) = pending.pop() {
        nodes += 1;
        match layer {
            DrawingLayerNode::Group(group) => {
                if nodes + pending.len() + group.children.len() > SCENE_MAX_NODES {
                    return Some(SceneExcess::Layers);
                }
                pending.extend(group.children.iter());
            }
            DrawingLayerNode::Path(path) => segments += path.segments.len(),
            _ => {}
        }
        if segments > SCENE_MAX_SEGMENTS {
            return Some(SceneExcess::Segments);
        }
    }
    refused(document)
}

thread_local! {
    static PREPARED: std::cell::RefCell<Vec<(u32, String, Option<SceneExcess>)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 👀️ Notes which drawing `instance` prepares, keeping what its last preparation of that drawing could not hold.
pub fn watch(instance: u32, document: &DrawingSnapshot) {
    let id = document.id.to_string_owner();
    PREPARED.with_borrow_mut(|rows| {
        let kept = rows.iter().find(|row| row.0 == instance && row.1 == id).and_then(|row| row.2);
        rows.retain(|row| row.0 != instance);
        rows.push((instance, id, kept));
    });
}

/// 🚨️ Records the limit a failed preparation names; any other failure leaves the canvas as it is.
pub fn failed(instance: u32, reason: &str) {
    let excess = if reason.contains("segment limit") {
        SceneExcess::Segments
    } else if ["cache count limit", "point-limit", "contour-limit", "retained frontier"].iter().any(|part| reason.contains(part)) {
        SceneExcess::Points
    } else {
        return;
    };
    PREPARED.with_borrow_mut(|rows| rows.iter_mut().filter(|row| row.0 == instance).for_each(|row| row.2 = Some(excess)));
}

/// ✅️ A picture was published, so nothing is left to say.
pub fn shown(instance: u32) {
    PREPARED.with_borrow_mut(|rows| rows.iter_mut().filter(|row| row.0 == instance).for_each(|row| row.2 = None));
}

fn refused(document: &DrawingSnapshot) -> Option<SceneExcess> {
    PREPARED.with_borrow(|rows| rows.iter().find(|row| row.2.is_some() && document.id == row.1.as_str()).and_then(|row| row.2))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
#[cfg(test)]
#[path = "🧪️tests/🚧️refused/🦀️.rs"]
mod refused_tests;
