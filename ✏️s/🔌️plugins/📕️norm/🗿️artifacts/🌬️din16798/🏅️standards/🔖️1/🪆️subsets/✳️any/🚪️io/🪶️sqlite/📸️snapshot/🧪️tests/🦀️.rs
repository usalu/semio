//! 🌬️ Complete building subject fidelity, independent semantic SQL and actual declaration-owned I/O laws.
use semio_framework_test_original_snapshot_owners as original_owners;
use pack::snapshot::ArtifactSqliteSnapshot as _;
use semio_s_artifact_norm_din16798_model::Din16798Snapshot;
#[test]
fn sqlite_snapshot_din16798_owned_native_decoder_controls_both_physical_payloads(){
 use store::io::IoPayload;
 let snapshot=fixture();let limits=SqliteDatabaseLimits::default();
 for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{
  let payload=match encoding{SnapshotEncoding::Binary=>IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&snapshot)),SnapshotEncoding::Text=>IoPayload::Text(pack::snapshot::ArtifactDsl::print_dsl(&snapshot))};
  let restored=original_owners::decode_native::<Din16798Snapshot>(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,limits)).unwrap();assert_eq!(restored,snapshot);
  assert!(original_owners::decode_native::<Din16798Snapshot>(&payload,&mut SqliteSnapshotControl::new(&mut |_|false,limits)).is_err());
  assert!(original_owners::decode_native::<Din16798Snapshot>(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits{max_value_bytes:1,..limits})).is_err());
  assert!(original_owners::decode_native::<Din16798Snapshot>(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits{max_file_bytes:1,..limits})).is_err());
 }
}
use store::{os_store::serialization::ArtifactSqliteSnapshotHost,sqlite_snapshot::{export_sqlite_database,import_sqlite_database,SnapshotEncoding,SqliteDatabase,SqliteDatabaseLimits,SqliteSnapshotControl,SqliteSnapshotPhase,SqliteValue}};

