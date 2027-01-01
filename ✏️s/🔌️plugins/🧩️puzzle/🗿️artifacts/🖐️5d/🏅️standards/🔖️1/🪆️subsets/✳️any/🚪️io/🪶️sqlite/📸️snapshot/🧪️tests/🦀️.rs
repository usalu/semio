//! 🧩️ Actual Puzzle5d capability and native scalar baselines precede owner mounting.
use crate::standards::v1::subsets::any::schema::document_records::{Puzzle5dAttribute, Puzzle5dAuthor, Puzzle5dBlockRule, Puzzle5dBlockSource, Puzzle5dCompatSpecificity, Puzzle5dFastener, Puzzle5dGrip, Puzzle5dGrip2d, Puzzle5dGrip3d, Puzzle5dGripTemplate, Puzzle5dKindCompatibility, Puzzle5dMeta, Puzzle5dPart, Puzzle5dPart2d, Puzzle5dPart3d, Puzzle5dPartAnchor, Puzzle5dRepresentation, Puzzle5dScale, Puzzle5dTargetVolume};
use crate::standards::v1::subsets::any::schema::kind_catalogs::{Puzzle5dCatalogFastenerKindExtra, Puzzle5dCatalogGripKindExtra, Puzzle5dCatalogPartKindExtra, Puzzle5dCatalogRopeKindExtra, Puzzle5dKindCatalogsExtra};
use semio_framework_test_fixtures::fixture_text;
use store::sqlite_snapshot::{SqliteDatabase, SqliteValue, SqliteSnapshotControl, SqliteSnapshotPhase, SnapshotEncoding};
use semio_framework_value::ValueError;

use crate::standards::v1::subsets::any::schema::snapshot::Puzzle5dSnapshot;
use store::os_store::serialization::ArtifactSqliteSnapshotHost;
use store::snapshot::ArtifactSqliteSnapshot;
use store::sqlite_snapshot::*;

use semio_framework_test_original_snapshot_owners as original_owners;

/// 🧾️ Settles one retained turn and its output slot into the produced value or a refusal.
fn turn<T,E,F>(operation:impl FnOnce(&mut Option<Result<T,E>>)->semio_framework_value::RetainedWorkOutcome<(),F>)->Result<T,()>{let mut out=None;match(operation(&mut out).result,out){(Ok(()),Some(Ok(value)))=>Ok(value),_=>Err(())}}

