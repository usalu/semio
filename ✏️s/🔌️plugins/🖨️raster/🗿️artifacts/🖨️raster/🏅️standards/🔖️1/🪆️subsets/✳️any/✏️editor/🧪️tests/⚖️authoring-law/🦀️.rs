//! ⚖️ Real-store authoring: a raster document edit authors, applies, undoes and redoes through the raster editor's own catalog and the runtime's canonical operation wire.
#![cfg(test)]
use semio_os_kernel::OpBinary;
use semio_plugin::{authoring_law::{author_through_document_store, StoreAuthoringPhase}, EditorApp};
use semio_framework_value::ToValue;
use semio_s_artifact_raster_raster_editor::RasterPlayApp;
use semio_s_artifact_raster_raster_model::{RasterLayerNode, RasterTransform};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_mutations_layers::create_layer::CreateLayer;
use semio_s_artifact_raster_raster_mutations_layers::delete_layer::DeleteLayer;

fn assert_canonical_mutation(row: &[u8], mutation: &RasterMutation) {
    assert_eq!(row, mutation.encode_op().expect("canonical Raster operation bytes"));
    let decoded = RasterMutation::decode_op(row).expect("the authored row decodes through the declared Raster operation codec");
    let document = |value: &RasterMutation| serde_json::to_value(value.to_value()).expect("independent serde_json document");
    assert_eq!(document(&decoded), document(mutation));
}

/// 🖨️ Creating a layer publishes one forward row equal to the independent serde_json document, and its inverse deletes the layer again.
#[semio_framework_async_macros::async_test]
async fn a_raster_document_edit_authors_applies_undoes_and_redoes_through_its_real_store() {
    let layer = RasterLayerNode::Pixel { id: "layer-1".into(), name: "Background".into(), visible: true, locked: false, clipping: false, alpha_locked: false, opacity: 1.0, blend_mode: Default::default(), transform: RasterTransform::default(), mask: None, width: Some(4), height: Some(4), image_key: None, content: None, style: None };
    let mutation = RasterMutation::CreateLayer(CreateLayer { parent_id: None, index: 0, layer: Box::new(layer) });
    let (mut applied, mut undone, mut redone) = (Vec::new(), None, Vec::new());
    let law = author_through_document_store::<EditorApp<RasterPlayApp>>(mutation.clone(), |phase, document| match phase {
        StoreAuthoringPhase::Applied => applied = document.layers.clone(),
        StoreAuthoringPhase::Undone => undone = Some(document.layers.len()),
        StoreAuthoringPhase::Redone => redone = document.layers.clone(),
    })
    .await;
    assert_eq!(applied.len(), 1);
    assert_eq!(undone, Some(0), "undo deletes the created layer");
    assert_eq!(redone, applied, "redo restores the created layer");
    assert_eq!(law.forward_rows.len(), 1);
    assert_canonical_mutation(&law.forward_rows[0], &mutation);
    assert_eq!(law.inverse_rows.len(), 1, "creating one layer is undone by exactly one row");
    assert_canonical_mutation(&law.inverse_rows[0], &RasterMutation::DeleteLayer(DeleteLayer { layer_id: "layer-1".into() }));
}
