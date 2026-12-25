//! 🧪️ The wfc grid2d files: every written picture is read back by a third-party reader, the problem round-trips through json and text.

use super::*;
use std::collections::BTreeMap;

const FIXTURE: &str = include_str!("../🧫️fixtures/🔣️grid.json");

fn fixture() -> (Grid2dSnapshot, BTreeMap<(u32, u32), String>, serde_json::Value) {
    let value: serde_json::Value = serde_json::from_str(FIXTURE).expect("fixture parses");
    let board = import_file("board.json", value["grid"].to_string().as_bytes()).expect("fixture grid imports");
    let assignments = value["assignments"].as_array().expect("fixture assignments").iter().map(|cell| ((cell["x"].as_u64().unwrap() as u32, cell["y"].as_u64().unwrap() as u32), cell["tileId"].as_str().unwrap().to_string())).collect();
    (board, assignments, value["expected"].clone())
}

fn export(format: &str) -> ExportedFile {
    let (board, assignments, _) = fixture();
    export_file(&board, &assignments, format).unwrap_or_else(|error| panic!("{format}: {error:?}"))
}

#[test]
fn every_declared_export_kind_writes_a_file_and_names_what_it_lost() {
    let (board, assignments, expected) = fixture();
    for format in EXPORT_FORMATS {
        assert!(crate::schema::snapshot::WFC_GRID2D_EXPORT_STDIO_KINDS.contains(&format!("stdio.{format}").as_str()));
        let file = export_file(&board, &assignments, format).unwrap_or_else(|error| panic!("{format}: {error:?}"));
        assert!(!file.bytes.is_empty(), "{format}");
        assert_eq!(file.name, format!("wfcgrid2d.{format}"));
        if !["json", "txt"].contains(&format) {
            for code in expected["notices"].as_array().unwrap() {
                assert!(file.notices.iter().any(|notice| notice.code.as_str() == code.as_str().unwrap() && !notice.text.de.is_empty()), "{format}: {code}");
            }
        }
    }
    assert_eq!(EXPORT_FORMATS.len(), crate::schema::snapshot::WFC_GRID2D_EXPORT_STDIO_KINDS.len());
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
    assert_eq!(read["tiles"].as_array().unwrap().len(), board.tiles.len());
    assert_eq!(read["schema"], "s.wfc.grid2d");
    assert_eq!(import_file("any/where/board.JSON", &json.bytes).expect("json imports"), board);
    for name in ["board.txt", "board.wfcgrid2d"] {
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
    twice.tiles.push(twice.tiles[0].clone());
    assert!(import_file("board.json", &export_file(&twice, &assignments, "json").unwrap().bytes).is_err(), "duplicate tile id");
    let mut outside = board.clone();
    outside.pinned[0].x = 9;
    assert!(import_file("board.json", &export_file(&outside, &assignments, "json").unwrap().bytes).is_err(), "pin outside the grid");
    let mut masked = board.clone();
    masked.pinned.clear();
    masked.masked = vec![crate::schema::snapshot::WfcCell2d { x: 2, y: 0 }];
    let file = export_file(&masked, &assignments, "svg").unwrap();
    assert!(!file.bytes.is_empty());
    assert!(file.notices.iter().any(|notice| notice.code.as_str() == "export.wfc.unsolved"));
    assert!(export_file(&Grid2dSnapshot { width: 0, ..Grid2dSnapshot::default() }, &assignments, "svg").is_err(), "a grid without cells has no picture");
}

/// 🚫️ Every refused file of the fixture says why, by code, with its places, in each language alone and as data with both.
#[test]
fn a_refused_file_says_why_in_each_language() {
    let value: serde_json::Value = serde_json::from_str(FIXTURE).expect("fixture parses");
    for case in value["refused"].as_array().expect("refused cases") {
        let code = case["code"].as_str().unwrap();
        let bytes = match (&case["bytes"], case["text"].as_str()) {
            (serde_json::Value::Array(bytes), _) => bytes.iter().map(|byte| byte.as_u64().unwrap() as u8).collect(),
            (_, Some(text)) => text.as_bytes().to_vec(),
            _ => {
                let mut grid = value["grid"].clone();
                for (key, row) in case["set"].as_object().unwrap() {
                    grid[key] = row.clone();
                }
                grid.to_string().into_bytes()
            }
        };
        let reason = import_file(case["name"].as_str().unwrap(), &bytes).expect_err(code);
        assert_eq!(reason.code.as_str(), code, "{}", reason.text.en);
        let template = REFUSALS.iter().find(|row| row.0 == code).expect("listed");
        assert!(!reason.text.en.contains('{') && !reason.text.de.contains('{'), "{code}: an unfilled place");
        assert_ne!(reason.text.en, reason.text.de, "{code}");
        assert!(!template.1.contains(" / ") && !template.2.contains(" / "), "{code}");
        for (name, expected) in case["params"].as_object().unwrap() {
            let expected = expected.as_str().unwrap();
            assert!(reason.text.en.contains(expected) && reason.text.de.contains(expected), "{code}: {name}");
        }
        let data: serde_json::Value = serde_json::from_str(&refusal_data(&reason)).expect("data");
        assert_eq!((data["0"]["code"].as_str(), data["0"]["text"]["en"].as_str(), data["0"]["text"]["de"].as_str()), (Some(code), Some(reason.text.en.as_str()), Some(reason.text.de.as_str())));
    }
}

