//! 🖌️ Style transfer: copy style, paste style and the eyedropper share one appearance record and one undo step.

use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_model::{layer_base, layer_id, snapshot::DrawingSnapshot, visit_selected_drawing_layers, DrawingLayerNode, FillStyle, StrokeStyle};
use semio_plugin::Fault;
use semio_s_artifact_draw_drawing_style::{replace_layer_fill::mutation::replace_layer_fill, replace_layer_stroke::mutation::replace_layer_stroke, set_layer_blend_mode::mutation::set_layer_blend_mode, set_layer_opacity::mutation::set_layer_opacity};

/// 🎨️ Copies fill and stroke as authored and applies opacity and blend mode when supplied.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
pub struct DrawingStyle {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<FillStyle>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub stroke: Option<StrokeStyle>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub opacity: Option<f64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub blend_mode: Option<String>,
}

impl DrawingStyle {
    /// 🖌️ Fill, stroke, opacity and blend mode, as copy style takes them.
    pub fn of(layer: &DrawingLayerNode) -> Self {
        let base = layer_base(layer);
        Self { opacity: Some(base.opacity), blend_mode: Some(base.blend_mode.to_string_owner()), ..Self::paint(layer) }
    }

    /// 💉️ Fill and stroke only, as the eyedropper takes them.
    pub fn paint(layer: &DrawingLayerNode) -> Self {
        let attributes = &layer_base(layer).attributes;
        Self { fill: attributes.fill.clone(), stroke: attributes.stroke.clone(), opacity: None, blend_mode: None }
    }
}

/// 🧾️ The mutations that give every unlocked selected layer the style; refuses when the whole selection is locked.
pub fn style_operations(document: &DrawingSnapshot, ids: &[String], style: &DrawingStyle) -> Result<Vec<DrawingMutation>, Fault> {
    let mut any_selected = false;
    let mut any_editable = false;
    let mut operations = Vec::new();
    visit_selected_drawing_layers(document, ids, |layer, locked| {
        any_selected = true;
        if locked { return; }
        any_editable = true;
        let id = layer_id(layer);
        let base = layer_base(layer);
        if base.attributes.fill != style.fill {
            operations.push(replace_layer_fill(id.clone(), style.fill.clone()));
        }
        if base.attributes.stroke != style.stroke {
            operations.push(replace_layer_stroke(id.clone(), style.stroke.clone()));
        }
        if let Some(opacity) = style.opacity.filter(|opacity| *opacity != base.opacity) {
            operations.push(set_layer_opacity(id.clone(), opacity));
        }
        if let Some(mode) = style.blend_mode.as_deref().filter(|mode| base.blend_mode.to_string_owner() != *mode) {
            operations.push(set_layer_blend_mode(id.clone(), mode.into()));
        }
    });
    if any_selected && !any_editable {
        return Err(Fault::from("drawing.layer.the-selected-layer-is-locked"));
    }
    Ok(operations)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