fn fixture()->Din16798Snapshot{semio_framework_pack_json::from_json_str(include_str!("🧫️fixtures/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()}
fn database(snapshot:&Din16798Snapshot)->SqliteDatabase{original_owners::with_sqlite_recipient(SqliteDatabaseLimits::default(),&mut |_|true,|sqlite_control|snapshot.to_sqlite_database(sqlite_control)).unwrap()}
fn roundtrip(snapshot:&Din16798Snapshot)->Din16798Snapshot{let bytes=export_sqlite_database(&database(snapshot),SqliteDatabaseLimits::default(),&mut |_|true).unwrap();original_owners::with_sqlite_recipient(SqliteDatabaseLimits::default(),&mut |_|true,|sqlite_control|Din16798Snapshot::from_sqlite_database(&import_sqlite_database(&bytes,SqliteDatabaseLimits::default(),&mut |_|true).unwrap(), sqlite_control)).unwrap()}

#[test]
fn hourly_comfort_preserves_all_hours_and_binary_words(){
    use semio_s_artifact_norm_din16798_model::{HourlyComfortEvidence,HourlyComfortSample};
    let f:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/⏱️hourly.json")).unwrap();
    let sample=HourlyComfortSample{outdoor_mean_c:f["sample"]["outdoorMeanC"].as_f64().unwrap(),operative_c:f["sample"]["operativeC"].as_f64().unwrap(),occupied_fraction:f["sample"]["occupiedFraction"].as_f64().unwrap()};
    let mut snapshot=fixture();snapshot.zones[0].hourly_comfort=Some(HourlyComfortEvidence{simulation_validation:f["simulationValidation"].as_str().unwrap().into(),test_reference_year:f["testReferenceYear"].as_str().unwrap().into(),reference_point:f["referencePoint"].as_str().unwrap().into(),temperature_stratified:true,reference_height_m:f["referenceHeightM"].as_f64().unwrap(),reference_height_justification:f["referenceHeightJustification"].as_str().unwrap().into(),adjustable_clothing:false,samples:vec![sample;8760]});
    snapshot.zones[0].hourly_comfort.as_mut().unwrap().samples[8759].operative_c=f64::from_bits(0x8000000000000000);
    let actual=roundtrip(&snapshot);assert_eq!(actual.zones[0].hourly_comfort.as_ref().unwrap().samples[8759].operative_c.to_bits(),0x8000000000000000);assert_eq!(database(&actual),database(&snapshot));
    let limits=SqliteDatabaseLimits::default();let payload=original_owners::encode_native(&snapshot,SnapshotEncoding::Binary,&mut SqliteSnapshotControl::new(&mut |_|true,limits)).unwrap();let decoded=original_owners::decode_native::<Din16798Snapshot>(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,limits)).unwrap();assert_eq!(database(&decoded),database(&snapshot));
    snapshot.zones[0].hourly_comfort.as_mut().unwrap().samples.pop();assert!(original_owners::with_sqlite_recipient(SqliteDatabaseLimits::default(),&mut |_|true,|control|snapshot.to_sqlite_database(control)).is_err());
}

#[test]
fn unoccupied_ventilation_is_owned_by_its_zone_and_round_trips() {
    let mut snapshot=fixture();
    snapshot.zones[0].unoccupied_ventilation=Some(semio_framework_pack_json::from_json_str(
        include_str!("🧫️fixtures/🌙️unoccupied.json"), semio_framework_pack_json::JsonMemberPolicy::Reject,
    ).unwrap());
    assert_eq!(roundtrip(&snapshot),snapshot);
    let actual=database(&snapshot);
    assert_eq!(actual.table("din16798_unoccupied_ventilation").unwrap().rows.len(),1);
}

fn set_every_word(s:&mut Din16798Snapshot,value:f64){
    s.theta_rm_c=value;s.outdoor_co2_ppm=value;s.envelope_n50_h_inv=value;s.envelope_volume_m3=value;s.cellar_area_m2=value;s.cellar_ventilation_m3_h=value;s.night_setback_k=value;
    for z in &mut s.zones{z.floor_area_m2=value;z.t_op_winter_c=value;z.t_op_summer_c=value;z.air_speed_m_s=value;z.clothing_clo=value;z.metabolic_rate_met=value;z.rh_percent=value;z.outdoor_air_supplied_m3_h=value;z.co2_ppm=value;z.illuminance_lx=value;z.noise_db=value;z.turbulence_intensity_percent=value;}
    for v in &mut s.vent_systems{v.sfp_w_m3_s=value;v.heat_recovery_eta=value;v.humidification_required_kg_h=value;v.humidification_provided_kg_h=value;v.fan_q_v_m3_s=value;v.fan_t_run_h=value;v.duct_test_pressure_pa=value;v.duct_leakage_m3_s_m2=value;v.design_airflow_m3_h=value;}
}

#[test]
fn sqlite_snapshot_din16798_actual_bare_factory_exposes_owned_relational_capability(){let codec=store::bare_artifact_codec::<Din16798Snapshot,semio_s_artifact_norm_din16798_mutations::Din16798Mutation>(semio_s_artifact_norm_din16798_model::DIN16798_DOCUMENT_SCHEMA);assert!(codec.snapshot_sqlite.is_some(),"DIN16798 has no owned relational capability");}

/// 🗂️ `value` without the members that record nothing: an absent member and `null` are the same document.
fn recorded(value:serde_json::Value)->serde_json::Value{
    match value{
        serde_json::Value::Object(members)=>members.into_iter().filter(|(_,member)|!member.is_null()).map(|(name,member)|(name,recorded(member))).collect(),
        serde_json::Value::Array(items)=>items.into_iter().map(recorded).collect(),
        other=>other,
    }
}

#[test]
fn sqlite_snapshot_din16798_all_neutral_fields_agree_with_serde_and_empty_domains(){let snapshot=fixture();assert_eq!(recorded(serde_json::to_value(&snapshot).unwrap()),recorded(serde_json::from_str::<serde_json::Value>(include_str!("🧫️fixtures/🔣️.json")).unwrap()));assert_eq!(roundtrip(&snapshot),snapshot);let mut empty=snapshot;empty.zones.clear();empty.vent_systems.clear();assert_eq!(database(&empty).tables.len(),include_str!("../🗄️.sql").to_ascii_uppercase().matches("CREATE TABLE").count(),"an empty document keeps every table of the schema");assert_eq!(roundtrip(&empty),empty);}

#[test]
fn sqlite_snapshot_din16798_native_unsigned_widths_and_annex_agree_with_serde(){
    let choices:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🛂️choices.json")).unwrap();let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for(owner,field,width)in[("zones","occupants","Unsigned32"),("ventSystems","yearsSinceInspection","Unsigned32"),("ventSystems","sfpRequiredClass","Unsigned8")]{
        for value in choices[format!("invalid{width}")].as_array().unwrap(){let mut invalid=fixture.clone();invalid[owner][0][field]=value.clone();let text=serde_json::to_string(&invalid).unwrap();assert!(serde_json::from_str::<Din16798Snapshot>(&text).is_err());assert!(semio_framework_pack_json::from_json_str::<Din16798Snapshot>(&text, semio_framework_pack_json::JsonMemberPolicy::Reject).is_err());}
        for value in choices[format!("valid{width}")].as_array().unwrap(){let mut valid=fixture.clone();valid[owner][0][field]=value.clone();let text=serde_json::to_string(&valid).unwrap();assert_eq!(serde_json::from_str::<Din16798Snapshot>(&text).unwrap(),semio_framework_pack_json::from_json_str::<Din16798Snapshot>(&text, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());}
    }
    for value in choices["annex"].as_array().unwrap(){let mut valid=fixture.clone();valid["annex"]=value.clone();let text=serde_json::to_string(&valid).unwrap();let snapshot=semio_framework_pack_json::from_json_str::<Din16798Snapshot>(&text, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();assert_eq!(serde_json::from_str::<Din16798Snapshot>(&text).unwrap(),snapshot);assert_eq!(roundtrip(&snapshot),snapshot);}
    let mut invalid=fixture;invalid["annex"]=serde_json::Value::String("unknown".into());let text=serde_json::to_string(&invalid).unwrap();assert!(serde_json::from_str::<Din16798Snapshot>(&text).is_err());assert!(semio_framework_pack_json::from_json_str::<Din16798Snapshot>(&text, semio_framework_pack_json::JsonMemberPolicy::Reject).is_err());
}

#[test]
fn sqlite_snapshot_din16798_every_numeric_domain_preserves_all_neutral_binary64_words(){let corpus:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔢️binary64.json")).unwrap();for word in corpus["ieee754Binary64Bits"].as_array().unwrap(){let mut snapshot=fixture();set_every_word(&mut snapshot,f64::from_bits(word.as_str().unwrap().parse().unwrap()));assert_eq!(database(&roundtrip(&snapshot)),database(&snapshot));}}

#[test]
fn sqlite_snapshot_din16798_independent_sqlite_joins_and_domain_edits(){
    use std::{io::Write,process::{Command,Stdio}};
    let mut expected=fixture();let bytes=export_sqlite_database(&database(&expected),SqliteDatabaseLimits::default(),&mut |_|true).unwrap();
    let script="import{Database}from'bun:sqlite';import{Buffer}from'node:buffer';const db=Database.deserialize(new Uint8Array(await Bun.stdin.arrayBuffer()));if(db.query('PRAGMA integrity_check').get().integrity_check!=='ok'||db.query('PRAGMA foreign_key_check').all().length)throw Error('integrity');const rows=db.query('SELECT z.ordinal,z.floor_area_m2,v.ordinal AS system_ordinal,v.sfp_w_m3_s FROM din16798_zone z JOIN din16798_vent_system v ON v.logical_id=z.vent_system_logical_id WHERE z.id=1 ORDER BY v.ordinal').all();if(rows.length!==2||rows[0].floor_area_m2!==120.25||rows[0].sfp_w_m3_s!==1500.25||rows[1].sfp_w_m3_s!==-1500.25)throw Error('ordered ambiguous logical relationships');if(db.query('SELECT vent_system_logical_id FROM din16798_zone WHERE id=2').get().vent_system_logical_id!=='missing system')throw Error('missing logical target');const word=value=>{const b=Buffer.alloc(8);b.writeDoubleBE(value);return BigInt.asIntN(64,b.readBigUInt64BE())};db.run(\"UPDATE din16798_zone SET floor_area_m2=42.5,floor_area_m2_ieee754_bits=?,floor_area_m2_ieee754_class='finite',name='Geändert 世界',occupants=4294967294 WHERE id=1\",[word(42.5)]);db.run(\"UPDATE din16798_vent_system SET sfp_required_class=254,years_since_inspection=4294967293 WHERE id=1\");db.run(\"UPDATE din16798_document SET annex='En'\");await Bun.write(Bun.stdout,db.serialize());db.close();";
    let mut child=Command::new("bun").args(["-e",script]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();child.stdin.take().unwrap().write_all(&bytes).unwrap();let output=child.wait_with_output().unwrap();assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    expected.zones[0].floor_area_m2=42.5;expected.zones[0].name="Geändert 世界".into();expected.zones[0].occupants=4294967294;expected.vent_systems[0].sfp_required_class=254;expected.vent_systems[0].years_since_inspection=4294967293;expected.annex=semio_s_plugin_norm_compliance::AnnexChoice::En;
    assert_eq!(original_owners::with_sqlite_recipient(SqliteDatabaseLimits::default(),&mut |_|true,|sqlite_control|Din16798Snapshot::from_sqlite_database(&import_sqlite_database(&output.stdout,SqliteDatabaseLimits::default(),&mut |_|true).unwrap(), sqlite_control)).unwrap(),expected);
}

#[test]
fn sqlite_snapshot_din16798_refuses_malformed_annex_widths_ordinals_parents_and_words(){
    let database=database(&fixture());for(table,index,column,value)in[("din16798_document",0,1,SqliteValue::Text("unknown".into())),("din16798_zone",0,7,SqliteValue::Integer(4294967296)),("din16798_vent_system",0,7,SqliteValue::Integer(256)),("din16798_vent_system",0,11,SqliteValue::Integer(-1)),("din16798_zone",0,1,SqliteValue::Integer(99)),("din16798_zone",1,2,SqliteValue::Integer(0)),("din16798_zone",0,2,SqliteValue::Integer(99)),("din16798_vent_system",0,1,SqliteValue::Integer(99)),("din16798_vent_system",1,2,SqliteValue::Integer(0)),("din16798_document",0,10,SqliteValue::Text("nan".into()))]{let mut invalid=database.clone();invalid.table_mut(table).unwrap().rows[index].values[column]=value;assert!(original_owners::with_sqlite_recipient(SqliteDatabaseLimits::default(),&mut |_|true,|sqlite_control|Din16798Snapshot::from_sqlite_database(&invalid, sqlite_control)).is_err(),"{table}");}
    let mut invalid=database.clone();invalid.table_mut("din16798_document").unwrap().rows.clear();assert!(original_owners::with_sqlite_recipient(SqliteDatabaseLimits::default(),&mut |_|true,|sqlite_control|Din16798Snapshot::from_sqlite_database(&invalid, sqlite_control)).is_err());
}

#[test]
fn sqlite_snapshot_din16798_initial_and_nested_operations_support_cancellation_and_native_admission(){
    let mut snapshot=fixture();assert!(original_owners::with_sqlite_recipient(SqliteDatabaseLimits::default(),&mut |_|false,|sqlite_control|snapshot.to_sqlite_database(sqlite_control)).is_err());assert!(original_owners::with_sqlite_recipient(SqliteDatabaseLimits{max_rows:1,..SqliteDatabaseLimits::default()},&mut |_|true,|sqlite_control|snapshot.to_sqlite_database(sqlite_control)).is_err());assert!(original_owners::with_sqlite_recipient(SqliteDatabaseLimits{max_value_bytes:0,..SqliteDatabaseLimits::default()},&mut |_|true,|sqlite_control|Din16798Snapshot::from_sqlite_database(&database(&snapshot), sqlite_control)).is_err());
    for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{snapshot.preflight_sqlite_snapshot_encoding(encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default())).unwrap();assert!(snapshot.preflight_sqlite_snapshot_encoding(encoding,&mut SqliteSnapshotControl::new(&mut |_|false,SqliteDatabaseLimits::default())).is_err());assert!(snapshot.preflight_sqlite_snapshot_encoding(encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits{max_file_bytes:1024,..SqliteDatabaseLimits::default()})).unwrap_err().to_string().contains("native encoding exceeds file byte limit"));}
    let controls:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🎛️control.json")).unwrap();snapshot.zones=vec![snapshot.zones[0].clone();controls["entityCount"].as_u64().unwrap()as usize];let cancel_at=controls["cancelAt"].as_u64().unwrap()as usize;
    for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let mut reached=false;assert!(original_owners::encode_native(&snapshot,encoding,&mut SqliteSnapshotControl::new(&mut|event|{if event.phase==SqliteSnapshotPhase::EncodeNative&&event.completed>=cancel_at{reached=true;false}else{true}},SqliteDatabaseLimits::default())).is_err());assert!(reached);}
    let large=database(&snapshot);for phase in[SqliteSnapshotPhase::ProjectSnapshot,SqliteSnapshotPhase::ReconstructSnapshot]{let mut reached=false;let mut callback=|event:store::sqlite_snapshot::SqliteSnapshotProgress|{if event.phase==phase&&event.completed>=cancel_at{reached=true;false}else{true}};let mut control=SqliteSnapshotControl::new(&mut callback,SqliteDatabaseLimits::default());assert!(if phase==SqliteSnapshotPhase::ProjectSnapshot{snapshot.to_sqlite_database(&mut control).is_err()}else{Din16798Snapshot::from_sqlite_database(&large,&mut control).is_err()});assert!(reached);}
}

#[test]
fn sqlite_snapshot_din16798_large_owned_text_cancels_before_projection_reconstruction_and_encoding_copy(){let mut snapshot=fixture();snapshot.zones[0].name="x".repeat(131073);let database=database(&snapshot);for phase in[SqliteSnapshotPhase::ProjectSnapshot,SqliteSnapshotPhase::ReconstructSnapshot,SqliteSnapshotPhase::EncodeNative]{let mut reached=false;let mut callback=|event:store::sqlite_snapshot::SqliteSnapshotProgress|{if event.phase==phase&&event.total>=65536&&event.completed>=65536&&event.completed<event.total{reached=true;false}else{true}};let mut control=SqliteSnapshotControl::new(&mut callback,SqliteDatabaseLimits::default());let rejected=match phase{SqliteSnapshotPhase::ProjectSnapshot=>snapshot.to_sqlite_database(&mut control).is_err(),SqliteSnapshotPhase::ReconstructSnapshot=>Din16798Snapshot::from_sqlite_database(&database,&mut control).is_err(),_=>original_owners::encode_native(&snapshot,SnapshotEncoding::Text,&mut control).is_err()};assert!(rejected);assert!(reached);}}

#[semio_framework_async_macros::async_test]
async fn sqlite_snapshot_din16798_actual_erased_codec_and_declaration_preserve_all_owned_words(){
    use {semio_framework_artifact_reference::ArtifactDialect,store::io::IoPayload,store::io::io_mechanism::io_export_sqlite_snapshot,store::io::io_mechanism::io_import_sqlite_snapshot};
    semio_plugin::PluginBuilder::<_, semio_plugin::app::NoPluginApp>::new("norm-energy").label(semio_plugin::LocalizedLabel::native("DIN16798 owned SQLite", "Eigenes DIN16798-SQLite")).version("0.0.1").package_id("semio:norm-energy").artifact(crate::declaration(crate::definition().unwrap()).unwrap()).try_build().unwrap();let codec=store::os_store::codec_registry::document_codec(semio_s_artifact_norm_din16798_model::DIN16798_DOCUMENT_SCHEMA).await.unwrap().unwrap();let provider=codec.snapshot_sqlite.as_ref().unwrap();let dialect=ArtifactDialect{artifact_kind:"s.norm-energy.din16798".into(),standard:"1".into(),subset:"*".into()};
    let corpus:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔢️binary64.json")).unwrap();for word in corpus["ieee754Binary64Bits"].as_array().unwrap(){let mut snapshot=fixture();set_every_word(&mut snapshot,f64::from_bits(word.as_str().unwrap().parse().unwrap()));let expected=database(&snapshot);for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=match encoding{SnapshotEncoding::Binary=>IoPayload::Binary(<Din16798Snapshot as pack::snapshot::ArtifactPack>::encode_pack_with(&snapshot,&store::PackEncodeOptions::default()).unwrap()),SnapshotEncoding::Text=>IoPayload::Text(<Din16798Snapshot as pack::snapshot::ArtifactDsl>::print_dsl(&snapshot))};let result=original_owners::export_sqlite(provider,&codec.schema,&dialect,&payload,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default())).unwrap().value;assert_eq!(result,expected);let result=original_owners::import_sqlite(provider,&codec.schema,&dialect,result,encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default())).unwrap().value;let restored=match result{IoPayload::Binary(bytes)=><Din16798Snapshot as pack::snapshot::ArtifactPack>::decode_pack(&bytes).unwrap(),IoPayload::Text(text)=><Din16798Snapshot as pack::snapshot::ArtifactDsl>::parse_dsl(&text).unwrap()};assert_eq!(database(&restored),expected);}}
    let snapshot=fixture();let output=async{let original_file_dialect=&dialect;let original_file_input=&snapshot;let original_file_encoding=SnapshotEncoding::Binary;let original_file_limits=SqliteDatabaseLimits::default();let original_file_progress:&mut dyn FnMut(store::sqlite_snapshot::SqliteSnapshotProgress)->bool=&mut |_|true;store::io::testing::with_snapshot_file_decoding(store::io::testing::ORIGINAL_FILE_CALLER,original_file_limits,original_file_progress,async|sqlite_control,native_owner|io_export_sqlite_snapshot(original_file_dialect,original_file_input,original_file_encoding,sqlite_control,native_owner).await).await}.await.unwrap();assert_eq!(async{let original_file_dialect=&dialect;let original_file_input=&output.value;let original_file_limits=SqliteDatabaseLimits::default();let original_file_progress:&mut dyn FnMut(store::sqlite_snapshot::SqliteSnapshotProgress)->bool=&mut |_|true;store::io::testing::with_snapshot_file_encoding(store::io::testing::ORIGINAL_FILE_CALLER,original_file_limits,original_file_progress,async|sqlite_control,native_owner|io_import_sqlite_snapshot::<Din16798Snapshot>(original_file_dialect,original_file_input,sqlite_control,native_owner).await).await}.await.unwrap().value,snapshot);
}

#[test]
fn sqlite_snapshot_din16798_genuine_output_admits_exact_row_and_file_frontiers(){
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
  let restored=original_owners::decode_native::<Din16798Snapshot>(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,limits)).unwrap();assert_eq!(original_owners::with_sqlite_recipient(limits,&mut |_|true,|sqlite_control|restored.to_sqlite_database(sqlite_control)).unwrap(),expected);
  for restricted in[SqliteDatabaseLimits{max_rows:rows-1,..limits},SqliteDatabaseLimits{max_file_bytes:physical-1,..limits},SqliteDatabaseLimits{max_value_bytes:1,..limits}]{assert!(original_owners::encode_native(&snapshot,encoding,&mut SqliteSnapshotControl::new(&mut |_|true,restricted)).is_err(),"{encoding:?}: {restricted:?}");}
  assert!(original_owners::encode_native(&snapshot,encoding,&mut SqliteSnapshotControl::new(&mut |_|false,limits)).is_err());
 }
}

