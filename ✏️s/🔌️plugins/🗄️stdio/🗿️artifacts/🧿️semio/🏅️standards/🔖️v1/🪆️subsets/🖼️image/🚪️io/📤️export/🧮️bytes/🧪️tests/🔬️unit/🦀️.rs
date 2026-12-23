//! 🧪️ The image byte export against language-neutral fixtures and third-party readers
//! (`image`, `resvg`, `lopdf`).
use super::encode_image;
use semio_framework_test_fixtures::fixture_text;
use semio_s_artifact_stdio_semio_image::io::SemioImageFormat;
use semio_s_artifact_stdio_semio_image::schema::snapshot::{SemioColorspace, SemioImageFrame, SemioImageMetadataEntry, SemioImageSnapshot, STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA};

const FORMATS: [(&str, SemioImageFormat); 7] = [("png", SemioImageFormat::Png), ("jpg", SemioImageFormat::Jpg), ("gif", SemioImageFormat::Gif), ("bmp", SemioImageFormat::Bmp), ("tiff", SemioImageFormat::Tiff), ("svg", SemioImageFormat::Svg), ("pdf", SemioImageFormat::Pdf)];

fn numbers(value: &serde_json::Value) -> Vec<u8> {
    value.as_array().unwrap().iter().map(|number| number.as_u64().unwrap() as u8).collect()
}

fn snapshot(case: &serde_json::Value) -> SemioImageSnapshot {
    SemioImageSnapshot {
        schema: STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA.into(),
        width: case["width"].as_u64().unwrap() as u32,
        height: case["height"].as_u64().unwrap() as u32,
        colorspace: SemioColorspace::Rgba,
        bit_depth: 8,
        frames: case["frames"].as_array().unwrap().iter().map(|frame| SemioImageFrame { delay_ms: frame["delayMs"].as_u64().unwrap() as u32, rgba8: numbers(&frame["rgba"]) }).collect(),
        icc: (!case["icc"].is_null()).then(|| numbers(&case["icc"])),
        metadata: case["metadata"].as_array().unwrap().iter().map(|pair| SemioImageMetadataEntry { key: pair[0].as_str().unwrap().into(), value: pair[1].as_str().unwrap().into() }).collect(),
    }
}

/// 🔮️ The pixels a third-party reader sees in the written bytes.
fn read_back(name: &str, bytes: &[u8], width: u32, height: u32) -> Vec<u8> {
    match name {
        "svg" => {
            let tree = resvg::usvg::Tree::from_data(bytes, &resvg::usvg::Options::default()).expect("resvg accepts the SVG");
            let mut pixmap = resvg::tiny_skia::Pixmap::new(width, height).unwrap();
            resvg::render(&tree, resvg::tiny_skia::Transform::identity(), &mut pixmap.as_mut());
            pixmap.pixels().iter().flat_map(|pixel| { let color = pixel.demultiply(); [color.red(), color.green(), color.blue(), color.alpha()] }).collect()
        }
        "pdf" => {
            let document = lopdf::Document::load_mem(bytes).expect("lopdf reads the PDF");
            assert_eq!(document.get_pages().len(), 1);
            let mut rgb = None;
            let mut alpha = None;
            for object in document.objects.values() {
                let Ok(stream) = object.as_stream() else { continue };
                if stream.dict.get(b"Subtype").and_then(|value| value.as_name()).ok() != Some(&b"Image"[..]) {
                    continue;
                }
                let data = stream.decompressed_content().unwrap_or_else(|_| stream.content.clone());
                if stream.dict.get(b"ColorSpace").and_then(|value| value.as_name()).ok() == Some(&b"DeviceGray"[..]) {
                    alpha = Some(data);
                } else {
                    rgb = Some(data);
                }
            }
            let rgb = rgb.expect("one color image");
            let alpha = alpha.unwrap_or_else(|| vec![255; rgb.len() / 3]);
            rgb.chunks_exact(3).zip(alpha).flat_map(|(pixel, alpha)| [pixel[0], pixel[1], pixel[2], alpha]).collect()
        }
        _ => {
            let format = match name { "png" => image::ImageFormat::Png, "jpg" => image::ImageFormat::Jpeg, "gif" => image::ImageFormat::Gif, "bmp" => image::ImageFormat::Bmp, _ => image::ImageFormat::Tiff };
            let decoded = image::load_from_memory_with_format(bytes, format).expect("image crate reads the file");
            assert_eq!((decoded.width(), decoded.height()), (width, height), "{name}");
            decoded.to_rgba8().into_raw()
        }
    }
}

#[test]
fn every_format_writes_what_a_third_party_reader_sees_and_names_what_it_drops() {
    let fixtures: serde_json::Value = serde_json::from_str(fixture_text!("../../../../🧪️tests/🧫️fixtures/🧮️bytes/🔣️.json")).unwrap();
    for case in fixtures["cases"].as_array().unwrap() {
        let image = snapshot(case);
        for (name, format) in FORMATS {
            let Some(expected) = case["notices"].get(name) else { continue };
            let label = format!("{} / {name}", case["name"].as_str().unwrap());
            let written = encode_image(&image, format).unwrap_or_else(|error| panic!("{label}: {error}"));
            let codes: Vec<&str> = written.notices.iter().map(|notice| notice.code.as_str()).collect();
            assert_eq!(&serde_json::json!(codes), expected, "{label}");
            let pixels = read_back(name, &written.value, image.width, image.height);
            if case["lossless"].as_array().unwrap().iter().any(|entry| entry == name) {
                assert_eq!(pixels, image.frames[0].rgba8, "{label}");
            }
            if name == "jpg" && case["name"] == "solid color for jpeg" {
                assert!(pixels.iter().zip(&image.frames[0].rgba8).all(|(a, b)| a.abs_diff(*b) <= 3), "{label}");
            }
        }
    }
}

#[test]
fn a_malformed_raster_is_refused() {
    let image = SemioImageSnapshot { width: 2, height: 2, frames: vec![SemioImageFrame { delay_ms: 0, rgba8: vec![0; 4] }], ..Default::default() };
    for (_, format) in FORMATS {
        assert!(encode_image(&image, format).is_err());
    }
}