fn laws()->serde_json::Value{serde_json::from_str(fixture_text!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json")).unwrap()}

fn block_source_fixture(source: &serde_json::Value) -> Puzzle5dBlockSource {
 let word = |field: &str, axis: usize| {
  f64::from_bits(u64::from_str_radix(source[field][axis].as_str().unwrap(), 16).unwrap())
 };
 Puzzle5dBlockSource {
  camera2d: std::array::from_fn(|axis| word("camera2d", axis)),
  camera3d: std::array::from_fn(|axis| word("camera3d", axis)),
  description: source["description"].as_str().unwrap().into(),
  variant: source["variant"].as_str().map(str::to_owned),
  compatibility: source["compatibility"].as_array().unwrap().iter().map(|rule| Puzzle5dBlockRule {
   id: rule["id"].as_str().unwrap().into(), source: rule["source"].as_str().unwrap().into(),
   target: rule["target"].as_str().unwrap().into(), bidirectional: rule["bidirectional"].as_bool().unwrap(),
  }).collect(),
 }
}

fn complete(word:u64)->Puzzle5dSnapshot{
 use crate::PUZZLE_5D_SCHEMA;
use crate::standards::v1::subsets::any::schema::document_records::{Puzzle5dAttribute, Puzzle5dAuthor, Puzzle5dCompatSpecificity, Puzzle5dFastener, Puzzle5dGrip, Puzzle5dGrip2d, Puzzle5dGrip3d, Puzzle5dGripTemplate, Puzzle5dKindCompatibility, Puzzle5dMeta, Puzzle5dPart, Puzzle5dPart2d, Puzzle5dPart3d, Puzzle5dPartAnchor, Puzzle5dRepresentation, Puzzle5dScale, Puzzle5dTargetVolume};
use crate::standards::v1::subsets::any::schema::kind_catalogs::{Puzzle5dCatalogFastenerKindExtra, Puzzle5dCatalogGripKindExtra, Puzzle5dCatalogPartKindExtra, Puzzle5dCatalogRopeKindExtra, Puzzle5dKindCatalogsExtra};
 let value=f64::from_bits(word);let f=laws();let presentation_fixture:serde_json::Value=serde_json::from_str(include_str!("../../../../🧬️schema/🧪️tests/🔣️presentation.json")).unwrap();let grip_fixture:serde_json::Value=serde_json::from_str(include_str!("../../../../🧬️schema/🧪️tests/🔣️grip-name.json")).unwrap();let child=&f["kindCatalogChild"];let target=&child["target"];let dialect=&target["dialect"];
 Puzzle5dSnapshot{schema:String::new(),domain:String::new(),label:Some(String::new()),meta:Puzzle5dMeta{description:"literal\0😀".into()},kind_catalogs:Some(store::os_store::artifact_child::ArtifactChild::new(child["childId"].as_str().unwrap().into(),semio_framework_artifact_reference::ArtifactRef{artifact_id:target["artifactId"].as_str().unwrap().into(),dialect:semio_framework_artifact_reference::ArtifactDialect{artifact_kind:dialect["artifactKind"].as_str().unwrap().into(),standard:dialect["standard"].as_str().unwrap().into(),subset:dialect["subset"].as_str().unwrap().into()}})),
  kind_catalogs_extra:Some(Puzzle5dKindCatalogsExtra{
   parts:vec![Puzzle5dCatalogPartKindExtra{id:String::new(),name:String::new(),label:String::new(),description:String::new(),icon:String::new(),image:String::new(),unit:String::new(),is_abstract:false,base_kinds:vec![String::new(),String::new()],representations:vec![Puzzle5dRepresentation{id:String::new(),name:String::new(),url:String::new(),mime:String::new(),tags:vec![String::new(),String::new()],lod:None,description:String::new(),attributes:vec![Puzzle5dAttribute {
        id:"attribute-1".into(),key:"finish".into(),value:"émaillé".into(),definition:Some("surface".into())
   }]}],grips:vec![Puzzle5dGripTemplate{id:String::new(),name:String::new(),label:String::new(),description:String::new(),icon:String::new(),grip_kind:None,point:[value;3],direction:[value;3],t:Some(value),angle_2d:None,radius_2d:None,mandatory:Some(false),radius:None}],attributes:vec![Puzzle5dAttribute{id:String::new(),key:String::new(),value:String::new(),definition:None}],authors:vec![Puzzle5dAuthor{id:String::new(),name:String::new(),email:Some(String::new()),role:None,rank:Some(i32::MIN)},Puzzle5dAuthor{id:"without-email".into(),..Default::default()}],presentation_2d:Some(semio_framework_pack_json::from_json_str(&presentation_fixture["part"]["presentation2d"].to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()),presentation_3d:Some(semio_framework_pack_json::from_json_str(&presentation_fixture["part"]["presentation3d"].to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()),block_source:Some(block_source_fixture(&f["blockSource"]))}],
   grips:vec![Puzzle5dCatalogGripKindExtra{id:String::new(),name:grip_fixture["expectedName"].as_str().unwrap().into(),code:Some(grip_fixture["kind"]["code"].as_str().unwrap().into()),label:Some(grip_fixture["kind"]["label"].as_str().unwrap().into()),order:Some(i32::MAX),compatible_with:vec![String::new(),String::new()],description:String::new(),icon:String::new(),color:String::new(),default_rope_kind:String::new()}],fasteners:vec![Puzzle5dCatalogFastenerKindExtra{id:String::new(),name:String::new(),label:None}],ropes:vec![Puzzle5dCatalogRopeKindExtra{id:String::new(),name:String::new(),label:String::new(),default_fastener_kind:String::new()}]}),
  kind_compatibility:vec![Puzzle5dKindCompatibility{source:"unresolved".into(),target:String::new(),bidirectional:false,important:true,specificity:Puzzle5dCompatSpecificity::Rope}],
  parts:vec![Puzzle5dPart{id:String::new(),part_kind:None,anchor:Puzzle5dPartAnchor::Derived,part_2d:Puzzle5dPart2d{x:value,y:value,shape:Some(String::new()),radius:Some(value),width:None,height:Some(value),text:None,icon_kind:Some(String::new()),hidden:None,locked:Some(false)},part_3d:Puzzle5dPart3d{origin:[value;3],mesh_url:Some(String::new()),representation_id:Some("secondary".into()),orientation:Some([value;4]),scale:Some(Puzzle5dScale::Uniform(value)),label:None},grips:vec![Puzzle5dGrip{id:String::new(),grip_kind:Some("unresolved".into()),grip_2d:Puzzle5dGrip2d{angle:value,grip_kind:None,radius:Some(value)},grip_3d:Puzzle5dGrip3d{position:[value;3],direction:Some([value;3]),radius:None,label:Some(String::new())}}]}].into(),
  fasteners:vec![Puzzle5dFastener{id:String::new(),source:String::new(),target:"unresolved".into(),fastener_kind:None,gap:value,shift:value,rise:value,rotation:value,turn:value,tilt:value,x:value,y:value}],
  target_volumes:vec![Puzzle5dTargetVolume{id:String::new(),origin:[value;3],orientation:None,scale:Some(Puzzle5dScale::Vec3([value;3])),hidden:false,locked:true}]}
}
fn project(s:&Puzzle5dSnapshot)->SqliteDatabase{original_owners::with_sqlite_recipient(SqliteDatabaseLimits::default(),&mut |_|true,|c|s.to_sqlite_database(c)).unwrap()}
fn restore(d:&SqliteDatabase)->Result<Puzzle5dSnapshot,semio_framework_value::ValueError>{original_owners::with_sqlite_recipient(SqliteDatabaseLimits::default(),&mut |_|true,|c|Puzzle5dSnapshot::from_sqlite_database(d,c))}

/// 🧳️ Retires the genuine test snapshot even when JSON validation refuses.
struct JsonSnapshotOwner(Option<Puzzle5dSnapshot>);
impl JsonSnapshotOwner {
 fn get(&self)->&Puzzle5dSnapshot{self.0.as_ref().unwrap()}
}
impl Drop for JsonSnapshotOwner {
 fn drop(&mut self){if let Some(snapshot)=self.0.take(){snapshot.retire_sqlite_snapshot();}}
}
#[test]
fn sqlite_snapshot_puzzle5d_declared_json_preserves_complete_entities_and_every_word(){
 use crate::standards::v1::subsets::any::io::{export::serializers::artifacts::json::v_rfc8259::any as output,import::deserializers::artifacts::json::v_rfc8259::any as input};
 let fixture=laws();let pointers=fixture["declaredJsonOptionalWordPointers"].as_array().expect("optional float roles");
 assert_eq!(pointers.len(),9);assert_eq!(pointers.iter().map(|pointer|pointer.as_str().unwrap()).collect::<std::collections::BTreeSet<_>>().len(),9);
 for hex in fixture["binary64Bits"].as_array().unwrap(){
  let word=u64::from_str_radix(hex.as_str().unwrap(),16).unwrap();let value=f64::from_bits(word);
  for present in [false,true]{
   let mut source=JsonSnapshotOwner(Some(complete(word)));
   if present{
    let snapshot=source.0.as_mut().unwrap();snapshot.parts[0].part_2d.width=Some(value);snapshot.parts[0].grips[0].grip_3d.radius=Some(value);snapshot.target_volumes[0].orientation=Some([value;4]);let grip=&mut snapshot.kind_catalogs_extra.as_mut().unwrap().parts[0].grips[0];grip.radius=Some(value);grip.angle_2d=Some(value);grip.radius_2d=Some(value);
   }
   let bytes=output::serialize_bytes(source.get()).expect("declared JSON export");
   let independent:serde_json::Value=serde_json::from_slice(&bytes).expect("independent JSON parse");
   let expected=serde_json::json!({"bits":format!("{word:016x}")});
   assert_eq!(independent["parts"][0]["2d"]["x"],expected);
   let block_source = &independent["kindCatalogsExtra"]["parts"][0]["blockSource"];
   for lane in ["camera2d", "camera3d"] {
    for (saved, reference) in block_source[lane].as_array().unwrap().iter().zip(fixture["blockSource"][lane].as_array().unwrap()) {
     assert_eq!(saved["bits"], *reference);
    }
   }
   assert_eq!(block_source["description"], fixture["blockSource"]["description"]);
   assert_eq!(block_source["variant"], fixture["blockSource"]["variant"]);
   assert_eq!(independent["kindCatalogsExtra"]["parts"][0]["authors"][0]["email"], "");
   assert!(independent["kindCatalogsExtra"]["parts"][0]["authors"][1]["email"].is_null());
   if present{for pointer in pointers{assert_eq!(independent.pointer(pointer.as_str().unwrap()),Some(&expected),"owned optional float {pointer}");}}
   assert_registered_json_route(source.get(),&independent);
   let restored=JsonSnapshotOwner(Some(input::deserialize_bytes(&serde_json::to_vec(&independent).unwrap()).expect("independently encoded declared JSON import")));
   assert_eq!(project(restored.get()),project(source.get()),"all declared JSON entities and words {hex}, optional words present={present}");
  }
 }
}

#[test]
fn sqlite_snapshot_puzzle5d_all_entities_and_words_cross_real_physical_files(){
 for hex in laws()["binary64Bits"].as_array().unwrap(){let expected=project(&complete(u64::from_str_radix(hex.as_str().unwrap(),16).unwrap()));for(name,count)in laws()["tableRowCounts"].as_object().unwrap(){assert_eq!(expected.table(name).unwrap().rows.len(),count.as_u64().unwrap()as usize,"{name}");}let bytes=export_sqlite_database(&expected,SqliteDatabaseLimits::default(),&mut |_|true).unwrap();let d=import_sqlite_database(&bytes,SqliteDatabaseLimits::default(),&mut |_|true).unwrap();assert_eq!(project(&restore(&d).unwrap()),expected);}
}

#[test]
fn sqlite_snapshot_puzzle5d_independent_sqlite_queries_edits_and_surrogate_renumbering(){
 use std::io::Write;
 use std::process::{Command,Stdio};
 let mut expected=complete(0);
 let grip=&mut expected.kind_catalogs_extra.as_mut().unwrap().parts[0].grips[0];grip.angle_2d=Some(0.25);grip.radius_2d=Some(4.0);grip.radius=Some(0.75);
 let part_count=laws()["pagedPartCount"].as_u64().unwrap();
 let first_part=expected.parts[0].clone();
 for index in 1..part_count {
     expected.parts.push(Puzzle5dPart{id:format!("part-{index}"),..first_part.clone()});
 }
 let source=project(&expected);
 let script=r#"import{Database}from'bun:sqlite';const d=Database.deserialize(new Uint8Array(await Bun.stdin.arrayBuffer()),{safeIntegers:true});if(d.query('PRAGMA integrity_check').get().integrity_check!=='ok'||d.query('PRAGMA foreign_key_check').all().length)throw Error('integrity');const t=d.query('SELECT name FROM sqlite_schema WHERE type=\'table\'').all();if(t.length!==30)throw Error('tablecount');const source=d.query('SELECT planar_x_ieee754_bits,description,variant FROM puzzle5_kind_block_source').get();if(source.planar_x_ieee754_bits!==-(1n<<63n)||source.description!=='Preview étagère'||source.variant!=='édition 🧊')throw Error('Block source context');const g=d.query('SELECT angle_2d,radius_2d,radius FROM puzzle5_grip_template').get();if(g.angle_2d!==0.25||g.radius_2d!==4||g.radius!==0.75)throw Error('grip geometry');for(const{name}of t)if(d.query('SELECT COUNT(*) AS n FROM '+name).get().n<1n)throw Error('empty table');d.exec('UPDATE puzzle5_part_board SET x=2,x_ieee754_bits=4611686018427387904,x_numeric_class=\'finite\'');d.query('UPDATE puzzle5_representation SET description=?').run('edited 日本\u0000');d.query('UPDATE puzzle5_kind_block_source SET variant=?').run('version 2');d.query('UPDATE puzzle5_representation_attribute SET value_text=?').run('satiné');for(const{name}of t){d.exec('UPDATE '+name+' SET id=id+1000');for(const fk of d.query('PRAGMA foreign_key_list('+name+')').all())d.exec('UPDATE '+name+' SET '+fk.from+'='+fk.from+'+1000')}if(d.query('PRAGMA foreign_key_check').all().length)throw Error('renumbered foreignkeys');await Bun.write(Bun.stdout,d.serialize());d.close();"#;
 let mut child = Command::new("bun").args(["-e", script])
     .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
 child.stdin.take().unwrap()
     .write_all(&export_sqlite_database(&source, SqliteDatabaseLimits::default(), &mut |_| true).unwrap())
     .unwrap();
 let output = child.wait_with_output().unwrap();
 assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
 let database = import_sqlite_database(&output.stdout, SqliteDatabaseLimits::default(), &mut |_| true).unwrap();
 let actual = restore(&database).unwrap();
 for part in expected.parts.iter_mut() {
     part.part_2d.x = 2.;
 }
 expected.kind_catalogs_extra.as_mut().unwrap().parts[0].representations[0].description = "edited 日本\0".into();
 expected.kind_catalogs_extra.as_mut().unwrap().parts[0].block_source.as_mut().unwrap().variant = Some("version 2".into());
 expected.kind_catalogs_extra.as_mut().unwrap().parts[0].representations[0].attributes[0].value = "satiné".into();
 assert_eq!(project(&actual), project(&expected));
}

#[test]
fn sqlite_snapshot_puzzle5d_rejects_malformed_graphs_presence_and_scalar_domains(){
 let source=project(&complete(0));for n in 0..15{let mut d=source.clone();match n{
  0=>d.table_mut("puzzle5_part_board").unwrap().rows[0].values[3]=SqliteValue::Integer(1),
  1=>{let row=&mut d.table_mut("puzzle5_part_world").unwrap().rows[0];for i in 15..18{row.values[i]=SqliteValue::Null;}},
  2=>d.table_mut("puzzle5_part_scale").unwrap().rows[0].values[2]=SqliteValue::Text("vec3".into()),
  3=>d.table_mut("puzzle5_grip").unwrap().rows[0].values[2]=SqliteValue::Integer(2),
  4=>{let t=d.table_mut("puzzle5_catalog_extra").unwrap();let mut r=t.rows[0].clone();r.rowid=2;r.values[0]=SqliteValue::Integer(2);t.rows.push(r);},
  5=>d.table_mut("puzzle5_author").unwrap().rows[0].values[7]=SqliteValue::Integer(i64::from(i32::MAX)+1),
  6=>d.table_mut("puzzle5_grip_board").unwrap().rows.clear(),
  7=>d.table_mut("puzzle5_part").unwrap().rows[0].values[5]=SqliteValue::Text("invalid".into()),
  8=>d.table_mut("puzzle5_attribute").unwrap().rows[0].values[1]=SqliteValue::Integer(999),
  9=>d.table_mut("puzzle5_part_kind_base").unwrap().rows[1].values[2]=SqliteValue::Integer(0),
  10=>d.table_mut("puzzle5_part").unwrap().rows[0].values[0]=SqliteValue::Integer(9),
  11=>d.table_mut("puzzle5_part_kind").unwrap().rows[0].values[10]=SqliteValue::Integer(2),
  12=>{let row=&mut d.table_mut("puzzle5_part_board").unwrap().rows[0];row.values[2]=SqliteValue::Integer(9007199254740993);row.values[3]=SqliteValue::Integer(9007199254740992f64.to_bits()as i64);},
  13=>{let t=d.table_mut("puzzle5_document").unwrap();t.sql=t.sql.replacen("TEXT NOT NULL","TEXT \"NOT\" \"NULL\"",1);},
  _=>d.table_mut("puzzle5_part_board").unwrap().rows[0].values[10]=SqliteValue::Null,
 }assert!(restore(&d).is_err(),"malformed case {n}");}
}

#[test]
fn sqlite_snapshot_puzzle5d_actual_typed_and_play_erased_io_preserves_every_field(){
 let declared=store::bare_artifact_codec::<crate::Puzzle5dSnapshot,crate::Puzzle5dMutation>(crate::PUZZLE_5D_SCHEMA);let typed=declared.snapshot_sqlite.expect("actual typed declaration");let typed_schema=declared.schema;
 let play=store::bare_artifact_codec::<crate::Puzzle5dPlaySnapshot,crate::Puzzle5dMutation>(crate::PUZZLE_5D_SCHEMA);let play_schema=play.schema;let play=play.snapshot_sqlite.expect("actual Play declaration");let dialect=semio_framework_artifact_reference::ArtifactDialect{artifact_kind:"s.puzzle.puzzle5d".into(),standard:"1".into(),subset:"*".into()};
 for hex in laws()["binary64Bits"].as_array().unwrap(){let s=complete(u64::from_str_radix(hex.as_str().unwrap(),16).unwrap());for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=match encoding{SnapshotEncoding::Binary=>store::io_schema::IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&s)),SnapshotEncoding::Text=>store::io_schema::IoPayload::Text(pack::snapshot::ArtifactDsl::print_dsl(&s))};for(provider,schema)in[(&typed,&typed_schema),(&play,&play_schema)]{let d=turn(|out|original_owners::with_decoding(|native_owner|(provider.export)(schema,&dialect,&payload,out,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), native_owner))).unwrap().value;assert_eq!(project(&restore(&d).unwrap()),project(&s));let actual=turn(|out|original_owners::with_encoding(|native_owner|(provider.import)(schema,&dialect,&mut Some(d),encoding,out,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), native_owner))).unwrap().value;assert_eq!(actual,payload);}}}
}

