//! 🔤️ Text to outlines: the glyph job of one text layer and the path layer that replaces it in place.
use semio_plugin::Fault;
use semio_s_artifact_draw_drawing_editor_commands::edit_selection::paths::{create, delete, path_layer, placed};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::{find_drawing_layer, layer_base, DrawingLayerNode, PathSegment};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_scene::preparation::{DocumentSceneContent, DocumentSceneNode, DocumentScenePlan, SceneTextPath};
use semio_s_artifact_draw_drawing_scene::text::DocumentTextJob;
use semio_s_artifact_draw_drawing_editor_interaction::clipboard::{invert, world};
use semio_s_artifact_draw_drawing_geometry::{multiply, shape_path_segment};

const IDENTITY: [f64; 6] = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

/// 🔎️ Whether the addressed layer is outlined from its glyphs instead of its stroke.
pub fn is_text(document: &DrawingSnapshot, id: &str) -> bool {
    matches!(find_drawing_layer(document, id), Some(DrawingLayerNode::Text(_)))
}

/// 🧵️ The resumable glyph resolution of one unlocked, visible text layer.
pub fn job(document: &DrawingSnapshot, id: &str, max_work: u64) -> Result<DocumentTextJob, Fault> {
    placed(document, id)?;
    measure(document, id, max_work)
}

/// 📏️ The resumable glyph resolution of any text layer, for reading its exact rectangle.
pub fn measure(document: &DrawingSnapshot, id: &str, max_work: u64) -> Result<DocumentTextJob, Fault> {
    let Some(DrawingLayerNode::Text(text)) = find_drawing_layer(document, id) else { return Err(Fault::from("drawing.text.layers")); };
    if text.content.len() > 262144 { return Err(Fault::from("drawing.text.too-long")); }
    let attributes = &text.base.attributes;
    let content = DocumentSceneContent::Text { content: text.content.to_string_owner(), x: text.x, y: text.y, size: text.size, font_family: text.font_family, typography: text.typography, path: text.path.as_ref().map(|path| SceneTextPath { layer_id: path.layer_id.to_string_owner(), start_offset: path.start_offset, side: path.side, matrix: IDENTITY, segments: Vec::new() }), fill_rule: attributes.fill_rule.clone(), fill: None, stroke: None };
    let node = DocumentSceneNode { source_path: vec![0], locked_ancestors: 0, id: id.into(), groups: Vec::new(), transform: IDENTITY, opacity: 1.0, blend_mode: "normal".into(), visible: true, content };
    let mut nodes = vec![node];
    if let Some(path) = &text.path { nodes.extend(baseline(document, id, &path.layer_id.to_string_owner())?); }
    Ok(DocumentTextJob::new(DocumentScenePlan { assets: Vec::new(), nodes }, max_work))
}

/// 🧵️ The referenced path or shape of a text on a path, in the coordinates of the text; nothing when it is gone, so the text stays straight.
fn baseline(document: &DrawingSnapshot, text: &str, id: &str) -> Result<Option<DocumentSceneNode>, Fault> {
    let segments: Vec<PathSegment> = match find_drawing_layer(document, id) {
        Some(DrawingLayerNode::Path(path)) => path.segments.iter().cloned().collect(),
        Some(DrawingLayerNode::Shape(shape)) => (0..).map_while(|at| shape_path_segment(shape, at)).collect(),
        _ => return Ok(None),
    };
    let fault = |error: semio_plugin::kernel::ClipboardError| semio_s_artifact_draw_drawing_model::drawing_fault(error);
    let transform = multiply(invert(world(document, text).map_err(fault)?).map_err(fault)?, world(document, id).map_err(fault)?);
    let content = DocumentSceneContent::Path { segments, fill_rule: Default::default(), fill: None, stroke: None };
    Ok(Some(DocumentSceneNode { source_path: vec![0], locked_ancestors: 0, id: id.into(), groups: Vec::new(), transform, opacity: 1.0, blend_mode: "normal".into(), visible: true, content }))
}

/// 🛤️ Replaces the text by a path layer of the same identity, place, paint and transform, so sibling indices never move.
pub fn replace(document: &DrawingSnapshot, id: &str, job: &DocumentTextJob, mutations: &mut Vec<DrawingMutation>) -> Result<(), Fault> {
    let plan = job.result().map_err(|error| semio_s_artifact_draw_drawing_model::drawing_fault(error))?;
    let segments: Vec<PathSegment> = match plan.nodes.first().map(|node| &node.content) {
        Some(DocumentSceneContent::Glyphs { content, segments, .. }) if !content.trim().is_empty() && !segments.is_empty() => segments.clone(),
        _ => return Err(Fault::from("drawing.text.no-glyphs")),
    };
    let source = placed(document, id)?;
    mutations.push(delete(id));
    mutations.push(create(source.parent_id.as_deref(), source.index, path_layer(layer_base(source.layer).clone(), segments)));
    Ok(())
}
