use super::*;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_model::RasterLayerNode;
use semio_s_artifact_stdio_semio_image::schema::snapshot::{SemioColorspace, SemioImageFrame, SemioImageSnapshot, STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA};

/// 🧹️ Every fixture document below owns a populated asset pool, so it must reach the artifact's own retirement seam instead of `RasterOwnedMap`'s fail-closed `Drop`.
fn retire(document: RasterSnapshot) {
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document);
}

/// 🧪️ Builds a real one-pixel-layer document whose asset child carries genuinely PNG-encoded
/// content (through the same `mint_raster_asset_child` funnel every mutation uses), so the
/// composite tests below exercise the real materialization path and never a fabricated handle.
fn document_with_solid_layer(red: u8, green: u8, blue: u8, alpha: u8, width: u32, height: u32) -> RasterSnapshot {
    let pixel_count = width as usize * height as usize;
    let mut rgba8 = Vec::with_capacity(pixel_count * 4);
    for _ in 0..pixel_count {
        rgba8.extend_from_slice(&[red, green, blue, alpha]);
    }
    let image = SemioImageSnapshot { schema: STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA.into(), width, height, colorspace: SemioColorspace::Rgba, bit_depth: 8, frames: vec![SemioImageFrame { delay_ms: 0, rgba8 }], icc: None, metadata: Vec::new() };
    raster_document_from_semio_image(image, "fixture", "Fixture").expect("fixture document")
}

#[semio_framework_async_macros::async_test]
async fn composite_svg_matches_adjusted_pixel_export() {
    let mut document=document_with_solid_layer(64,64,64,255,2,2);
    let mut adjustment=semio_s_artifact_raster_raster_model::create_layer_of_kind("adjustment").expect("a layer kind");
    if let RasterLayerNode::Adjustment {params,..}=&mut adjustment {if let Some(mut entry)=params.remove_entry("brightness") {drop(entry.take());}params.insert("brightness".into(),semio_framework_value::DslValue::float(0.2)).unwrap();}
    document.layers.push(adjustment);
    let svg=raster_document_json_to_svg(&document);
    retire(document);
    let (svg,width,height)=svg.unwrap();
    let encoded=semio_os_host_media_raster::rasterize_svg_to_png_base64(&svg,width,height).unwrap();
    let png=semio_framework_io_base64::base64_standard_decode(encoded.as_bytes()).unwrap();
    let image=semio_framework_pixels::decode_png(&png).unwrap();
    assert_eq!((image.width,image.height),(2,2));
    assert_eq!(image.pixels,[115,115,115,255].repeat(4));
}

/// 🧪️ The real end-to-end pixel hop this packet exists for: composite → stdio's own
/// `semio/image` → `bmp` serializer → stdio's own `encode_bmp`, then all the way back. A BMP v3
/// file starts with `BM`, and the round trip must recover the same RGB (alpha is the format's
/// own documented loss).
#[semio_framework_async_macros::async_test]
async fn bmp_export_writes_real_bytes_that_import_reads_back() {
    let document = document_with_solid_layer(200, 100, 50, 255, 3, 2);
    let bytes = crate::export::serializers::artifacts::bmp::v_v3::any::serialize_bytes(&document).expect("bmp export");
    assert_eq!(&bytes[..2], b"BM", "real BITMAPFILEHEADER magic, not DSL text");
    let reimported = crate::import::deserializers::artifacts::bmp::v_v3::any::deserialize_bytes(&bytes).expect("bmp import");
    let composite = raster_composite_image(&reimported).expect("composite of the reimported document");
    assert_eq!((composite.width, composite.height), (3, 2));
    assert_eq!(&composite.frames[0].rgba8[..3], &[200, 100, 50]);
    retire(reimported);
    retire(document);
}

/// 🧪️ A PNG export must carry the 8-byte PNG signature — the single sharpest proof that no leaf
/// is printing this artifact's own DSL text under a foreign extension any more.
#[semio_framework_async_macros::async_test]
async fn png_export_writes_a_real_png_signature() {
    let document = document_with_solid_layer(0, 128, 255, 255, 2, 2);
    let bytes = crate::export::serializers::artifacts::png::v1_2::any::serialize_bytes(&document).expect("png export");
    assert_eq!(&bytes[..8], &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]);
    retire(document);
}

