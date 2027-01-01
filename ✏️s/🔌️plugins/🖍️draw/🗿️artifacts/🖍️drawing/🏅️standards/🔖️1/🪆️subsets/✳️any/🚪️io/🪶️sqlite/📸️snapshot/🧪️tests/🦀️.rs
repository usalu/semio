//! 🖍️ Native Draw semantic entities, exact words and actual owner I/O.
use semio_framework_test_fixtures::fixture_text;
use semio_framework_test_original_snapshot_owners as original_owners;
use pack::snapshot::ArtifactSqliteSnapshot as _;
use semio_s_artifact_draw_drawing_model::DRAWING_DOCUMENT_SCHEMA;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use store::io::IoPayload;
use store::sqlite_snapshot::{SqliteDatabaseLimits, SqliteSnapshotPhase, SnapshotEncoding, export_sqlite_database, import_sqlite_database};
fn dialect()->semio_framework_artifact_reference::ArtifactDialect {semio_framework_artifact_reference::ArtifactDialect{artifact_kind:"s.draw.drawing".into(),standard:"1".into(),subset:"*".into()}}
fn provider()->store::os_store::serialization::ArtifactSqliteSnapshotCodec{<DrawingSnapshot as ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot>::sqlite_snapshot_codec().expect("Draw snapshot must declare full semantic SQLite capability")}
fn fixture() -> serde_json::Value {
    serde_json::from_str(fixture_text!("../../../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json")).unwrap()
}
#[test]
fn sqlite_snapshot_draw_actual_io_declaration_capability(){let codec=semio_s_artifact_draw_drawing::io().native.codec;let p=codec.snapshot_sqlite.expect("actual Draw native declaration must publish semantic SQLite capability");assert_eq!(p.snapshot_type,Some(std::any::TypeId::of::<DrawingSnapshot>()));}
#[test]
fn sqlite_snapshot_draw_owned_complete_fields_both_native_encodings() {
    let snapshot: DrawingSnapshot = serde_json::from_value(fixture()["snapshot"].clone()).unwrap();
    let codec = provider();
    let dialect = dialect();
    let limits = SqliteDatabaseLimits::default();
    for encoding in [SnapshotEncoding::Binary, SnapshotEncoding::Text] {
        let payload = match encoding {
            SnapshotEncoding::Binary => IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&snapshot)),
            SnapshotEncoding::Text => IoPayload::Text(pack::snapshot::ArtifactDsl::print_dsl(&snapshot)),
        };
        let database = original_owners::with_sqlite_recipient(limits, &mut |_| true, |control| {
            original_owners::export_sqlite(&codec, DRAWING_DOCUMENT_SCHEMA, &dialect, &payload, control)
        }).unwrap().value;
        assert_eq!(database.table("draw_layer").unwrap().rows.len(), 8);
        assert_eq!(database.table("draw_segment").unwrap().rows.len(), 6);
        let result = original_owners::with_sqlite_recipient(limits, &mut |_| true, |control| {
            original_owners::import_sqlite(&codec, DRAWING_DOCUMENT_SCHEMA, &dialect, database, encoding, control)
        }).unwrap().value;
        let restored = match result {
            IoPayload::Binary(bytes) => pack::snapshot::ArtifactPack::decode_pack(&bytes).unwrap(),
            IoPayload::Text(text) => pack::snapshot::ArtifactDsl::parse_dsl(&text).unwrap(),
        };
        assert_eq!(snapshot, restored);
    }
}
#[test]
fn sqlite_snapshot_draw_exact_foreign_dialect_and_initial_cancellation() {
    let codec = provider();
    let snapshot: DrawingSnapshot = serde_json::from_value(fixture()["snapshot"].clone()).unwrap();
    let payload = IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&snapshot));
    let mut foreign = dialect();
    foreign.artifact_kind = "s.stdio.semio".into();
    let limits = SqliteDatabaseLimits::default();
    let rejected = original_owners::with_sqlite_recipient(limits, &mut |_| true, |control| {
        original_owners::export_sqlite(&codec, DRAWING_DOCUMENT_SCHEMA, &foreign, &payload, control)
    });
    assert_eq!(rejected.unwrap_err().cause.kind(), semio_framework_value::ValueRefusalKind::UnsupportedOwner);
    let mut first_checkpoint = None;
    let cancelled = original_owners::with_sqlite_recipient(limits, &mut |progress| {
        first_checkpoint = Some((progress.phase, progress.completed));
        false
    }, |control| {
        original_owners::export_sqlite(&codec, DRAWING_DOCUMENT_SCHEMA, &dialect(), &payload, control)
    });
    assert!(cancelled.is_err());
    assert_eq!(first_checkpoint, Some((SqliteSnapshotPhase::DecodeNative, 0)));
}