#[test]
fn sqlite_snapshot_puzzle5d_exact_borrowed_and_owned_row_frontiers_admit_before_copy(){
 let s=complete(0);let d=project(&s);let count=d.tables.iter().map(|t|t.rows.len()).sum::<usize>();for max_rows in[count,count-1]{let limits=SqliteDatabaseLimits{max_rows,..SqliteDatabaseLimits::default()};let mut accept=|_|true;assert_eq!(original_owners::with_sqlite_recipient(limits,&mut accept,|c|s.to_sqlite_database(c)).is_ok(),max_rows==count);assert_eq!(original_owners::with_sqlite_recipient(limits,&mut accept,|c|Puzzle5dSnapshot::from_sqlite_database(&d,c)).is_ok(),max_rows==count);for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{assert_eq!(turn(|out|original_owners::with_encoding(|native_owner|s.encode_sqlite_snapshot_native(encoding,&mut SqliteSnapshotControl::new(&mut accept,limits), native_owner,out))).is_ok(),max_rows==count);}}
 let mut s=s;s.parts[0].part_2d.text=Some("😀".repeat(100000));let limits=SqliteDatabaseLimits{max_schema_bytes:32,..SqliteDatabaseLimits::default()};assert!(original_owners::with_sqlite_recipient(limits,&mut |_|true,|c|s.to_sqlite_database(c)).is_err());assert!(restore(&project(&Puzzle5dSnapshot::default())).is_ok());
}

