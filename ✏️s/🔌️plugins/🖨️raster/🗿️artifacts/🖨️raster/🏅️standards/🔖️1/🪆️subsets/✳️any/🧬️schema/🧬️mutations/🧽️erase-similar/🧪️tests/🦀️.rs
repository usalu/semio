//! 🧽️ The magic eraser's mutation over the shared table: which pixels of a green layer with a red wall lose their alpha, and
//! that the inverse restores the document exactly.
use semio_s_artifact_raster_raster_model::snapshot::{retire_raster_snapshot, RasterSnapshot};
use semio_s_artifact_raster_raster_model::{find_layer, mint_raster_image_child, raster_image_content_id, semio_image_from_rgba8, RasterLayerMask, RasterLayerNode, SemioImageSnapshot, RASTER_DOCUMENT_SCHEMA};
use semio_s_artifact_raster_raster_mutations::{inverse_raster_mutation, text::apply_raster_mutation, RasterMutation};
use semio_s_artifact_raster_raster_mutations_pixels::erase_similar::EraseSimilar;
use semio_s_artifact_raster_raster_mutations_pixels::fill_region::{fill_region, RasterSeed};
use semio_s_artifact_raster_raster_mutations_pixels::paint_stroke::{paint_stroke, RasterBrush, RasterStrokePoint};

const WALL: [u8; 4] = [200, 20, 20, 255];
const FIELD: [u8; 4] = [20, 200, 20, 255];

fn document(width: u32, height: u32, wall: &[u64]) -> RasterSnapshot {
    let identity = r#"{"x":0.0,"y":0.0,"a":1.0,"b":0.0,"c":0.0,"d":1.0}"#;
    let mut document: RasterSnapshot = semio_framework_pack_json::from_json_str(&format!(
        r#"{{"schema":"{RASTER_DOCUMENT_SCHEMA}","id":"erase","title":"Erase","canvas":{{"x":0.0,"y":0.0,"width":{width},"height":{height}}},"layers":[{{"kind":"pixel","id":"paint","name":"Paint","visible":true,"opacity":1.0,"blendMode":"normal","transform":{identity},"width":{width},"height":{height},"imageKey":"wall"}}]}}"#
    ), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the erase base decodes");
    let pixels = (0..width * height).flat_map(|index| if wall.contains(&u64::from(index % width)) { WALL } else { FIELD }).collect();
    let image = semio_image_from_rgba8(width, height, pixels).expect("an image");
    assert!(document.assets.insert("wall".into(), mint_raster_image_child("wall", &image)).is_ok());
    document
}

fn alphas(document: &RasterSnapshot) -> Vec<u8> {
    let Some(RasterLayerNode::Pixel { image_key: Some(key), .. }) = find_layer(&document.layers, "paint") else { panic!("the painted layer") };
    let image = document.assets.get(key).and_then(|child| child.local_owner::<SemioImageSnapshot>()).expect("the image");
    image.frames[0].rgba8.chunks_exact(4).map(|pixel| pixel[3]).collect()
}

#[test]
fn the_magic_eraser_erases_the_listed_pixels_and_its_inverse_restores_them() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("fixture json");
    let number = |value: &serde_json::Value| value.as_u64().expect("number") as u32;
    let (width, height) = (number(&fixture["width"]), number(&fixture["height"]));
    let wall: Vec<u64> = fixture["wallColumns"].as_array().unwrap().iter().map(|column| column.as_u64().unwrap()).collect();
    for case in fixture["cases"].as_array().unwrap() {
        let before = document(width, height, &wall);
        let selection = case["selection"].as_array().map(|runs| crate::selection_fixture(&runs.iter().map(|run| (number(&run[0]), number(&run[1]), number(&run[2]))).collect::<Vec<_>>()));
        let erase = RasterMutation::EraseSimilar(EraseSimilar { layer_id: "paint".into(), target: "pixels".into(), seed: RasterSeed { x: number(&case["seed"][0]), y: number(&case["seed"][1]) }, tolerance: number(&case["tolerance"]), contiguous: case["contiguous"].as_bool().unwrap(), selection });
        let after = apply_raster_mutation(&before, &erase).expect("the eraser applies");
        let expected: Vec<u8> = (0..width * height).map(|index| {
            let erased = match case["erasedColumns"].as_array() {
                Some(columns) => columns.iter().any(|column| number(column) == index % width),
                None => case["erasedPixels"].as_array().unwrap().iter().any(|pixel| number(pixel) == index),
            };
            if erased { 0 } else { 255 }
        }).collect();
        assert_eq!(alphas(&after), expected, "{}", case["name"]);
        let mut restored = after.clone();
        for undo in inverse_raster_mutation(&before, &erase).expect("an inverse") {
            let next = apply_raster_mutation(&restored, &undo).expect("every undo step applies");
            retire_raster_snapshot(std::mem::replace(&mut restored, next));
            crate::retire_fixture(undo);
        }
        assert_eq!(restored, before, "{}", case["name"]);
        for document in [before, after, restored] {
            retire_raster_snapshot(document);
        }
        crate::retire_fixture(erase);
    }
}

