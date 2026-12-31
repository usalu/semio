//! 🔀️ The importer/exporter mesh of raster: every declared kind round-trips, and an independent third-party library reads every export and writes every import.
use crate::export::serializers::artifacts as out;
use crate::import::deserializers::artifacts as inn;
use crate::*;
use semio_s_artifact_raster_raster_model::snapshot::{retire_raster_snapshot, RasterSnapshot};
use semio_s_artifact_stdio_semio_image::schema::snapshot::{SemioColorspace, SemioImageFrame, SemioImageSnapshot, STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA};
use std::io::Cursor;

struct Case {
    width: u32,
    height: u32,
    opaque: Vec<u8>,
    translucent: Vec<u8>,
    solid: Vec<u8>,
    tolerance: u8,
}

fn case() -> Case {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🔀️mesh.json")).unwrap();
    let bytes = |name: &str| fixture[name].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect::<Vec<u8>>();
    Case { width: fixture["width"].as_u64().unwrap() as u32, height: fixture["height"].as_u64().unwrap() as u32, opaque: bytes("opaque"), translucent: bytes("translucent"), solid: bytes("jpegSolid"), tolerance: fixture["jpegTolerance"].as_u64().unwrap() as u8 }
}

fn document(width: u32, height: u32, rgba8: Vec<u8>) -> RasterSnapshot {
    let image = SemioImageSnapshot { schema: STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA.into(), width, height, colorspace: SemioColorspace::Rgba, bit_depth: 8, frames: vec![SemioImageFrame { delay_ms: 0, rgba8 }], icc: None, metadata: Vec::new() };
    raster_document_from_semio_image(image, "mesh", "Mesh").unwrap()
}

fn pixels(document: RasterSnapshot) -> (u32, u32, Vec<u8>) {
    let composite = raster_composite_image(&document);
    retire_raster_snapshot(document);
    let composite = composite.unwrap();
    (composite.width, composite.height, composite.frames[0].rgba8.clone())
}

fn oracle_reads(bytes: &[u8], format: image::ImageFormat) -> (u32, u32, Vec<u8>) {
    let decoded = image::load_from_memory_with_format(bytes, format).expect("the image crate reads our export").to_rgba8();
    (decoded.width(), decoded.height(), decoded.into_raw())
}

fn oracle_writes(case: &Case, rgba8: &[u8], format: image::ImageFormat) -> Vec<u8> {
    let buffer = image::RgbaImage::from_raw(case.width, case.height, rgba8.to_vec()).unwrap();
    let dynamic = image::DynamicImage::ImageRgba8(buffer);
    let dynamic = if matches!(format, image::ImageFormat::Jpeg | image::ImageFormat::Bmp) { image::DynamicImage::ImageRgb8(dynamic.to_rgb8()) } else { dynamic };
    let mut bytes = Cursor::new(Vec::new());
    dynamic.write_to(&mut bytes, format).unwrap();
    bytes.into_inner()
}

type Export = fn(&RasterSnapshot) -> Result<Vec<u8>, String>;
type Import = fn(&[u8]) -> Result<RasterSnapshot, String>;

fn lossless(case: &Case, rgba8: &[u8], format: image::ImageFormat, export: Export, import: Import) {
    let source = document(case.width, case.height, rgba8.to_vec());
    let bytes = export(&source);
    retire_raster_snapshot(source);
    let bytes = bytes.unwrap();
    let expected = (case.width, case.height, rgba8.to_vec());
    assert_eq!(oracle_reads(&bytes, format), expected, "{format:?} export");
    assert_eq!(pixels(import(&bytes).unwrap()), expected, "{format:?} round trip");
    assert_eq!(pixels(import(&oracle_writes(case, rgba8, format)).unwrap()), expected, "{format:?} import of a third-party file");
}

#[semio_framework_async_macros::async_test]
async fn png_cells_agree_with_the_image_crate() {
    let case = case();
    lossless(&case, &case.translucent, image::ImageFormat::Png, out::png::v1_2::any::serialize_bytes, inn::png::v1_2::any::deserialize_bytes);
}

#[semio_framework_async_macros::async_test]
async fn tiff_cells_agree_with_the_image_crate() {
    let case = case();
    lossless(&case, &case.translucent, image::ImageFormat::Tiff, out::tiff::v6_0::any::serialize_bytes, inn::tiff::v6_0::any::deserialize_bytes);
}