fn assert_draw_words(database:&store::sqlite_snapshot::SqliteDatabase,word:u64){
 let scalars=&database.table("draw_scalar").unwrap().rows;assert!(scalars.len()>100);for row in scalars{assert_eq!(row.integer(2).unwrap() as u64,word);}
 let layers=&database.table("draw_layer").unwrap().rows;assert_eq!(layers.len(),8);let kinds=layers.iter().map(|row|row.text(4).unwrap()).collect::<std::collections::BTreeSet<_>>();assert_eq!(kinds.len(),7);assert_eq!(database.table("draw_segment").unwrap().rows.len(),6);
}
#[semio_framework_async_macros::async_test]
async fn sqlite_snapshot_draw_every_scalar_word_typed_file_and_erased_native_io(){
 use {semio_os_kernel::io::register_native_snapshot_codec,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId,semio_os_kernel::io::io_mechanism::io_export_sqlite_snapshot,semio_os_kernel::io::io_mechanism::io_import_sqlite_snapshot};
 use std::{io::Write,process::{Command,Stdio}};
 let fixture=fixture();let finite:DrawingSnapshot=serde_json::from_value(fixture["snapshot"].clone()).unwrap();
 let limits=SqliteDatabaseLimits::default();let original=original_owners::with_sqlite_recipient(limits,&mut |_|true,|sqlite_control|finite.to_sqlite_database(sqlite_control)).unwrap();let bytes=export_sqlite_database(&original,limits,&mut |_|true).unwrap();
 let native=Dialect{artifact_kind:"s.draw.drawing",standard:StandardId("1"),subset:SubsetId("*")};register_native_snapshot_codec(native,semio_s_artifact_draw_drawing::io().native.codec).unwrap();let coordinate=native.into();let codec=provider();
 let edit=r#"import {Database} from 'bun:sqlite';const word=BigInt('0x'+process.argv.at(-1));const view=new DataView(new ArrayBuffer(8));view.setBigUint64(0,word);const value=view.getFloat64(0),exponent=(word>>52n)&2047n,fraction=word&((1n<<52n)-1n),kind=exponent!==2047n?'finite':fraction!==0n?'nan':word>>63n===0n?'positiveInfinity':'negativeInfinity';const db=Database.deserialize(new Uint8Array(await Bun.stdin.arrayBuffer()));if(db.query('PRAGMA integrity_check').get().integrity_check!=='ok'||db.query('PRAGMA foreign_key_check').all().length)throw Error('integrity');db.query('UPDATE draw_scalar SET value=?,bits=?,class=?').run(kind==='nan'?null:value,BigInt.asIntN(64,word),kind);if(db.query('SELECT count(*) AS count FROM draw_scalar').get().count<=100||db.query('SELECT DISTINCT printf("%016x",bits) AS word FROM draw_scalar').all().some(row=>row.word!==process.argv.at(-1)))throw Error('word projection');await Bun.write(Bun.stdout,db.serialize());db.close();"#;
 for value in fixture["ieeeWords"].as_array().unwrap(){let hex=value.as_str().unwrap();let word=u64::from_str_radix(hex,16).unwrap();let mut child=Command::new("bun").args(["-e",edit,hex]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();child.stdin.take().unwrap().write_all(&bytes).unwrap();let output=child.wait_with_output().unwrap();assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));let database=import_sqlite_database(&output.stdout,limits,&mut |_|true).unwrap();let snapshot=original_owners::with_sqlite_recipient(limits,&mut |_|true,|sqlite_control|DrawingSnapshot::from_sqlite_database(&database, sqlite_control)).unwrap();assert_draw_words(&original_owners::with_sqlite_recipient(limits,&mut |_|true,|sqlite_control|snapshot.to_sqlite_database(sqlite_control)).unwrap(),word);
  for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text]{let file=async{let original_file_dialect=&coordinate;let original_file_input=&snapshot;let original_file_encoding=encoding;let original_file_limits=limits;let original_file_progress:&mut dyn FnMut(semio_os_kernel::sqlite_snapshot::SqliteSnapshotProgress)->bool=&mut |_|true;semio_os_kernel::io::testing::with_snapshot_file_decoding(semio_os_kernel::io::testing::ORIGINAL_FILE_CALLER,original_file_limits,original_file_progress,async|sqlite_control,native_owner|io_export_sqlite_snapshot(original_file_dialect,original_file_input,original_file_encoding,sqlite_control,native_owner).await).await}.await.unwrap().value;assert!(file.starts_with(b"SQLite format 3\0"));let restored=async{let original_file_dialect=&coordinate;let original_file_input=&file;let original_file_limits=limits;let original_file_progress:&mut dyn FnMut(semio_os_kernel::sqlite_snapshot::SqliteSnapshotProgress)->bool=&mut |_|true;semio_os_kernel::io::testing::with_snapshot_file_encoding(semio_os_kernel::io::testing::ORIGINAL_FILE_CALLER,original_file_limits,original_file_progress,async|sqlite_control,native_owner|io_import_sqlite_snapshot::<DrawingSnapshot>(original_file_dialect,original_file_input,sqlite_control,native_owner).await).await}.await.unwrap().value;assert_draw_words(&original_owners::with_sqlite_recipient(limits,&mut |_|true,|sqlite_control|restored.to_sqlite_database(sqlite_control)).unwrap(),word);
   let payload = original_owners::with_sqlite_recipient(limits, &mut |_| true, |control| {
       original_owners::import_sqlite(&codec, DRAWING_DOCUMENT_SCHEMA, &dialect(), database.clone(), encoding, control)
   }).unwrap().value;
   let exported = original_owners::with_sqlite_recipient(limits, &mut |_| true, |control| {
       original_owners::export_sqlite(&codec, DRAWING_DOCUMENT_SCHEMA, &dialect(), &payload, control)
   }).unwrap().value;
   assert_draw_words(&exported, word);
  }
 }
}