fn norm_complete_source(case:&serde_json::Value)->Din16798Snapshot{let mut source=fixture();if case["id"]=="emptyCollections"{source.zones.clear();source.vent_systems.clear();}source}
fn norm_independent_complete_extent(source:&Din16798Snapshot)->serde_json::Value{
 use store::{os_store::serialization::ArtifactSqliteSnapshotHost as _,sqlite_snapshot::*};use std::{io::Write,process::{Command,Stdio}};let database=original_owners::with_sqlite_recipient(SqliteDatabaseLimits::default(),&mut |_|true,|sqlite_control|source.to_sqlite_database(sqlite_control)).unwrap();let bytes=export_sqlite_database(&database,SqliteDatabaseLimits::default(),&mut |_|true).unwrap();let script=concat!(include_str!("../../../../../../../../../../../../../🧰️framework/🔨️modules/🚪️io/🪶️sqlite-snapshot/🧪️tests/🔮️semantic-extent/🟦️.ts"),"\nawait Bun.write(Bun.stdout,JSON.stringify(independentSqliteExtent(new Uint8Array(await Bun.stdin.arrayBuffer()))));");let mut child=Command::new("bun").args(["-e",script]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();child.stdin.take().unwrap().write_all(&bytes).unwrap();let output=child.wait_with_output().unwrap();assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));serde_json::from_slice(&output.stdout).unwrap()
}
#[test]
fn sqlite_snapshot_din16798_complete_independent_native_semantic_limits(){
 use store::{os_store::serialization::ArtifactSqliteSnapshotHost as _,sqlite_snapshot::*};let contract:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🎛️semantic.json")).unwrap();
 for case in contract["cases"].as_array().unwrap(){let source=norm_complete_source(case);let extent=norm_independent_complete_extent(&source);assert_eq!(extent["rows"],case["rows"]);assert_eq!(extent["valueBytes"],case["valueBytes"]);assert_eq!(extent["schemaBytes"],contract["schemaBytes"]);assert_eq!(extent["tableWidths"],contract["tableWidths"]);let limits=SqliteDatabaseLimits{max_rows:case["rows"].as_u64().unwrap()as usize,max_value_bytes:case["valueBytes"].as_u64().unwrap()as usize,max_schema_bytes:contract["schemaBytes"].as_u64().unwrap()as usize,max_tables:20,max_columns:49,..SqliteDatabaseLimits::default()};let database=original_owners::with_sqlite_recipient(limits,&mut |_|true,|sqlite_control|source.to_sqlite_database(sqlite_control)).unwrap();assert_eq!(original_owners::with_sqlite_recipient(limits,&mut |_|true,|sqlite_control|Din16798Snapshot::from_sqlite_database(&database, sqlite_control)).unwrap(),source);
  for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{source.preflight_sqlite_snapshot_encoding(encoding,&mut SqliteSnapshotControl::new(&mut |_|true,limits)).unwrap();let payload=original_owners::encode_native(&source,encoding,&mut SqliteSnapshotControl::new(&mut |_|true,limits)).unwrap();assert_eq!(original_owners::decode_native::<Din16798Snapshot>(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,limits)).unwrap(),source);
   for short in[SqliteDatabaseLimits{max_rows:limits.max_rows-1,..limits},SqliteDatabaseLimits{max_value_bytes:limits.max_value_bytes-1,..limits},SqliteDatabaseLimits{max_schema_bytes:limits.max_schema_bytes-1,..limits},SqliteDatabaseLimits{max_tables:19,..limits},SqliteDatabaseLimits{max_columns:48,..limits}]{assert!(original_owners::with_sqlite_recipient(short,&mut |_|true,|sqlite_control|source.to_sqlite_database(sqlite_control)).is_err(),"relational copied limits {short:?}");assert!(original_owners::with_sqlite_recipient(short,&mut |_|true,|sqlite_control|Din16798Snapshot::from_sqlite_database(&database, sqlite_control)).is_err(),"reconstruct copied limits {short:?}");assert!(source.preflight_sqlite_snapshot_encoding(encoding,&mut SqliteSnapshotControl::new(&mut |_|true,short)).is_err(),"preflight copied limits {encoding:?} {short:?}");assert!(original_owners::encode_native(&source,encoding,&mut SqliteSnapshotControl::new(&mut |_|true,short)).is_err(),"encoder copied limits {encoding:?} {short:?}");assert!(original_owners::decode_native::<Din16798Snapshot>(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,short)).is_err(),"decoder copied limits {encoding:?} {short:?}");}
  }
 }
}
#[test]
fn sqlite_snapshot_din16798_complete_independent_copied_columns_admission(){
 use store::{os_store::serialization::ArtifactSqliteSnapshotHost as _,sqlite_snapshot::*};let source=fixture();let database=original_owners::with_sqlite_recipient(SqliteDatabaseLimits::default(),&mut |_|true,|sqlite_control|source.to_sqlite_database(sqlite_control)).unwrap();let limits=SqliteDatabaseLimits{max_columns:48,..SqliteDatabaseLimits::default()};assert!(original_owners::with_sqlite_recipient(limits,&mut |_|true,|sqlite_control|source.to_sqlite_database(sqlite_control)).is_err());assert!(original_owners::with_sqlite_recipient(limits,&mut |_|true,|sqlite_control|Din16798Snapshot::from_sqlite_database(&database, sqlite_control)).is_err());for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=original_owners::encode_native(&source,encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default())).unwrap();assert!(source.preflight_sqlite_snapshot_encoding(encoding,&mut SqliteSnapshotControl::new(&mut |_|true,limits)).is_err(),"preflight copied columns {encoding:?}");assert!(original_owners::encode_native(&source,encoding,&mut SqliteSnapshotControl::new(&mut |_|true,limits)).is_err(),"encoder copied columns {encoding:?}");assert!(original_owners::decode_native::<Din16798Snapshot>(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,limits)).is_err(),"decoder copied columns {encoding:?}");}
}

