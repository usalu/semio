//! 🧪️ Laws of the geometry commands over one document: what a whole image resize and a moved selection leave behind, and
//! that undoing each command's mutations restores the document.

use crate::change_canvas_size::{self, ChangeCanvasSize};
use crate::crop_canvas::{self, CropCanvas};
use crate::transform_canvas::{self, TransformCanvas};
use crate::nudge_layer::{move_layer, NudgeLayer};
use crate::resize_image::{ImageResize, ResizeImage};
use crate::transform_layer::{self, TransformLayer};
use crate::transform_selection::{SelectionEdit, SelectionTransform, TransformSelection};
use crate::{RasterConfig, RasterMutation, RasterSnapshot};
use protocol::{ColdMutation, Mutation};
use semio_plugin::artifact_app_laws::OriginalWorkFixture;
use semio_s_artifact_raster_raster_editor_session::selection::RasterPixelSelection;
use semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot;
use semio_s_artifact_raster_raster_model::{find_layer, mint_raster_image_child, semio_image_from_rgba8, RasterCanvas, RasterGuide, RasterLayerNode, RasterSelectionSpan, RasterSelectionSpans, SemioImageSnapshot};
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("the fixture parses")
}

fn decoded<T: semio_framework_value::FromValue>(value: &Value) -> T {
    semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the row decodes")
}

fn pixels() -> Vec<u8> {
    (0..4u8).flat_map(|y| (0..4u8).flat_map(move |x| [x * 60, y * 60, (x + y) * 30, 255])).collect()
}

fn document() -> RasterSnapshot {
    let mut document: RasterSnapshot = decoded(&fixture()["document"]);
    let image = semio_image_from_rgba8(4, 4, pixels());
    assert!(document.assets.insert("source".into(), mint_raster_image_child("source", &image)).is_ok());
    document
}

fn applied(state: &RasterSnapshot, mutation: &RasterMutation) -> RasterSnapshot {
    let (diff, _) = mutation.diff(state).into_parts();
    let next = protocol::apply_diff_cold(&diff, state).expect("the diff applies");
    protocol::MutationDiff::retire_cold(diff);
    next
}

/// 🧹️ Returns packed selection pages through their granted retirement.
fn retire<T: semio_framework_value::retirement::RetireOwned>(value: T) {
    let mut caller = OriginalWorkFixture::new();
    caller.retire_owned(value, OriginalWorkFixture::stock());
    caller.finish();
}

/// ↩️ Applies `mutations`, hands the result to `check`, undoes them in reverse and asserts the document is restored.
fn round_trip(name: &str, mutations: Vec<RasterMutation>, check: impl FnOnce(&RasterSnapshot)) {
    assert!(!mutations.is_empty(), "{name} edits the document");
    let original = document();
    let mut state = original.clone();
    let mut undo = Vec::new();
    for mutation in &mutations {
        undo.push(mutation.inverse(&state).expect("an inverse"));
        let next = applied(&state, mutation);
        assert!(next != state, "{name}: every mutation changes the document");
        retire_raster_snapshot(std::mem::replace(&mut state, next));
    }
    check(&state);
    for inverse in undo.into_iter().rev() {
        for mutation in inverse {
            let next = applied(&state, &mutation);
            retire_raster_snapshot(std::mem::replace(&mut state, next));
            mutation.retire_cold();
        }
    }
    assert_eq!(state, original, "{name}: undo restores the document");
    retire_raster_snapshot(state);
    retire_raster_snapshot(original);
    mutations.into_iter().for_each(|mutation| mutation.retire_cold());
}

fn session() -> RasterConfig {
    let row = &fixture()["selection"];
    let number = |value: &Value| value.as_u64().expect("a number") as u32;
    let spans: Vec<RasterSelectionSpan> = row["spans"].as_array().expect("spans").iter().map(|span| RasterSelectionSpan { start: number(&span["start"]), length: number(&span["length"]), coverage: number(&span["coverage"]) }).collect();
    let text = |key: &str| row[key].as_str().expect("a string").to_string();
    let selection = RasterPixelSelection { layer_id: text("layerId"), target: text("target"), width: number(&row["width"]), height: number(&row["height"]), spans: RasterSelectionSpans::from_rows(spans.into_iter()).expect("the rows pack") };
    RasterConfig { pixel_selection: Some(selection), paint_target: "pixels".into(), ..RasterConfig::default() }
}

fn selection_edit(mut job: SelectionTransform, document: &RasterSnapshot) -> SelectionEdit {
    let config = session();
    for _ in 0..1_000 {
        if let Some(edit) = job.step(document, &config).expect("a step") {
            retire(config);
            return edit;
        }
    }
    panic!("the selection transform never finishes");
}

fn resize_mutations(document: &RasterSnapshot) -> Vec<RasterMutation> {
    let payload: ResizeImage = decoded(&fixture()["commands"]["resizeImage"]);
    let mut job = ImageResize::from_command(&payload, document).expect("the resize starts").expect("the size changes");
    for _ in 0..1_000 {
        if let Some(mutations) = job.step(document).expect("a step") {
            return mutations;
        }
    }
    panic!("the resize never finishes");
}

fn pixel_layer<'a>(state: &'a RasterSnapshot, id: &str) -> (u32, u32, f64, f64, Option<&'a str>) {
    match find_layer(&state.layers, id) {
        Some(RasterLayerNode::Pixel { width, height, transform, image_key, .. }) => (width.expect("a width"), height.expect("a height"), transform.x, transform.y, image_key.as_deref()),
        _ => panic!("{id} is a pixel layer"),
    }
}

