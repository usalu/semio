//! ⚡️ Complete building energy subject and actual declaration-owned SQLite I/O laws.
use semio_framework_test_original_snapshot_owners as original_owners;
use pack::snapshot::ArtifactSqliteSnapshot as _;
use semio_s_artifact_norm_din18599_model::Din18599Snapshot;
#[test]
fn sqlite_snapshot_din18599_owned_native_decoder_controls_both_physical_payloads(){
 use store::io::IoPayload;
 let snapshot=fixture();let limits=SqliteDatabaseLimits::default();
 for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{
  let payload=match encoding{SnapshotEncoding::Binary=>IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&snapshot)),SnapshotEncoding::Text=>IoPayload::Text(pack::snapshot::ArtifactDsl::print_dsl(&snapshot))};
  let restored=original_owners::decode_native::<Din18599Snapshot>(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,limits)).unwrap();assert_eq!(restored,snapshot);
  assert!(original_owners::decode_native::<Din18599Snapshot>(&payload,&mut SqliteSnapshotControl::new(&mut |_|false,limits)).is_err());
  assert!(original_owners::decode_native::<Din18599Snapshot>(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits{max_value_bytes:1,..limits})).is_err());
  assert!(original_owners::decode_native::<Din18599Snapshot>(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits{max_file_bytes:1,..limits})).is_err());
 }
}
use store::{os_store::serialization::ArtifactSqliteSnapshotHost,sqlite_snapshot::{export_sqlite_database,import_sqlite_database,SnapshotEncoding,SqliteDatabase,SqliteDatabaseLimits,SqliteSnapshotControl,SqliteSnapshotPhase,SqliteValue}};