#[test]
fn sqlite_snapshot_din16798_borrowed_complete_gate_copied_limits_exact_and_one_short(){
 use store::{os_store::serialization::ArtifactSqliteSnapshotHost as _,sqlite_snapshot::*};
 let contract:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🎛️semantic.json")).unwrap();let defaults=SqliteDatabaseLimits::default();
 for case in contract["cases"].as_array().unwrap(){let source=norm_complete_source(case);let extent=norm_independent_complete_extent(&source);assert_eq!(extent["rows"],case["rows"]);assert_eq!(extent["valueBytes"],case["valueBytes"]);assert_eq!(extent["schemaBytes"],contract["schemaBytes"]);assert_eq!(extent["tableWidths"],contract["tableWidths"]);
 for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=match encoding{SnapshotEncoding::Binary=>store::io::IoPayload::Binary(<Din16798Snapshot as pack::snapshot::ArtifactPack>::encode_pack_with(&source,&Default::default()).unwrap()),SnapshotEncoding::Text=>store::io::IoPayload::Text(<Din16798Snapshot as pack::snapshot::ArtifactDsl>::print_dsl(&source))};
 for(role,total)in[("rows",case["rows"].as_u64().unwrap()as usize),("bytes",case["valueBytes"].as_u64().unwrap()as usize),("schema",contract["schemaBytes"].as_u64().unwrap()as usize),("tables",20),("columns",49)]{for accepted in[true,false]{let maximum=total-usize::from(!accepted);let limits=match role{"rows"=>SqliteDatabaseLimits{max_rows:maximum,..defaults},"bytes"=>SqliteDatabaseLimits{max_value_bytes:maximum,..defaults},"schema"=>SqliteDatabaseLimits{max_schema_bytes:maximum,..defaults},"tables"=>SqliteDatabaseLimits{max_tables:maximum,..defaults},"columns"=>SqliteDatabaseLimits{max_columns:maximum,..defaults},_=>unreachable!()};let result=original_owners::with_decoding(|native_owner|{let mut output=None;store::decode_sqlite_snapshot_record_native(&payload,<Din16798Snapshot as pack::snapshot::ArtifactDsl>::envelope_id(),Din16798Snapshot::__dsl_spec_producer(),&mut |record, snapshot_output, native| { let constructed: Result<_, semio_framework_value::ValueError> = (|| {semio_s_artifact_norm_din16798_io::sqlite::snapshot::admission::admit(record,native,limits)})(); *snapshot_output = Some(constructed?); Ok(()) },&mut SqliteSnapshotControl::new(&mut |_|true,defaults),native_owner,&mut output)}).result;assert_eq!(result.is_ok(),accepted,"borrowed full CST before typed ownership {encoding:?} {role} {limits:?}");}}}
 source.retire_sqlite_snapshot();}
}