#[test]
fn sqlite_snapshot_puzzle5d_all_four_copy_phases_have_real_interior_cancellation(){
 let mut s=complete(0);s.kind_catalogs_extra.as_mut().unwrap().parts[0].description="日本😀".repeat(32768);let d=project(&s);
 for phase in[SqliteSnapshotPhase::ProjectSnapshot,SqliteSnapshotPhase::ReconstructSnapshot,SqliteSnapshotPhase::EncodeNative,SqliteSnapshotPhase::DecodeNative]{let mut interior=false;let mut callback=|p:SqliteSnapshotProgress|{if p.phase==phase&&p.total>65536&&p.completed>=65536&&p.completed<p.total{interior=true;false}else{true}};let result=match phase{SqliteSnapshotPhase::ProjectSnapshot=>original_owners::with_sqlite_recipient(SqliteDatabaseLimits::default(),&mut callback,|c|s.to_sqlite_database(c).map(|_|()).map_err(|_|())),SqliteSnapshotPhase::ReconstructSnapshot=>original_owners::with_sqlite_recipient(SqliteDatabaseLimits::default(),&mut callback,|c|Puzzle5dSnapshot::from_sqlite_database(&d,c).map(|_|()).map_err(|_|())),SqliteSnapshotPhase::EncodeNative=>{let mut permit=|_|true;let mut c=SqliteSnapshotControl::new(&mut permit,SqliteDatabaseLimits::default());let mut native=|p:semio_framework_value::native_encoding::NativeEncodeProgress|if p.total>65536&&p.completed>=65536&&p.completed<p.total{interior=true;false}else{true};turn(|out|original_owners::with_encoding_observed(&mut native,|native_owner|s.encode_sqlite_snapshot_native(SnapshotEncoding::Text,&mut c, native_owner,out))).map(|_|())},_=>{let mut permit=|_|true;let mut c=SqliteSnapshotControl::new(&mut permit,SqliteDatabaseLimits::default());let mut native=|p:semio_framework_value_native_owned::native_decoding::NativeDecodeProgress|if p.total>65536&&p.completed>=65536&&p.completed<p.total{interior=true;false}else{true};turn(|out|original_owners::with_decoding_observed(&mut native,|native_owner|Puzzle5dSnapshot::decode_sqlite_snapshot_native(&store::io_schema::IoPayload::Text(pack::snapshot::ArtifactDsl::print_dsl(&s)),&mut c, native_owner,out))).map(|_|())}};assert!(result.is_err(),"phase {phase:?} completed without cancellation");assert!(interior,"phase {phase:?}");}
}