#[semio_framework_async_macros::async_test]
async fn bmp_cells_agree_with_the_image_crate() {
    let case = case();
    lossless(&case, &case.opaque, image::ImageFormat::Bmp, out::bmp::v_v3::any::serialize_bytes, inn::bmp::v_v3::any::deserialize_bytes);
}

#[semio_framework_async_macros::async_test]
async fn gif_cells_agree_with_the_image_crate() {
    let case = case();
    lossless(&case, &case.opaque, image::ImageFormat::Gif, out::gif::v87a::any::serialize_bytes, inn::gif::v87a::any::deserialize_bytes);
}

#[semio_framework_async_macros::async_test]
async fn jpg_cells_agree_with_the_image_crate_within_the_tolerance() {
    let case = case();
    let solid = case.solid.repeat((case.width * case.height) as usize);
    let near = |actual: (u32, u32, Vec<u8>), label: &str| {
        assert_eq!((actual.0, actual.1), (case.width, case.height), "{label}");
        assert!(actual.2.iter().zip(&solid).all(|(a, b)| a.abs_diff(*b) <= case.tolerance), "{label}: {:?}", actual.2);
    };
    let source = document(case.width, case.height, solid.clone());
    let bytes = out::jpg::v_jfif_1_01::any::serialize_bytes(&source);
    retire_raster_snapshot(source);
    let bytes = bytes.unwrap();
    near(oracle_reads(&bytes, image::ImageFormat::Jpeg), "jpg export");
    near(pixels(inn::jpg::v_jfif_1_01::any::deserialize_bytes(&bytes).unwrap()), "jpg round trip");
    near(pixels(inn::jpg::v_jfif_1_01::any::deserialize_bytes(&oracle_writes(&case, &solid, image::ImageFormat::Jpeg)).unwrap()), "jpg import of a third-party file");
}

#[semio_framework_async_macros::async_test]
async fn json_cells_keep_the_pixels_and_serde_json_reads_them() {
    let case = case();
    let source = document(case.width, case.height, case.translucent.clone());
    let bytes = out::json::v_rfc8259::any::serialize_bytes(&source);
    retire_raster_snapshot(source);
    let bytes = bytes.unwrap();
    let value: serde_json::Value = serde_json::from_slice(&bytes).expect("serde_json reads our export");
    let (id, content) = value["assetContents"].as_object().unwrap().iter().next().unwrap();
    assert!(value["assets"].get(id).is_some());
    let asset = semio_s_artifact_raster_raster_model::RasterImageAsset { mime: content["mime"].as_str().unwrap().into(), data: semio_framework_io_base64::base64_standard_decode(content["data"].as_str().unwrap().as_bytes()).unwrap() };
    let image = semio_image_snapshot_from_raster_asset(&asset).expect("the embedded image pack decodes");
    assert_eq!((image.width, image.height, image.frames[0].rgba8.as_slice()), (case.width, case.height, case.translucent.as_slice()));
    let expected = (case.width, case.height, case.translucent.clone());
    assert_eq!(pixels(inn::json::v_rfc8259::any::deserialize_bytes(&bytes).unwrap()), expected, "json round trip");
    let rewritten = serde_json::to_vec(&value).unwrap();
    assert_eq!(pixels(inn::json::v_rfc8259::any::deserialize_bytes(&rewritten).unwrap()), expected, "json import of a third-party file");
}

#[semio_framework_async_macros::async_test]
async fn svg_export_renders_to_the_composite_in_resvg() {
    let case = case();
    let source = document(case.width, case.height, case.opaque.clone());
    ensure_stdio_drawing_registered();
    let bytes = out::svg::v1_1::any::serialize_bytes(&source);
    retire_raster_snapshot(source);
    let tree = resvg::usvg::Tree::from_data(&bytes.unwrap(), &resvg::usvg::Options::default()).expect("usvg reads our export");
    let mut pixmap = resvg::tiny_skia::Pixmap::new(case.width, case.height).unwrap();
    resvg::render(&tree, resvg::tiny_skia::Transform::identity(), &mut pixmap.as_mut());
    assert_eq!(pixmap.data(), case.opaque);
}