#[semio_framework_async_macros::async_test]
async fn png_import_retains_source_color_and_metadata_and_produces_preview_pixels() {
    let fixture: serde_json::Value =
        serde_json::from_str(runtime_fixture_text("../../../🧪️tests/🧫️fixtures/📷️png-import.json")).unwrap();
    let png = semio_framework_io_base64::base64_standard_decode(
        fixture["sourceBase64"].as_str().unwrap().as_bytes(),
    ).unwrap();
    let document = crate::import::deserializers::artifacts::png::v1_2::any::deserialize_bytes(&png)
        .expect("a grayscale PNG with UTF-8 metadata is a valid raster input");
    let source = document.assets.iter().next().and_then(|(asset_id, child)| {
        let source = child.local_owner::<SemioImageSnapshot>()?;
        let preview = raster_asset(&document.assets, asset_id);
        Some((source, preview))
    });
    let composite = raster_composite_image(&document);
    retire(document);
    let (source, preview) = source.expect("the import materializes its pixel layer");
    let expected = semio_framework_value::bytes::decode_base64(fixture["rgba8"].as_str().unwrap()).unwrap();
    assert_eq!(source.bit_depth, fixture["sourceBitDepth"].as_u64().unwrap() as u8);
    assert_eq!(source.colorspace, SemioColorspace::Grayscale);
    assert!(source.metadata.iter().any(|entry| {
        entry.key == "Description" && entry.value == fixture["caption"].as_str().unwrap()
    }));
    assert_eq!(source.frames[0].rgba8, expected);
    let preview = preview.expect("the editor can render the imported pixels");
    let preview = semio_framework_pixels::decode_png(&preview.data).unwrap();
    let extent = (fixture["width"].as_u64().unwrap() as u32, fixture["height"].as_u64().unwrap() as u32);
    assert_eq!((preview.width, preview.height), extent);
    assert_eq!(preview.pixels, expected);
    let composite = composite.unwrap();
    assert_eq!((composite.width, composite.height), extent);
    assert_eq!(composite.frames[0].rgba8, expected);
}

/// 🧫️ The one cross-language oracle both implementations of the bmp hop assert. The bun twin
/// (`🚪️io/🧪️tests/🟦️.ts`) writes and reads the SAME `bmpHex` from its own hand-written BMP v3
/// codec, so a drift between this plugin's Rust path (composite → stdio `SemioImageToBmp` →
/// stdio `encode_bmp`) and an independent second implementation fails in BOTH languages instead
/// of going unnoticed.
static BMP_PARITY_FIXTURES: std::sync::LazyLock<&[&str]> = std::sync::LazyLock::new(|| &*Box::leak(Box::new( [runtime_fixture_text("../../../🧪️tests/🧫️fixtures/🪟️solid-3x2.json"), runtime_fixture_text("../../../🧪️tests/🧫️fixtures/🌈️gradient-5x3.json")])));

fn parity_fixture(text: &str) -> (u32, u32, Vec<u8>, String) {
    use semio_s_artifact_stdio_json::schema::snapshot::{JsonValue};
    use semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::base::io::text::snapshot::{parse_json_text};
    let JsonValue::Object { members } = parse_json_text(text).expect("parity fixture is valid json") else { panic!("parity fixture root must be an object") };
    let member = |key: &str| members.iter().find(|entry| entry.key == key).map(|entry| entry.value.clone()).unwrap_or_else(|| panic!("parity fixture has no {key:?} member"));
    let number = |value: &JsonValue| match value {
        JsonValue::Number { lexeme } => lexeme.parse::<u32>().expect("parity fixture numbers are integers"),
        other => panic!("parity fixture expected a number, got {other:?}"),
    };
    let width = number(&member("width"));
    let height = number(&member("height"));
    let JsonValue::String { value: rgba8_base64 } = member("rgba8") else { panic!("parity fixture rgba8 must be a base64 string") };
    let rgba8 = semio_framework_value::bytes::decode_base64(&rgba8_base64).expect("parity fixture rgba8 is canonical base64");
    let JsonValue::String { value: bmp_hex } = member("bmpHex") else { panic!("parity fixture bmpHex must be a string") };
    (width, height, rgba8, bmp_hex)
}

fn hex_of(bytes: &[u8]) -> String {
    bytes.iter().fold(String::with_capacity(bytes.len() * 2), |mut text, byte| {
        text.push_str(&format!("{byte:02x}"));
        text
    })
}

fn bytes_of(hex: &str) -> Vec<u8> {
    (0..hex.len() / 2).map(|index| u8::from_str_radix(&hex[index * 2..index * 2 + 2], 16).expect("parity fixture hex")).collect()
}

