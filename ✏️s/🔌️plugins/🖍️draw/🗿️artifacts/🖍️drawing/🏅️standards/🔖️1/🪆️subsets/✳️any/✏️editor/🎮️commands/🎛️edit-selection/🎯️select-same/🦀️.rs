//! 🎯️ "Select same": the shown, unlocked layers that look like a selected one in one respect.
use semio_s_artifact_draw_drawing_geometry::similarity::{similar, Criterion, Item, Paint, SIMILARITY_TOLERANCE};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::{layer_base, layer_kind_label, DrawingLayerNode, FillStyle};

/// 🎛️ The `editSelection` operations this module answers.
pub const OPERATIONS: [(&str, Criterion); 7] = [
    ("selectSameFill", Criterion::Fill),
    ("selectSameStroke", Criterion::Stroke),
    ("selectSameStrokeWidth", Criterion::StrokeWidth),
    ("selectSameOpacity", Criterion::Opacity),
    ("selectSameFont", Criterion::Font),
    ("selectSameType", Criterion::Kind),
    ("selectSameAppearance", Criterion::Appearance),
];

pub fn criterion(operation: &str) -> Option<Criterion> {
    OPERATIONS.iter().find(|(name, _)| *name == operation).map(|(_, criterion)| *criterion)
}

fn paint(fill: &FillStyle) -> Paint {
    match fill {
        FillStyle::Solid { color } => Paint::Solid(*color),
        FillStyle::LinearGradient { stops, .. } => Paint::Gradient { kind: "linearGradient", stops: stops.iter().map(|stop| (stop.offset, stop.color)).collect() },
        FillStyle::RadialGradient { stops, .. } => Paint::Gradient { kind: "radialGradient", stops: stops.iter().map(|stop| (stop.offset, stop.color)).collect() },
        FillStyle::ConicGradient { stops, .. } => Paint::Gradient { kind: "conicGradient", stops: stops.iter().map(|stop| (stop.offset, stop.color)).collect() },
        FillStyle::Pattern { asset, opacity, .. } => Paint::Pattern { key: asset.to_string_owner(), opacity: opacity.unwrap_or(1.0) },
    }
}

/// 🧾️ Every shown, unlocked layer that is not a group, in paint order.
fn items(document: &DrawingSnapshot) -> Vec<Item> {
    let mut stack = document.layers.iter().collect::<Vec<_>>();
    stack.reverse();
    let mut items = Vec::new();
    while let Some(layer) = stack.pop() {
        let base = layer_base(layer);
        if base.locked || !base.visible { continue; }
        if let DrawingLayerNode::Group(group) = layer {
            let mut children = group.children.iter().collect::<Vec<_>>();
            children.reverse();
            stack.extend(children);
            continue;
        }
        let fill = base.attributes.fill.as_ref().map(paint);
        let font = match layer {
            DrawingLayerNode::Text(text) => {
                let typography = text.typography.as_ref();
                Some(format!("{} {} {}", text.font_family.as_str(), typography.and_then(|typography| typography.weight).unwrap_or(400), typography.and_then(|typography| typography.italic).unwrap_or(false)))
            }
            _ => None,
        };
        items.push(Item { id: base.id.to_string_owner(), kind: layer_kind_label(layer), fill, stroke: base.attributes.stroke.as_ref().map(|stroke| (stroke.paint.as_ref().map(paint).unwrap_or(Paint::Solid(stroke.color)), stroke.width)), opacity: base.opacity, font });
    }
    items
}

/// 🎯️ The layers to select; empty when nothing selected has the property, so the selection then stays.
pub fn plan(document: &DrawingSnapshot, ids: &[String], criterion: Criterion) -> Vec<String> {
    similar(&items(document), ids, criterion, SIMILARITY_TOLERANCE)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
