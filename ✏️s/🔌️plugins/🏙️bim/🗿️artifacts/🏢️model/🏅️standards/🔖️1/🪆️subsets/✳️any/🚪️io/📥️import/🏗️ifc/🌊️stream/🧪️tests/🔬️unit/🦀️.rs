//! 🔬️ The incremental reader gives the model of the one-piece import, wherever the chunks are cut.

use super::*;
use crate::standards::v1::subsets::any::io::import::ifc::{import_ifc2x3, import_ifc4};

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../🧫️fixtures/🔣️.json")).expect("the fixture is JSON")
}

fn streamed<'a>(chunks: impl Iterator<Item = &'a [u8]>) -> (ModelSnapshot, Vec<String>) {
    let mut cursor = IfcCursor::default();
    for chunk in chunks {
        cursor.push(chunk).expect("the chunk is taken");
    }
    cursor.finish().expect("the file imports")
}

#[test]
fn every_boundary_of_the_small_file_gives_the_one_piece_model() {
    let text = fixture()["text"].as_str().expect("text").as_bytes().to_vec();
    let whole = import_ifc4(&text).expect("one piece");
    for cut in 0..=text.len() {
        assert_eq!(streamed([&text[..cut], &text[cut..]].into_iter()), whole, "cut at {cut}");
    }
    assert_eq!(streamed(text.chunks(1)), whole);
}

#[test]
fn the_fixtures_stream_to_the_one_piece_model() {
    let fixture = fixture();
    for case in fixture["files"].as_array().expect("files") {
        let file = case["file"].as_str().expect("file");
        let bytes = std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../..").join(file)).expect(file);
        let whole = if case["schema"] == "IFC2X3" { import_ifc2x3(&bytes) } else { import_ifc4(&bytes) }.expect(file);
        for size in fixture["chunks"].as_array().expect("chunks") {
            let size = size.as_u64().expect("size") as usize;
            assert_eq!(streamed(bytes.chunks(size)), whole, "{file} in chunks of {size}");
        }
    }
}

#[test]
fn the_mapping_takes_bounded_steps_and_can_be_dropped_between_them() {
    let fixture = fixture();
    let case = &fixture["files"].as_array().expect("files")[2];
    let bytes = std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../..").join(case["file"].as_str().expect("file"))).expect("the office file");
    let read = || {
        let mut cursor = IfcCursor::default();
        cursor.push(&bytes).expect("the file is taken");
        cursor
    };
    let mut cursor = read();
    let mut steps = 1;
    let stepped = loop {
        if let Some(mapped) = cursor.finish_step().expect("the step runs") {
            break mapped;
        }
        steps += 1;
    };
    assert!(steps > fixture["leastSteps"].as_u64().expect("least steps"), "{steps} steps");
    assert_eq!(stepped, import_ifc4(&bytes).expect("one piece"));
    let mut cancelled = read();
    assert!(cancelled.finish_step().expect("the first step runs").is_none());
}

#[test]
fn a_file_cut_off_is_refused() {
    let text = fixture()["text"].as_str().expect("text").as_bytes().to_vec();
    let mut cursor = IfcCursor::default();
    cursor.push(&text[..text.len() / 2]).expect("the chunk is taken");
    assert!(cursor.finish().is_err());
}
