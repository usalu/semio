//! 🗒️ The dimensions and notes of a CAD document as drawing layers, seen from above: the measured lines, their value or
//! text, coloured by their layer. A hidden layer's entries are left out.

use semio_s_artifact_cad_cad_interaction_commits::annotations::{annotation_shape, AnnotationShape};
use semio_s_artifact_cad_cad_interaction_commits::scene::CommitScene;
use semio_s_artifact_cad_cad_model::snapshot::{CadAnnotation, CadPaneId, CadSnapshot};
use semio_s_artifact_cad_cad_play::CadComposedPane;
use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint2, SemioRgba, SemioTransform};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawLayer, DrawNode, DrawStyle, PathSegment, SemioDrawingSnapshot};

fn flat(point: [f64; 3]) -> SemioPoint2 {
    SemioPoint2 { x: point[0], y: point[1] }
}

fn sum(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|axis| a[axis] + b[axis])
}

/// 🔤️ What the annotation reads: its own text, else its measured value in the units of the model.
fn caption(annotation: &CadAnnotation, shape: &AnnotationShape) -> String {
    if !annotation.text.trim().is_empty() {
        return annotation.text.clone();
    }
    match shape {
        AnnotationShape::Dimension { value, .. } => format!("{value:.2} m"),
        AnnotationShape::Angle { value, .. } => format!("{:.1}°", value.to_degrees()),
        AnnotationShape::Radius { value, .. } => format!("R {value:.2} m"),
        AnnotationShape::Note { .. } => String::new(),
    }
}

/// ✏️ The line segments of an annotation and where its text stands.
fn strokes(shape: &AnnotationShape) -> (Vec<([f64; 3], [f64; 3])>, [f64; 3]) {
    let middle = |a: [f64; 3], b: [f64; 3]| std::array::from_fn(|axis| (a[axis] + b[axis]) * 0.5);
    match *shape {
        AnnotationShape::Dimension { from, to, offset, witness, .. } => (vec![(sum(from, offset), sum(to, offset)), (from, sum(from, offset)), (witness, sum(to, offset))], middle(sum(from, offset), sum(to, offset))),
        AnnotationShape::Radius { center, rim, offset, .. } => (vec![(sum(center, offset), sum(rim, offset))], middle(sum(center, offset), sum(rim, offset))),
        AnnotationShape::Angle { vertex, direction_a, direction_b, .. } => (vec![(vertex, sum(vertex, direction_a)), (vertex, sum(vertex, direction_b))], sum(vertex, std::array::from_fn(|axis| (direction_a[axis] + direction_b[axis]) * 0.25))),
        AnnotationShape::Note { at } => (Vec::new(), at),
    }
}

/// 🖊️ Appends one drawing layer per shown annotation to `drawing`; answers how many could not be drawn.
pub fn append_annotations(drawing: &mut SemioDrawingSnapshot, snapshot: &CadSnapshot, panes: &[(CadPaneId, CadComposedPane)]) -> usize {
    let mut unresolved = 0;
    let scenes: Vec<(CadPaneId, CommitScene)> = panes.iter().map(|(pane, composed)| (*pane, CommitScene::new(composed.objects.clone(), composed.geometry(*pane).cloned()))).collect();
    for annotation in &snapshot.annotations {
        let layer = snapshot.layers.iter().find(|layer| layer.id == annotation.layer);
        if layer.is_some_and(|layer| layer.hidden) {
            continue;
        }
        let shape = scenes.iter().find(|(pane, _)| pane.model_definition_id() == annotation.model_definition_id).and_then(|(_, scene)| annotation_shape(scene, annotation));
        let Some(shape) = shape else {
            unresolved += 1;
            continue;
        };
        let style = layer.and_then(|layer| {
            let hex = layer.color.as_deref()?.strip_prefix('#')?;
            let channel = |at: usize| hex.get(at..at + 2).and_then(|pair| u8::from_str_radix(pair, 16).ok()).map(|value| f32::from(value) / 255.0);
            let color = SemioRgba { r: channel(0)?, g: channel(2)?, b: channel(4)?, a: 1.0 };
            Some(DrawStyle { name: format!("cad-layer-{}", layer.id), fill: None, stroke: Some(color), stroke_width: None, opacity: None, paint: None })
        });
        let named = style.as_ref().map(|style| style.name.clone());
        if let Some(style) = style {
            if !drawing.styles.iter().any(|known| known.name == style.name) {
                drawing.styles.push(style);
            }
        }
        let (lines, at) = strokes(&shape);
        let mut children = Vec::new();
        if !lines.is_empty() {
            let segments = lines.into_iter().flat_map(|(from, to)| [PathSegment::MoveTo { to: flat(from) }, PathSegment::LineTo { to: flat(to) }]).collect();
            children.push(DrawNode::Path { segments, style: named.clone() });
        }
        children.push(DrawNode::Text { value: caption(annotation, &shape), at: flat(at), style: named, metadata: None });
        let name = layer.map_or_else(|| "annotations".to_string(), |layer| layer.name.clone());
        drawing.layers.push(DrawLayer { id: annotation.id.clone(), name, visible: true, root: DrawNode::Group { transform: SemioTransform::identity(), children } });
    }
    unresolved
}
