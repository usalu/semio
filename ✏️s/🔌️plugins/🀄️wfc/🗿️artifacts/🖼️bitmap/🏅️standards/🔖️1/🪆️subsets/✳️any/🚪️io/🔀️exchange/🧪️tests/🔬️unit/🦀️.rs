//! 🧪️ Bitmap files in and out, checked against `image`, `usvg` and `lopdf` over one language-neutral fixture.

use super::*;
use crate::editor::bitmap::commands::media;
use crate::mutations::inverse_bitmap_mutation;
use crate::schema::snapshot::BitmapColor;
use std::io::Cursor;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../🧫️fixtures/🔣️.json")).expect("the fixture is json")
}

fn number(value: &serde_json::Value) -> u32 {
    value.as_u64().expect("a number") as u32
}

fn sample() -> BitmapInput {
    let fixture = fixture();
    let sample = &fixture["sample"];
    let palette = sample["palette"].as_array().expect("palette").iter().map(|color| BitmapColor { r: number(&color[0]), g: number(&color[1]), b: number(&color[2]), a: number(&color[3]) }).collect();
    let pixels = sample["pixels"].as_array().expect("pixels").iter().map(|index| number(index) as u8).collect();
    BitmapInput { width: number(&sample["width"]), height: number(&sample["height"]), palette, pixels }
}

fn rgba(input: &BitmapInput) -> image::RgbaImage {
    image::RgbaImage::from_raw(input.width, input.height, input.pixels.iter().flat_map(|index| { let color = &input.palette[usize::from(*index)]; [color.r as u8, color.g as u8, color.b as u8, color.a as u8] }).collect()).expect("the sample covers its size")
}

fn third_party(picture: &image::RgbaImage, format: image::ImageFormat) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    let dynamic = image::DynamicImage::ImageRgba8(picture.clone());
    let dynamic = if format == image::ImageFormat::Jpeg { image::DynamicImage::ImageRgb8(dynamic.to_rgb8()) } else { dynamic };
    dynamic.write_to(&mut bytes, format).expect("the oracle encodes");
    bytes.into_inner()
}

fn document() -> (BitmapSnapshot, Vec<u8>) {
    let input = sample();
    let mut document = BitmapSnapshot::default();
    (document.output.width, document.output.height) = (input.width, input.height);
    let pixels = input.pixels.clone();
    document.input = input;
    (document, pixels)
}

fn imported_sample(name: &str, bytes: &[u8]) -> (BitmapInput, Vec<Loss>) {
    match import_file(name, bytes).expect("the picture imports") {
        (Imported::Sample(input), losses) => (input, losses),
        _ => panic!("{name}: a picture is a sample"),
    }
}

#[test]
fn a_third_party_picture_becomes_the_exact_sample() {
    let expected = sample();
    for (name, format) in [("a.png", image::ImageFormat::Png), ("a.BMP", image::ImageFormat::Bmp), ("a.tif", image::ImageFormat::Tiff), ("a.gif", image::ImageFormat::Gif)] {
        let (input, losses) = imported_sample(name, &third_party(&rgba(&expected), format));
        assert_eq!(rgba(&input), rgba(&expected), "{name}");
        assert_eq!(input.palette.len(), expected.palette.len(), "{name}");
        assert!(losses.is_empty(), "{name}: {losses:?}");
    }
    let (input, _) = imported_sample("a.jpeg", &third_party(&rgba(&expected), image::ImageFormat::Jpeg));
    assert_eq!((input.width, input.height), (expected.width, expected.height));
}

#[test]
fn every_picture_export_is_read_by_the_third_party_decoder_and_imports_again() {
    let (document, solved) = document();
    let expected = rgba(&document.input);
    for (format, oracle) in [("png", image::ImageFormat::Png), ("gif", image::ImageFormat::Gif), ("bmp", image::ImageFormat::Bmp), ("tiff", image::ImageFormat::Tiff), ("jpg", image::ImageFormat::Jpeg)] {
        let file = export_file(&document, format, Some(&solved)).expect(format);
        let decoded = image::load_from_memory_with_format(&file.bytes, oracle).expect(format).to_rgba8();
        assert_eq!(decoded.dimensions(), expected.dimensions(), "{format}");
        if format == "jpg" {
            assert!(file.losses.contains(&Loss::Compression));
            continue;
        }
        if format == "gif" {
            assert!(file.losses.is_empty(), "black without transparency stays black");
        }
        assert_eq!(decoded, expected, "{format}");
        let (again, _) = imported_sample(&file.name, &file.bytes);
        assert_eq!(rgba(&again), expected, "{format}");
    }
}