#[semio_framework_async_macros::async_test]
async fn pdf_export_holds_the_composite_and_its_transparency_for_lopdf() {
    let case = case();
    let source = document(case.width, case.height, case.translucent.clone());
    let bytes = out::pdf::v1_7::any::serialize_bytes(&source);
    retire_raster_snapshot(source);
    let pdf = lopdf::Document::load_mem(&bytes.unwrap()).expect("lopdf reads our export");
    assert_eq!(pdf.get_pages().len(), 1);
    let samples = |stream: &lopdf::Stream| stream.decompressed_content().unwrap_or_else(|_| stream.content.clone());
    let image = pdf.objects.values().filter_map(|object| object.as_stream().ok()).find(|stream| stream.dict.has(b"SMask")).expect("an image with a soft mask");
    assert_eq!((image.dict.get(b"Width").unwrap().as_i64().unwrap(), image.dict.get(b"Height").unwrap().as_i64().unwrap()), (i64::from(case.width), i64::from(case.height)));
    let mask = pdf.get_object(image.dict.get(b"SMask").unwrap().as_reference().unwrap()).unwrap().as_stream().unwrap();
    assert_eq!(samples(image), case.translucent.chunks_exact(4).flat_map(|p| p[..3].to_vec()).collect::<Vec<_>>());
    assert_eq!(samples(mask), case.translucent.iter().skip(3).step_by(4).copied().collect::<Vec<_>>());
}

#[semio_framework_async_macros::async_test]
async fn every_loss_of_a_target_format_is_reported() {
    let case = case();
    let mut source = document(case.width, case.height, case.translucent.clone());
    let codes = |kind: &str| raster_export_losses(kind, &source, true).iter().map(|diagnostic| diagnostic.code.0.to_string()).collect::<Vec<_>>();
    assert_eq!(codes("stdio.json"), Vec::<String>::new());
    assert_eq!(codes("stdio.png"), Vec::<String>::new());
    assert_eq!(codes("stdio.jpg"), ["raster.export.alpha-dropped", "raster.export.lossy"]);
    assert_eq!(codes("stdio.bmp"), ["raster.export.alpha-dropped"]);
    let mut second_layer = source.layers[0].clone();
    if let semio_s_artifact_raster_raster_model::RasterLayerNode::Pixel { id, .. } = &mut second_layer { *id = "foreign-test-layer".into(); }
    source.layers.push(second_layer);
    assert!(raster_export_losses("stdio.psd", &source, true).is_empty());
    assert_eq!(raster_export_losses("stdio.png", &source, true)[0].code.0, "raster.export.layers-flattened");
    retire_raster_snapshot(source);
}

#[semio_framework_async_macros::async_test]
async fn an_opened_document_becomes_rows_that_keep_its_pixels_under_free_ids() {
    use semio_s_artifact_raster_raster_mutations::{retire_raster_mutation, RasterMutation};
    let case = case();
    let current = document(case.width, case.height, case.opaque.clone());
    let source = document(case.width, case.height, case.translucent.clone());
    let bytes = out::json::v_rfc8259::any::serialize_bytes(&source);
    retire_raster_snapshot(source);
    let imported = inn::json::v_rfc8259::any::deserialize_bytes(&bytes.unwrap()).unwrap();
    let rows = raster_document_append_mutations(&current, imported).unwrap();
    let mut opened = semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();
    opened.canvas = current.canvas;
    for row in &rows {
        match row {
            RasterMutation::AddLayerAsset(added) => {
                assert!(current.assets.get(&added.asset_id).is_none(), "asset id is free");
                let image = added.asset.image().clone();
                let child = semio_s_artifact_raster_raster_model::image_content_child_handle(&added.asset_id, &image).with_local_owner(std::sync::Arc::new(image));
                assert!(opened.assets.insert(added.asset_id.clone(), child).is_ok());
            }
            RasterMutation::CreateLayer(created) => {
                assert_eq!(created.index, current.layers.len() + opened.layers.len());
                assert!(current.layers.iter().all(|layer| semio_s_artifact_raster_raster_model::layer_node_id(layer) != semio_s_artifact_raster_raster_model::layer_node_id(&created.layer)), "layer id is free");
                opened.layers.push((*created.layer).clone());
            }
            other => panic!("unexpected row {other:?}"),
        }
    }
    rows.into_iter().for_each(retire_raster_mutation);
    retire_raster_snapshot(current);
    assert_eq!(pixels(opened), (case.width, case.height, case.translucent.clone()));
}