#[test]
fn local_thermal_comfort_preserves_optional_measurements_and_binary_words(){
    use semio_s_artifact_norm_din16798_model::LocalThermalComfortEvidence;
    let mut snapshot=fixture();let mut evidence:LocalThermalComfortEvidence=semio_framework_pack_json::from_json_str(include_str!("🧫️fixtures/🌡️local.json"),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    evidence.warm_ceiling_asymmetry_k=Some(f64::from_bits(0x8000000000000000));snapshot.zones[0].local_thermal_comfort=Some(evidence);
    let actual=roundtrip(&snapshot);let restored=actual.zones[0].local_thermal_comfort.as_ref().unwrap();assert_eq!(restored.warm_ceiling_asymmetry_k.unwrap().to_bits(),0x8000000000000000);assert!(restored.floor_surface_temperature_c.is_none());assert_eq!(database(&actual),database(&snapshot));
    let limits=SqliteDatabaseLimits::default();for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text] {let payload=original_owners::encode_native(&snapshot,encoding,&mut SqliteSnapshotControl::new(&mut |_|true,limits)).unwrap();let decoded=original_owners::decode_native::<Din16798Snapshot>(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,limits)).unwrap();assert_eq!(database(&decoded),database(&snapshot));}
}

#[test]
fn sqlite_snapshot_din16798_preserves_monthly_and_inspection_evidence() {
    let mut snapshot=fixture();
    let mut evidence:semio_s_artifact_norm_din16798_model::VentilationInspectionEvidence=semio_framework_pack_json::from_json_str(include_str!("🧫️fixtures/🗂️inspection.json"),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    evidence.supply_airflow_m3_h=Some(1200.25);evidence.extract_airflow_m3_h=Some(-0.0);evidence.fan_power_kw=Some(1.25);evidence.fan_power_reference=Some("meter".into());evidence.filter_findings=Some("blocked".into());evidence.fan_performance_test_reference=Some("common operating point".into());
    snapshot.vent_systems[0].inspection_evidence=Some(evidence);
    let monthly=r#"{"scope":"slovenianSimplified","reference":"audit","year":2024,"m01Hours":100,"m02Hours":null,"m03Hours":0,"m04Hours":null,"m05Hours":null,"m06Hours":null,"m07Hours":null,"m08Hours":null,"m09Hours":null,"m10Hours":null,"m11Hours":null,"m12Hours":null,"supplyPowerKw":2,"extractPowerKw":0,"controlFactor":0.85}"#;
    snapshot.vent_systems[0].monthly_fan_evidence=Some(semio_framework_pack_json::from_json_str(monthly,semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
    let result=roundtrip(&snapshot);assert_eq!(database(&result),database(&snapshot));assert_eq!(result.vent_systems[0].inspection_evidence.as_ref().unwrap().extract_airflow_m3_h.unwrap().to_bits(),(-0.0f64).to_bits());
    for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text] {let limits=SqliteDatabaseLimits::default();let payload=original_owners::encode_native(&snapshot,encoding,&mut SqliteSnapshotControl::new(&mut |_|true,limits)).unwrap();let restored=original_owners::decode_native::<Din16798Snapshot>(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,limits)).unwrap();assert_eq!(database(&restored),database(&snapshot));}
}

#[test]
fn building_airflow_evidence_is_counted_and_roundtrips_native_sqlite_and_binary() {
    let limits=SqliteDatabaseLimits::default();
    let airflow:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/envelope-wind.json")).unwrap();
    for present in 0..8u8 {
        let mut snapshot=fixture();
        snapshot.envelope_pressure_test=(present&1!=0).then(||serde_json::from_value(airflow["envelopePressureTest"].clone()).unwrap());
        snapshot.site_wind=(present&2!=0).then(||serde_json::from_value(airflow["siteWind"].clone()).unwrap());
        snapshot.steady_pressure=(present&4!=0).then(||serde_json::from_str(include_str!("🧫️fixtures/steady-pressure.json")).unwrap());
        assert_eq!(roundtrip(&snapshot),snapshot,"{present:03b}");
        let rows=database(&snapshot).tables.iter().map(|table|table.rows.len()).sum::<usize>();
        for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text] {
            let payload=original_owners::encode_native(&snapshot,encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits{max_rows:rows,..limits})).unwrap();
            let decoded=original_owners::decode_native::<Din16798Snapshot>(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits{max_rows:rows,..limits})).unwrap();
            assert_eq!(decoded,snapshot,"{present:03b} {encoding:?}");
            assert!(original_owners::encode_native(&snapshot,encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits{max_rows:rows-1,..limits})).is_err(),"{present:03b} {encoding:?}");
        }
    }
}

