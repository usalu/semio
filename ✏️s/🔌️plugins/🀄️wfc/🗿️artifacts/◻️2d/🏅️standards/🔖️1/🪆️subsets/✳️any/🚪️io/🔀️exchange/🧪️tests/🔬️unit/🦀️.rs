//! 🧪️ The wfc2d files: every written picture is read back by a third-party reader, the problem round-trips through json and text.

use super::*;
use std::collections::BTreeMap;

const FIXTURE: &str = include_str!("../🧫️fixtures/🔣️board.json");

fn fixture() -> (Wfc2dSnapshot, BTreeMap<String, String>, serde_json::Value) {
    let value: serde_json::Value = serde_json::from_str(FIXTURE).expect("fixture parses");
    let board = import_file("board.json", value["board"].to_string().as_bytes()).expect("fixture board imports");
    let assignments = serde_json::from_value(value["assignments"].clone()).expect("fixture assignments");
    (board, assignments, value["expected"].clone())
}

fn export(format: &str) -> ExportedFile {
    let (board, assignments, _) = fixture();
    export_file(&board, &assignments, format).unwrap_or_else(|error| panic!("{format}: {error}"))
}

#[test]
fn every_declared_export_kind_writes_a_file_and_names_what_it_lost() {
    let (board, assignments, expected) = fixture();
    for format in EXPORT_FORMATS {
        assert!(crate::schema::snapshot::WFC_2D_EXPORT_STDIO_KINDS.contains(&format!("stdio.{format}").as_str()));
        let file = export_file(&board, &assignments, format).unwrap_or_else(|error| panic!("{format}: {error}"));
        assert!(!file.bytes.is_empty(), "{format}");
        assert_eq!(file.name, format!("wfc2d.{format}"));
        if !["json", "txt"].contains(&format) {
            for code in expected["notices"].as_array().unwrap() {
                assert!(file.notices.iter().any(|notice| notice.code.as_str() == code.as_str().unwrap() && !notice.text.de.is_empty()), "{format}: {code}");
            }
        }
    }
    assert_eq!(EXPORT_FORMATS.len(), crate::schema::snapshot::WFC_2D_EXPORT_STDIO_KINDS.len());
}

#[test]
fn roxmltree_reads_the_svg_board() {
    let (_, _, expected) = fixture();
    let text = String::from_utf8(export("svg").bytes).unwrap();
    let document = roxmltree::Document::parse(&text).expect("svg parses");
    assert_eq!(document.root_element().tag_name().name(), "svg");
    let shapes = document.descendants().filter(|node| matches!(node.tag_name().name(), "path" | "rect" | "polygon" | "polyline")).count();
    assert_eq!(shapes as u64, expected["shapes"].as_u64().unwrap(), "{text}");
}

#[test]
fn the_image_crate_reads_the_png_board_and_finds_the_tile_colours() {
    let (_, _, expected) = fixture();
    let picture = image::load_from_memory_with_format(&export("png").bytes, image::ImageFormat::Png).expect("png decodes").to_rgba8();
    assert_eq!(u64::from(picture.width()), expected["width"].as_u64().unwrap());
    assert!(u64::from(picture.height()).abs_diff(expected["height"].as_u64().unwrap()) <= 1);
    for pixel in expected["pixels"].as_array().unwrap() {
        let (x, y) = (pixel["x"].as_u64().unwrap() as u32, pixel["y"].as_u64().unwrap() as u32);
        let wanted: [u8; 4] = serde_json::from_value(pixel["rgba"].clone()).unwrap();
        assert_eq!(picture.get_pixel(x, y).0, wanted, "({x},{y})");
    }
}

#[test]
fn lopdf_reads_the_pdf_board_as_one_page() {
    let document = lopdf::Document::load_mem(&export("pdf").bytes).expect("pdf parses");
    assert_eq!(document.get_pages().len(), 1);
}

#[test]
fn the_dxf_crate_reads_the_dxf_board() {
    let (_, _, expected) = fixture();
    let drawing = dxf::Drawing::load(&mut std::io::Cursor::new(export("dxf").bytes)).expect("dxf parses");
    assert!(drawing.entities().count() as u64 >= expected["shapes"].as_u64().unwrap());
}

#[test]
fn the_dwg_board_is_a_dwg_file() {
    assert!(export("dwg").bytes.starts_with(b"AC10"));
}

#[test]
fn serde_json_reads_the_json_board_and_import_round_trips_json_and_text() {
    let (board, _, _) = fixture();
    let json = export("json");
    let read: serde_json::Value = serde_json::from_slice(&json.bytes).expect("json parses");
    assert_eq!(read["slots"].as_array().unwrap().len(), board.slots.len());
    assert_eq!(read["schema"], "s.wfc.wfc2d");
    assert_eq!(import_file("any/where/board.JSON", &json.bytes).expect("json imports"), board);
    for name in ["board.txt", "board.wfc2d"] {
        assert_eq!(import_file(name, &export("txt").bytes).expect("text imports"), board);
    }
}

#[test]
fn a_file_that_is_no_board_is_refused() {
    let (board, assignments, _) = fixture();
    for (name, bytes) in [("board.svg", "<svg/>"), ("board.json", "{}"), ("board.json", "not json"), ("board.txt", "not a board")] {
        assert!(import_file(name, bytes.as_bytes()).is_err(), "{name}: {bytes}");
    }
    let mut twice = board.clone();
    twice.slots.push(twice.slots[0].clone());
    assert!(import_file("board.json", &export_file(&twice, &assignments, "json").unwrap().bytes).is_err(), "duplicate slot id");
    let mut dangling = board.clone();
    dangling.edges[0].to_slot_id = "nowhere".into();
    assert!(import_file("board.json", &export_file(&dangling, &assignments, "json").unwrap().bytes).is_err(), "dangling edge");
    assert!(export_file(&Wfc2dSnapshot::default(), &assignments, "svg").is_err(), "an empty board has no picture");
}
