//! 🎭️ Making and releasing clipping masks: a group clips its children to the geometry of its lowest child.
use semio_s_artifact_draw_drawing_model::compositing::{DrawingCompositing, DrawingMask, DrawingMaskMode};
use semio_s_artifact_draw_drawing_model::{layer_base, DrawingLayerNode};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_style::replace_layer_compositing::mutation::replace_layer_compositing;
use semio_plugin::Fault;

/// 🧩️ Selections that become one clipping group on their own, without a new group around them.
pub fn clips_itself(selected:&[&DrawingLayerNode])->bool{matches!(selected,[DrawingLayerNode::Group(_)])}

/// 🎭️ Sets a clip mask on `group`, keeping its other effects and a named mask source.
pub fn clip(group:&semio_framework_value::paged::PagedUtf8<{usize::MAX}>,current:Option<&DrawingCompositing>)->DrawingMutation{
    let mut compositing=current.cloned().unwrap_or_default();
    let source=compositing.mask.take().and_then(|mask|mask.source);
    compositing.mask=Some(DrawingMask{mode:DrawingMaskMode::Clip,source});
    replace_layer_compositing(group.clone(),Some(compositing))
}

/// 🔓️ Removes the mask of every selected group that carries one.
pub fn release(selected:&[&DrawingLayerNode])->Result<Vec<DrawingMutation>,Fault>{
    let mutations=selected.iter().filter_map(|layer|{
        let base=layer_base(layer);
        let mut compositing=base.attributes.compositing.clone()?;
        compositing.mask.take()?;
        Some(replace_layer_compositing(base.id.clone(),compositing.canonical()))
    }).collect::<Vec<_>>();
    if mutations.is_empty(){return Err(Fault::from("drawing.mask.select-a-group-with-a-mask"));}
    Ok(mutations)
}