#[test]
fn optional_zone_records_independent_presence_roundtrips_native_sqlite_and_binary() {
    for (factor, reference, air) in [(None,None,None),(Some(0.8),None,None),(None,Some("design report"),None),(None,None,Some(23.5)),(Some(1.2),Some("measurement"),Some(0.0))] {
        let mut snapshot=fixture();
        snapshot.zones[0].ventilation_effectiveness=factor;
        snapshot.zones[0].ventilation_effectiveness_reference=reference.map(str::to_owned);
        snapshot.zones[0].local_air_temperature_c=air;
        assert_eq!(roundtrip(&snapshot),snapshot);
        let limits=SqliteDatabaseLimits::default();
        for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text] {
            let payload=original_owners::encode_native(&snapshot,encoding,&mut SqliteSnapshotControl::new(&mut |_|true,limits)).unwrap();
            let decoded=original_owners::decode_native::<Din16798Snapshot>(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,limits)).unwrap();
            assert_eq!(decoded,snapshot);
        }
    }
}

#[test]
fn sqlite_site_sampling_preserves_absence_empty_zero_and_authored_values() {
    let mut snapshot=fixture();
    let base:semio_s_artifact_norm_din16798_model::VentilationInspectionEvidence=serde_json::from_str(include_str!("🧫️fixtures/🗂️inspection.json")).unwrap();
    for (scope,count,reference) in [(None,None,None),(Some(""),Some(0),Some("")),(Some("roof units"),Some(3),Some("site log"))] {
        let mut evidence=base.clone();evidence.on_site_inspected_scope=scope.map(str::to_owned);evidence.on_site_measurement_count=count;evidence.on_site_sampling_reference=reference.map(str::to_owned);snapshot.vent_systems[0].inspection_evidence=Some(evidence);
        assert_eq!(roundtrip(&snapshot),snapshot);
    }
}

