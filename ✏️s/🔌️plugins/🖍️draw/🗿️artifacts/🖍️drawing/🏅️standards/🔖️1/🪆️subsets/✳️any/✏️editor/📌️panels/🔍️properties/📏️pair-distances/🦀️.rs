//! 📏️ The one source of measured boxes and sentences: the bounds behind the transform panel's X, Y, width and height,
//! read by the panel row, the canvas outline and the hover lines alike. Twin of `🟦️.ts`.

use crate::terminology::{layer_display_name, DrawingPlayLabels};
use semio_s_artifact_draw_drawing_geometry::measure_labels::{measure_lines, measure_sentence, MeasureWords};
use semio_s_artifact_draw_drawing_geometry::transform_panel::{panel_options, unit_factor};
use semio_s_artifact_draw_drawing_model::affine::drawing_transform_to_matrix;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::{layer_base, DrawingLayerNode};
use std::collections::BTreeMap;

const IDENTITY: [f64; 6] = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
const LAYERS: usize = 4_096;
const NAME: usize = 64;

/// 🗣️ The localized templates of the measure sentence.
pub fn measure_words(labels: &DrawingPlayLabels) -> MeasureWords<'_> {
    MeasureWords {
        distance: labels.measure_distance.as_str(),
        none: labels.measure_none.as_str(),
        sides: [labels.measure_left.as_str(), labels.measure_right.as_str(), labels.measure_top.as_str(), labels.measure_bottom.as_str(), labels.measure_horizontal.as_str(), labels.measure_vertical.as_str()],
    }
}

/// 🌳️ A layer found by id: its place among the ids, its parent's world matrix and whether it shows through its groups.
type Found<'a> = (usize, &'a DrawingLayerNode, [f64; 6], bool);

/// 🔎️ The outermost of the layers `ids`, in the order of `ids`; `None` beyond the traversal capacity.
fn outermost<'a>(document: &'a DrawingSnapshot, ids: &[String]) -> Option<Vec<Found<'a>>> {
    let mut stack = vec![(document.layers.iter(), IDENTITY, true, false)];
    let mut found = Vec::new();
    let mut remaining = LAYERS;
    while let Some((layers, parent, visible, inside)) = stack.last_mut() {
        let Some(layer) = layers.next() else {
            stack.pop();
            continue;
        };
        remaining = remaining.checked_sub(1)?;
        let base = layer_base(layer);
        let (parent, visible, inside) = (*parent, *visible && base.visible, *inside);
        let chosen = ids.iter().position(|id| base.id.eq_str(id));
        if let Some(order) = chosen.filter(|_| !inside) {
            found.push((order, layer, parent, visible));
        }
        if let DrawingLayerNode::Group(group) = layer {
            let matrix = semio_s_artifact_draw_drawing_geometry::multiply(parent, drawing_transform_to_matrix(&base.transform));
            stack.push((group.children.iter(), matrix, visible, inside || chosen.is_some()));
        }
    }
    found.sort_by_key(|entry| entry.0);
    Some(found)
}

/// 📦️ `[left, top, right, bottom]` of a found layer as the transform panel reads it: a text by its glyph rectangle in
/// `texts`, by the estimate while it is missing there; `None` for a hidden layer.
fn boxed(&(_, layer, parent, visible): &Found<'_>, texts: &BTreeMap<String, [f64; 4]>) -> Option<[f64; 4]> {
    let (x, y, width, height) = semio_s_artifact_draw_drawing_geometry::drawing_layer_bounds_measured(layer, parent, texts).filter(|_| visible)?;
    Some([x, y, x + width, y + height])
}

/// 📏️ The two boxes of one measure and the layer it names. Without `hovered`: the two outermost layers of `selected`, when
/// there are exactly two. With it: everything selected as one box, then the hovered layer. Locked layers count, a hidden
/// one gives nothing.
pub fn measured<'a>(document: &'a DrawingSnapshot, selected: &[String], hovered: Option<&str>, texts: &BTreeMap<String, [f64; 4]>) -> Option<(&'a DrawingLayerNode, [[f64; 4]; 2])> {
    let chosen = outermost(document, selected)?;
    let Some(hovered) = hovered else {
        let [first, second] = chosen.as_slice() else { return None };
        return Some((second.1, [boxed(first, texts)?, boxed(second, texts)?]));
    };
    if selected.iter().any(|id| id == hovered) {
        return None;
    }
    let boxes = chosen.iter().map(|entry| boxed(entry, texts)).collect::<Option<Vec<_>>>()?;
    let own = boxes.into_iter().reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])])?;
    let target = outermost(document, &[hovered.to_string()])?;
    let target = target.first()?;
    Some((target.1, [own, boxed(target, texts)?]))
}

/// ♿️ The sentence of one measure, lengths in the panel's unit.
pub fn sentence(layer: &DrawingLayerNode, [own, other]: [[f64; 4]; 2], settings: &[String], labels: &DrawingPlayLabels) -> String {
    let chosen = panel_options(settings.iter().map(String::as_str));
    let lines = measure_lines(own, other, IDENTITY, unit_factor(chosen.unit).unwrap_or(1.0), chosen.unit);
    let name: String = layer_display_name(layer, labels).chars().take(NAME).collect();
    measure_sentence(&lines, &name, &measure_words(labels))
}

/// ♿️ The sentence from the first of two selected layers to the second.
pub fn pair_sentence(document: &DrawingSnapshot, ids: &[String], settings: &[String], texts: &BTreeMap<String, [f64; 4]>, labels: &DrawingPlayLabels) -> Option<String> {
    measured(document, ids, None, texts).map(|(layer, boxes)| sentence(layer, boxes, settings, labels))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
