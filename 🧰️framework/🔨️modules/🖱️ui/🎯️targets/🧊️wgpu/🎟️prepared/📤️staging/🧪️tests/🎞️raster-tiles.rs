//! 📏️ Neutral padded tile geometry and source-custody laws.
use super::RasterTileLayout;

#[test]
fn raster_tiles_preserve_neighbour_samples_and_exact_uvs() {
    fn number(row: &serde_json::Value, index: usize) -> u32 {
        u32::try_from(row[index].as_u64().unwrap()).unwrap()
    }
    let data: serde_json::Value = serde_json::from_str(include_str!("🔣️raster-tiles.json")).unwrap();
    for row in data["cases"].as_array().unwrap() {
        let layout = RasterTileLayout::new(number(&row["size"], 0), number(&row["size"], 1)).unwrap();
        assert_eq!(layout.count(), row["tiles"].as_u64().unwrap() as usize);
        assert!(layout.tile(layout.count()).is_none());
        let tile = layout.tile(row["index"].as_u64().unwrap() as usize).unwrap();
        assert_eq!([tile.left, tile.top, tile.width, tile.height], std::array::from_fn(|i| number(&row["rect"], i)));
        assert_eq!([tile.padded_left, tile.padded_top, tile.padded_width, tile.padded_height], std::array::from_fn(|i| number(&row["padded"], i)));
        assert_eq!(tile.uv(), std::array::from_fn(|i| row["uv"][i].as_f64().unwrap() as f32));
        assert!(tile.rgba_bytes() <= 1024 * 1024);
    }
    let row = &data["copy"];
    let layout = RasterTileLayout::new(number(&row["size"], 0), number(&row["size"], 1)).unwrap();
    let tile = layout.tile(row["index"].as_u64().unwrap() as usize).unwrap();
    let image: Vec<_> = (0..layout.width()).flat_map(|x| [x as u8, 0, 0, 255]).collect();
    let expected: Vec<_> = row["rgba"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    let mut unreserved = vec![42];
    assert!(!tile.fill_reserved(&image, &mut unreserved));
    assert_eq!(unreserved, [42]);
    let mut output = Vec::with_capacity(tile.rgba_bytes());
    assert!(!tile.fill_reserved(&image[..image.len() - 4], &mut output));
    assert!(tile.fill_reserved(&image, &mut output));
    assert_eq!(output, expected);
    assert!(RasterTileLayout::new(0, 1).is_none());
}

#[test]
fn raster_tile_presentation_uses_shared_visible_edges() {
    fn rect(value: &serde_json::Value) -> [f32; 4] {
        std::array::from_fn(|i| value[i].as_f64().unwrap() as f32)
    }

    let data: serde_json::Value = serde_json::from_str(include_str!("🔣️raster-tiles.json")).unwrap();
    let row = &data["projection"];
    let layout = RasterTileLayout::new(row["size"][0].as_u64().unwrap() as u32, row["size"][1].as_u64().unwrap() as u32).unwrap();
    let bounds = rect(&row["bounds"]);
    for piece in row["pieces"].as_array().unwrap() {
        let index = piece["index"].as_u64().unwrap() as usize;
        let (quad, uv) = layout.presentation(index, bounds).unwrap();
        assert_eq!(quad, rect(&piece["rect"]));
        assert_eq!(uv, layout.tile(index).unwrap().uv());
    }
    assert!(layout.presentation(layout.count(), bounds).is_none());
}

#[test]
fn raster_tile_batch_retries_the_exact_tile_until_the_sink_accepts_it() {
    use super::{RasterTileBatch, RasterTileUploadError};
    let data: serde_json::Value = serde_json::from_str(include_str!("🔣️raster-tiles.json")).unwrap();
    let row = &data["copy"];
    let width = row["size"][0].as_u64().unwrap() as u32;
    let height = row["size"][1].as_u64().unwrap() as u32;
    let image: Vec<_> = (0..width).flat_map(|x| [x as u8, 0, 0, 255]).collect();
    let mut batch = RasterTileBatch::new(width, height, image).ok().unwrap();
    let mut pending = None;
    let refused = batch.stage_next(|index, _, pixels| {
        assert_eq!(index, 0);
        pending = Some((pixels.as_ptr(), pixels.len()));
        Err::<(), _>("busy")
    });
    assert!(matches!(refused, Err(RasterTileUploadError::Sink("busy"))));
    assert_eq!(batch.completed(), 0);
    assert!(batch.stage_next(|index, _, pixels| {
        assert_eq!(index, 0);
        assert_eq!(pending, Some((pixels.as_ptr(), pixels.len())));
        drop(std::mem::take(pixels));
        Ok::<(), ()>(())
    }).ok().flatten().is_some());
    let last = batch.stage_next(|index, _, pixels| {
        assert_eq!(index, row["index"].as_u64().unwrap() as usize);
        Ok::<_, ()>(std::mem::take(pixels))
    }).ok().flatten().unwrap();
    let expected: Vec<_> = row["rgba"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    assert_eq!(last, expected);
    assert_eq!(batch.completed(), batch.count());
    assert!(batch.retry_last());
    assert_eq!(batch.completed() + 1, batch.count());
    let retry = batch.stage_next(|index, _, pixels| {
        assert_eq!(index, row["index"].as_u64().unwrap() as usize);
        Ok::<_, ()>(std::mem::take(pixels))
    }).ok().flatten().unwrap();
    assert_eq!(retry, expected);
    assert_eq!(batch.completed(), batch.count());
}
