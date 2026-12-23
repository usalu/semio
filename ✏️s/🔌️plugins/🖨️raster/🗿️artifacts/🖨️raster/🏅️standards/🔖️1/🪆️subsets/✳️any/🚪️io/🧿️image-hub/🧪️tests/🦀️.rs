use super::image_hub::*;
use semio_framework_artifact_reference::ArtifactDialect;
use semio_os_kernel::io::io_mechanism::{io_register, io_route};
use semio_os_kernel::io::io_schema::IoPayload;
use semio_os_kernel::sqlite_snapshot::SqliteDatabaseLimits;
use semio_s_artifact_raster_raster_model::snapshot::{retire_raster_snapshot, RasterSnapshot};
use semio_s_artifact_raster_raster_model::{RasterGuide, RasterLayerNode, RASTER_DIALECT};
use semio_s_artifact_stdio_semio_image::schema::snapshot::{SemioColorspace, SemioImageFrame, SemioImageMetadataEntry, SemioImageSnapshot, STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA};

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("neutral image hub fixture")
}

fn bytes_of(value: &serde_json::Value) -> Vec<u8> {
    value.as_array().expect("bytes").iter().map(|byte| byte.as_u64().expect("byte") as u8).collect()
}

fn image(width: u32, height: u32, frames: Vec<Vec<u8>>) -> SemioImageSnapshot {
    SemioImageSnapshot { schema: STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA.into(), width, height, colorspace: SemioColorspace::Rgba, bit_depth: 8, frames: frames.into_iter().map(|rgba8| SemioImageFrame { delay_ms: 0, rgba8 }).collect(), icc: None, metadata: Vec::new() }
}

fn codes(diagnostics: &[semio_framework_diagnostic::Diagnostic]) -> Vec<&str> {
    diagnostics.iter().map(|diagnostic| diagnostic.code.as_str()).collect()
}

fn import(source: &SemioImageSnapshot) -> (RasterDocumentOwner, Vec<semio_framework_diagnostic::Diagnostic>) {
    let (document, diagnostics) = image_to_raster(source).expect("import");
    (RasterDocumentOwner::new(document), diagnostics)
}

fn export(document: &RasterSnapshot) -> (SemioImageSnapshot, Vec<semio_framework_diagnostic::Diagnostic>) {
    raster_to_image(document, &mut || Ok(())).expect("export")
}

/// 🔁️ Both edges through the registry: the image comes back equal, alpha and colour under alpha 0 included.
#[semio_framework_async_macros::async_test]
async fn registered_edges_round_trip_every_pixel_with_alpha() {
    let case = &fixture()["roundTrip"];
    let mut source = image(case["width"].as_u64().unwrap() as u32, case["height"].as_u64().unwrap() as u32, vec![bytes_of(&case["rgba8"])]);
    source.frames[0].delay_ms = case["delayMs"].as_u64().unwrap() as u32;
    source.metadata = case["metadata"].as_array().unwrap().iter().map(|row| SemioImageMetadataEntry { key: row[0].as_str().unwrap().into(), value: row[1].as_str().unwrap().into() }).collect();
    io_register(io_entries()).expect("raster edges register");
    let (hub, raster) = (ArtifactDialect::from(IMAGE_DIALECT), ArtifactDialect::from(RASTER_DIALECT));
    let payload = IoPayload::Binary(<SemioImageSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&source));
    let inward = io_route(&hub, &raster, 1).await.expect("import route").value;
    let document = semio_framework_test_original_snapshot_owners::io_run(&inward, payload, SqliteDatabaseLimits::default(), &mut |_| true).await.expect("import");
    assert_eq!(codes(&document.diagnostics), Vec::<&str>::new());
    let outward = io_route(&raster, &hub, 1).await.expect("export route").value;
    let exported = semio_framework_test_original_snapshot_owners::io_run(&outward, document.value, SqliteDatabaseLimits::default(), &mut |_| true).await.expect("export");
    assert_eq!(codes(&exported.diagnostics), Vec::<&str>::new());
    let IoPayload::Binary(bytes) = exported.value else { panic!("binary image pack") };
    assert_eq!(<SemioImageSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&bytes).expect("image pack"), source);
}

