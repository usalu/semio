//! 🧪️ Deleting a layer releases the images only it showed, and undo restores the layer and its images.
use super::*;
use crate::config::RasterConfig;
use protocol::{ColdMutation, Mutation};
use semio_framework_pixels::RasterImage;
use semio_plugin::{ArtifactView, ConfigView};
use semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot;
use semio_s_artifact_raster_raster_model::snapshot::{retire_raster_snapshot, RasterSnapshot};
use semio_s_artifact_raster_raster_mutations::RasterMutation;

fn document(fixture: &serde_json::Value) -> RasterSnapshot {
    let mut document = empty_raster_snapshot();
    document.layers = semio_framework_pack_json::from_json_str(&fixture["layers"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the layers decode");
    for key in fixture["images"].as_array().expect("images") {
        let key = key.as_str().expect("a key");
        let image = RasterImage { width: 1, height: 1, pixels: vec![255, 0, 0, 255] };
        let asset = semio_s_artifact_raster_raster_model::RasterImageAsset { mime: "image/png".into(), data: semio_framework_pixels::encode_png(&image).expect("a PNG") };
        document.assets.insert(key.to_string(), semio_s_artifact_raster_raster_io::mint_raster_asset_child(key, &asset)).expect("the asset is filed");
    }
    document
}

fn apply(document: &mut RasterSnapshot, mutation: &RasterMutation) {
    let (next, messages) = semio_os_kernel::apply_mutation(document, mutation).expect("the mutation applies");
    assert!(messages.is_empty());
    retire_raster_snapshot(std::mem::replace(document, next));
}

fn delete(document: &RasterSnapshot, layer_id: &str) -> Vec<RasterMutation> {
    let history = semio_plugin::HistoryView::empty();
    let view = ArtifactView::new(document, &history);
    let config = RasterConfig::default();
    let emit = handle(&DeleteLayer { layer_id: layer_id.into() }, &view, &ConfigView { snapshot: &config, window: None }).expect("the layer deletes");
    emit.artifact_mutations
}

#[test]
fn deleting_a_layer_releases_its_images_and_undo_restores_them() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("the fixture parses");
    for row in fixture["cases"].as_array().expect("cases") {
        let name = row["name"].as_str().expect("a name");
        let mut current = document(&fixture);
        for earlier in row["without"].as_array().into_iter().flatten() {
            for mutation in delete(&current, earlier.as_str().expect("a layer")) {
                apply(&mut current, &mutation);
                mutation.retire_cold();
            }
        }
        let before = current.clone();
        let mut inverses = Vec::new();
        for mutation in delete(&current, row["layerId"].as_str().expect("a layer")) {
            inverses.push(mutation.inverse(&current).expect("the mutation inverts"));
            apply(&mut current, &mutation);
            mutation.retire_cold();
        }
        let released = row["released"].as_array().expect("released").iter().map(|key| key.as_str().expect("a key")).collect::<Vec<_>>();
        for key in &released {
            assert!(!current.assets.contains_key(key), "{name}: {key} is released");
        }
        assert_eq!(current.assets.len(), before.assets.len() - released.len(), "{name}");
        for inverse in inverses.into_iter().rev().flatten() {
            apply(&mut current, &inverse);
            inverse.retire_cold();
        }
        assert_eq!(current, before, "{name}: undo");
        retire_raster_snapshot(current);
        retire_raster_snapshot(before);
    }
}