/// 🎭️ A mask filed under its content whose pixels carry colour: every repaint leaves white plus coverage, so its undo must
/// bring the whole image back.
#[test]
fn paint_fill_and_erase_on_a_coloured_mask_restore_its_exact_bytes() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/coloured-mask.json")).expect("fixture json");
    let number = |value: &serde_json::Value| value.as_u64().expect("number") as u32;
    let (width, height) = (number(&fixture["width"]), number(&fixture["height"]));
    let stored: Vec<u8> = fixture["mask"].as_array().unwrap().iter().map(|byte| number(byte) as u8).collect();
    let bytes = |document: &RasterSnapshot| {
        let Some(RasterLayerNode::Pixel { mask: Some(mask), .. }) = find_layer(&document.layers, "paint") else { panic!("the masked layer") };
        document.assets.get(mask.image_key.as_deref().expect("a mask image")).and_then(|child| child.local_owner::<SemioImageSnapshot>()).expect("the mask image").frames[0].rgba8.clone()
    };
    for edit in fixture["edits"].as_array().unwrap() {
        let mut before = document(width, height, &[]);
        let image = semio_image_from_rgba8(width, height, stored.clone()).expect("an image");
        let key = raster_image_content_id("image", &image);
        assert!(before.assets.insert(key.clone(), mint_raster_image_child(&key, &image)).is_ok());
        let RasterLayerNode::Pixel { mask, .. } = &mut before.layers[0] else { panic!("the pixel layer") };
        *mask = Some(RasterLayerMask { enabled: true, linked: true, invert: false, width: Some(width), height: Some(height), image_key: Some(key), transform: Default::default() });
        let color = || edit["color"].as_array().unwrap().iter().map(|channel| channel.as_f64().unwrap()).collect::<Vec<_>>();
        let seed = || RasterSeed { x: number(&edit["seed"][0]), y: number(&edit["seed"][1]) };
        let mutation = match edit["name"].as_str().unwrap() {
            "paint" => paint_stroke("paint", "mask", "brush", RasterBrush { size: 1.0, hardness: 1.0, opacity: 1.0, color: color() }, vec![RasterStrokePoint { x: edit["x"].as_f64().unwrap(), y: edit["y"].as_f64().unwrap() }]),
            "fill" => fill_region("paint", "mask", seed(), 0, <[f64; 4]>::try_from(color()).expect("four channels")),
            _ => RasterMutation::EraseSimilar(EraseSimilar { layer_id: "paint".into(), target: "mask".into(), seed: seed(), tolerance: 0, contiguous: true, selection: None }),
        };
        let after = apply_raster_mutation(&before, &mutation).expect("the repaint applies");
        assert_ne!(bytes(&after), stored, "{}", edit["name"]);
        let mut restored = after.clone();
        for undo in inverse_raster_mutation(&before, &mutation).expect("an inverse") {
            let next = apply_raster_mutation(&restored, &undo).expect("every undo step applies");
            retire_raster_snapshot(std::mem::replace(&mut restored, next));
            crate::retire_fixture(undo);
        }
        assert_eq!(bytes(&restored), stored, "{}", edit["name"]);
        assert_eq!(restored, before, "{}", edit["name"]);
        for document in [before, after, restored] {
            retire_raster_snapshot(document);
        }
        crate::retire_fixture(mutation);
    }
}
