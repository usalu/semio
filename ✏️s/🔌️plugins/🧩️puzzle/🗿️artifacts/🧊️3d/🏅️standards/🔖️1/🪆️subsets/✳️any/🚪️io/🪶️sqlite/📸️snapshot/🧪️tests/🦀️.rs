//! 🧊️ Exact Native capability and controlled Scale laws precede semantic owner mounting.
use ::semio_os_kernel::os_store::serialization::{ArtifactStoreSnapshot as _,ArtifactSqliteSnapshotHost as _};
use semio_s_artifact_puzzle_3d_model::snapshot::Puzzle3dSnapshot;
use semio_s_artifact_puzzle_3d_model::*;
use store::snapshot::{ArtifactDsl,ArtifactPack,ArtifactSqliteSnapshot};
use semio_s_artifact_puzzle_3d_editor_snapshot::Puzzle3dPlaySnapshot;

fn words() -> Vec<u64> {
    let corpus: serde_json::Value = serde_json::from_str(std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json")).expect("committed test data reads").as_str()).unwrap();
    corpus["binary64Bits"].as_array().unwrap().iter().map(|v| u64::from_str_radix(v.as_str().unwrap(), 16).unwrap()).collect()
}
fn specimen(word: u64) -> Puzzle3dSnapshot {
    let f = f64::from_bits(word);
    let mut s = Puzzle3dSnapshot::default();
    s.schema = String::new();
    s.domain = "literal\0😀".into();
    s.objects.push(Puzzle3dObject { representation_id: Some("representation-😀".into()),
        id: String::new(),
        label: Some(String::new()),
        object_kind: Some("unresolved".into()),
        anchor: Puzzle3dObjectAnchor::Derived,
        origin: [f; 3],
        orientation: Some([f; 4]),
        scale: Some(Puzzle3dScale::Uniform(f)),
        mesh_url: Some(String::new()),
        vortices: vec![Puzzle3dVortex { id: String::new(), vortex_kind: None, label: Some(String::new()), position: [f; 3], direction: Some([f; 3]), radius: Some(f), hidden: false, locked: true }],
        hidden: false,
        locked: true,
    });
    s.target_volumes.push(Puzzle3dTargetVolume { id: String::new(), origin: [f; 3], orientation: Some([f; 4]), scale: Some(Puzzle3dScale::Vec3([f; 3])), hidden: true, locked: false });
    s.references.push(Puzzle3dReference { id: String::new(), source: Puzzle3dReferenceSource { url: "literal\0!@/😀".into(), media_kind: Some(String::new()) }, origin: [f; 3], width_world: f, hidden: false, locked: true });
    s.attractions.push(Puzzle3dAttraction { id: String::new(), attracting: "unresolved\0😀".into(), attracted: String::new(), gap: f, shift: f, rise: f, rotation: f, turn: f, tilt: f, x: f, y: f });
    s.meta.kind_compatibility = [Puzzle3dCompatSpecificity::General, Puzzle3dCompatSpecificity::Object, Puzzle3dCompatSpecificity::Attraction, Puzzle3dCompatSpecificity::Cable, Puzzle3dCompatSpecificity::Vortex]
        .into_iter()
        .map(|specificity| Puzzle3dKindCompatibility { source: String::new(), target: "unresolved".into(), bidirectional: false, important: true, specificity, id: Some("rule-α".into()) })
        .collect();
    s.meta.kind_catalogs = Some(Puzzle3dKindCatalogs {
        objects: vec![Puzzle3dCatalogObjectKind {
            id: String::new(),
            name: "name\0😀".into(),
            label: String::new(),
            description: "description".into(),
            icon: String::new(),
            image: String::new(),
            unit: String::new(),
            variant: Some("Slotted façade".into()),
            is_abstract: true,
            base_kinds: vec![String::new(), "unresolved".into()],
            representations: vec![Puzzle3dRepresentation { id: String::new(), name: String::new(), url: String::new(), mime: String::new(), tags: vec![String::new(), String::new()], lod: Some(String::new()), description: String::new(), attributes: vec![Puzzle3dAttribute { id: String::new(), key: "fabrication".into(), value: "Laser-cut".into(), definition: Some("manufacturing-step".into()) }] }],
            vortices: vec![Puzzle3dCatalogVortexTemplate {
                id: String::new(),
                name: String::new(),
                label: String::new(),
                description: String::new(),
                icon: String::new(),
                vortex_kind: Some(String::new()),
                point: [f; 3],
                direction: [f; 3],
                t: Some(f),
                mandatory: Some(false),
                radius: Some(f),
            }],
            attributes: vec![Puzzle3dAttribute { id: String::new(), key: String::new(), value: "value\0😀".into(), definition: Some(String::new()) }],
            authors: vec![Puzzle3dAuthor { id: String::new(), name: String::new(), email: String::new(), role: Some(String::new()), rank: Some(i32::MIN) }],
        }],
        vortices: vec![Puzzle3dCatalogVortexKind {
            id: String::new(),
            code: Some(String::new()),
            name: Some("Hinge socket".into()),
            label: Some(String::new()),
            order: Some(i32::MAX),
            compatible_with: vec![String::new(), "unresolved".into()],
            description: String::new(),
            icon: String::new(),
            color: String::new(),
            default_cable_kind: String::new(),
        }],
        cables: vec![Puzzle3dCatalogCableKind { id: String::new(), label: String::new(), name: String::new(), default_attraction_kind: String::new() }],
        attractions: vec![Puzzle3dCatalogAttractionKind { id: String::new(), label: String::new(), name: String::new() }],
    });
    s
}

#[test]
fn sqlite_snapshot_puzzle3d_actual_typed_bare_capability_is_present() {
    assert!(<Puzzle3dSnapshot as ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot>::sqlite_snapshot_codec().is_some());
}
#[test]
fn sqlite_snapshot_puzzle3d_actual_play_bare_capability_is_present() {
    assert!(<Puzzle3dPlaySnapshot as ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot>::sqlite_snapshot_codec().is_some());
}
#[test]
fn sqlite_snapshot_puzzle3d_native_typed_text_and_pack_preserve_every_word() {
    for word in words() {
        let s = specimen(word);
        let text = s.print_dsl();
        assert_eq!(Puzzle3dSnapshot::parse_dsl(&text).unwrap().print_dsl(), text);
        let pack = s.encode_pack_with(&store::PackEncodeOptions::default()).unwrap();
        assert_eq!(Puzzle3dSnapshot::decode_pack(&pack).unwrap().print_dsl(), text);
    }
}
#[test]
fn sqlite_snapshot_puzzle3d_play_text_preserves_the_actual_typed_snapshot() {
    for word in words() {
        let s = specimen(word);
        let pack = s.encode_pack_with(&store::PackEncodeOptions::default()).unwrap();
        let p = Puzzle3dPlaySnapshot::decode_pack(&pack).unwrap();
        let text = p.print_dsl();
        let out = Puzzle3dPlaySnapshot::parse_dsl(&text).unwrap();
        assert_eq!(out.typed().print_dsl(), s.print_dsl());
    }
}
#[test]
fn sqlite_snapshot_puzzle3d_declared_json_preserves_every_word() {
    for word in words() {
        let s = specimen(word);
        let bytes = semio_s_artifact_puzzle_3d_io::export::serializers::artifacts::json::v_rfc8259::any::serialize_bytes(&s).unwrap();
        let independent:serde_json::Value=serde_json::from_slice(&bytes).expect("independent declared JSON parse");
        assert_registered_json_route(&s,&independent);
        let out = semio_s_artifact_puzzle_3d_io::import::deserializers::artifacts::json::v_rfc8259::any::deserialize_bytes(&bytes).unwrap();
        assert_eq!(out.print_dsl(), s.print_dsl());
    }
}
#[test]
fn sqlite_snapshot_puzzle3d_controlled_scale_has_real_metadata_and_both_variants() {
    for word in words() {
        let f = f64::from_bits(word);
        for s in [Puzzle3dScale::Uniform(f), Puzzle3dScale::Vec3([f; 3])] {
            let mut callback = |_| true;
            let mut output = semio_framework_value::NativeEncodeControl::new(4096, &mut callback);
            <Puzzle3dScale as semio_framework_dsl_record::DslField>::shape_controlled(&mut output).unwrap();
            let value = <Puzzle3dScale as semio_framework_dsl_record::DslField>::to_value_controlled(&s, &mut output).unwrap();
            let mut callback = |_| true;
            let mut input = semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(4096, &mut callback);
            let out = <Puzzle3dScale as semio_framework_dsl_record::DslField>::from_value_controlled(&value, &mut input).unwrap();
            match (s, out) {
                (Puzzle3dScale::Uniform(a), Puzzle3dScale::Uniform(b)) => assert_eq!(a.to_bits(), b.to_bits()),
                (Puzzle3dScale::Vec3(a), Puzzle3dScale::Vec3(b)) => assert_eq!(a.map(f64::to_bits), b.map(f64::to_bits)),
                _ => panic!("Scale variant changed"),
            }
        }
    }
}

fn independent_puzzle3_edit(bytes: &[u8], edit: &str) -> Vec<u8> {
    use std::io::Write;
    let corpus: serde_json::Value = serde_json::from_str(std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json")).expect("committed test data reads").as_str()).unwrap();
    let script = r#"import{Database}from'bun:sqlite';const db=Database.deserialize(await Bun.stdin.bytes());if(db.query('PRAGMA integrity_check').get().integrity_check!=='ok'||db.query('PRAGMA foreign_key_check').all().length)throw Error('SQLite integrity');const counts=JSON.parse(process.argv[1]);for(const[name,count]of Object.entries(counts)){if(db.query('SELECT count(*) AS n FROM '+name).get().n!==count)throw Error(name+' count');}if(process.argv[2])db.exec(process.argv[2]);process.stdout.write(db.serialize());"#;
    let mut child =
        std::process::Command::new("bun").args(["--eval", script, &corpus["nativeTableRowCounts"].to_string(), edit]).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(bytes).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    output.stdout
}
#[test]
fn sqlite_snapshot_puzzle3d_all23_tables_physical_oracle_and_edit_reconstruct_all_words() {
    use store::sqlite_snapshot::*;
    use store::os_store::serialization::ArtifactSqliteSnapshotHost;
    for word in words() {
        let expected = specimen(word);
        let mut cb = |_| true;
        let mut control = SqliteSnapshotControl::new(&mut cb, SqliteDatabaseLimits::default());
        let database = expected.to_sqlite_database(&mut control).unwrap();
        assert_eq!(database.tables.len(), 24);
        assert_eq!(database.tables.iter().map(|t| t.rows.len()).sum::<usize>(), 30);
        let bytes = export_sqlite_database(&database, SqliteDatabaseLimits::default(), &mut |_| true).unwrap();
        let edited = independent_puzzle3_edit(&bytes, "UPDATE puzzle3_document SET domain='independent'; UPDATE puzzle3_reference_source SET url='unresolved!@/';");
        let database = import_sqlite_database(&edited, SqliteDatabaseLimits::default(), &mut |_| true).unwrap();
        let actual = Puzzle3dSnapshot::from_sqlite_database(&database, &mut control).unwrap();
        let mut expected = expected;
        expected.domain = "independent".into();
        expected.references[0].source.url = "unresolved!@/".into();
        assert_eq!(actual.print_dsl(), expected.print_dsl());
    }
}
#[test]
fn sqlite_snapshot_puzzle3d_independently_edited_malformed_graphs_are_rejected() {
    use store::sqlite_snapshot::*;
    use store::os_store::serialization::ArtifactSqliteSnapshotHost;
    let mut cb = |_| true;
    let mut control = SqliteSnapshotControl::new(&mut cb, SqliteDatabaseLimits::default());
    let database = specimen(0).to_sqlite_database(&mut control).unwrap();
    let bytes = export_sqlite_database(&database, SqliteDatabaseLimits::default(), &mut |_| true).unwrap();
    let corpus: serde_json::Value = serde_json::from_str(std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json")).expect("committed test data reads").as_str()).unwrap();
    for edit in corpus["nativeMalformedSql"].as_array().unwrap() {
        let file = independent_puzzle3_edit(&bytes, edit.as_str().unwrap());
        match import_sqlite_database(&file, SqliteDatabaseLimits::default(), &mut |_| true) {
            Err(_) => {}
            Ok(database) => assert!(Puzzle3dSnapshot::from_sqlite_database(&database, &mut control).is_err(), "{}", edit),
        }
    }
}
#[test]
fn sqlite_snapshot_puzzle3d_actual_typed_and_play_erased_codecs_keep_all23_domain_tables() {
    use store::sqlite_snapshot::*;
    let dialect = semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.puzzle.puzzle3d".into(), standard: "1".into(), subset: "*".into() };
    for word in words() {
        let value = specimen(word);
        for codec in [<Puzzle3dSnapshot as ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot>::sqlite_snapshot_codec().unwrap(), <Puzzle3dPlaySnapshot as ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot>::sqlite_snapshot_codec().unwrap()] {
            for encoding in [SnapshotEncoding::Binary, SnapshotEncoding::Text] {
                let payload = match encoding {
                    SnapshotEncoding::Binary => store::io_schema::IoPayload::Binary(value.encode_pack()),
                    SnapshotEncoding::Text => store::io_schema::IoPayload::Text(value.print_dsl()),
                };
                let database = original_owners::export_sqlite(&codec, PUZZLE_3D_SCHEMA, &dialect, &payload, &mut SqliteSnapshotControl::new(&mut |_| true, SqliteDatabaseLimits::default())).unwrap().value;
                assert_eq!(database.tables.len(), 24);
                let output = original_owners::import_sqlite(&codec, PUZZLE_3D_SCHEMA, &dialect, database, encoding, &mut SqliteSnapshotControl::new(&mut |_| true, SqliteDatabaseLimits::default())).unwrap().value;
                let actual = match output {
                    store::io_schema::IoPayload::Binary(bytes) => Puzzle3dSnapshot::decode_pack(&bytes).unwrap(),
                    store::io_schema::IoPayload::Text(text) => Puzzle3dSnapshot::parse_dsl(&text).unwrap(),
                };
                assert_eq!(actual.print_dsl(), value.print_dsl());
            }
        }
    }
}

#[test]
fn sqlite_snapshot_puzzle3d_exact_rows_and_all_four_interior_copy_phases() {
    use store::sqlite_snapshot::*;
    use store::os_store::serialization::ArtifactSqliteSnapshotHost;
    let small = specimen(0);
    let exact = SqliteDatabaseLimits { max_rows: 30, ..Default::default() };
    let short = SqliteDatabaseLimits { max_rows: 29, ..Default::default() };
    let mut cb = |_| true;
    assert!(original_owners::with_sqlite_recipient(exact,&mut cb,|sqlite_control|small.to_sqlite_database(sqlite_control)).is_ok());
    assert!(original_owners::with_sqlite_recipient(short,&mut cb,|sqlite_control|small.to_sqlite_database(sqlite_control)).is_err());
    let payload = store::io_schema::IoPayload::Binary(small.encode_pack());
    assert!(original_owners::decode_native::<Puzzle3dSnapshot>(&payload, &mut SqliteSnapshotControl::new(&mut cb, short)).is_err());
    assert!(original_owners::encode_native(&small, SnapshotEncoding::Binary, &mut SqliteSnapshotControl::new(&mut cb, short)).is_err());
    let mut large = small;
    large.meta.kind_catalogs.as_mut().unwrap().objects[0].description = "引用😀".repeat(20000);
    let database = original_owners::with_sqlite_recipient(Default::default(),&mut cb,|sqlite_control|large.to_sqlite_database(sqlite_control)).unwrap();
    let payload = store::io_schema::IoPayload::Binary(large.encode_pack());
    for phase in [SqliteSnapshotPhase::ProjectSnapshot, SqliteSnapshotPhase::ReconstructSnapshot, SqliteSnapshotPhase::DecodeNative, SqliteSnapshotPhase::EncodeNative] {
        let mut hit = false;
        let mut callback = |p: SqliteSnapshotProgress| {
            if p.phase == phase && p.total >= 65536 && p.completed >= 65536 && p.completed < p.total {
                hit = true;
                false
            } else {
                true
            }
        };
        let mut control = SqliteSnapshotControl::new(&mut callback, Default::default());
        let rejected = match phase {
            SqliteSnapshotPhase::ProjectSnapshot => large.to_sqlite_database(&mut control).is_err(),
            SqliteSnapshotPhase::ReconstructSnapshot => Puzzle3dSnapshot::from_sqlite_database(&database, &mut control).is_err(),
            SqliteSnapshotPhase::DecodeNative => original_owners::decode_native::<Puzzle3dSnapshot>(&payload, &mut control).is_err(),
            SqliteSnapshotPhase::EncodeNative => original_owners::encode_native(&large, SnapshotEncoding::Binary, &mut control).is_err(),
            _ => unreachable!(),
        };
        assert!(rejected);
        assert!(hit, "{:?}", phase);
    }
}

mod populated_public_owner {
use super::*;use semio_plugin_reactor_app::__semio_dispatch_PluginApp;use semio_plugin::plugin_app_close_prelude::*;use store::sqlite_snapshot::{SnapshotEncoding,SqliteDatabaseLimits};
semio_framework_dispatch_macros::dyn_enum_close! {
/// 🗃️ Actual owner editor/viewer app wrappers for public I/O registration.
pub enum PublicApps: PluginApp {Editor(VcsArtifactApp<EditorApp<semio_s_artifact_puzzle_3d_editor::Puzzle3dPlayApp>>),Viewer(VcsArtifactApp<ViewerApp<semio_s_artifact_puzzle_3d_viewer::Puzzle3dViewer>>),}
}
struct PublicOwned(Option<Puzzle3dSnapshot>);impl PublicOwned{fn new(value:Puzzle3dSnapshot)->Self{Self(Some(value))}fn get(&self)->&Puzzle3dSnapshot{self.0.as_ref().unwrap()}}impl Drop for PublicOwned{fn drop(&mut self){if let Some(value)=self.0.take(){<Puzzle3dSnapshot as store::os_store::serialization::ArtifactSqliteSnapshotHost>::retire_sqlite_snapshot(value);}}}
fn exact(a:&Puzzle3dSnapshot,b:&Puzzle3dSnapshot){use semio_framework_value::{DslValue,Number,ToValue};fn same(a:&DslValue,b:&DslValue){match(a,b){(DslValue::Number(Number::Float(a)),DslValue::Number(Number::Float(b)))=>assert_eq!(a.to_bits(),b.to_bits()),(DslValue::Array(a),DslValue::Array(b))=>{assert_eq!(a.len(),b.len());for(a,b)in a.iter().zip(b){same(a,b);}},(DslValue::Object(a),DslValue::Object(b))=>{assert_eq!(a.len(),b.len());for((ka,a),(kb,b))in a.iter().zip(b){assert_eq!(ka,kb);same(a,b);}},_=>assert_eq!(a,b)}}same(&a.to_value(),&b.to_value());}

#[test]
fn sqlite_snapshot_puzzle3d_declared_txt_preserves_complete_fields_and_every_word() {
    use semio_s_artifact_puzzle_3d_io::{export::serializers::artifacts::txt::v_utf_8::any::serialize_bytes, import::deserializers::artifacts::txt::v_utf_8::any::deserialize_bytes};
    use store::{os_store::serialization::ArtifactSqliteSnapshotHost, sqlite_snapshot::*};
    let corpus: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json")).unwrap()).unwrap();
    assert_eq!(corpus["textCarrier"]["encoding"], "utf-8");
    for word in words() {
        let expected = PublicOwned::new(specimen(word));
        assert_eq!(expected.get().domain, corpus["textCarrier"]["domain"].as_str().unwrap());
        let bytes = serialize_bytes(expected.get()).unwrap();
        assert_eq!(std::str::from_utf8(&bytes).unwrap(), expected.get().print_dsl());
        let actual = PublicOwned::new(deserialize_bytes(&bytes).unwrap());
        exact(actual.get(), expected.get());
        let mut accept = |_| true;
        let database = original_owners::with_sqlite_recipient(Default::default(), &mut accept, |control| actual.get().to_sqlite_database(control)).unwrap();
        let physical = export_sqlite_database(&database, Default::default(), &mut accept).unwrap();
        let independent = independent_puzzle3_edit(&physical, "");
        let database = import_sqlite_database(&independent, Default::default(), &mut accept).unwrap();
        let oracle = PublicOwned::new(original_owners::with_sqlite_recipient(Default::default(), &mut accept, |control| Puzzle3dSnapshot::from_sqlite_database(&database, control)).unwrap());
        exact(oracle.get(), expected.get());
        assert_eq!(serialize_bytes(oracle.get()).unwrap(), bytes);
    }
    for invalid in corpus["textCarrier"]["invalidHex"].as_array().unwrap() {
        let hex = invalid.as_str().unwrap();
        let bytes: Vec<u8> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap()).collect();
        assert!(deserialize_bytes(&bytes).is_err(), "{hex}");
    }
}

fn register(){semio_plugin::PluginBuilder::<semio_plugin::component::app::NeedsLabel, PublicApps>::new("puzzle").label(semio_plugin::LocalizedLabel::native("Populated public SQLite", "Befülltes öffentliches SQLite")).version("0.0.1").package_id("semio:puzzle").declare_artifact(semio_s_artifact_puzzle_3d::artifact::<PublicApps>()).try_build().unwrap();}
#[semio_framework_async_macros::async_test]
async fn sqlite_snapshot_puzzle3d_populated_actual_app_public_both_forms(){
use {semio_framework_artifact_reference::ArtifactDialect,store::io::io_mechanism::io_export_sqlite_snapshot,store::io::io_mechanism::io_import_sqlite_snapshot,store::io::io_mechanism::io_route};use store::io_schema::{IoFidelity,SQLITE_SNAPSHOT};
register();let dialect=ArtifactDialect{artifact_kind:"s.puzzle.puzzle3d".into(),standard:"1".into(),subset:"*".into()};let sqlite=ArtifactDialect::from(SQLITE_SNAPSHOT);for route in[io_route(&dialect,&sqlite,1).await.unwrap().value,io_route(&sqlite,&dialect,1).await.unwrap().value]{assert_eq!(route.hops.len(),1);assert_eq!(route.fidelity,IoFidelity::Exact);}
for word in words(){let expected=PublicOwned::new(specimen(word));for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let bytes=async{let original_file_dialect=&dialect;let original_file_input=expected.get();let original_file_encoding=encoding;let original_file_limits=SqliteDatabaseLimits::default();let original_file_progress:&mut dyn FnMut(store::sqlite_snapshot::SqliteSnapshotProgress)->bool=&mut |_|true;store::io::testing::with_snapshot_file_decoding(store::io::testing::ORIGINAL_FILE_CALLER,original_file_limits,original_file_progress,async|sqlite_control,native_owner|io_export_sqlite_snapshot(original_file_dialect,original_file_input,original_file_encoding,sqlite_control,native_owner).await).await}.await.unwrap().value;let actual=PublicOwned::new(async{let original_file_dialect=&dialect;let original_file_input=&bytes;let original_file_limits=SqliteDatabaseLimits::default();let original_file_progress:&mut dyn FnMut(store::sqlite_snapshot::SqliteSnapshotProgress)->bool=&mut |_|true;store::io::testing::with_snapshot_file_encoding(store::io::testing::ORIGINAL_FILE_CALLER,original_file_limits,original_file_progress,async|sqlite_control,native_owner|io_import_sqlite_snapshot::<Puzzle3dSnapshot>(original_file_dialect,original_file_input,sqlite_control,native_owner).await).await}.await.unwrap().value);exact(actual.get(),expected.get());assert_eq!((actual.get()).encode_pack(),(expected.get()).encode_pack());assert_eq!((actual.get()).print_dsl(),(expected.get()).print_dsl());}}
}
#[semio_framework_async_macros::async_test]
async fn sqlite_snapshot_puzzle3d_populated_public_independent_edit_retirement(){
use {semio_framework_artifact_reference::ArtifactDialect,store::io::io_mechanism::io_export_sqlite_snapshot,store::io::io_mechanism::io_import_sqlite_snapshot};use std::{io::Write,process::{Command,Stdio}};
register();let dialect=ArtifactDialect{artifact_kind:"s.puzzle.puzzle3d".into(),standard:"1".into(),subset:"*".into()};
for word in words(){let expected=PublicOwned::new(specimen(word));for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let bytes=async{let original_file_dialect=&dialect;let original_file_input=expected.get();let original_file_encoding=encoding;let original_file_limits=SqliteDatabaseLimits::default();let original_file_progress:&mut dyn FnMut(store::sqlite_snapshot::SqliteSnapshotProgress)->bool=&mut |_|true;store::io::testing::with_snapshot_file_decoding(store::io::testing::ORIGINAL_FILE_CALLER,original_file_limits,original_file_progress,async|sqlite_control,native_owner|io_export_sqlite_snapshot(original_file_dialect,original_file_input,original_file_encoding,sqlite_control,native_owner).await).await}.await.unwrap().value;
let script=r#"import{Database}from'bun:sqlite';const d=Database.deserialize(await Bun.stdin.bytes(),{safeIntegers:true});if(d.query('PRAGMA integrity_check').get().integrity_check!=='ok'||d.query('PRAGMA foreign_key_check').all().length)throw Error('integrity');if(d.query('SELECT COUNT(*) AS n FROM sqlite_schema WHERE type=\'table\'').get().n!==24n)throw Error('table census');const c=JSON.parse(process.argv[2]);for(const[name,count]of Object.entries(c.nativeTableRowCounts))if(d.query('SELECT COUNT(*) AS n FROM '+name).get().n!==BigInt(count))throw Error(name);const m=d.query('SELECT * FROM semio_snapshot').get();if(JSON.stringify(Object.keys(m))!==JSON.stringify(['id','artifact_kind','standard','subset','schema_version','native_encoding'])||m.id!==1n||m.schema_version!==1n)throw Error('completePublicMetadata');if(m.artifact_kind!=='s.puzzle.puzzle3d'||m.standard!=='1'||m.subset!=='*'||m.native_encoding!==process.argv[1])throw Error('metadata');d.query('UPDATE puzzle3_document SET domain=? WHERE id=1').run('independent 日本\u0000');await Bun.write(Bun.stdout,d.serialize());d.close();"#;
let mut child=Command::new("bun").args(["--eval",script,encoding.as_str(),&(serde_json::from_str::<serde_json::Value>(std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json")).expect("committed test data reads").as_str()).unwrap()).to_string()]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();child.stdin.take().unwrap().write_all(&bytes).unwrap();let out=child.wait_with_output().unwrap();assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));let actual=PublicOwned::new(async{let original_file_dialect=&dialect;let original_file_input=&out.stdout;let original_file_limits=SqliteDatabaseLimits::default();let original_file_progress:&mut dyn FnMut(store::sqlite_snapshot::SqliteSnapshotProgress)->bool=&mut |_|true;store::io::testing::with_snapshot_file_encoding(store::io::testing::ORIGINAL_FILE_CALLER,original_file_limits,original_file_progress,async|sqlite_control,native_owner|io_import_sqlite_snapshot::<Puzzle3dSnapshot>(original_file_dialect,original_file_input,sqlite_control,native_owner).await).await}.await.unwrap().value);let mut literal=specimen(word);literal.domain="independent 日本\0".into();let literal=PublicOwned::new(literal);exact(actual.get(),literal.get());assert_eq!((actual.get()).encode_pack(),(literal.get()).encode_pack());assert_eq!((actual.get()).print_dsl(),(literal.get()).print_dsl());}}
}
}

#[test]
fn sqlite_snapshot_puzzle3d_borrowed_scale_matches_neutral_list_shape() {
    let corpus: serde_json::Value = serde_json::from_str(std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json")).expect("committed test data reads").as_str()).unwrap();
    assert_eq!(corpus["scaleDsl"]["shape"], "list");
    assert_eq!(corpus["scaleDsl"]["item"], "float");
    let semio_framework_dsl_record::BorrowedShape::List(item) = <Puzzle3dScale as semio_framework_dsl_record::BorrowedDslField>::SHAPE else { panic!("Scale metadata lost its self-delimiting list") };
    assert!(matches!(item(), semio_framework_dsl_record::BorrowedShape::Float));
    for row in corpus["scaleDsl"]["invalidSamples"].as_array().unwrap() {
        let sample: Vec<f64> = serde_json::from_value(row.clone()).unwrap();
        let value = <Vec<f64> as semio_framework_dsl_record::DslField>::to_value(&sample);
        assert!(<Puzzle3dScale as semio_framework_dsl_record::DslField>::from_value(&value).is_err());
    }
    for row in corpus["scaleDsl"]["samples"].as_array().unwrap() {
        let sample: Vec<f64> = serde_json::from_value(row.clone()).unwrap();
        let scale = if sample.len() == 1 { Puzzle3dScale::Uniform(sample[0]) } else { Puzzle3dScale::Vec3([sample[0],sample[1],sample[2]]) };
        let value = <Puzzle3dScale as semio_framework_dsl_record::DslField>::to_value(&scale);
        assert_eq!(value, <Vec<f64> as semio_framework_dsl_record::DslField>::to_value(&sample));
    }
}

/// 🚏️ Executes the canonical native entry and independently encoded foreign carrier over every field.
fn assert_registered_json_route(source:&Puzzle3dSnapshot,expected:&serde_json::Value){
 use pack::snapshot::{ArtifactNativeSnapshot,NativeSnapshotInput,NativeSnapshotEncoding};
 use store::io::io_mechanism::{IoRunControl,IoEntryDirection};
 use store::io_schema::IoPayload;
 let entries=semio_s_artifact_puzzle_3d_io::routes::entries();
 let export=entries.iter().find(|entry|entry.direction==IoEntryDirection::Export&&entry.into.artifact_kind=="s.stdio.json").expect("canonical JSON export");
 let import=entries.iter().find(|entry|entry.direction==IoEntryDirection::Import&&entry.from.artifact_kind=="s.stdio.json").expect("canonical JSON import");
 let native=original_owners::with_encoding(|owner|source.encode_native_snapshot(NativeSnapshotEncoding::Binary,owner.native())).expect("original native carrier");
 let exported=original_owners::with_decoding(|owner|(export.run)(&native,&mut IoRunControl::decoding(owner.native(),original_owners::original_grant()))).expect("actual registered JSON export").value;
 let IoPayload::Text(exported)=exported else{panic!("canonical JSON entry preserves its text carrier")};let exported=exported.into_bytes();
 assert_eq!(&serde_json::from_slice::<serde_json::Value>(&exported).expect("independent registered JSON parse"),expected,"complete registered wire");
 let foreign=IoPayload::Binary(serde_json::to_vec(expected).expect("independent registered JSON encode"));
 let restored=original_owners::with_encoding(|owner|(import.run)(&foreign,&mut IoRunControl::encoding(owner.native(),original_owners::original_grant()))).expect("actual registered JSON import").value;
 let IoPayload::Binary(restored)=restored else{panic!("native binary entry output")};
 let restored=RouteSnapshotOwner(Some(original_owners::with_decoding(|owner|Puzzle3dSnapshot::decode_native_snapshot(NativeSnapshotInput::Binary(&restored),owner.native())).expect("original restored native carrier")));
 let project=|snapshot:&Puzzle3dSnapshot|original_owners::with_sqlite_recipient(store::sqlite_snapshot::SqliteDatabaseLimits::default(),&mut |_|true,|control|snapshot.to_sqlite_database(control)).unwrap();
 assert_eq!(project(restored.0.as_ref().unwrap()),project(source),"all registered native entities and exact words");
}
struct RouteSnapshotOwner(Option<Puzzle3dSnapshot>);
impl Drop for RouteSnapshotOwner{fn drop(&mut self){if let Some(snapshot)=self.0.take(){snapshot.retire_sqlite_snapshot();}}}