#[test]
fn method2_level1_native_archive_preserves_evidence_and_row_limits() {
 let mut snapshot=fixture();snapshot.vent_systems[0].inspection_evidence=Some(semio_s_artifact_norm_din16798_model::VentilationInspectionEvidence { inspection_method:Some(semio_s_artifact_norm_din16798_model::InspectionMethod::Method2),method2_level1_agreement:Some(semio_s_artifact_norm_din16798_model::Level1Agreement::Agreed),method2_on_site_visit:Some(semio_s_artifact_norm_din16798_model::OnSiteVisitState::Completed),method2_system_parameters:Some("airflow".into()),method2_efficiency_values:Some("COP".into()),method2_level1_reference:Some("survey".into()),..Default::default() });
 assert_eq!(roundtrip(&snapshot),snapshot);let actual=database(&snapshot);let rows=actual.tables.iter().map(|table|table.rows.len()).sum::<usize>();let limits=SqliteDatabaseLimits::default();
 for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text] {let payload=original_owners::encode_native(&snapshot,encoding,&mut SqliteSnapshotControl::new(&mut |_|true,limits)).unwrap();let decoded=original_owners::decode_native::<Din16798Snapshot>(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits{max_rows:rows,..limits})).unwrap();assert_eq!(decoded,snapshot);assert!(original_owners::decode_native::<Din16798Snapshot>(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits{max_rows:rows-1,..limits})).is_err());}
}

