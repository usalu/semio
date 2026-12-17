import fs from 'node:fs/promises';import {createPatch} from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const file='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs';let old=await fs.readFile(file,'utf8');let at=old.indexOf('#[test]\nfn sqlite_snapshot_process3d_tagged_variant_fields_project_retained_statements()');if(at<0)throw Error('anchor');let test=`#[test]
fn sqlite_snapshot_process3d_tap_sqlite_both_native_encodings() {
    use store::sqlite_snapshot::*;
    let codec=store::bare_artifact_codec::<Process3dSnapshot,semio_s_artifact_process_process3d_mutations::Process3dMutation>(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA);
    let capability=codec.snapshot_sqlite.unwrap();
    let dialect=semio_framework_artifact_reference::ArtifactDialect {artifact_kind:"s.process.process3d".into(),standard:"1".into(),subset:"*".into()};
    for word in words() {
        let mut expected=full(word);let f=f64::from_bits(word);let material=crate::snapshot::StockMaterial::MildSteel;
        expected.workshop.machines[0].capabilities[0].recipe=MeasureRecipe::ThreadTap {minor_radius:"minor".into(),major_radius:"major".into(),pitch:"pitch".into(),stroke_depth:"stroke".into(),lead_length:"lead".into(),required_material:material};
        expected.step_payloads.push(ProcessStep {id:"tap".into(),label:String::new(),input:String::new(),enabled:true,origin:None,measure:ProcessMeasure::ThreadTap {minor_radius:f,major_radius:f,pitch:f,stroke_depth:f,lead_length:f,required_material:material,pose:pose(f)}});
        for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text] {
            let input=match encoding {SnapshotEncoding::Binary=>store::io_schema::IoPayload::Binary(expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()),SnapshotEncoding::Text=>store::io_schema::IoPayload::Text(expected.print_dsl())};
            let mut exported=None;
            assert!(original_owners::with_decoding(|owner|(capability.export)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&input,&mut exported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());
            let database=exported.unwrap().unwrap().value;assert_eq!(database.table("process3_measure_thread_tap").unwrap().single_row().unwrap().text(7).unwrap(),"mildSteel");
            let mut imported=None;
            assert!(original_owners::with_encoding(|owner|(capability.import)(semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA,&dialect,&mut Some(database),encoding,&mut imported,&mut SqliteSnapshotControl::new(&mut |_| true,SqliteDatabaseLimits::default()),owner)).result.is_ok());
            let actual=match imported.unwrap().unwrap().value {store::io_schema::IoPayload::Text(v)=>Process3dSnapshot::parse_dsl(&v).unwrap(),store::io_schema::IoPayload::Binary(v)=>Process3dSnapshot::decode_pack(&v).unwrap()};assert_full(&actual,&expected,word);
        }
    }
}
`;await fs.writeFile(new URL('./tap-native-sql-test.patch',import.meta.url),createPatch(file,old,old.slice(0,at)+test+old.slice(at)));console.log('tap native SQL test staged');