fn fixture()->Din18599Snapshot{semio_framework_pack_json::from_json_str(include_str!("🧫️fixtures/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()}
fn database(snapshot:&Din18599Snapshot)->SqliteDatabase{original_owners::with_sqlite_recipient(SqliteDatabaseLimits::default(),&mut |_|true,|sqlite_control|snapshot.to_sqlite_database(sqlite_control)).unwrap()}
fn roundtrip(snapshot:&Din18599Snapshot)->Din18599Snapshot{let bytes=export_sqlite_database(&database(snapshot),SqliteDatabaseLimits::default(),&mut |_|true).unwrap();original_owners::with_sqlite_recipient(SqliteDatabaseLimits::default(),&mut |_|true,|sqlite_control|Din18599Snapshot::from_sqlite_database(&import_sqlite_database(&bytes,SqliteDatabaseLimits::default(),&mut |_|true).unwrap(), sqlite_control)).unwrap()}
fn set_every_word(s:&mut Din18599Snapshot,v:f64){s.net_floor_area_m2=v;s.heated_volume_m3=v;s.geg_qp_factor=v;s.delta_u_wb_w_m2k=v;for z in &mut s.zones{z.area_m2=v;z.volume_m3=v;z.theta_i_heat_c=v;z.theta_i_cool_c=v;z.internal_gains_w_m2=v;z.lighting_power_w_m2=v;z.c_wirk_wh_m2k=v;}for e in &mut s.elements{e.area_m2=v;e.u_value_w_m2k=v;e.orientation_deg=v;e.tilt_deg=v;e.g_value=v;e.fc=v;e.transparent_area_ratio=Some(v);}s.heating.generation_efficiency=v;s.heating.distribution_efficiency=v;s.heating.storage_efficiency=v;s.heating.transfer_efficiency=v;s.dhw.specific_demand_kwh_person_a=v;s.dhw.storage_loss_kwh_a=v;s.dhw.distribution_loss_kwh_a=v;s.ventilation.airflow_m3_h=v;s.ventilation.heat_recovery_eta=v;s.ventilation.fan_power_w=v;if let Some(p)=&mut s.cooling.plant{p.eer=v;}s.lighting.control_factor=v;s.renewables.pv_area_m2=v;s.renewables.pv_efficiency=v;s.renewables.solar_thermal_kwh_a=v;s.climate.theta_e_c=[v;12];s.climate.g_h_w_m2=[v;12];}

#[test]
fn sqlite_snapshot_din18599_fan_schedules_roundtrip() {
    use semio_s_artifact_norm_din18599_model::FanOperatingSchedule::*;
    for schedule in [None, Some(IndividualOffice2018), Some(GroupOffice2018), Some(ClassroomOrKindergarten2018)] {
        let mut snapshot = fixture(); snapshot.zones[0].fan_schedule = schedule;
        assert_eq!(roundtrip(&snapshot), snapshot);
        for encoding in [SnapshotEncoding::Binary, SnapshotEncoding::Text] {
            let payload = match encoding { SnapshotEncoding::Binary => store::io::IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&snapshot)), SnapshotEncoding::Text => store::io::IoPayload::Text(pack::snapshot::ArtifactDsl::print_dsl(&snapshot)) };
            assert_eq!(original_owners::decode_native::<Din18599Snapshot>(&payload, &mut SqliteSnapshotControl::new(&mut |_| true, SqliteDatabaseLimits::default())).unwrap(), snapshot);
        }
    }
}

#[test]
fn sqlite_snapshot_din18599_actual_bare_factory_exposes_owned_relational_capability(){let codec=store::bare_artifact_codec::<Din18599Snapshot,semio_s_artifact_norm_din18599_mutations::Din18599Mutation>(semio_s_artifact_norm_din18599_model::DIN18599_DOCUMENT_SCHEMA);assert!(codec.snapshot_sqlite.is_some(),"DIN18599 has no owned relational capability");}

#[test]
fn sqlite_snapshot_din18599_all_neutral_fields_agree_with_serde_and_empty_domains(){let snapshot=fixture();assert_eq!(serde_json::to_value(&snapshot).unwrap(),serde_json::from_str::<serde_json::Value>(include_str!("🧫️fixtures/🔣️.json")).unwrap());assert_eq!(roundtrip(&snapshot),snapshot);let mut empty=snapshot;empty.zones.clear();empty.elements.clear();empty.cooling.plant=None;empty.stated_zeros=None;assert_eq!(database(&empty).tables.len(),24);assert_eq!(roundtrip(&empty),empty);}

#[test]
fn sqlite_snapshot_din18599_all_native_choices_and_unsigned32_widths_agree_with_serde(){
    let choices:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🛂️choices.json")).unwrap();let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for field in["buildingCategory","attachment","useClass","method","automationClass","constructionState","usageProfile","kind","adjacency"]{for value in choices[field].as_array().unwrap(){let mut valid=fixture.clone();let row=if field=="usageProfile"{&mut valid["zones"][0]}else if field=="kind"||field=="adjacency"{&mut valid["elements"][0]}else{&mut valid};row[field]=value.clone();let text=serde_json::to_string(&valid).unwrap();let snapshot=semio_framework_pack_json::from_json_str::<Din18599Snapshot>(&text, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();assert_eq!(snapshot,serde_json::from_str::<Din18599Snapshot>(&text).unwrap());assert_eq!(roundtrip(&snapshot),snapshot);}}
    for value in choices["invalidUnsigned32"].as_array().unwrap(){let mut invalid=fixture.clone();invalid["zones"][0]["occupants"]=value.clone();let text=serde_json::to_string(&invalid).unwrap();assert!(serde_json::from_str::<Din18599Snapshot>(&text).is_err());assert!(semio_framework_pack_json::from_json_str::<Din18599Snapshot>(&text, semio_framework_pack_json::JsonMemberPolicy::Reject).is_err());}for value in choices["validUnsigned32"].as_array().unwrap(){let mut valid=fixture.clone();valid["dhw"]["dwellingCount"]=value.clone();let text=serde_json::to_string(&valid).unwrap();assert_eq!(semio_framework_pack_json::from_json_str::<Din18599Snapshot>(&text, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap(),serde_json::from_str::<Din18599Snapshot>(&text).unwrap());}
}

#[test]
fn sqlite_snapshot_din18599_every_numeric_domain_retains_each_neutral_binary64_word(){let corpus:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔢️binary64.json")).unwrap();for word in corpus["ieee754Binary64Bits"].as_array().unwrap(){let mut snapshot=fixture();set_every_word(&mut snapshot,f64::from_bits(word.as_str().unwrap().parse().unwrap()));assert_eq!(database(&roundtrip(&snapshot)),database(&snapshot));}}

#[test]
fn sqlite_snapshot_din18599_independent_sqlite_joins_climate_identity_and_plant_edits(){
    use std::{io::Write,process::{Command,Stdio}};
    let mut expected=fixture();let bytes=export_sqlite_database(&database(&expected),SqliteDatabaseLimits::default(),&mut |_|true).unwrap();
    let script="import{Database}from'bun:sqlite';import{Buffer}from'node:buffer';const db=Database.deserialize(new Uint8Array(await Bun.stdin.arrayBuffer()));if(db.query('PRAGMA integrity_check').get().integrity_check!=='ok'||db.query('PRAGMA foreign_key_check').all().length)throw Error('integrity');const rows=db.query('SELECT e.ordinal AS element,z.ordinal AS zone,e.u_value_w_m2k FROM din18599_element e JOIN din18599_zone z ON z.logical_id=e.zone_logical_id WHERE e.id=1 ORDER BY z.ordinal').all();if(rows.length!==2||rows[0].zone!==0||rows[1].zone!==1||rows[0].u_value_w_m2k!==1.125)throw Error('ordered ambiguous logical relationship');if(db.query('SELECT zone_logical_id FROM din18599_element WHERE id=2').get().zone_logical_id!=='missing zone')throw Error('unresolved logical reference');const c=db.query('SELECT artifact_id,artifact_kind,standard,subset FROM din18599_climate_child').get();if(c.artifact_id!=='climate-document'||c.artifact_kind!=='s.stdio.semio'||c.standard!=='table'||c.subset!=='*')throw Error('climate child identity');const b=Buffer.alloc(8);b.writeDoubleBE(0.75);db.run(\"UPDATE din18599_heating SET generation_efficiency=0.75,generation_efficiency_ieee754_bits=?,generation_efficiency_ieee754_class='finite',energy_carrier='Geändert 世界'\",[BigInt.asIntN(64,b.readBigUInt64BE())]);db.run(\"UPDATE din18599_zone SET occupants=4294967294 WHERE id=1\");db.run(\"UPDATE din18599_climate_child SET artifact_id='changed-climate',subset='changed-subset'\");db.run('DELETE FROM din18599_cooling_plant');await Bun.write(Bun.stdout,db.serialize());db.close();";
    let mut child=Command::new("bun").args(["-e",script]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();child.stdin.take().unwrap().write_all(&bytes).unwrap();let output=child.wait_with_output().unwrap();assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));expected.heating.generation_efficiency=0.75;expected.heating.energy_carrier="Geändert 世界".into();expected.zones[0].occupants=4294967294;expected.climate_table.target.artifact_id="changed-climate".into();expected.climate_table.target.dialect.subset="changed-subset".into();expected.cooling.plant=None;assert_eq!(original_owners::with_sqlite_recipient(SqliteDatabaseLimits::default(),&mut |_|true,|sqlite_control|Din18599Snapshot::from_sqlite_database(&import_sqlite_database(&output.stdout,SqliteDatabaseLimits::default(),&mut |_|true).unwrap(), sqlite_control)).unwrap(),expected);
}

#[test]
fn sqlite_snapshot_din18599_refuses_malformed_choices_widths_parents_ordinals_and_word_companions(){let database=database(&fixture());for(table,index,column,value)in[("din18599_document",0,1,SqliteValue::Text("unknown".into())),("din18599_zone",0,16,SqliteValue::Text("unknown".into())),("din18599_zone",0,11,SqliteValue::Integer(4294967296)),("din18599_zone",0,6,SqliteValue::Text("unknown".into())),("din18599_element",0,6,SqliteValue::Text("unknown".into())),("din18599_element",0,14,SqliteValue::Text("unknown".into())),("din18599_zone",1,2,SqliteValue::Integer(0)),("din18599_element",0,2,SqliteValue::Integer(99)),("din18599_document",0,11,SqliteValue::Text("nan".into())),("din18599_climate_month",0,0,SqliteValue::Integer(13)),("din18599_stated_zero",0,2,SqliteValue::Integer(1)),("din18599_stated_zero",1,3,SqliteValue::Text("dhw.storageLossKwhA".into())),("din18599_climate_month",11,5,SqliteValue::Text("nan".into()))]{let mut invalid=database.clone();invalid.table_mut(table).unwrap().rows[index].values[column]=value;assert!(original_owners::with_sqlite_recipient(SqliteDatabaseLimits::default(),&mut |_|true,|sqlite_control|Din18599Snapshot::from_sqlite_database(&invalid, sqlite_control)).is_err(),"{table}");}for name in["climate_child","climate_month","zone","element","heating","dhw","ventilation","cooling","cooling_plant","lighting","renewables","stated_zero"]{let mut invalid=database.clone();invalid.table_mut(&format!("din18599_{name}")).unwrap().rows[0].values[1]=SqliteValue::Integer(99);assert!(original_owners::with_sqlite_recipient(SqliteDatabaseLimits::default(),&mut |_|true,|sqlite_control|Din18599Snapshot::from_sqlite_database(&invalid, sqlite_control)).is_err(),"{name}");}for name in["document","climate_child","climate_month","heating","dhw","ventilation","cooling","lighting","renewables"]{let mut invalid=database.clone();invalid.table_mut(&format!("din18599_{name}")).unwrap().rows.clear();assert!(original_owners::with_sqlite_recipient(SqliteDatabaseLimits::default(),&mut |_|true,|sqlite_control|Din18599Snapshot::from_sqlite_database(&invalid, sqlite_control)).is_err(),"{name}");}}

#[test]
fn sqlite_snapshot_din18599_initial_and_nested_operations_support_cancellation_and_native_admission(){
    let mut snapshot=fixture();assert!(original_owners::with_sqlite_recipient(SqliteDatabaseLimits::default(),&mut |_|false,|sqlite_control|snapshot.to_sqlite_database(sqlite_control)).is_err());assert!(original_owners::with_sqlite_recipient(SqliteDatabaseLimits{max_rows:1,..SqliteDatabaseLimits::default()},&mut |_|true,|sqlite_control|snapshot.to_sqlite_database(sqlite_control)).is_err());assert!(original_owners::with_sqlite_recipient(SqliteDatabaseLimits{max_value_bytes:0,..SqliteDatabaseLimits::default()},&mut |_|true,|sqlite_control|Din18599Snapshot::from_sqlite_database(&database(&snapshot), sqlite_control)).is_err());
    for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{snapshot.preflight_sqlite_snapshot_encoding(encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default())).unwrap();assert!(snapshot.preflight_sqlite_snapshot_encoding(encoding,&mut SqliteSnapshotControl::new(&mut |_|false,SqliteDatabaseLimits::default())).is_err());assert!(snapshot.preflight_sqlite_snapshot_encoding(encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits{max_file_bytes:1024,..SqliteDatabaseLimits::default()})).unwrap_err().to_string().contains("native encoding exceeds file byte limit"));}
    let controls:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🎛️control.json")).unwrap();snapshot.zones=vec![snapshot.zones[0].clone();controls["entityCount"].as_u64().unwrap()as usize];let cancel_at=controls["cancelAt"].as_u64().unwrap()as usize;for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let mut reached=false;assert!(original_owners::encode_native(&snapshot,encoding,&mut SqliteSnapshotControl::new(&mut|event|{if event.phase==SqliteSnapshotPhase::EncodeNative&&event.completed>=cancel_at{reached=true;false}else{true}},SqliteDatabaseLimits::default())).is_err());assert!(reached);}let large=database(&snapshot);for phase in[SqliteSnapshotPhase::ProjectSnapshot,SqliteSnapshotPhase::ReconstructSnapshot]{let mut reached=false;let mut callback=|event:store::sqlite_snapshot::SqliteSnapshotProgress|{if event.phase==phase&&event.completed>=cancel_at{reached=true;false}else{true}};let mut control=SqliteSnapshotControl::new(&mut callback,SqliteDatabaseLimits::default());assert!(if phase==SqliteSnapshotPhase::ProjectSnapshot{snapshot.to_sqlite_database(&mut control).is_err()}else{Din18599Snapshot::from_sqlite_database(&large,&mut control).is_err()});assert!(reached);}
}

