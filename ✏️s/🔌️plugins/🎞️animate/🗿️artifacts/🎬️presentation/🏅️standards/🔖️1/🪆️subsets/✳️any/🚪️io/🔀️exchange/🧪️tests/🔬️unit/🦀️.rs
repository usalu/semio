//! 🔬️ Round trips of every presentation file format over `🧫️fixtures/🔣️.json`, each written file also read by a third-party
//! library (zip and roxmltree for PPTX, lopdf for PDF, pulldown-cmark for Markdown, png for pictures, serde_json for JSON).

use super::*;
use std::io::Read;

const FIXTURE: &str = include_str!("../🧫️fixtures/🔣️.json");

fn fixture() -> serde_json::Value {
    serde_json::from_str(FIXTURE).unwrap()
}

fn frame(value: &serde_json::Value) -> FigureTileFrame {
    let number = |key: &str| value[key].as_f64().unwrap();
    FigureTileFrame { x: number("x"), y: number("y"), width: number("width"), height: number("height") }
}

fn text(value: &serde_json::Value) -> String {
    value.as_str().unwrap().to_string()
}

fn source_with(src: String) -> FigureTileSource {
    let value = &fixture()["source"];
    FigureTileSource { src, kind: text(&value["kind"]), frame: frame(&value["frame"]), source_aspect: None, pdf_page: None }
}

fn source() -> FigureTileSource {
    source_with(text(&fixture()["source"]["src"]))
}

fn tiles() -> Vec<FigureTileDraft> {
    fixture()["tiles"].as_array().unwrap().iter().map(|tile| FigureTileDraft { id: text(&tile["id"]), name: text(&tile["name"]), crop: frame(&tile["crop"]) }).collect()
}

fn presentation(source: &FigureTileSource) -> PresentationSnapshot {
    semio_s_artifact_animate_presentation_inferences::presentation_snapshot_with_tiles(source, &tiles())
}

fn outline() -> Vec<String> {
    fixture()["outline"].as_array().unwrap().iter().map(text).collect()
}

fn single(kind: FileKind) -> (ExportedFile, Vec<Notice>) {
    let mut exported = export_presentation(&presentation(&source()), kind, None).unwrap();
    assert_eq!(exported.files.len(), 1);
    let file = exported.files.remove(0);
    assert_eq!(file.name, format!("habitat.{}", kind.extension()));
    assert_eq!(file.media_type, kind.media_type());
    (file, exported.notices)
}

fn codes(notices: &[Notice]) -> Vec<&str> {
    notices.iter().map(|notice| notice.code.as_str()).collect()
}

fn source_picture() -> Vec<u8> {
    let picture = &fixture()["picture"];
    let (width, height) = (picture["width"].as_u64().unwrap() as u32, picture["height"].as_u64().unwrap() as u32);
    let rgba: Vec<u8> = (0..width * height).flat_map(|index| [(index * 7) as u8, (index * 3) as u8, index as u8, 255]).collect();
    semio_framework_pixels::encode_png_rgba8(width, height, &rgba).unwrap()
}

#[test]
fn pptx_round_trips_source_names_and_crops() {
    let (file, _) = single(FileKind::Pptx);
    let imported = import_presentation(&file.name, &file.bytes).unwrap();
    assert_eq!(imported.source, Some(source()));
    assert_eq!(imported.tiles, tiles());
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(&file.bytes)).unwrap();
    for (index, tile) in tiles().iter().enumerate() {
        let mut xml = String::new();
        archive.by_name(&format!("ppt/slides/slide{}.xml", index + 2)).unwrap().read_to_string(&mut xml).unwrap();
        let document = roxmltree::Document::parse(&xml).unwrap();
        let words: String = document.descendants().filter(|node| node.tag_name().name() == "t").filter_map(|node| node.text()).collect();
        assert_eq!(words, tile.name);
        let offset = document.descendants().find(|node| node.tag_name().name() == "off").unwrap();
        assert_eq!(offset.attribute("x").unwrap().parse::<f64>().unwrap(), (tile.crop.x * SLIDE_WIDTH).round());
        assert_eq!(offset.attribute("y").unwrap().parse::<f64>().unwrap(), (tile.crop.y * SLIDE_HEIGHT).round());
    }
}

