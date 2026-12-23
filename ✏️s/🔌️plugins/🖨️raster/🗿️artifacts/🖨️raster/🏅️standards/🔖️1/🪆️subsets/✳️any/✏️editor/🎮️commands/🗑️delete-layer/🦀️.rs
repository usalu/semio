//! 🖼️ 🖼️ Raster play app commands command — `delete-layer`.

use crate::config::{RasterConfig, RasterConfigMutation};
use semio_s_artifact_raster_raster_mutations_layers::delete_layer as layer_delete;
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_mutations_pixels::remove_layer_asset::RemoveLayerAsset;
use semio_s_artifact_raster_raster_model::{find_layer, layer_node_id, RasterLayerNode};
use std::collections::BTreeSet;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "delete-layer")]
pub struct DeleteLayer {
    pub layer_id: String,
}

/// 🔎️ Collects the image keys the layers and masks of `layers` show, leaving out the subtree of `skipped`.
fn image_keys<'a>(layers: &'a [RasterLayerNode], skipped: Option<&str>, keys: &mut BTreeSet<&'a str>) {
    for layer in layers.iter().filter(|layer| Some(layer_node_id(layer)) != skipped) {
        let (image, mask, children) = match layer {
            RasterLayerNode::Pixel { image_key, mask, .. } => (image_key.as_deref(), mask.as_ref(), None),
            RasterLayerNode::Group { children, mask, .. } => (None, mask.as_ref(), Some(children)),
            RasterLayerNode::Adjustment { .. } => (None, None, None),
        };
        keys.extend(image.into_iter().chain(mask.and_then(|mask| mask.image_key.as_deref())));
        if let Some(children) = children {
            image_keys(children, skipped, keys);
        }
    }
}

/// 🧹️ Removes `layer_id` and then the images only its subtree showed, so they stop counting against the document.
fn removal(document: &RasterSnapshot, layer: &RasterLayerNode) -> Vec<RasterMutation> {
    let layer_id = layer_node_id(layer);
    let (mut shown, mut kept) = (BTreeSet::new(), BTreeSet::new());
    image_keys(std::slice::from_ref(layer), None, &mut shown);
    image_keys(&document.layers, Some(layer_id), &mut kept);
    let mut mutations = vec![RasterMutation::DeleteLayer(layer_delete::mutation::DeleteLayer { layer_id: layer_id.to_string() })];
    mutations.extend(shown.difference(&kept).filter(|key| document.assets.contains_key(key)).map(|key| RasterMutation::RemoveLayerAsset(RemoveLayerAsset { asset_id: (*key).to_string() })));
    mutations
}

/// 🕹️ Deletes the layer; framework topology validation prunes its selection after publication.
pub fn handle(payload: &DeleteLayer, doc: &ArtifactView<'_, RasterSnapshot>, _cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    let document = doc.snapshot;
    semio_s_artifact_raster_raster_model::require_layer_edit(&document.layers,&payload.layer_id,true).map_err(Fault::from)?;
    let Some(layer) = find_layer(&document.layers, &payload.layer_id) else {
        return Ok(Emit::default());
    };
    Ok(Emit { artifact_mutations: removal(document, layer), ..Default::default() })
}