#[test]
fn sqlite_snapshot_puzzle5d_actual_native_capability_is_explicit(){
 assert!(store::bare_artifact_codec::<Puzzle5dSnapshot,crate::Puzzle5dMutation>(crate::PUZZLE_5D_SCHEMA).snapshot_sqlite.is_some(),"Puzzle5d actual native owner must declare semantic SQLite capability");
}

#[test]
fn sqlite_snapshot_puzzle5d_play_native_capability_owns_the_same_complete_parent(){
 assert!(store::bare_artifact_codec::<crate::Puzzle5dPlaySnapshot,crate::Puzzle5dMutation>(crate::PUZZLE_5D_SCHEMA).snapshot_sqlite.is_some(),"Puzzle5d actual Play owner must declare its complete persisted parent capability");
}

#[test]
fn sqlite_snapshot_puzzle5d_native_part_and_scale_words_survive_actual_text_and_pack(){
 for hex in laws()["binary64Bits"].as_array().unwrap(){
  let bits=u64::from_str_radix(hex.as_str().unwrap(),16).unwrap();let value=f64::from_bits(bits);
  let mut expected=Puzzle5dSnapshot::default();let mut part=crate::standards::v1::subsets::any::schema::document_records::Puzzle5dPart::default();part.id="literal\0😀".into();part.part_2d.x=value;part.part_2d.y=value;part.part_3d.origin=[value;3];part.part_3d.scale=Some(crate::standards::v1::subsets::any::schema::document_records::Puzzle5dScale::Uniform(value));expected.parts.push(part);
  let packed=<Puzzle5dSnapshot as pack::snapshot::ArtifactPack>::encode_pack_with(&expected,&store::PackEncodeOptions::default()).unwrap();
  let binary=<Puzzle5dSnapshot as pack::snapshot::ArtifactPack>::decode_pack_with(&packed,&store::PackDecodeOptions::default()).unwrap();
  let text=<Puzzle5dSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(&expected);let textual=<Puzzle5dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(&text).unwrap();
  for actual in[binary,textual]{assert_eq!(actual.parts[0].part_2d.x.to_bits(),bits,"x {hex}");assert_eq!(actual.parts[0].part_2d.y.to_bits(),bits,"y {hex}");assert_eq!(actual.parts[0].part_3d.origin.map(f64::to_bits),[bits;3],"origin {hex}");match actual.parts[0].part_3d.scale{Some(crate::standards::v1::subsets::any::schema::document_records::Puzzle5dScale::Uniform(value))=>assert_eq!(value.to_bits(),bits,"scale {hex}"),_=>panic!("uniform scale variant lost")};assert_eq!(actual.parts[0].id,expected.parts[0].id);}
 }
}

