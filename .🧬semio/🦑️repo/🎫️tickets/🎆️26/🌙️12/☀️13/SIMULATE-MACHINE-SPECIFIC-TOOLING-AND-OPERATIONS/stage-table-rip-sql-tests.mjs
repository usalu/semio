import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/",path=root+"🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs",fields=Object.keys(JSON.parse(await readFile(import.meta.dir+"/table-rip-cut.json","utf8")).cases[0].tool).map(s=>s.replace(/[A-Z]/g,x=>"_"+x.toLowerCase())),before=await readFile(path,"utf8");let s=before;
s=s.replace(/assert_eq!\(database.tables.len\(\), (?:75|77|79)\);/,"assert_eq!(database.tables.len(), 81);");
let a="            ProcessMeasure::ChainBarCrosscut {";let i=s.indexOf(a);assert(i>=0);s=s.slice(0,i)+'            ProcessMeasure::TableRip {'+fields.join(',')+',station,fence,feed} => {for value in ['+fields.join(',')+',station,fence,&feed[0],&feed[1]] {assert_eq!(value.to_bits(),w);}}\n'+s.slice(i);
a="#[test]\nfn sqlite_snapshot_diamond_wire_both_native_encodings()";i=s.indexOf(a);assert(i>=0);
const test=`#[test]
fn sqlite_snapshot_table_rip_both_native_encodings() {
 use store::sqlite_snapshot::*;
 let codec=store::bare_artifact_codec::<Process3dSnapshot,semio_s_artifact_process_process3d_mutations::Process3dMutation>(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA);
 let capability=codec.snapshot_sqlite.unwrap();let dialect=semio_framework_artifact_reference::ArtifactDialect {artifact_kind:"s.process.process3d".into(),standard:"1".into(),subset:"*".into()};
 for word in words() {let mut expected=full(word);let f=f64::from_bits(word);expected.workshop.machines[0].capabilities[0].recipe=MeasureRecipe::TableRip {${fields.map(x=>x+':"'+x+'".into()').join(',')}};
 expected.step_payloads.push(ProcessStep {id:"rip".into(),label:String::new(),input:"stock".into(),enabled:true,origin:None,measure:ProcessMeasure::TableRip {${fields.map(x=>x+':f').join(',')},station:f,fence:f,feed:[f;2]}});
 for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text] {let input=match encoding {SnapshotEncoding::Binary=>store::io_schema::IoPayload::Binary(expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()),SnapshotEncoding::Text=>store::io_schema::IoPayload::Text(expected.print_dsl())};let mut exported=None;assert!(original_owners::with_decoding(|owner|(capability.export)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&input,&mut exported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let database=exported.unwrap().unwrap().value;assert!(database.table("process3_measure_table_rip").unwrap().single_row().is_ok());let mut imported=None;assert!(original_owners::with_encoding(|owner|(capability.import)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&mut Some(database),encoding,&mut imported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());let actual=match imported.unwrap().unwrap().value {store::io_schema::IoPayload::Text(v)=>Process3dSnapshot::parse_dsl(&v).unwrap(),store::io_schema::IoPayload::Binary(v)=>Process3dSnapshot::decode_pack(&v).unwrap()};assert_full(&actual,&expected,word);}}
}
`;
s=s.slice(0,i)+test+s.slice(i);
const fmt=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(s),stdout:"ignore",stderr:"pipe"});assert.equal(fmt.exitCode,0,fmt.stderr.toString());
assert(!Bun.argv.includes("--apply"));export const plannedEdits=[[path,before,s]];console.log("Table rip SQLite native round-trip law staged; Rust syntax checked.");
