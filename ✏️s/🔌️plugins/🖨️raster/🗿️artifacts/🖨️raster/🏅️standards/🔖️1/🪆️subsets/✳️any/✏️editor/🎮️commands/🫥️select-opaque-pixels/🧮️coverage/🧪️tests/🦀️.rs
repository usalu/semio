//! 🧪️ The language-neutral coverage cases, read by this test and by the TypeScript test.
use super::*;
use semio_s_artifact_raster_raster_model::{mint_raster_image_child, semio_image_from_rgba8};
use serde_json::{json, Value};

const IDENTITY: CompositeAffine = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

fn bytes(value: &Value) -> Vec<u8> {
    value.as_array().map(|values| values.iter().map(|value| value.as_u64().unwrap() as u8).collect()).unwrap_or_default()
}

fn coverage(row: &Value, chunk: usize) -> Vec<u8> {
    let size = [row["width"].as_u64().unwrap() as u32, row["height"].as_u64().unwrap() as u32];
    let (pixels, grey) = (bytes(&row["pixels"]), bytes(&row["maskPixels"]));
    let mask = &row["mask"];
    let invert = mask["invert"].as_bool().unwrap_or(false);
    let (source, placed) = if row["target"] == "mask" {
        (OpaqueSource::Mask { pixels: &grey, invert }, None)
    } else {
        let placed = mask.is_object().then(|| {
            let own = [mask["width"].as_u64().unwrap() as u32, mask["height"].as_u64().unwrap() as u32];
            let scale = mask["scale"].as_f64().unwrap();
            let transform = [scale, 0.0, 0.0, scale, mask["x"].as_f64().unwrap(), mask["y"].as_f64().unwrap()];
            OpaqueMask { pixels: &grey, width: own[0], height: own[1], from_layer: mask_placement(IDENTITY, true, transform, size, size, own, own).unwrap(), invert }
        });
        (OpaqueSource::Alpha(&pixels), placed)
    };
    let count = (size[0] * size[1]) as usize;
    let mut matched = Vec::new();
    while !advance_opaque(&source, placed.as_ref(), size[0], count, &mut matched, chunk, &mut || true).unwrap().done {}
    matched
}

#[test]
fn coverage_is_the_same_in_every_chunk_size_and_matches_the_reference() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let whole = coverage(row, usize::MAX);
        assert_eq!(coverage(row, 3), whole, "{}", row["name"]);
        assert_eq!(whole, bytes(&row["expected"]), "{}", row["name"]);
    }
}

fn document(row: &Value) -> RasterSnapshot {
    let [width, height] = ["width", "height"].map(|name| row[name].as_u64().unwrap() as u32);
    let masking = row["target"] == "mask";
    let mask = &row["mask"];
    let own = |name: &str, fallback: u32| mask[name].as_u64().map_or(fallback, |value| value as u32);
    let (mask_width, mask_height) = (own("width", width), own("height", height));
    let scale = mask["scale"].as_f64().unwrap_or(1.0);
    let identity = json!({"x":0.0,"y":0.0,"a":1.0,"b":0.0,"c":0.0,"d":1.0});
    let covered = (mask.is_object() || masking).then(|| {
        let transform = json!({"x":mask["x"].as_f64().unwrap_or(0.0),"y":mask["y"].as_f64().unwrap_or(0.0),"a":scale,"b":0.0,"c":0.0,"d":scale});
        json!({"enabled":true,"linked":true,"invert":mask["invert"].as_bool().unwrap_or(false),"width":mask_width,"height":mask_height,"imageKey":"mask","transform":transform})
    });
    let layer = json!({"kind":"pixel","id":"layer","name":"layer","transform":identity,"mask":covered,"width":width,"height":height,"imageKey":"layer"});
    let text = json!({"schema":"s.raster.raster","id":"opaque","title":"Opaque","canvas":{"x":0.0,"y":0.0,"width":64,"height":64},"layers":[layer]}).to_string();
    let mut document: RasterSnapshot = semio_framework_pack_json::from_json_str(&text, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let pixels = if masking { vec![0; (width * height * 4) as usize] } else { bytes(&row["pixels"]) };
    for (key, width, height, rgba) in [("layer", width, height, pixels), ("mask", mask_width, mask_height, bytes(&row["maskPixels"]))] {
        if !rgba.is_empty() { document.assets.insert(key.to_string(), mint_raster_image_child(key, &semio_image_from_rgba8(width, height, rgba))).unwrap(); }
    }
    document
}

#[test]
fn a_document_layer_yields_the_same_coverage() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let document = document(row);
        let [width, height] = ["width", "height"].map(|name| row[name].as_u64().unwrap() as u32);
        let mut matched = Vec::new();
        while !advance_layer(&document, "layer", row["target"].as_str().unwrap(), width, height, &mut matched, 3, &mut || true).unwrap().done {}
        assert_eq!(matched, bytes(&row["expected"]), "{}", row["name"]);
    }
}

#[test]
fn a_stopped_turn_adds_nothing_and_a_wrong_source_is_refused() {
    let pixels = [0u8; 16];
    let mut matched = Vec::new();
    assert_eq!(advance_opaque(&OpaqueSource::Alpha(&pixels), None, 2, 4, &mut matched, 4, &mut || false).unwrap().completed, 0);
    assert!(advance_opaque(&OpaqueSource::Alpha(&pixels), None, 2, 5, &mut matched, 4, &mut || true).is_err());
}