/// 🎚️ A 16 bit PNG written by the `png` crate keeps 8 bits, rounded to nearest, and says so.
#[semio_framework_async_macros::async_test]
async fn sixteen_bit_sources_lose_depth_by_name() {
    use semio_plugin::ArtifactDeserializer;
    let case = &fixture()["sixteenBit"];
    let (width, height) = (case["width"].as_u64().unwrap() as u32, case["height"].as_u64().unwrap() as u32);
    let samples: Vec<u8> = case["rgba16"].as_array().unwrap().iter().flat_map(|sample| (sample.as_u64().unwrap() as u16).to_be_bytes()).collect();
    let mut file = Vec::new();
    let mut encoder = png::Encoder::new(&mut file, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Sixteen);
    encoder.write_header().unwrap().write_image_data(&samples).unwrap();
    let decoded = semio_s_artifact_stdio_png::standards::v1_2::subsets::any::io::decode_png(&file).expect("16 bit png");
    let hub = semio_framework_async::poll::resolve_ready(semio_s_artifact_stdio_semio_image_import::deserializers::artifacts::png::v1_2::any::SemioImageFromPng::deserialize(&decoded)).expect("png to image hub");
    assert_eq!(hub.bit_depth, 16);
    let (document, diagnostics) = import(&hub);
    assert_eq!(codes(&diagnostics), ["raster.image.bit-depth-reduced"]);
    let (exported, _) = export(document.document());
    assert_eq!(exported.bit_depth, 8);
    assert_eq!(exported.frames[0].rgba8, bytes_of(&case["rgba8"]));
}

#[semio_framework_async_macros::async_test]
async fn frames_become_layers_and_export_composites_the_visible_one() {
    let first = vec![255, 0, 0, 255, 0, 255, 0, 255];
    let (document, diagnostics) = import(&image(2, 1, vec![first.clone(), vec![0, 0, 255, 255, 9, 9, 9, 255]]));
    assert_eq!(codes(&diagnostics), Vec::<&str>::new());
    assert_eq!(document.document().layers.len(), 2);
    let (exported, losses) = export(document.document());
    assert_eq!(exported.frames.len(), 1);
    assert_eq!(exported.frames[0].rgba8, first);
    assert_eq!(codes(&losses), ["raster.image.layers-flattened", "raster.image.hidden-layers-dropped"]);
}

#[semio_framework_async_macros::async_test]
async fn frames_beyond_the_asset_capacity_are_named() {
    let (document, diagnostics) = import(&image(1, 1, vec![vec![1, 2, 3, 4]; 65]));
    assert_eq!(codes(&diagnostics), ["raster.image.frames-dropped"]);
    assert_eq!(document.document().layers.len(), 64);
}

#[semio_framework_async_macros::async_test]
async fn moved_layers_and_guides_are_reported_and_cancellation_stops_the_composite() {
    let (mut source, _) = image_to_raster(&image(2, 1, vec![vec![255, 0, 0, 255, 0, 255, 0, 255]])).expect("import");
    if let RasterLayerNode::Pixel { transform, .. } = &mut source.layers[0] {
        transform.x = 1.0;
    }
    source.guides.push(RasterGuide { axis: Default::default(), position: 0.0 });
    let (_, losses) = export(&source);
    assert_eq!(codes(&losses), ["raster.image.layers-flattened", "raster.image.outside-canvas-clipped", "raster.image.guides-dropped"]);
    assert!(raster_to_image(&source, &mut || Err("cancelled".into())).is_err());
    retire_raster_snapshot(source);
}

#[semio_framework_async_macros::async_test]
async fn declared_edges_match_the_neutral_fixture() {
    let dialect = |value: semio_framework_artifact_reference::Dialect| serde_json::json!({ "artifactKind": value.artifact_kind, "standard": value.standard.0, "subset": value.subset.0 });
    let entries: Vec<_> = io_entries().iter().map(|entry| serde_json::json!({ "from": dialect(entry.from), "into": dialect(entry.into), "fidelity": format!("{:?}", entry.fidelity), "sniffs": entry.sniff.is_some() })).collect();
    assert_eq!(serde_json::json!(entries), fixture()["entries"]);
}
