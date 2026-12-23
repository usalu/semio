use super::export_file;
use crate::standards::v1::subsets::any::schema::snapshot::SSpaceSnapshot;
use semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::{decode_document_archive, document_archive_member};
use std::io::{Cursor, Read};

const FIXTURE: &str = include_str!("../🧫️fixtures/🔣️.json");

fn fixture() -> serde_json::Value {
    serde_json::from_str(FIXTURE).expect("fixture")
}

fn document() -> SSpaceSnapshot {
    semio_framework_value::FromValue::from_value(semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&fixture()["document"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture json"))).expect("fixture document")
}

#[test]
fn serde_json_reads_the_json_export() {
    let file = export_file(&document(), "json").expect("export");
    assert_eq!(file.name, "space-index.json");
    let value: serde_json::Value = serde_json::from_slice(&file.bytes).expect("third-party JSON");
    assert_eq!(value, fixture()["document"]);
}

#[test]
fn the_text_export_reads_back_exactly() {
    let file = export_file(&document(), "txt").expect("export");
    let text = std::str::from_utf8(&file.bytes).expect("utf-8");
    assert_eq!(<SSpaceSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text).expect("parse"), document());
}

#[test]
fn the_zip_crate_reads_the_zip_export_and_it_reads_back_exactly() {
    let file = export_file(&document(), "zip").expect("export");
    assert_eq!(decode_document_archive::<SSpaceSnapshot>(&file.bytes).expect("decode"), document());
    let mut archive = zip::ZipArchive::new(Cursor::new(file.bytes)).expect("third-party zip");
    let mut text = String::new();
    archive.by_name(&document_archive_member::<SSpaceSnapshot>()).expect("DSL member").read_to_string(&mut text).expect("utf-8");
    assert_eq!(text.into_bytes(), export_file(&document(), "txt").expect("export").bytes);
    let mut rendition = String::new();
    archive.by_name("snapshot.json").expect("JSON member").read_to_string(&mut rendition).expect("utf-8");
    assert_eq!(serde_json::from_str::<serde_json::Value>(&rendition).expect("JSON"), fixture()["document"]);
    assert_eq!(archive.len(), 2);
}

#[test]
fn unknown_formats_are_refused() {
    assert!(export_file(&document(), "step").is_err());
}

#[semio_framework_async_macros::async_test]
async fn every_export_composer_writes_the_exported_file() {
    use crate::standards::v1::subsets::any::io::{export_stdio_kinds, io_registry};
    let source = [semio_plugin::io::ErasedComposeSource { dialect: semio_framework_artifact_reference::Dialect { artifact_kind: "s.space.space", standard: semio_framework_artifact_reference::StandardId("1"), subset: semio_framework_artifact_reference::SubsetId("*") }, payload: semio_plugin::io::IoPayload::Binary(<SSpaceSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&document()).expect("pack")) }];
    let written: Vec<String> = io_registry::entries().iter().map(|entry| entry.writes.artifact_kind.trim_start_matches("s.").to_string()).collect();
    assert_eq!(written, export_stdio_kinds());
    for entry in io_registry::entries() {
        let format = entry.writes.artifact_kind.trim_start_matches("s.stdio.");
        let composed = (entry.compose)(&source).await.expect("compose");
        let semio_plugin::io::IoPayload::Binary(bytes) = composed.payload else { panic!("binary payload") };
        assert_eq!(bytes, export_file(&document(), format).expect("export").bytes, "{format}");
    }
}
