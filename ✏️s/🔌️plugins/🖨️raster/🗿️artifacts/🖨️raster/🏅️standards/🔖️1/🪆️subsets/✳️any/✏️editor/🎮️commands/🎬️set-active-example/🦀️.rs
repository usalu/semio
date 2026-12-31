//! 🎬️ 🖼️ Raster play app commands command — `set-active-example`.

use crate::config::{RasterConfig, RasterConfigMutation};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_examples::raster_example_document;
use semio_s_artifact_raster_raster_model::{RasterLayerNode, RasterOwnedMap};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "set-active-example")]
pub struct SetActiveExample {
    pub example_id: String,
}

/// 🧹️ Empties one owned map entry by entry and releases every page backing, so the map reaches
/// `Drop` in the only state its guard admits. `ArtifactChild`/`DslValue` entries carry no drop guard
/// of their own.
fn drain_owned_map<V>(map: &mut RasterOwnedMap<V>) {
    while map.take_last_entry().is_some() {}
    while let Some(page) = map.take_empty_page_backing() {
        page.release();
    }
}

/// 🎞️ Media a committed example declares but its `.dsl.semio` carrier cannot carry — the same split
/// `📸️remodel`'s `example_media_operations` uses for synthetic-orbit frame PNGs.
pub fn example_media(example_id: &str) -> Vec<(String, semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot)> {
    let decoded = |asset| semio_s_artifact_raster_raster_io::semio_image_snapshot_from_raster_asset(&asset).expect("curated image decodes");
    if example_id == semio_s_artifact_raster_raster_examples::art_raster_sunset::ID {
        return semio_s_artifact_raster_raster_examples::art_raster_sunset::image_assets().map(|(key, asset)| (key.to_owned(), decoded(asset))).collect();
    }
    if example_id != semio_s_artifact_raster_raster_examples::art_raster_demo::ID && example_id != semio_s_artifact_raster_raster_examples::art_raster_emblem_study::ID {
        return Vec::new();
    }
    vec![("semio-emblem".to_owned(), decoded(semio_s_artifact_raster_raster_examples::art_raster_demo::emblem_image_asset()))]
}

/// 🌱️ The registered example as a complete document, its declared media already planted in the asset pool.
pub fn example_document(example_id: &str) -> Option<RasterSnapshot> {
    let mut document = match example_id {
        "" => semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot(),
        id => raster_example_document(id)?.ok()?,
    };
    for (asset_id, image) in example_media(example_id) {
        let child = semio_s_artifact_raster_raster_model::image_content_child_handle(&asset_id, &image)
            .with_local_owner(std::sync::Arc::new(image));
        if let Some(reference) = document.assets.get_mut(&asset_id) {
            *reference = child;
        } else if document.assets.insert(asset_id, child).is_err() {
            dismantle(document);
            return None;
        }
    }
    Some(document)
}

/// 🔍️ Matches the full snapshot and requires the open document's materialized image owners.
fn matches_example(current: &RasterSnapshot, example: &RasterSnapshot) -> bool {
    current == example
        && example.assets.keys().all(|asset_id| {
            current.assets.get(asset_id).is_some_and(|asset| {
                asset.local_owner::<semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot>().is_some()
            })
        })
}

/// 🧹️ Dismantles a document that is not handed on: the asset pool is drained and the layer forest released before the drop.
pub fn dismantle(mut document: RasterSnapshot) {
    drain_owned_map(&mut document.assets);
    release_layer_forest(std::mem::take(&mut document.layers));
}

fn release_layer_forest(layers: Vec<RasterLayerNode>) {
    for layer in layers {
        match layer {
            RasterLayerNode::Adjustment { mut params, .. } => drain_owned_map(&mut params),
            RasterLayerNode::Group { children, .. } => release_layer_forest(children),
            RasterLayerNode::Pixel { .. } => {}
        }
    }
}

/// 🎬️ Loads one registered example as the open document through the load effect — no mutation rows, no history row. An
/// id this subset does not register is a no-op rather than a fault — the navbar switcher is free-text on the wire, and an
/// unknown id must not destroy the open document. The shell replays `setActiveExample` on every boot, so a document that
/// already matches the example snapshot and has its materialized images is left alone.
pub fn handle(payload: &SetActiveExample, doc: &ArtifactView<'_, RasterSnapshot>, _cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    for layer in &doc.snapshot.layers {semio_s_artifact_raster_raster_model::require_layer_edit(&doc.snapshot.layers,semio_s_artifact_raster_raster_model::layer_node_id(layer),true).map_err(Fault::from)?;}
    let Some(example) = example_document(&payload.example_id) else {
        if raster_example_document(&payload.example_id).is_some() {
            return Err(Fault::from("raster.example.unreadable"));
        }
        return Ok(Emit::default());
    };
    if matches_example(doc.snapshot, &example) {
        dismantle(example);
        return Ok(Emit::default());
    }
    if let Err(fault) = semio_s_artifact_raster_raster_import_ingress::image_storage::admit_document(&example) {
        dismantle(example);
        return Err(fault);
    }
    let effect = crate::raster_reset_document_effect(&example);
    dismantle(example);
    Ok(Emit { effects: vec![effect], ..Default::default() })
}