#[test]
fn sqlite_snapshot_din18599_large_child_identity_cancels_before_any_encoding_or_semantic_copy(){let mut snapshot=fixture();snapshot.climate_table.child_id="x".repeat(131073);let database=database(&snapshot);for phase in[SqliteSnapshotPhase::ProjectSnapshot,SqliteSnapshotPhase::ReconstructSnapshot,SqliteSnapshotPhase::EncodeNative]{let mut reached=false;let mut callback=|event:store::sqlite_snapshot::SqliteSnapshotProgress|{if event.phase==phase&&event.total>=65536&&event.completed>=65536&&event.completed<event.total{reached=true;false}else{true}};let mut control=SqliteSnapshotControl::new(&mut callback,SqliteDatabaseLimits::default());let rejected=match phase{SqliteSnapshotPhase::ProjectSnapshot=>snapshot.to_sqlite_database(&mut control).is_err(),SqliteSnapshotPhase::ReconstructSnapshot=>Din18599Snapshot::from_sqlite_database(&database,&mut control).is_err(),_=>original_owners::encode_native(&snapshot,SnapshotEncoding::Text,&mut control).is_err()};assert!(rejected);assert!(reached);}}

#[semio_framework_async_macros::async_test]
async fn sqlite_snapshot_din18599_actual_erased_codec_and_declaration_preserve_all_owned_words(){
    use {semio_framework_artifact_reference::ArtifactDialect,store::io::IoPayload,store::io::io_mechanism::io_export_sqlite_snapshot,store::io::io_mechanism::io_import_sqlite_snapshot};
    semio_plugin::PluginBuilder::<_, semio_plugin::app::NoPluginApp>::new("norm-energy").label(semio_plugin::LocalizedLabel::native("DIN18599 owned SQLite", "Eigenes DIN18599-SQLite")).version("0.0.1").package_id("semio:norm-energy").artifact(crate::declaration(crate::definition().unwrap()).unwrap()).try_build().unwrap();let codec=store::os_store::codec_registry::document_codec(semio_s_artifact_norm_din18599_model::DIN18599_DOCUMENT_SCHEMA).await.unwrap().unwrap();let provider=codec.snapshot_sqlite.as_ref().unwrap();let dialect=ArtifactDialect{artifact_kind:"s.norm-energy.din18599".into(),standard:"1".into(),subset:"*".into()};let corpus:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔢️binary64.json")).unwrap();
    for word in corpus["ieee754Binary64Bits"].as_array().unwrap(){let mut snapshot=fixture();set_every_word(&mut snapshot,f64::from_bits(word.as_str().unwrap().parse().unwrap()));let expected=database(&snapshot);for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=match encoding{SnapshotEncoding::Binary=>IoPayload::Binary(<Din18599Snapshot as pack::snapshot::ArtifactPack>::encode_pack_with(&snapshot,&store::PackEncodeOptions::default()).unwrap()),SnapshotEncoding::Text=>IoPayload::Text(<Din18599Snapshot as pack::snapshot::ArtifactDsl>::print_dsl(&snapshot))};let result=original_owners::export_sqlite(provider,&codec.schema,&dialect,&payload,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default())).unwrap().value;assert_eq!(result,expected);let result=original_owners::import_sqlite(provider,&codec.schema,&dialect,result,encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default())).unwrap().value;let restored=match result{IoPayload::Binary(bytes)=><Din18599Snapshot as pack::snapshot::ArtifactPack>::decode_pack(&bytes).unwrap(),IoPayload::Text(text)=><Din18599Snapshot as pack::snapshot::ArtifactDsl>::parse_dsl(&text).unwrap()};assert_eq!(database(&restored),expected);}}
    let snapshot=fixture();let output=async{let original_file_dialect=&dialect;let original_file_input=&snapshot;let original_file_encoding=SnapshotEncoding::Binary;let original_file_limits=SqliteDatabaseLimits::default();let original_file_progress:&mut dyn FnMut(store::sqlite_snapshot::SqliteSnapshotProgress)->bool=&mut |_|true;store::io::testing::with_snapshot_file_decoding(store::io::testing::ORIGINAL_FILE_CALLER,original_file_limits,original_file_progress,async|sqlite_control,native_owner|io_export_sqlite_snapshot(original_file_dialect,original_file_input,original_file_encoding,sqlite_control,native_owner).await).await}.await.unwrap();assert_eq!(async{let original_file_dialect=&dialect;let original_file_input=&output.value;let original_file_limits=SqliteDatabaseLimits::default();let original_file_progress:&mut dyn FnMut(store::sqlite_snapshot::SqliteSnapshotProgress)->bool=&mut |_|true;store::io::testing::with_snapshot_file_encoding(store::io::testing::ORIGINAL_FILE_CALLER,original_file_limits,original_file_progress,async|sqlite_control,native_owner|io_import_sqlite_snapshot::<Din18599Snapshot>(original_file_dialect,original_file_input,sqlite_control,native_owner).await).await}.await.unwrap().value,snapshot);
}

