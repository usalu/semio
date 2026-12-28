//! ➕️ What one PDF import adds as the drawing's operations: the only place that names them. A list operation for many layers, or pictures held by reference, changes these two functions.
use semio_s_artifact_draw_drawing_model::{DrawingImageAsset,DrawingLayerNode};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_structure::create_layer::mutation::CreateLayer;
use semio_s_artifact_draw_drawing_structure::import_image_asset::mutation::ImportImageAsset;

/// 🖼️ Adds the named pictures.
pub fn add_pictures(pictures:Vec<(String,DrawingImageAsset)>)->impl Iterator<Item=DrawingMutation>{
 pictures.into_iter().map(|(asset_id,asset)|DrawingMutation::ImportImageAsset(ImportImageAsset{asset_id:asset_id.into(),asset}))
}
/// 🧱️ Creates the layers in order: parent, position and node.
pub fn add_layers(layers:Vec<(Option<String>,Option<usize>,DrawingLayerNode)>)->impl Iterator<Item=DrawingMutation>{
 layers.into_iter().map(|(parent,index,layer)|DrawingMutation::CreateLayer(CreateLayer{parent_id:parent.map(Into::into),index,layer:Box::new(layer)}))
}