#[test]
fn sqlite_snapshot_puzzle5d_actual_play_text_retains_the_typed_word_authority(){
 for hex in laws()["binary64Bits"].as_array().unwrap(){
  let bits=u64::from_str_radix(hex.as_str().unwrap(),16).unwrap();let mut expected=Puzzle5dSnapshot::default();let mut part=crate::standards::v1::subsets::any::schema::document_records::Puzzle5dPart::default();part.id="literal\0😀".into();part.part_2d.x=f64::from_bits(bits);expected.parts.push(part);
  let packed=<Puzzle5dSnapshot as pack::snapshot::ArtifactPack>::encode_pack_with(&expected,&store::PackEncodeOptions::default()).unwrap();let play=<crate::Puzzle5dPlaySnapshot as pack::snapshot::ArtifactPack>::decode_pack_with(&packed,&store::PackDecodeOptions::default()).unwrap();
  let text=<crate::Puzzle5dPlaySnapshot as pack::snapshot::ArtifactDsl>::print_dsl(&play);let restored=<crate::Puzzle5dPlaySnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(&text).unwrap();assert_eq!(restored.typed().parts.len(),1,"part ownership {hex}");assert_eq!(restored.typed().parts[0].part_2d.x.to_bits(),bits,"actual Play Text {hex}");
 }
}

