use semio_os_store_text_io::text_format::parse_document_pack;
use semio_s_artifact_raster_raster_model::{RasterLayerNode, snapshot::{RasterSnapshot, retire_raster_snapshot}};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot;

const ASSET: &str = "image-in-asset-39743355846a4f0de4be77a1a3fb09c70000000000000001";

fn references(layers: &[RasterLayerNode], asset: &str) -> usize {
    layers.iter().map(|layer| match layer {
        RasterLayerNode::Pixel { image_key: Some(key), .. } => usize::from(key == asset),
        RasterLayerNode::Group { children, .. } => references(children, asset),
        _ => 0,
    }).sum()
}

pub async fn inspect_png_text_archive(pack: &[u8], spr: &[u8]) -> Result<(), String> {
    let parsed = parse_document_pack::<RasterSnapshot, RasterMutation>(pack, spr, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer)
        .await.map_err(|error| error.to_string())?;
    let snapshot = parsed.into_snapshot();
    let result = (|| {
        if references(&snapshot.layers, ASSET) != 1 { return Err("expected one pixel layer referencing the captured imported asset".into()); }
        let image = snapshot.assets.get(ASSET).and_then(|child| child.local_owner::<SemioImageSnapshot>())
            .ok_or("captured asset has no materialized Semio image")?;
        let actual: Vec<(&str, &str)> = image.metadata.iter().map(|row| (row.key.as_str(), row.value.as_str())).collect();
        if actual != [("Title", "café"), ("Comment", "hello"), ("Description", "雪")] { return Err(format!("metadata mismatch: {actual:?}")); }
        if (image.width, image.height, image.frames.len()) != (32, 32, 1) { return Err("unexpected decoded image dimensions or frame count".into()); }
        let mut pixels = Vec::with_capacity(32 * 32 * 4);
        for y in 0..32u8 { for x in 0..32u8 { pixels.extend_from_slice(&[2+6*x, 3+6*y, 20+3*x+4*y, 255]); } }
        if image.frames[0].rgba8 != pixels { return Err("image RGBA differs from independently generated source".into()); }
        Ok(())
    })();
    retire_raster_snapshot(snapshot);
    result
}