#[test]
fn an_image_resize_scales_pixels_placements_guides_and_canvas_and_undoes() {
    let fixture = fixture();
    let expected = &fixture["resized"];
    let before = document();
    let mutations = resize_mutations(&before);
    retire_raster_snapshot(before);
    round_trip("resizeImage", mutations, |state| {
        assert_eq!(state.canvas, decoded::<RasterCanvas>(&expected["canvas"]));
        assert_eq!(state.guides, expected["guides"].as_array().expect("guides").iter().map(decoded::<RasterGuide>).collect::<Vec<_>>());
        let number = |layer: &str, key: &str| expected[layer][key].as_f64().expect("a number");
        let (width, height, x, y, key) = pixel_layer(state, "paint");
        assert_eq!((f64::from(width), f64::from(height), x, y), (number("paint", "width"), number("paint", "height"), number("paint", "x"), number("paint", "y")));
        let (width, height, ..) = pixel_layer(state, "blank");
        assert_eq!((f64::from(width), f64::from(height)), (number("blank", "width"), number("blank", "height")));
        let Some(RasterLayerNode::Group { transform, .. }) = find_layer(&state.layers, "set") else { panic!("a group") };
        assert_eq!((transform.x, transform.y), (number("set", "x"), number("set", "y")));
        assert_eq!(state.assets.len(), 1, "the replaced image is released");
        let image = state.assets.get(key.expect("an image")).and_then(|asset| asset.local_owner::<SemioImageSnapshot>()).expect("materialized pixels");
        let source = pixels();
        let doubled: Vec<u8> = (0..8usize).flat_map(|y| (0..8usize).map(move |x| (y / 2) * 4 + x / 2)).flat_map(|at| source[at * 4..at * 4 + 4].to_vec()).collect();
        assert_eq!((image.width, image.height, image.frames[0].rgba8.as_slice()), (8, 8, doubled.as_slice()));
    });
}

#[test]
fn a_selection_transform_moves_the_selection_with_the_pixels_and_undoes() {
    let fixture = fixture();
    let before = document();
    let payload: TransformSelection = decoded(&fixture["commands"]["transformSelection"]);
    let edit = selection_edit(SelectionTransform::from_command(&payload).expect("valid controls").expect("it moves"), &before);
    retire_raster_snapshot(before);
    let moved = edit.selection.expect("still selected");
    let expected = &fixture["selectionMoved"];
    assert_eq!((u64::from(moved.width), u64::from(moved.height)), (expected["width"].as_u64().expect("a width"), expected["height"].as_u64().expect("a height")));
    let spans: Vec<(u32, u32, u32)> = moved.spans.iter().map(|span| (span.start, span.length, span.coverage)).collect();
    let wanted: Vec<(u32, u32, u32)> = expected["spans"].as_array().expect("spans").iter().map(|span| (span["start"].as_u64().expect("a start") as u32, span["length"].as_u64().expect("a length") as u32, span["coverage"].as_u64().expect("a coverage") as u32)).collect();
    assert_eq!(spans, wanted);
    round_trip("transformSelection", edit.mutations, |state| {
        let (width, height, .., key) = pixel_layer(state, "paint");
        assert_eq!((width, height), (moved.width, moved.height));
        assert!(moved.validate_current(state, key).is_ok(), "the moved selection fits the edited image");
    });
    retire(moved);
}

#[test]
fn every_other_geometry_command_undoes() {
    let commands = &fixture()["commands"];
    let before = document();
    let layer: TransformLayer = decoded(&commands["transformLayer"]);
    let turned = transform_layer::change(&layer, &before).expect("valid").expect("it moves");
    let nudge: NudgeLayer = decoded(&commands["nudgeLayer"]);
    let nudged = move_layer(&nudge, "paint", &before).expect("valid").expect("it moves");
    let filter = crate::controls::filter("bilinear").expect("a filter");
    let pixel_nudge = selection_edit(SelectionTransform::new("paint".into(), "pixels".into(), [1.0, 0.0, 0.0, 1.0, nudge.dx, nudge.dy], filter), &before);
    let size: ChangeCanvasSize = decoded(&commands["changeCanvasSize"]);
    let sized = change_canvas_size::change(&size, before.canvas).expect("valid").expect("it changes");
    let crop: CropCanvas = decoded(&commands["cropCanvas"]);
    let cropped = crop_canvas::change(&crop, before.canvas).expect("valid").expect("it changes");
    let quarter = transform_canvas::mutations(&TransformCanvas { operation: "rotateClockwise".into() }, &before).expect("every layer is editable");
    retire_raster_snapshot(before);
    round_trip("transformCanvas", quarter, |_| {});
    round_trip("transformLayer", vec![RasterMutation::ChangeLayerTransform(turned)], |_| {});
    round_trip("nudgeLayer", vec![RasterMutation::ChangeLayerTransform(nudged)], |_| {});
    let (nudge_mutations, nudged_selection) = pixel_nudge.into_parts();
    retire(nudged_selection);
    round_trip("nudgeLayer pixels", nudge_mutations, |_| {});
    round_trip("changeCanvasSize", vec![RasterMutation::ChangeCanvas(sized)], |_| {});
    round_trip("cropCanvas", vec![RasterMutation::ChangeCanvas(cropped)], |_| {});
}

#[path = "../../✂️crop-canvas/🧪️tests/🦀️.rs"]
mod crop_rows;

#[path = "../../👣️nudge-layer/🧪️tests/🦀️.rs"]
mod nudge_rows;