#[test]
fn sqlite_snapshot_din18599_genuine_output_admits_exact_row_and_file_frontiers(){
 use store::{os_store::serialization::ArtifactSqliteSnapshotHost as _,sqlite_snapshot::{SqliteDatabaseLimits,SqliteSnapshotControl,SnapshotEncoding,export_sqlite_database}};
 use std::{io::Write,process::{Command,Stdio}};
 let snapshot=fixture();let limits=SqliteDatabaseLimits::default();let expected=original_owners::with_sqlite_recipient(limits,&mut |_|true,|sqlite_control|snapshot.to_sqlite_database(sqlite_control)).unwrap();let rows=expected.tables.iter().map(|table|table.rows.len()).sum::<usize>();assert!(rows>0);
 let bytes=export_sqlite_database(&expected,limits,&mut |_|true).unwrap();
 let script=r#"import{Database}from'bun:sqlite';const db=Database.deserialize(new Uint8Array(await Bun.stdin.arrayBuffer()),{safeIntegers:true});if(db.query('PRAGMA integrity_check').get().integrity_check!=='ok'||db.query('PRAGMA foreign_key_check').all().length)throw Error('integrity');const tables=db.query("SELECT name FROM sqlite_schema WHERE type='table' ORDER BY name").all();const rows=tables.reduce((n,t)=>n+Number(db.query('SELECT COUNT(*) AS count FROM "'+t.name.replaceAll('"','""')+'"').get().count),0);await Bun.write(Bun.stdout,String(rows));db.close();"#;
 let mut child=Command::new("bun").args(["-e",script]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();child.stdin.take().unwrap().write_all(&bytes).unwrap();let output=child.wait_with_output().unwrap();assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));assert_eq!(String::from_utf8(output.stdout).unwrap().parse::<usize>().unwrap(),rows);
 for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{
  let payload=original_owners::encode_native(&snapshot,encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits{max_rows:rows,..limits})).unwrap();
  let physical=match &payload{store::io::IoPayload::Binary(value)=>value.len(),store::io::IoPayload::Text(value)=>value.len()};assert!(physical>0);
  let repeated=original_owners::encode_native(&snapshot,encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits{max_rows:rows,max_file_bytes:physical,..limits})).unwrap();assert_eq!(repeated,payload);
  let restored=original_owners::decode_native::<Din18599Snapshot>(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,limits)).unwrap();assert_eq!(original_owners::with_sqlite_recipient(limits,&mut |_|true,|sqlite_control|restored.to_sqlite_database(sqlite_control)).unwrap(),expected);
  for restricted in[SqliteDatabaseLimits{max_rows:rows-1,..limits},SqliteDatabaseLimits{max_file_bytes:physical-1,..limits},SqliteDatabaseLimits{max_value_bytes:1,..limits}]{assert!(original_owners::encode_native(&snapshot,encoding,&mut SqliteSnapshotControl::new(&mut |_|true,restricted)).is_err(),"{encoding:?}: {restricted:?}");}
  assert!(original_owners::encode_native(&snapshot,encoding,&mut SqliteSnapshotControl::new(&mut |_|false,limits)).is_err());
 }
}

