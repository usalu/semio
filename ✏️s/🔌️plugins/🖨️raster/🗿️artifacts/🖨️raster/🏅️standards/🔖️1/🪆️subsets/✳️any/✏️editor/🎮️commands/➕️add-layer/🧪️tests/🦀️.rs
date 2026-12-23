//! 🧪️ A pixel layer from either creating command has the canvas size, and undo removes it.
use super::*;
use protocol::{ColdMutation, Mutation};
use semio_plugin::{ArtifactView, ConfigView};
use semio_s_artifact_raster_raster_editor_session::config::RasterConfig;
use semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot;
use semio_s_artifact_raster_raster_model::snapshot::{retire_raster_snapshot, RasterSnapshot};
use semio_s_artifact_raster_raster_model::RasterLayerNode;
use semio_s_artifact_raster_raster_mutations::RasterMutation;

fn apply(document: &mut RasterSnapshot, mutation: &RasterMutation) {
    let (next, messages) = semio_os_kernel::apply_mutation(document, mutation).expect("the mutation applies");
    assert!(messages.is_empty());
    retire_raster_snapshot(std::mem::replace(document, next));
}

fn created(document: &RasterSnapshot, command: &str, kind: &str) -> Vec<RasterMutation> {
    let history = semio_plugin::HistoryView::empty();
    let view = ArtifactView::new(document, &history);
    let config = RasterConfig::default();
    let config = ConfigView { snapshot: &config, window: None };
    let emit = match command {
        "addLayer" => add_layer::handle(&add_layer::AddLayer { kind: kind.into() }, &view, &config),
        _ => drop_layer_kind::handle(&drop_layer_kind::DropLayerKind { kind: kind.into() }, &view, &config),
    };
    emit.expect("the layer is created").artifact_mutations
}

#[test]
fn a_new_pixel_layer_has_the_canvas_size_and_undo_removes_it() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("the fixture parses");
    let canvas = &fixture["canvas"];
    let side = |value: &serde_json::Value| value.as_u64().expect("a side") as u32;
    for command in ["addLayer", "dropLayerKind"] {
        for row in fixture["cases"].as_array().expect("cases") {
            let kind = row["kind"].as_str().expect("a kind");
            let mut current = empty_raster_snapshot();
            current.canvas.x = canvas["x"].as_f64().expect("x");
            current.canvas.y = canvas["y"].as_f64().expect("y");
            current.canvas.width = side(&canvas["width"]);
            current.canvas.height = side(&canvas["height"]);
            let before = current.clone();
            let mut inverses = Vec::new();
            for mutation in created(&current, command, kind) {
                inverses.push(mutation.inverse(&current).expect("the mutation inverts"));
                apply(&mut current, &mutation);
                mutation.retire_cold();
            }
            assert_eq!(current.layers.len(), 1, "{command} {kind}");
            let size = match &current.layers[0] {
                RasterLayerNode::Pixel { width, height, .. } => Some((*width, *height)),
                _ => None,
            };
            let expected = row["expected"].as_object().map(|size| (Some(side(&size["width"])), Some(side(&size["height"]))));
            assert_eq!(size, expected, "{command} {kind}");
            for inverse in inverses.into_iter().rev().flatten() {
                apply(&mut current, &inverse);
                inverse.retire_cold();
            }
            assert_eq!(current, before, "{command} {kind}: undo");
            retire_raster_snapshot(current);
            retire_raster_snapshot(before);
        }
    }
}