#[test]
fn sqlite_snapshot_puzzle5d_controlled_native_scale_preserves_both_exact_variants(){
 for hex in laws()["binary64Bits"].as_array().unwrap(){
  let bits=u64::from_str_radix(hex.as_str().unwrap(),16).unwrap();let value=f64::from_bits(bits);
  for expected in [crate::standards::v1::subsets::any::schema::document_records::Puzzle5dScale::Uniform(value),crate::standards::v1::subsets::any::schema::document_records::Puzzle5dScale::Vec3([value;3])]{
   let mut accepted=|_|true;let mut encoding=semio_framework_value::NativeEncodeControl::new(4096,&mut accepted);
   let shape=<crate::standards::v1::subsets::any::schema::document_records::Puzzle5dScale as semio_framework_dsl_record::DslField>::shape_controlled(&mut encoding).expect("Scale requires genuine controlled metadata");assert!(matches!(shape,semio_framework_dsl_record::Shape::List(_)));
   let field=<crate::standards::v1::subsets::any::schema::document_records::Puzzle5dScale as semio_framework_dsl_record::DslField>::to_value_controlled(&expected,&mut encoding).expect("Scale requires genuine controlled output");
   let mut accepted_decode=|_|true;let mut decoding=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(4096,&mut accepted_decode);let actual=<crate::standards::v1::subsets::any::schema::document_records::Puzzle5dScale as semio_framework_dsl_record::DslField>::from_value_controlled(&field,&mut decoding).expect("Scale requires genuine controlled input");
   match(expected,actual){(crate::standards::v1::subsets::any::schema::document_records::Puzzle5dScale::Uniform(_),crate::standards::v1::subsets::any::schema::document_records::Puzzle5dScale::Uniform(actual))=>assert_eq!(actual.to_bits(),bits),(crate::standards::v1::subsets::any::schema::document_records::Puzzle5dScale::Vec3(_),crate::standards::v1::subsets::any::schema::document_records::Puzzle5dScale::Vec3(actual))=>assert_eq!(actual.map(f64::to_bits),[bits;3]),_=>panic!("Scale variant changed")}
  }
 }
 let mut cancelled=|_|false;let mut encoding=semio_framework_value::NativeEncodeControl::new(4096,&mut cancelled);assert!(<crate::standards::v1::subsets::any::schema::document_records::Puzzle5dScale as semio_framework_dsl_record::DslField>::to_value_controlled(&crate::standards::v1::subsets::any::schema::document_records::Puzzle5dScale::Uniform(0.0),&mut encoding).is_err());
 let mut accepted=|_|true;let mut decoding=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(0,&mut accepted);assert!(<crate::standards::v1::subsets::any::schema::document_records::Puzzle5dScale as semio_framework_dsl_record::DslField>::from_value_controlled(&semio_framework_dsl_record::FieldValue::List(vec![semio_framework_dsl_record::FieldValue::Float(0.0)]),&mut decoding).is_err());
}