fn norm_complete_source(case:&serde_json::Value)->Din18599Snapshot{let mut source=fixture();if case["id"]=="emptyCollections"{source.zones.clear();source.elements.clear();source.stated_zeros=None;}source}
fn norm_independent_complete_extent(source:&Din18599Snapshot)->serde_json::Value{
 use store::{os_store::serialization::ArtifactSqliteSnapshotHost as _,sqlite_snapshot::*};use std::{io::Write,process::{Command,Stdio}};let database=original_owners::with_sqlite_recipient(SqliteDatabaseLimits::default(),&mut |_|true,|sqlite_control|source.to_sqlite_database(sqlite_control)).unwrap();let bytes=export_sqlite_database(&database,SqliteDatabaseLimits::default(),&mut |_|true).unwrap();let script=concat!(include_str!("../../../../../../../../../../../../../🧰️framework/🔨️modules/🚪️io/🪶️sqlite-snapshot/🧪️tests/🔮️semantic-extent/🟦️.ts"),"\nawait Bun.write(Bun.stdout,JSON.stringify(independentSqliteExtent(new Uint8Array(await Bun.stdin.arrayBuffer()))));");let mut child=Command::new("bun").args(["-e",script]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();child.stdin.take().unwrap().write_all(&bytes).unwrap();let output=child.wait_with_output().unwrap();assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));serde_json::from_slice(&output.stdout).unwrap()
}
#[test]
fn sqlite_snapshot_din18599_complete_independent_native_semantic_limits(){
 use store::{os_store::serialization::ArtifactSqliteSnapshotHost as _,sqlite_snapshot::*};let contract:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🎛️semantic.json")).unwrap();
 for case in contract["cases"].as_array().unwrap(){let source=norm_complete_source(case);let extent=norm_independent_complete_extent(&source);assert_eq!(extent["rows"],case["rows"]);assert_eq!(extent["valueBytes"],case["valueBytes"]);assert_eq!(extent["schemaBytes"],contract["schemaBytes"]);assert_eq!(extent["tableWidths"],contract["tableWidths"]);let limits=SqliteDatabaseLimits{max_rows:case["rows"].as_u64().unwrap()as usize,max_value_bytes:case["valueBytes"].as_u64().unwrap()as usize,max_schema_bytes:contract["schemaBytes"].as_u64().unwrap()as usize,max_tables:24,max_columns:32,..SqliteDatabaseLimits::default()};let database=original_owners::with_sqlite_recipient(limits,&mut |_|true,|sqlite_control|source.to_sqlite_database(sqlite_control)).unwrap();assert_eq!(original_owners::with_sqlite_recipient(limits,&mut |_|true,|sqlite_control|Din18599Snapshot::from_sqlite_database(&database, sqlite_control)).unwrap(),source);
  for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{source.preflight_sqlite_snapshot_encoding(encoding,&mut SqliteSnapshotControl::new(&mut |_|true,limits)).unwrap();let payload=original_owners::encode_native(&source,encoding,&mut SqliteSnapshotControl::new(&mut |_|true,limits)).unwrap();assert_eq!(original_owners::decode_native::<Din18599Snapshot>(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,limits)).unwrap(),source);
   for short in[SqliteDatabaseLimits{max_rows:limits.max_rows-1,..limits},SqliteDatabaseLimits{max_value_bytes:limits.max_value_bytes-1,..limits},SqliteDatabaseLimits{max_schema_bytes:limits.max_schema_bytes-1,..limits},SqliteDatabaseLimits{max_tables:11,..limits},SqliteDatabaseLimits{max_columns:26,..limits}]{assert!(original_owners::with_sqlite_recipient(short,&mut |_|true,|sqlite_control|source.to_sqlite_database(sqlite_control)).is_err(),"relational copied limits {short:?}");assert!(original_owners::with_sqlite_recipient(short,&mut |_|true,|sqlite_control|Din18599Snapshot::from_sqlite_database(&database, sqlite_control)).is_err(),"reconstruct copied limits {short:?}");assert!(source.preflight_sqlite_snapshot_encoding(encoding,&mut SqliteSnapshotControl::new(&mut |_|true,short)).is_err(),"preflight copied limits {encoding:?} {short:?}");assert!(original_owners::encode_native(&source,encoding,&mut SqliteSnapshotControl::new(&mut |_|true,short)).is_err(),"encoder copied limits {encoding:?} {short:?}");assert!(original_owners::decode_native::<Din18599Snapshot>(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,short)).is_err(),"decoder copied limits {encoding:?} {short:?}");}
  }
 }
}
#[test]
fn sqlite_snapshot_din18599_complete_independent_copied_columns_admission(){
 use store::{os_store::serialization::ArtifactSqliteSnapshotHost as _,sqlite_snapshot::*};let source=fixture();let database=original_owners::with_sqlite_recipient(SqliteDatabaseLimits::default(),&mut |_|true,|sqlite_control|source.to_sqlite_database(sqlite_control)).unwrap();let limits=SqliteDatabaseLimits{max_columns:26,..SqliteDatabaseLimits::default()};assert!(original_owners::with_sqlite_recipient(limits,&mut |_|true,|sqlite_control|source.to_sqlite_database(sqlite_control)).is_err());assert!(original_owners::with_sqlite_recipient(limits,&mut |_|true,|sqlite_control|Din18599Snapshot::from_sqlite_database(&database, sqlite_control)).is_err());for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=original_owners::encode_native(&source,encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default())).unwrap();assert!(source.preflight_sqlite_snapshot_encoding(encoding,&mut SqliteSnapshotControl::new(&mut |_|true,limits)).is_err(),"preflight copied columns {encoding:?}");assert!(original_owners::encode_native(&source,encoding,&mut SqliteSnapshotControl::new(&mut |_|true,limits)).is_err(),"encoder copied columns {encoding:?}");assert!(original_owners::decode_native::<Din18599Snapshot>(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,limits)).is_err(),"decoder copied columns {encoding:?}");}
}

