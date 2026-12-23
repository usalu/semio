use super::{export_file, import_file};
use crate::SHomeSnapshot;
use std::io::{Cursor, Read, Write};

const FIXTURE: &str = include_str!("../🧫️fixtures/🔣️.json");

fn fixture() -> serde_json::Value {
    serde_json::from_str(FIXTURE).expect("fixture")
}

fn document() -> SHomeSnapshot {
    semio_framework_value::FromValue::from_value(semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&fixture()["document"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture json"))).expect("fixture document")
}

fn member() -> String {
    fixture()["member"].as_str().expect("member").to_string()
}

fn third_party_zip(members: &[(&str, &[u8])]) -> Vec<u8> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, bytes) in members {
        writer.start_file(*name, zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated)).expect("member");
        writer.write_all(bytes).expect("bytes");
    }
    writer.finish().expect("archive").into_inner()
}

#[test]
fn every_export_kind_reads_back_exactly() {
    for format in ["json", "txt", "zip"] {
        let file = export_file(&document(), format).expect("export");
        let read = import_file(&file.name, &file.bytes).expect("import");
        assert_eq!(read.snapshot, document(), "{format}");
        assert!(read.ignored.is_empty(), "{format}: {:?}", read.ignored);
    }
}

#[test]
fn serde_json_reads_the_json_export() {
    let file = export_file(&document(), "json").expect("export");
    let value: serde_json::Value = serde_json::from_slice(&file.bytes).expect("third-party JSON");
    assert_eq!(value, fixture()["document"]);
}

#[test]
fn the_zip_crate_reads_the_zip_export() {
    let file = export_file(&document(), "zip").expect("export");
    let mut archive = zip::ZipArchive::new(Cursor::new(file.bytes)).expect("third-party zip");
    let mut text = String::new();
    archive.by_name(&member()).expect("DSL member").read_to_string(&mut text).expect("utf-8");
    assert_eq!(text, fixture()["dsl"].as_str().expect("dsl"));
    let mut rendition = String::new();
    archive.by_name("snapshot.json").expect("JSON member").read_to_string(&mut rendition).expect("utf-8");
    assert_eq!(serde_json::from_str::<serde_json::Value>(&rendition).expect("JSON"), fixture()["document"]);
    assert_eq!(archive.len(), 2);
}

#[test]
fn third_party_files_are_read_and_their_extra_members_reported() {
    let unknown = fixture()["unknown"].clone();
    let name = unknown["name"].as_str().expect("name");
    let mut object = fixture()["document"].clone();
    object[name] = unknown["value"].clone();
    let read = import_file("third-party.JSON", &serde_json::to_vec(&object).expect("json")).expect("import json");
    assert_eq!((read.snapshot, read.ignored), (document(), vec![name.to_string()]));
    let archive = third_party_zip(&[(&member(), fixture()["dsl"].as_str().expect("dsl").as_bytes()), (name, b"extra")]);
    let read = import_file("third-party.zip", &archive).expect("import zip");
    assert_eq!((read.snapshot, read.ignored), (document(), vec![name.to_string()]));
}

#[test]
fn unreadable_and_unknown_files_are_refused() {
    assert!(import_file("a.zip", b"not an archive").is_err());
    assert!(import_file("a.zip", &third_party_zip(&[("other.txt", b"x")])).is_err());
    assert!(import_file("a.json", b"[").is_err());
    assert!(import_file("a.step", b"").is_err());
    assert!(export_file(&document(), "step").is_err());
}

#[test]
fn the_exported_text_is_the_document_text() {
    let file = export_file(&document(), "txt").expect("export");
    assert_eq!(std::str::from_utf8(&file.bytes).expect("utf-8"), fixture()["dsl"].as_str().expect("dsl"));
    assert_eq!(import_file("third-party.txt", fixture()["dsl"].as_str().expect("dsl").as_bytes()).expect("import txt").snapshot, document());
}
