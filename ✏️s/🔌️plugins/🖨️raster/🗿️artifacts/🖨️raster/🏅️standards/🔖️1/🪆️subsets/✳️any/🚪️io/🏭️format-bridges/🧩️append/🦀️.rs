//! 🧩️ An opened document becomes mutations on the current one: its pixels as asset content, its layers on top, as one undoable edit.
use semio_s_artifact_raster_raster_model::snapshot::{retire_raster_snapshot, RasterSnapshot};
use semio_s_artifact_raster_raster_model::{layer_node_id, validate_raster_guides, RasterImagePayload, RasterLayerNode, SemioImageSnapshot};
use semio_s_artifact_raster_raster_mutations::{retire_raster_mutation, RasterMutation};
use std::collections::{BTreeMap, BTreeSet};

/// 🆔️ `id` itself while it is free, else the first free `id-2`, `id-3`, …; the answer is taken.
fn claim(taken: &mut BTreeSet<String>, id: &str) -> String {
    let mut candidate = id.to_owned();
    let mut suffix = 1_u32;
    while !taken.insert(candidate.clone()) {
        suffix += 1;
        candidate = format!("{id}-{suffix}");
    }
    candidate
}

fn layer_ids(layers: &[RasterLayerNode], ids: &mut BTreeSet<String>) {
    for layer in layers {
        ids.insert(layer_node_id(layer).to_owned());
        if let RasterLayerNode::Group { children, .. } = layer {
            layer_ids(children, ids);
        }
    }
}

fn rename(layer: &mut RasterLayerNode, taken: &mut BTreeSet<String>, assets: &BTreeMap<String, String>) {
    let repoint = |key: &mut Option<String>| {
        if let Some(renamed) = key.as_ref().and_then(|key| assets.get(key)) {
            *key = Some(renamed.clone());
        }
    };
    match layer {
        RasterLayerNode::Pixel { id, image_key, mask, .. } => {
            *id = claim(taken, id);
            repoint(image_key);
            if let Some(mask) = mask {
                repoint(&mut mask.image_key);
            }
        }
        RasterLayerNode::Group { id, mask, children, .. } => {
            *id = claim(taken, id);
            if let Some(mask) = mask {
                repoint(&mut mask.image_key);
            }
            for child in children {
                rename(child, taken, assets);
            }
        }
        RasterLayerNode::Adjustment { id, .. } => *id = claim(taken, id),
    }
}

fn payload(document: &RasterSnapshot, key: &str) -> Result<RasterImagePayload, String> {
    let owner = document.assets.get(key).and_then(|child| child.local_owner::<SemioImageSnapshot>()).ok_or_else(|| format!("asset {key} has no materialized pixels"))?;
    let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_depth: 1, ..Default::default() };
    RasterImagePayload::from_shared(owner, grant).result.map(|(payload, _)| payload).map_err(|(error, _)| format!("asset {key}: {error:?}"))
}

/// 📥️ The rows that add `imported` to `current`: every asset, then every root layer on top under ids `current` does not use.
/// An empty `current` also takes the canvas; guides are joined. The caller owns the rows and `imported` is consumed.
pub fn raster_document_append_mutations(current: &RasterSnapshot, mut imported: RasterSnapshot) -> Result<Vec<RasterMutation>, String> {
    let mut rows = Vec::new();
    let mut taken_assets: BTreeSet<String> = current.assets.keys().cloned().collect();
    let mut renamed = BTreeMap::new();
    for key in imported.assets.keys().cloned().collect::<Vec<_>>() {
        let asset = match payload(&imported, &key) {
            Ok(asset) => asset,
            Err(error) => {
                rows.into_iter().for_each(retire_raster_mutation);
                retire_raster_snapshot(imported);
                return Err(error);
            }
        };
        let asset_id = claim(&mut taken_assets, &key);
        renamed.insert(key, asset_id.clone());
        rows.push(RasterMutation::AddLayerAsset(semio_s_artifact_raster_raster_mutations_pixels::add_layer_asset::AddLayerAsset { asset_id, asset }));
    }
    let mut taken = BTreeSet::new();
    layer_ids(&current.layers, &mut taken);
    for (offset, mut layer) in std::mem::take(&mut imported.layers).into_iter().enumerate() {
        rename(&mut layer, &mut taken, &renamed);
        rows.push(RasterMutation::CreateLayer(semio_s_artifact_raster_raster_mutations_layers::create_layer::CreateLayer { parent_id: None, index: current.layers.len() + offset, layer: Box::new(layer) }));
    }
    if current.layers.is_empty() && imported.canvas != current.canvas {
        rows.push(RasterMutation::ChangeCanvas(semio_s_artifact_raster_raster_mutations_layer_props::change_canvas::ChangeCanvas { expected: current.canvas, canvas: imported.canvas }));
    }
    let mut guides = current.guides.clone();
    for guide in &imported.guides {
        if !guides.contains(guide) {
            guides.push(guide.clone());
        }
    }
    if guides != current.guides && validate_raster_guides(&guides).is_ok() {
        rows.push(RasterMutation::ChangeGuides(semio_s_artifact_raster_raster_mutations_layer_props::change_guides::ChangeGuides { expected: current.guides.clone(), guides }));
    }
    retire_raster_snapshot(imported);
    Ok(rows)
}