fn parity_document(width: u32, height: u32, rgba8: Vec<u8>) -> RasterSnapshot {
    let image = SemioImageSnapshot { schema: STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA.into(), width, height, colorspace: SemioColorspace::Rgba, bit_depth: 8, frames: vec![SemioImageFrame { delay_ms: 0, rgba8 }], icc: None, metadata: Vec::new() };
    raster_document_from_semio_image(image, "parity", "Parity").expect("parity document")
}

/// 🧪️ The Rust bmp EXPORT must produce the exact bytes the TypeScript twin produces.
#[semio_framework_async_macros::async_test]
async fn bmp_export_matches_the_typescript_parity_fixture() {
    for text in (*BMP_PARITY_FIXTURES) {
        let (width, height, rgba8, bmp_hex) = parity_fixture(text);
        let document = parity_document(width, height, rgba8);
        let bytes = crate::export::serializers::artifacts::bmp::v_v3::any::serialize_bytes(&document).expect("bmp export");
        assert_eq!(hex_of(&bytes), bmp_hex, "the Rust bmp writer drifted from the TypeScript twin");
        retire(document);
    }
}

/// 🧪️ The Rust bmp IMPORT must recover the exact canvas the TypeScript twin recovers.
#[semio_framework_async_macros::async_test]
async fn bmp_import_matches_the_typescript_parity_fixture() {
    for text in (*BMP_PARITY_FIXTURES) {
        let (width, height, rgba8, bmp_hex) = parity_fixture(text);
        let document = crate::import::deserializers::artifacts::bmp::v_v3::any::deserialize_bytes(&bytes_of(&bmp_hex)).expect("bmp import");
        let composite = raster_composite_image(&document).expect("composite of the imported document");
        assert_eq!((composite.width, composite.height), (width, height));
        assert_eq!(composite.frames[0].rgba8, rgba8, "the Rust bmp reader drifted from the TypeScript twin");
        retire(document);
    }
}

fn runtime_fixture_text(relative: &str) -> &'static str {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    Box::leak(std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("fixture {}: {error}", path.display())).into_boxed_str())
}

#[test]
fn json_carries_exact_owned_image_and_rejects_missing_or_invalid_content() {
    use semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageMetadataEntry;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("json-portability.json")).unwrap();
    let frames = fixture["frames"].as_array().unwrap().iter().map(|row| SemioImageFrame { delay_ms: row["delayMs"].as_u64().unwrap() as u32, rgba8: serde_json::from_value(row["rgba8"].clone()).unwrap() }).collect();
    let metadata = fixture["metadata"].as_array().unwrap().iter().map(|row| SemioImageMetadataEntry { key: row["key"].as_str().unwrap().into(), value: row["value"].as_str().unwrap().into() }).collect();
    let image = SemioImageSnapshot { schema: STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA.into(), width: 1, height: 1, colorspace: SemioColorspace::Rgba, bit_depth: 8, frames, icc: Some(serde_json::from_value(fixture["icc"].clone()).unwrap()), metadata };
    let document = raster_document_from_semio_image(image.clone(), "fixture", "Fixture").unwrap();
    let output = export::serializers::artifacts::json::v_rfc8259::any::serialize_bytes(&document).unwrap();
    let bounded = export::serializers::artifacts::json::v_rfc8259::any::serialize_bytes_bounded;
    assert!(bounded(&document, 1).unwrap().is_none());
    assert_eq!(bounded(&document, output.len()).unwrap().unwrap(), output);
    let mut value: serde_json::Value = serde_json::from_slice(&output).unwrap();
    let contents = value["assetContents"].as_object().unwrap();
    let (id, asset) = contents.iter().next().unwrap();
    assert_eq!(asset["mime"], fixture["mime"]);
    let id = id.clone();
    let restored = import::deserializers::artifacts::json::v_rfc8259::any::deserialize_bytes(&output).unwrap();
    assert_eq!(restored.assets.get(&id).unwrap().local_owner::<SemioImageSnapshot>().unwrap().as_ref(), &image);
    retire(restored);
    let saved = value["assetContents"][&id].clone();
    value["assetContents"].as_object_mut().unwrap().remove(&id);
    assert!(import::deserializers::artifacts::json::v_rfc8259::any::deserialize_bytes(&serde_json::to_vec(&value).unwrap()).is_err());
    value["assetContents"][&id] = saved;
    value["assetContents"][&id]["data"] = serde_json::Value::String("YQ==".into());
    assert!(import::deserializers::artifacts::json::v_rfc8259::any::deserialize_bytes(&serde_json::to_vec(&value).unwrap()).is_err());
    retire(document);
}