#[test]
fn ahu_observation_native_archive_preserves_evidence_and_row_limits() {
 let mut snapshot=fixture();snapshot.vent_systems[0].inspection_evidence=Some(semio_s_artifact_norm_din16798_model::VentilationInspectionEvidence { inspection_method:Some(semio_s_artifact_norm_din16798_model::InspectionMethod::Method2),ahu_observation_state:Some(semio_s_artifact_norm_din16798_model::ObservationState::Present),ahu_observation_scope:Some("AHU-1".into()),ahu_observation_condition:Some("functional".into()),ahu_casing_tightness:Some("seal wear".into()),ahu_cleanliness:Some("clean".into()),ahu_observation_reference:Some("survey".into()),..Default::default() });
 assert_eq!(roundtrip(&snapshot),snapshot);let actual=database(&snapshot);let rows=actual.tables.iter().map(|table|table.rows.len()).sum::<usize>();let limits=SqliteDatabaseLimits::default();
 for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text] {let payload=original_owners::encode_native(&snapshot,encoding,&mut SqliteSnapshotControl::new(&mut |_|true,limits)).unwrap();let decoded=original_owners::decode_native::<Din16798Snapshot>(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits{max_rows:rows,..limits})).unwrap();assert_eq!(decoded,snapshot);assert!(original_owners::decode_native::<Din16798Snapshot>(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits{max_rows:rows-1,..limits})).is_err());}
}

#[test]
fn specific_cooling_native_archive_preserves_evidence_and_row_limits() {
 let mut snapshot=fixture();snapshot.vent_systems[0].inspection_evidence=Some(semio_s_artifact_norm_din16798_model::VentilationInspectionEvidence { inspection_method:Some(semio_s_artifact_norm_din16798_model::InspectionMethod::Method2),cooling_specific_load_wm2:Some(45.0),cooling_specific_capacity_wm2:Some(60.0),cooling_specific_area_basis:Some("Net area A".into()),cooling_load_reference:Some("Load L".into()),cooling_capacity_reference:Some("Inventory I".into()),..Default::default() });
 assert_eq!(roundtrip(&snapshot),snapshot);let actual=database(&snapshot);let rows=actual.tables.iter().map(|table|table.rows.len()).sum::<usize>();let limits=SqliteDatabaseLimits::default();
 for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text] {let payload=original_owners::encode_native(&snapshot,encoding,&mut SqliteSnapshotControl::new(&mut |_|true,limits)).unwrap();let decoded=original_owners::decode_native::<Din16798Snapshot>(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits{max_rows:rows,..limits})).unwrap();assert_eq!(decoded,snapshot);assert!(original_owners::decode_native::<Din16798Snapshot>(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits{max_rows:rows-1,..limits})).is_err());}
}

#[test]
fn meter_recommendation_native_archive_preserves_evidence_and_row_limits() {
 let mut snapshot=fixture();snapshot.vent_systems[0].inspection_evidence=Some(semio_s_artifact_norm_din16798_model::VentilationInspectionEvidence { inspection_method:Some(semio_s_artifact_norm_din16798_model::InspectionMethod::Method2),meter_presence:Some(semio_s_artifact_norm_din16798_model::ObservationState::Present),meter_records:Some(semio_s_artifact_norm_din16798_model::MeterRecordsState::Unavailable),meter_use_consistency:Some(semio_s_artifact_norm_din16798_model::MeterUseConsistency::NotAssessed),meter_evidence_reference:Some("meter survey".into()),meter_recording_recommendation:Some("record regularly".into()),..Default::default() });
 assert_eq!(roundtrip(&snapshot),snapshot);let actual=database(&snapshot);let rows=actual.tables.iter().map(|table|table.rows.len()).sum::<usize>();let limits=SqliteDatabaseLimits::default();
 for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text] {let payload=original_owners::encode_native(&snapshot,encoding,&mut SqliteSnapshotControl::new(&mut |_|true,limits)).unwrap();let decoded=original_owners::decode_native::<Din16798Snapshot>(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits{max_rows:rows,..limits})).unwrap();assert_eq!(decoded,snapshot);assert!(original_owners::decode_native::<Din16798Snapshot>(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits{max_rows:rows-1,..limits})).is_err());}
}

#[test]
fn cooling_sizing_and_refrigeration_native_archive_preserves_evidence_and_row_limits() {
 let mut snapshot=fixture();snapshot.vent_systems[0].inspection_evidence=Some(semio_s_artifact_norm_din16798_model::VentilationInspectionEvidence { inspection_method:Some(semio_s_artifact_norm_din16798_model::InspectionMethod::Method2),refrigeration_parameter_assessment:Some(semio_s_artifact_norm_din16798_model::RefrigerationAssessment::Identified),cooling_sizing_applicability:Some(semio_s_artifact_norm_din16798_model::CoolingSizingApplicability::Applicable),cooling_sizing_reference:Some("review".into()),..Default::default() });
 assert_eq!(roundtrip(&snapshot),snapshot);let actual=database(&snapshot);let rows=actual.tables.iter().map(|table|table.rows.len()).sum::<usize>();let limits=SqliteDatabaseLimits::default();
 for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text] {let payload=original_owners::encode_native(&snapshot,encoding,&mut SqliteSnapshotControl::new(&mut |_|true,limits)).unwrap();let decoded=original_owners::decode_native::<Din16798Snapshot>(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits{max_rows:rows,..limits})).unwrap();assert_eq!(decoded,snapshot);assert!(original_owners::decode_native::<Din16798Snapshot>(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits{max_rows:rows-1,..limits})).is_err());}
}