#[test]
fn sqlite_snapshot_din18599_borrowed_complete_gate_copied_limits_exact_and_one_short(){
 use store::{os_store::serialization::ArtifactSqliteSnapshotHost as _,sqlite_snapshot::*};
 let contract:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🎛️semantic.json")).unwrap();let defaults=SqliteDatabaseLimits::default();
 for case in contract["cases"].as_array().unwrap(){let source=norm_complete_source(case);let extent=norm_independent_complete_extent(&source);assert_eq!(extent["rows"],case["rows"]);assert_eq!(extent["valueBytes"],case["valueBytes"]);assert_eq!(extent["schemaBytes"],contract["schemaBytes"]);assert_eq!(extent["tableWidths"],contract["tableWidths"]);
 for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=match encoding{SnapshotEncoding::Binary=>store::io::IoPayload::Binary(<Din18599Snapshot as pack::snapshot::ArtifactPack>::encode_pack_with(&source,&Default::default()).unwrap()),SnapshotEncoding::Text=>store::io::IoPayload::Text(<Din18599Snapshot as pack::snapshot::ArtifactDsl>::print_dsl(&source))};
 for(role,total)in[("rows",case["rows"].as_u64().unwrap()as usize),("bytes",case["valueBytes"].as_u64().unwrap()as usize),("schema",contract["schemaBytes"].as_u64().unwrap()as usize),("tables",24),("columns",32)]{for accepted in[true,false]{let maximum=total-usize::from(!accepted);let limits=match role{"rows"=>SqliteDatabaseLimits{max_rows:maximum,..defaults},"bytes"=>SqliteDatabaseLimits{max_value_bytes:maximum,..defaults},"schema"=>SqliteDatabaseLimits{max_schema_bytes:maximum,..defaults},"tables"=>SqliteDatabaseLimits{max_tables:maximum,..defaults},"columns"=>SqliteDatabaseLimits{max_columns:maximum,..defaults},_=>unreachable!()};let result=original_owners::with_decoding(|native_owner|{let mut output=None;store::decode_sqlite_snapshot_record_native(&payload,<Din18599Snapshot as pack::snapshot::ArtifactDsl>::envelope_id(),Din18599Snapshot::__dsl_spec_producer(),&mut |record, snapshot_output, native| { let constructed: Result<_, semio_framework_value::ValueError> = (|| {semio_s_artifact_norm_din18599_io::sqlite::snapshot::admission::admit(record,native,limits)})(); *snapshot_output = Some(constructed?); Ok(()) },&mut SqliteSnapshotControl::new(&mut |_|true,defaults),native_owner,&mut output)}).result;assert_eq!(result.is_ok(),accepted,"borrowed full CST before typed ownership {encoding:?} {role} {limits:?}");}}}
 source.retire_sqlite_snapshot();}
}


