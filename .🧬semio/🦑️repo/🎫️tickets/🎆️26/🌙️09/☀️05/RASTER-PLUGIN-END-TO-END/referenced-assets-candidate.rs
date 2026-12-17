use semio_s_artifact_raster_raster_model::RasterLayerNode;

pub fn asset_is_referenced(layers: &[RasterLayerNode], asset: &str) -> bool {
    let mut forests: [&[RasterLayerNode]; 33] = [&[]; 33];
    let mut indexes = [0usize; 33];
    let mut depth = 0usize;
    forests[0] = layers;
    loop {
        if indexes[depth] == forests[depth].len() {
            if depth == 0 { return false; }
            depth -= 1;
            continue;
        }
        let node = &forests[depth][indexes[depth]];
        indexes[depth] += 1;
        match node {
            RasterLayerNode::Pixel { image_key, mask, .. } => {
                if image_key.as_deref() == Some(asset) || mask.as_ref().and_then(|v| v.image_key.as_deref()) == Some(asset) { return true; }
            }
            RasterLayerNode::Group { mask, children, .. } => {
                if mask.as_ref().and_then(|v| v.image_key.as_deref()) == Some(asset) { return true; }
                if !children.is_empty() {
                    if depth == 32 { return true; }
                    depth += 1;
                    forests[depth] = children;
                    indexes[depth] = 0;
                }
            }
            RasterLayerNode::Adjustment { .. } => {}
        }
    }
}
