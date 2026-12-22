use super::*;
use semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_document;

/// 🚚️ Replays the shared edit sequence: every image is encoded once while the history owns it, and the manifest names it by one digest.
#[test]
fn an_unchanged_image_is_encoded_once_across_an_edit_sequence() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../../🧰️framework/🔨️modules/🗺️surface/🎨️paint/🧪️tests/🧫️fixtures/🚚️asset-transport/🔣️.json")).unwrap();
    let images: BTreeMap<String, Arc<SemioImageSnapshot>> = fixture["images"].as_object().unwrap().iter().map(|(name, row)| {
        let (width, height) = (row["width"].as_u64().unwrap() as u32, row["height"].as_u64().unwrap() as u32);
        let pixel: Vec<u8> = row["rgba"].as_array().unwrap().iter().map(|channel| channel.as_u64().unwrap() as u8).collect();
        (name.clone(), Arc::new(semio_s_artifact_raster_raster_model::semio_image_from_rgba8(width, height, pixel.repeat((width * height) as usize))))
    }).collect();
    let mut history = Vec::new();
    let mut digests = BTreeMap::<String, String>::new();
    for step in fixture["steps"].as_array().unwrap() {
        let name = step["name"].as_str().unwrap();
        let mut document = empty_raster_document();
        for (asset_id, image) in step["assets"].as_object().unwrap() {
            let image = images[image.as_str().unwrap()].clone();
            let handle = semio_s_artifact_raster_raster_model::image_content_child_handle(asset_id, &image).with_local_owner(image);
            assert!(document.assets.insert(asset_id.clone(), handle).is_ok(), "{name}");
        }
        let encodes = scene_image_census().0;
        let manifest: serde_json::Value = serde_json::from_str(&assets_json_from_document(&document)).unwrap();
        history.push(document);
        assert_eq!(scene_image_census().0 - encodes, step["encodes"].as_u64().unwrap() as usize, "{name}");
        assert_eq!(manifest.as_object().unwrap().len(), step["assets"].as_object().unwrap().len(), "{name}");
        for (asset_id, image) in step["assets"].as_object().unwrap() {
            let entry = &manifest[asset_id];
            let digest = entry["digest"].as_str().unwrap();
            assert_eq!(digests.entry(image.as_str().unwrap().to_owned()).or_insert_with(|| digest.to_owned()), digest, "{name}");
            assert_eq!(entry["width"].as_u64().unwrap(), u64::from(images[image.as_str().unwrap()].width), "{name}");
            assert_eq!(entry["mime"], "image/png", "{name}");
            assert!(!entry["data"].as_str().unwrap().is_empty(), "{name}");
        }
    }
    for document in history {
        semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document);
    }
}

/// ♻️ An image no snapshot owns any more leaves the encoding memo.
#[test]
fn a_dropped_image_releases_its_encoding() {
    let mut document = empty_raster_document();
    let image = Arc::new(semio_s_artifact_raster_raster_model::semio_image_from_rgba8(1, 1, vec![1, 2, 3, 255]));
    let handle = semio_s_artifact_raster_raster_model::image_content_child_handle("only", &image).with_local_owner(image);
    assert!(document.assets.insert("only".to_owned(), handle).is_ok());
    assets_json_from_document(&document);
    assert_eq!(scene_image_census().1, 1);
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document);
    let empty = empty_raster_document();
    assert_eq!(assets_json_from_document(&empty), "{}");
    assert_eq!(scene_image_census().1, 0);
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(empty);
}