#[test]
fn markdown_round_trips_the_outline_and_reports_the_crops() {
    let (file, notices) = single(FileKind::Md);
    assert!(codes(&notices).contains(&"animate.presentation.crops-not-kept"));
    let markdown = String::from_utf8(file.bytes.clone()).unwrap();
    let (mut words, mut breaks) = (Vec::new(), 0);
    for event in pulldown_cmark::Parser::new(&markdown) {
        match event {
            pulldown_cmark::Event::Text(word) | pulldown_cmark::Event::Code(word) => words.push(word.to_string()),
            pulldown_cmark::Event::Rule => breaks += 1,
            _ => {}
        }
    }
    assert_eq!(breaks, tiles().len());
    let joined = words.concat();
    for line in outline() {
        assert!(joined.contains(&line), "{line} missing in {markdown}");
    }
    let imported = import_presentation(&file.name, &file.bytes).unwrap();
    assert_eq!(imported.source.as_ref().map(|source| (source.src.clone(), source.kind.clone())), Some((source().src, source().kind)));
    assert_eq!(imported.tiles.iter().map(|tile| tile.name.clone()).collect::<Vec<_>>(), tiles().iter().map(|tile| tile.name.clone()).collect::<Vec<_>>());
    assert!(codes(&imported.notices).contains(&"animate.presentation.crops-not-kept"));
}

#[test]
fn pdf_round_trips_the_text_of_every_slide_and_reports_the_crops() {
    let (file, notices) = single(FileKind::Pdf);
    assert!(codes(&notices).contains(&"animate.presentation.crops-not-kept"));
    let document = lopdf::Document::load_mem(&file.bytes).unwrap();
    let pages: Vec<u32> = document.get_pages().keys().copied().collect();
    assert_eq!(pages.len(), tiles().len() + 1);
    for (page, tile) in pages.iter().skip(1).zip(tiles()) {
        let words = document.extract_text(&[*page]).unwrap();
        assert!(words.contains(&tile.name), "{words}");
    }
    let imported = import_presentation(&file.name, &file.bytes).unwrap();
    assert_eq!(imported.tiles.iter().map(|tile| tile.name.clone()).collect::<Vec<_>>(), tiles().iter().map(|tile| tile.name.clone()).collect::<Vec<_>>());
    assert!(codes(&imported.notices).contains(&"animate.presentation.crops-not-kept"));
}

#[test]
fn json_and_text_round_trip_the_presentation() {
    for kind in [FileKind::Json, FileKind::Txt] {
        let (file, notices) = single(kind);
        assert!(notices.is_empty());
        let imported = import_presentation(&file.name, &file.bytes).unwrap();
        assert_eq!((imported.source, imported.tiles), (Some(source()), tiles()));
    }
    let (file, _) = single(FileKind::Json);
    let value: serde_json::Value = serde_json::from_slice(&file.bytes).unwrap();
    assert!(value.is_object());
}

#[test]
fn png_writes_the_overview_and_one_picture_per_tile() {
    let picture = source_picture();
    let exported = export_presentation(&presentation(&source()), FileKind::Png, Some(&picture)).unwrap();
    assert_eq!(exported.files.iter().map(|file| file.name.as_str()).collect::<Vec<_>>(), ["01-habitat-overview.png", "02-roof-garden.png", "03-stair-tower.png"]);
    assert_eq!(exported.files[0].bytes, picture);
    for (file, size) in exported.files.iter().skip(1).zip(fixture()["picture"]["tileSizes"].as_array().unwrap()) {
        let reader = png::Decoder::new(file.bytes.as_slice()).read_info().unwrap();
        assert_eq!([u64::from(reader.info().width), u64::from(reader.info().height)], [size[0].as_u64().unwrap(), size[1].as_u64().unwrap()]);
    }
    assert!(export_presentation(&presentation(&source()), FileKind::Png, None).is_err());
}

#[test]
fn an_embedded_source_travels_in_the_pptx() {
    let embedded = source_with(format!("data:image/png;base64,{}", base64_codec::base64_standard_encode(&source_picture())));
    let exported = export_presentation(&presentation(&embedded), FileKind::Pptx, None).unwrap();
    assert!(!codes(&exported.notices).contains(&"animate.presentation.picture-not-embedded"));
    let imported = import_presentation("deck.pptx", &exported.files[0].bytes).unwrap();
    assert_eq!(imported.source.map(|source| source.src), Some(embedded.src));
}

#[test]
fn unreadable_and_unknown_files_are_refused() {
    for name in ["deck.pptx", "deck.pdf", "deck.json", "deck.png"] {
        assert!(import_presentation(name, b"not a deck").is_err(), "{name}");
    }
}