#[test]
fn sqlite_snapshot_puzzle5d_borrowed_scale_matches_neutral_list_shape() {
    let corpus: serde_json::Value = serde_json::from_str(fixture_text!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    assert_eq!(corpus["scaleDsl"]["shape"], "list");
    assert_eq!(corpus["scaleDsl"]["item"], "float");
    let semio_framework_dsl_record::BorrowedShape::List(item) = <crate::standards::v1::subsets::any::schema::document_records::Puzzle5dScale as semio_framework_dsl_record::BorrowedDslField>::SHAPE else { panic!("Scale metadata lost its self-delimiting list") };
    assert!(matches!(item(), semio_framework_dsl_record::BorrowedShape::Float));
    for row in corpus["scaleDsl"]["invalidSamples"].as_array().unwrap() {
        let sample: Vec<f64> = serde_json::from_value(row.clone()).unwrap();
        let value = <Vec<f64> as semio_framework_dsl_record::DslField>::to_value(&sample);
        assert!(<crate::standards::v1::subsets::any::schema::document_records::Puzzle5dScale as semio_framework_dsl_record::DslField>::from_value(&value).is_err());
    }
    for row in corpus["scaleDsl"]["samples"].as_array().unwrap() {
        let sample: Vec<f64> = serde_json::from_value(row.clone()).unwrap();
        let scale = if sample.len() == 1 { crate::standards::v1::subsets::any::schema::document_records::Puzzle5dScale::Uniform(sample[0]) } else { crate::standards::v1::subsets::any::schema::document_records::Puzzle5dScale::Vec3([sample[0],sample[1],sample[2]]) };
        let value = <crate::standards::v1::subsets::any::schema::document_records::Puzzle5dScale as semio_framework_dsl_record::DslField>::to_value(&scale);
        assert_eq!(value, <Vec<f64> as semio_framework_dsl_record::DslField>::to_value(&sample));
    }
}

/// 🚏️ Executes the canonical native entry and independently encoded foreign carrier over every field.
fn assert_registered_json_route(source:&Puzzle5dSnapshot,expected:&serde_json::Value){
 use pack::snapshot::{ArtifactNativeSnapshot,NativeSnapshotInput,NativeSnapshotEncoding};
 use store::io::io_mechanism::{IoRunControl,IoEntryDirection};
 use store::io_schema::IoPayload;
 let entries=crate::standards::v1::subsets::any::io::routes::entries();
 let export=entries.iter().find(|entry|entry.direction==IoEntryDirection::Export&&entry.into.artifact_kind=="s.stdio.json").expect("canonical JSON export");
 let import=entries.iter().find(|entry|entry.direction==IoEntryDirection::Import&&entry.from.artifact_kind=="s.stdio.json").expect("canonical JSON import");
 let native=original_owners::with_encoding(|owner|source.encode_native_snapshot(NativeSnapshotEncoding::Binary,owner.native())).expect("original native carrier");
 let exported=original_owners::with_decoding(|owner|(export.run)(&native,&mut IoRunControl::decoding(owner.native(),original_owners::original_grant()))).expect("actual registered JSON export").value;
 let IoPayload::Text(exported)=exported else{panic!("canonical JSON entry preserves its text carrier")};let exported=exported.into_bytes();
 assert_eq!(&serde_json::from_slice::<serde_json::Value>(&exported).expect("independent registered JSON parse"),expected,"complete registered wire");
 let foreign=IoPayload::Binary(serde_json::to_vec(expected).expect("independent registered JSON encode"));
 let restored=original_owners::with_encoding(|owner|(import.run)(&foreign,&mut IoRunControl::encoding(owner.native(),original_owners::original_grant()))).expect("actual registered JSON import").value;
 let IoPayload::Binary(restored)=restored else{panic!("native binary entry output")};
 let restored=RouteSnapshotOwner(Some(original_owners::with_decoding(|owner|Puzzle5dSnapshot::decode_native_snapshot(NativeSnapshotInput::Binary(&restored),owner.native())).expect("original restored native carrier")));
 let project=|snapshot:&Puzzle5dSnapshot|original_owners::with_sqlite_recipient(store::sqlite_snapshot::SqliteDatabaseLimits::default(),&mut |_|true,|control|snapshot.to_sqlite_database(control)).unwrap();
 assert_eq!(project(restored.0.as_ref().unwrap()),project(source),"all registered native entities and exact words");
}
struct RouteSnapshotOwner(Option<Puzzle5dSnapshot>);
impl Drop for RouteSnapshotOwner{fn drop(&mut self){if let Some(snapshot)=self.0.take(){snapshot.retire_sqlite_snapshot();}}}

#[test]
fn sqlite_unplaced_presentation_preserves_presence_and_negative_zero() {
 let mut source=complete(0);let extra=source.kind_catalogs_extra.as_ref().unwrap();
 let value=extra.parts[0].presentation_2d.as_ref().unwrap().width.unwrap();assert_eq!(value.to_bits(),(-0.0f64).to_bits());
 let expected_3d=extra.parts[0].presentation_3d.clone();
 let restored=restore(&project(&source)).unwrap();let actual=restored.kind_catalogs_extra.as_ref().unwrap();
 assert_eq!(actual.parts[0].presentation_2d.as_ref().unwrap().width.unwrap().to_bits(),(-0.0f64).to_bits());
 assert_eq!(actual.parts[0].presentation_3d,expected_3d);
 source.kind_catalogs_extra.as_mut().unwrap().parts[0].presentation_2d=None;
 source.kind_catalogs_extra.as_mut().unwrap().parts[0].presentation_3d=Some(Default::default());
 let restored=restore(&project(&source)).unwrap();let actual=restored.kind_catalogs_extra.as_ref().unwrap();
 assert!(actual.parts[0].presentation_2d.is_none());assert_eq!(actual.parts[0].presentation_3d,Some(Default::default()));
}

#[test]
fn sqlite_block_source_preserves_words_and_optional_rows() {
 let mut snapshot = complete(0);
 let expected = block_source_fixture(&laws()["blockSource"]);
 for variant in [expected.variant.clone(), Some(String::new()), None] {
  snapshot.kind_catalogs_extra.as_mut().unwrap().parts[0].block_source.as_mut().unwrap().variant = variant.clone();
  let projected = project(&snapshot);
  let bytes = export_sqlite_database(&projected, SqliteDatabaseLimits::default(), &mut |_| true).unwrap();
  let database = import_sqlite_database(&bytes, SqliteDatabaseLimits::default(), &mut |_| true).unwrap();
  let restored = restore(&database).unwrap();
  let source = restored.kind_catalogs_extra.as_ref().unwrap().parts[0].block_source.as_ref().unwrap();
  assert_eq!(source.camera2d.map(f64::to_bits), expected.camera2d.map(f64::to_bits));
  assert_eq!(source.camera3d.map(f64::to_bits), expected.camera3d.map(f64::to_bits));
  assert_eq!(source.description, expected.description);
  assert_eq!(source.variant, variant);
  assert_eq!(source.compatibility, expected.compatibility);
 }
 let mut duplicate = project(&snapshot);
 let table = duplicate.table_mut("puzzle5_kind_block_source").unwrap();
 let mut repeated = table.rows[0].clone();
 repeated.rowid += 1;
 repeated.values[0] = SqliteValue::Integer(repeated.rowid);
 table.rows.push(repeated);
 assert!(restore(&duplicate).is_err());
 snapshot.kind_catalogs_extra.as_mut().unwrap().parts[0].block_source = None;
 let projected = project(&snapshot);
 assert!(projected.table("puzzle5_kind_block_source").unwrap().rows.is_empty());
 assert!(restore(&projected).unwrap().kind_catalogs_extra.as_ref().unwrap().parts[0].block_source.is_none());
}