#[test]
fn sqlite_pattern_fill_and_stroke_opacity_are_independent() {
 let fixture=fixture();let limits=SqliteDatabaseLimits::default();
 for case in fixture["patternOpacityCases"].as_array().unwrap(){
  let mut value=fixture["snapshot"].clone();
  let mut fill=serde_json::json!({"kind":"pattern","asset":"","width":2.0,"height":3.0,"transform":[1.0,0.0,0.0,1.0,0.0,0.0]});
  let mut stroke=fill.clone();
  if !case["fill"].is_null(){fill["opacity"]=case["fill"].clone();}
  if !case["stroke"].is_null(){stroke["opacity"]=case["stroke"].clone();}
  value["layers"][0]["attributes"]["fill"]=fill;
  value["layers"][0]["attributes"]["stroke"]["paint"]=stroke;
  let snapshot:DrawingSnapshot=serde_json::from_value(value).unwrap();
  let database=original_owners::with_sqlite_recipient(limits,&mut |_|true,|control|snapshot.to_sqlite_database(control)).unwrap();
  let restored=original_owners::with_sqlite_recipient(limits,&mut |_|true,|control|DrawingSnapshot::from_sqlite_database(&database,control)).unwrap();
  assert_eq!(snapshot,restored,"{case}");
 }
}
