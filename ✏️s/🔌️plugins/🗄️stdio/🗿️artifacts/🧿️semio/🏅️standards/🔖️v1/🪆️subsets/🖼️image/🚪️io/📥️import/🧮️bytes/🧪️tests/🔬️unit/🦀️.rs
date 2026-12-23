//! 🧪️ The image byte import: round trips through the byte export on language-neutral fixtures, and
//! files a third-party encoder (`image`) writes.
use super::decode_image;
use semio_framework_test_fixtures::fixture_text;
use semio_s_artifact_stdio_semio_image::io::SemioImageFormat;
use semio_s_artifact_stdio_semio_image::schema::snapshot::{SemioColorspace, SemioImageFrame, SemioImageSnapshot, STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_image_export::encode_image;

const FORMATS: [(&str, SemioImageFormat, image::ImageFormat); 5] = [("png", SemioImageFormat::Png, image::ImageFormat::Png), ("jpg", SemioImageFormat::Jpg, image::ImageFormat::Jpeg), ("gif", SemioImageFormat::Gif, image::ImageFormat::Gif), ("bmp", SemioImageFormat::Bmp, image::ImageFormat::Bmp), ("tiff", SemioImageFormat::Tiff, image::ImageFormat::Tiff)];

fn numbers(value: &serde_json::Value) -> Vec<u8> {
    value.as_array().unwrap().iter().map(|number| number.as_u64().unwrap() as u8).collect()
}

fn cases() -> Vec<serde_json::Value> {
    let fixtures: serde_json::Value = serde_json::from_str(fixture_text!("../../../../🧪️tests/🧫️fixtures/🧮️bytes/🔣️.json")).unwrap();
    fixtures["cases"].as_array().unwrap().clone()
}

#[test]
fn lossless_formats_round_trip_the_fixture_pixels() {
    for case in cases() {
        let frames = case["frames"].as_array().unwrap().iter().map(|frame| SemioImageFrame { delay_ms: frame["delayMs"].as_u64().unwrap() as u32, rgba8: numbers(&frame["rgba"]) }).collect();
        let image = SemioImageSnapshot { schema: STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA.into(), width: case["width"].as_u64().unwrap() as u32, height: case["height"].as_u64().unwrap() as u32, colorspace: SemioColorspace::Rgba, bit_depth: 8, frames, icc: (!case["icc"].is_null()).then(|| numbers(&case["icc"])), metadata: Vec::new() };
        for (name, format, _) in FORMATS {
            if !case["lossless"].as_array().unwrap().iter().any(|entry| entry == name) {
                continue;
            }
            let label = format!("{} / {name}", case["name"].as_str().unwrap());
            let written = encode_image(&image, format).unwrap_or_else(|error| panic!("{label}: {error}")).value;
            let read = decode_image(&written, format).unwrap_or_else(|error| panic!("{label}: {error}")).value;
            assert_eq!((read.width, read.height), (image.width, image.height), "{label}");
            assert_eq!(read.frames[0].rgba8, image.frames[0].rgba8, "{label}");
            if format == SemioImageFormat::Tiff {
                assert_eq!(read.icc, image.icc, "{label}");
            }
        }
    }
}

#[test]
fn files_of_the_image_crate_import_and_deeper_samples_are_named() {
    let pixels = image::RgbImage::from_fn(9, 7, |x, y| image::Rgb([(x * 25) as u8, (y * 30) as u8, 77]));
    let wide = image::ImageBuffer::from_fn(9, 7, |x, y| image::Rgb([(x * 7000) as u16, (y * 9000) as u16, 40000u16]));
    for (name, format, oracle) in FORMATS {
        let mut file = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgb8(pixels.clone()).write_to(&mut file, oracle).unwrap();
        let read = decode_image(file.get_ref(), format).unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_eq!((read.value.width, read.value.height), (9, 7), "{name}");
        let expected = image::load_from_memory_with_format(file.get_ref(), oracle).unwrap().to_rgba8().into_raw();
        let tolerance = if name == "jpg" { 3 } else { 0 };
        assert!(read.value.frames[0].rgba8.iter().zip(&expected).all(|(a, b)| a.abs_diff(*b) <= tolerance), "{name}");
    }
    for (format, oracle) in [(SemioImageFormat::Png, image::ImageFormat::Png), (SemioImageFormat::Tiff, image::ImageFormat::Tiff)] {
        let mut file = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgb16(wide.clone()).write_to(&mut file, oracle).unwrap();
        let read = decode_image(file.get_ref(), format).unwrap();
        assert!(read.notices.iter().any(|notice| notice.code == "image.bitDepth.reduced"), "{format:?}");
        let expected = image::DynamicImage::ImageRgb16(wide.clone()).to_rgba8().into_raw();
        assert!(read.value.frames[0].rgba8.iter().zip(&expected).all(|(a, b)| a.abs_diff(*b) <= 1), "{format:?}");
    }
}

#[test]
fn vector_and_page_formats_are_refused_by_name() {
    assert!(decode_image(b"<svg/>", SemioImageFormat::Svg).unwrap_err().contains("SVG"));
    assert!(decode_image(b"%PDF-1.7", SemioImageFormat::Pdf).unwrap_err().contains("PDF"));
}
