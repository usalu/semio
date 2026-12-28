//! 📼️ The bytes every persisted encoding writes for one shared set of drawings, compared with their record; only the ignored recording test writes it.
use pack::snapshot::{ArtifactDsl, ArtifactPack, ArtifactSqliteSnapshot};
use semio_framework_test_original_snapshot_owners as original_owners;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use serde_json::{json, Map, Value};
use std::io::Write;
use store::sqlite_snapshot::{export_sqlite_database, SqliteDatabaseLimits};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../../");
const SET: &str = "🚪️io/🧪️tests/🧫️fixtures/🧾️recorded-bytes/🔣️.json";
const RECORD: &str = "🚪️io/🧪️tests/🧫️fixtures/🧾️recorded-bytes/📼️.json";

fn read(path: &str) -> Value {
    serde_json::from_str(&std::fs::read_to_string(format!("{ROOT}{path}")).unwrap_or_else(|error| panic!("{path}: {error}"))).unwrap()
}

fn entry(bytes: &[u8]) -> Value {
    json!({ "sha256": semio_framework_hash::sha256_hex(bytes), "hex": semio_framework_hash::hex_lower(bytes) })
}

/// 🧾️ The four encodings of one drawing, each proven to read back as the drawing where it has a reader here.
fn encodings(name: &str, snapshot: &DrawingSnapshot) -> Value {
    let canonical = semio_framework_pack_json::to_json_string(snapshot);
    let text = ArtifactDsl::print_dsl(snapshot);
    let binary = ArtifactPack::encode_pack(snapshot);
    assert_eq!(&<DrawingSnapshot as ArtifactDsl>::parse_dsl(&text).unwrap(), snapshot, "{name}: text");
    assert_eq!(&<DrawingSnapshot as ArtifactPack>::decode_pack(&binary).unwrap(), snapshot, "{name}: binary");
    let limits = SqliteDatabaseLimits::default();
    let database = original_owners::with_sqlite_recipient(limits, &mut |_| true, |control| snapshot.to_sqlite_database(control)).unwrap().value;
    let sqlite = export_sqlite_database(&database, limits, &mut |_| true).unwrap();
    json!({ "canonicalJson": entry(canonical.as_bytes()), "text": entry(text.as_bytes()), "binary": entry(&binary), "sqlite": entry(&sqlite) })
}

fn current() -> Value {
    let mut drawings = Map::new();
    for row in read(SET)["drawings"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let document = read(row["fixture"].as_str().unwrap()).pointer(row["pointer"].as_str().unwrap()).unwrap().clone();
        drawings.insert(name.to_string(), encodings(name, &serde_json::from_value(document).unwrap()));
    }
    Value::Object(drawings)
}

#[test]
fn persisted_encodings_keep_their_recorded_bytes() {
    let recorded = read(RECORD);
    let current = current();
    assert_eq!(recorded.as_object().unwrap().keys().collect::<Vec<_>>(), current.as_object().unwrap().keys().collect::<Vec<_>>());
    for (name, encodings) in current.as_object().unwrap() {
        for (encoding, value) in encodings.as_object().unwrap() {
            assert_eq!(value["sha256"], recorded[name][encoding]["sha256"], "{name}: {encoding} digest");
            assert_eq!(value["hex"], recorded[name][encoding]["hex"], "{name}: {encoding} bytes");
        }
    }
}

/// ⏺️ Writes the record once; an existing record is never replaced, a changed layout is edited by hand.
#[test]
#[ignore = "records the bytes: run once with --ignored before a layout changes"]
fn record_persisted_encodings() {
    let text = serde_json::to_string_pretty(&current()).unwrap();
    let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(format!("{ROOT}{RECORD}")).expect("the record exists and is not replaced");
    file.write_all(text.as_bytes()).unwrap();
}