#[test]
fn sqlite_snapshot_din18599_preserves_twelve_pv_evidence_months() {
    let mut snapshot = fixture();
    snapshot.renewables.pv_monthly = Some(serde_json::from_str(include_str!("🧫️fixtures/pv-monthly.json")).unwrap());
    assert_eq!(roundtrip(&snapshot), snapshot);
    snapshot.renewables.pv_monthly = None;
    assert_eq!(roundtrip(&snapshot), snapshot);
}

#[test]
fn sqlite_snapshot_transparent_area_ratio_preserves_absence_zero_and_exact_value() {
    for value in [None, Some(0.0), Some(0.7), Some(1.0)] {
        let mut snapshot = fixture();
        snapshot.elements[0].transparent_area_ratio = value;
        assert_eq!(roundtrip(&snapshot), snapshot);
        for encoding in [SnapshotEncoding::Binary, SnapshotEncoding::Text] {
            let payload = match encoding { SnapshotEncoding::Binary => store::io::IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&snapshot)), SnapshotEncoding::Text => store::io::IoPayload::Text(pack::snapshot::ArtifactDsl::print_dsl(&snapshot)) };
            assert_eq!(original_owners::decode_native::<Din18599Snapshot>(&payload, &mut SqliteSnapshotControl::new(&mut |_| true, SqliteDatabaseLimits::default())).unwrap(), snapshot);
        }
    }
}

