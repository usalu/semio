//! 🖼️ Sparse image facet delta with finite positive dimensions.
pub fn diff(payload:&super::mutation::UpdateImage,base:&semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot)->protocol::MutationOutcome<semio_s_artifact_draw_drawing_diff::DrawingDiff> {
    let image=match semio_s_artifact_draw_drawing_model::find_drawing_layer(base,&payload.layer_id) {
        Some(semio_s_artifact_draw_drawing_model::DrawingLayerNode::Image(image))=>image,
        Some(_)=>return protocol::MutationOutcome::error("mutation.target-mismatch","The target layer is not an image",[payload.layer_id.to_string_owner()]),
        None=>return protocol::MutationOutcome::error("mutation.target-missing","The target image layer does not exist",[payload.layer_id.to_string_owner()]),
    };
    if ![payload.width,payload.height].iter().all(|value|value.is_finite()&&*value>0.0)||payload.crop.is_some_and(|crop|!crop.valid()) {return protocol::MutationOutcome::fatal("mutation.invariant","Image dimensions and crop must be finite and positive",[payload.layer_id.to_string_owner()]);}
    let patch=semio_s_artifact_draw_drawing_diff::DrawingLayerPatch {
        image_key:(image.image_key!=payload.image_key).then(||payload.image_key.to_string_owner()),
        image_width:(image.width!=payload.width).then_some(payload.width),
        image_height:(image.height!=payload.height).then_some(payload.height),
        image_crop:(image.crop!=payload.crop).then_some(semio_s_artifact_draw_drawing_diff::DrawingImageCropPatch{value:payload.crop}),
        ..Default::default()
    };
    if patch.is_empty(){return protocol::MutationOutcome::empty();}
    protocol::MutationOutcome::new(semio_s_artifact_draw_drawing_diff::layer_base_patch(&payload.layer_id,patch))
}
