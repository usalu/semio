//! 🖼️ Artboard size and fit-to-drawing, each one undoable document step.
use semio_s_artifact_draw_drawing_editor_tool::DrawingSession;
use semio_s_artifact_draw_drawing_geometry::view::{drawing_artboard_fit, DRAWING_ARTBOARD_MAXIMUM};
use semio_s_artifact_draw_drawing_model::{affine::drawing_transform_to_matrix, layer_base, DrawingArtboard, DrawingLayerNode};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_mutations::{set_artboard, DrawingMutation};
use semio_s_artifact_draw_drawing_transform::drag_layers::mutation::drag_layers;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};

const ARTBOARD_WALK_CAPACITY: usize = 4_096;

/// 📐️ The document mutations that set one artboard edge; empty when nothing changes.
pub fn plan_size(document: &DrawingSnapshot, dimension: &str, value: f64) -> Result<Vec<DrawingMutation>, Fault> {
    plan_size_measured(document, dimension, value, &Default::default())
}

/// 📏️ [`plan_size`] deriving the other edge of an unauthored artboard from the exact text rectangles in `texts`.
pub fn plan_size_measured(document: &DrawingSnapshot, dimension: &str, value: f64, texts: &std::collections::BTreeMap<String, [f64; 4]>) -> Result<Vec<DrawingMutation>, Fault> {
    if !(1.0..=DRAWING_ARTBOARD_MAXIMUM).contains(&value) { return Err(Fault::from("drawing.artboard.size")); }
    let current = semio_s_artifact_draw_drawing_geometry::resolve_drawing_artboard_measured(document, texts).unwrap_or(DrawingArtboard { width: 1024.0, height: 1024.0 });
    let next = match dimension {
        "width" => DrawingArtboard { width: value, height: current.height },
        "height" => DrawingArtboard { width: current.width, height: value },
        _ => return Err(Fault::from("drawing.operation.unknown-artboard-dimension")),
    };
    Ok(if document.artboard.as_ref() == Some(&next) { Vec::new() } else { vec![set_artboard(Some(next))] })
}

/// 🖼️ The document mutations that move the visible artwork to the origin and size the artboard around it. Moving needs every layer unlocked.
pub fn plan_fit(document: &DrawingSnapshot) -> Result<Vec<DrawingMutation>, Fault> {
    plan_fit_measured(document, &Default::default())
}

/// 📏️ [`plan_fit`] bounding each text by its exact glyph rectangle from `texts`.
pub fn plan_fit_measured(document: &DrawingSnapshot, texts: &std::collections::BTreeMap<String, [f64; 4]>) -> Result<Vec<DrawingMutation>, Fault> {
    let mut boxes = Vec::new();
    let mut locked = false;
    let mut remaining = ARTBOARD_WALK_CAPACITY;
    let mut stack = document.layers.iter().map(|layer| (layer, [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], true)).collect::<Vec<_>>();
    while let Some((layer, parent, shown)) = stack.pop() {
        remaining = remaining.checked_sub(1).ok_or_else(|| Fault::from("drawing.artboard.exceeds-artboard-fitting-capacity"))?;
        let base = layer_base(layer);
        locked |= base.locked;
        let shown = shown && base.visible;
        if let DrawingLayerNode::Group(group) = layer {
            let matrix = semio_s_artifact_draw_drawing_geometry::multiply(parent, drawing_transform_to_matrix(&base.transform));
            stack.extend(group.children.iter().map(|child| (child, matrix, shown)));
        } else if shown {
            if let Some((x, y, width, height)) = semio_s_artifact_draw_drawing_geometry::drawing_layer_bounds_measured(layer, parent, texts) { boxes.push([x, y, x + width, y + height]); }
        }
    }
    let fit = drawing_artboard_fit(boxes).ok_or_else(|| Fault::from("drawing.artboard.nothing-visible"))?;
    let mut mutations = Vec::new();
    if fit.offset != [0.0, 0.0] {
        if locked { return Err(Fault::from("drawing.layer.all-locked-fit")); }
        let targets = document.layers.iter().map(|layer| layer_base(layer).id.clone()).collect::<Vec<_>>();
        mutations.push(drag_layers(targets.into(), fit.offset[0], fit.offset[1]));
    }
    let next = DrawingArtboard { width: fit.size[0], height: fit.size[1] };
    if document.artboard.as_ref() != Some(&next) { mutations.push(set_artboard(Some(next))); }
    Ok(mutations)
}

pub mod set_artboard_size {
    use super::*;
    #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "artboard-size")]
    pub struct SetArtboardSize { pub dimension: String, pub value: f64 }
    pub fn handle(payload: &SetArtboardSize, doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, _session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
        Ok(Emit::mutations(plan_size(doc.snapshot, &payload.dimension, payload.value)?))
    }
}

pub mod fit_artboard_to_drawing {
    use super::*;
    #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "fit-artboard-to-drawing")]
    pub struct FitArtboardToDrawing {}
    pub fn handle(_payload: &FitArtboardToDrawing, doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, _session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
        Ok(Emit::mutations(plan_fit(doc.snapshot)?))
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