#[test]
fn sqlite_snapshot_preserves_extended_bridge_evidence_and_signed_values() {
    use semio_s_artifact_norm_din18599_model::{ThermalBridgeCategory, ThermalBridgeCorrectionEvidence, ThermalBridgeEvidence};
    let mut snapshot = fixture();
    snapshot.thermal_bridge_correction = Some(ThermalBridgeCorrectionEvidence { category: ThermalBridgeCategory::B, coverage_confirmed: true, bridges: vec![
        ThermalBridgeEvidence { id: "reveal".into(), source: "Bavaria guide".into(), length_m: 48.3, actual_psi_w_mk: 0.18, reference_psi_w_mk: Some(0.07) },
        ThermalBridgeEvidence { id: "other".into(), source: "project simulation".into(), length_m: 2.0, actual_psi_w_mk: -0.02, reference_psi_w_mk: None },
    ] });
    assert_eq!(roundtrip(&snapshot), snapshot);
    for encoding in [SnapshotEncoding::Binary, SnapshotEncoding::Text] {
        let payload = match encoding { SnapshotEncoding::Binary => store::io::IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&snapshot)), SnapshotEncoding::Text => store::io::IoPayload::Text(pack::snapshot::ArtifactDsl::print_dsl(&snapshot)) };
        let decoded = original_owners::decode_native::<Din18599Snapshot>(&payload, &mut store::sqlite_snapshot::SqliteSnapshotControl::new(&mut |_| true, Default::default())).unwrap();
        assert_eq!(decoded, snapshot);
    }
}

#[test]
fn sqlite_snapshot_preserves_documented_air_treatment() {
    use semio_s_artifact_norm_din18599_model::{AirTreatmentEvidence, AirTreatmentPeriod, AirTreatmentProcess, AirTreatmentScope};
    let mut snapshot = fixture();
    snapshot.air_treatment_evidence = Some(AirTreatmentEvidence { period: AirTreatmentPeriod::July, process: AirTreatmentProcess::Cooling, indicator_kwh_per_m3_h: 0.15, airflow_m3_h: 500.0, indicator_reference: "adjusted".into(), airflow_reference: "design".into(), scope: AirTreatmentScope::NonResidentialMechanicalOutsideAir });
    assert_eq!(roundtrip(&snapshot), snapshot);
    assert_eq!(database(&snapshot).table("din18599_air_treatment").unwrap().rows.len(), 1);
}
