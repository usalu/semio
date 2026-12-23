//! 🎨️ The appearance new artwork starts with.

/// 🎨️ Paint new artwork without replacing an explicitly supplied appearance.
pub fn initialize_appearance(layer: &mut semio_s_artifact_draw_drawing_model::DrawingLayerNode) {
    use semio_s_artifact_draw_drawing_model::{DrawingLayerNode, FillStyle, StrokeStyle};
    let filled=matches!(layer,DrawingLayerNode::Shape(shape) if shape.shape_kind!="line") || matches!(layer,DrawingLayerNode::Boolean(_) | DrawingLayerNode::Trace(_));
    let outlined=matches!(layer,DrawingLayerNode::Shape(_) | DrawingLayerNode::Path(_));
    let text=matches!(layer,DrawingLayerNode::Text(_));
    let attributes=&mut semio_s_artifact_draw_drawing_model::layer_base_mut(layer).attributes;
    if attributes.fill.is_some() || attributes.stroke.is_some() { return; }
    if filled { attributes.fill=Some(FillStyle::Solid { color:[0.2,0.7,0.65,1.0] }); }
    else if text { attributes.fill=Some(FillStyle::Solid { color:[0.0,0.0,0.0,1.0] }); }
    if outlined { attributes.stroke=Some(StrokeStyle::solid([0.1,0.15,0.2,1.0],2.0,semio_s_artifact_draw_drawing_model::stroke::StrokeCap::Round,semio_s_artifact_draw_drawing_model::stroke::StrokeJoin::Round)); }
}