#[test]
fn drawing_exports_are_read_by_third_party_parsers() {
    let (document, solved) = document();
    let svg = export_file(&document, "svg", Some(&solved)).expect("svg");
    let tree = usvg::Tree::from_data(&svg.bytes, &usvg::Options::default()).expect("usvg reads the svg");
    fn paths(group: &usvg::Group) -> usize {
        group.children().iter().map(|node| match node { usvg::Node::Group(group) => paths(group), usvg::Node::Path(_) => 1, _ => 0 }).sum()
    }
    assert_eq!(paths(tree.root()), number(&fixture()["drawingRuns"]) as usize);
    let pdf = export_file(&document, "pdf", Some(&solved)).expect("pdf");
    assert_eq!(lopdf::Document::load_mem(&pdf.bytes).expect("lopdf reads the pdf").get_pages().len(), 1);
}

#[test]
fn text_exports_hold_the_whole_document_without_a_solve() {
    let (document, _) = document();
    for format in ["json", "txt"] {
        let file = export_file(&document, format, None).expect(format);
        let (imported, losses) = import_file(&file.name, &file.bytes).expect(format);
        assert_eq!(imported, Imported::Document(Box::new(document.clone())), "{format}");
        assert!(losses.is_empty());
    }
    assert_eq!(export_file(&document, "png", None), Err(ExchangeError::Unsolved));
    assert_eq!(export_file(&document, "dwg", None), Err(ExchangeError::Format("dwg".into())));
}

#[test]
fn what_the_sample_cannot_hold_is_named() {
    let fixture = fixture();
    let quantise = &fixture["quantise"];
    let colors = number(&quantise["colors"]);
    let many = image::RgbaImage::from_fn(number(&quantise["width"]), number(&quantise["height"]), |x, y| {
        let at = (y * number(&quantise["width"]) + x) % colors;
        image::Rgba([(at % 256) as u8, (at / 256 * 90) as u8, 7, 255])
    });
    let (input, losses) = imported_sample("many.png", &third_party(&many, image::ImageFormat::Png));
    assert_eq!(input.palette.len(), number(&quantise["paletteAfter"]) as usize);
    assert_eq!(losses, vec![Loss::Colors { from: colors as usize, to: input.palette.len() }]);
    let oversize = &fixture["oversize"];
    let wide = image::RgbaImage::from_pixel(number(&oversize["width"]), number(&oversize["height"]), image::Rgba([1, 2, 3, 128]));
    let (input, losses) = imported_sample("wide.png", &third_party(&wide, image::ImageFormat::Png));
    assert_eq!((input.width, input.height), (number(&oversize["sampledWidth"]), number(&oversize["sampledHeight"])));
    assert_eq!(input.palette, vec![BitmapColor { r: 1, g: 2, b: 3, a: 128 }]);
    assert!(matches!(losses.as_slice(), [Loss::Resampled { .. }]));
}

#[test]
fn further_gif_frames_are_named() {
    let mut bytes = Vec::new();
    {
        let mut encoder = image::codecs::gif::GifEncoder::new(&mut bytes);
        encoder.encode_frames([image::Frame::new(rgba(&sample())), image::Frame::new(rgba(&sample()))]).expect("the oracle encodes two frames");
    }
    let (input, losses) = imported_sample("two.gif", &bytes);
    assert_eq!(rgba(&input), rgba(&sample()));
    assert_eq!(losses, vec![Loss::Frames { dropped: 1 }]);
}

#[test]
fn gif_keeps_opaque_black_next_to_transparent_pixels() {
    let (mut document, solved) = document();
    document.input.palette[0] = BitmapColor { r: 0, g: 0, b: 0, a: 0 };
    let file = export_file(&document, "gif", Some(&solved)).expect("gif");
    assert!(file.losses.contains(&Loss::BlackShifted));
    let decoded = image::load_from_memory_with_format(&file.bytes, image::ImageFormat::Gif).expect("oracle").to_rgba8();
    assert_eq!(decoded.get_pixel(0, 0).0[3], 0);
    assert_eq!(decoded.get_pixel(0, 2).0, [0, 0, 1, 255]);
}

#[test]
fn a_picture_import_is_one_undoable_mutation_batch() {
    let current = crate::examples::rooms_16::snapshot();
    let mut losses = Vec::new();
    let target = media::imported_document(&current, Imported::Sample(sample()), &mut losses);
    let operations = crate::editor::bitmap::commands::set_active_example::transition_operations(&current, &target);
    let mut state = current.clone();
    let mut inverses = Vec::new();
    for mutation in &operations {
        inverses.push(inverse_bitmap_mutation(&state, mutation).expect("every step has an inverse"));
        state = vcs::apply_mutation(&state, mutation).expect("the step applies").0;
    }
    assert_eq!(state.input, sample());
    assert_eq!(state, target);
    for mutation in inverses.into_iter().rev().flatten() {
        state = vcs::apply_mutation(&state, &mutation).expect("the inverse applies").0;
    }
    assert_eq!(state, current);
}
