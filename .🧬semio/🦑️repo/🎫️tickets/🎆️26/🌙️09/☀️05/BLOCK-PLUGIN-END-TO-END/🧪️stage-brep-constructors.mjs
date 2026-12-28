import {readFileSync,writeFileSync,mkdirSync} from "node:fs";
import {createPatch} from "diff";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
const paths=[...new Bun.Glob("**/*.rs").scanSync({cwd:"✏️s",onlyFiles:true})].map(path=>`✏️s/${path}`).filter(path=>/BlockRepresentation\s*\{/.test(readFileSync(path,"utf8"))).sort(),changes=[];let count=0;
for(const file of paths){
 if(file.endsWith("🧱️document-fields/♻️retirement/🦀️.rs")||file.endsWith("🪶️sqlite/📸️snapshot/🦀️.rs"))continue;
 const before=readFileSync(file,"utf8"),pattern=/\bBlockRepresentation\s*\{(?=\s*id\s*(?::|,))/g;
 const hits=[...before.matchAll(pattern)];if(!hits.length)continue;
 let after=before.replace(pattern,match=>`${match} source: None,`);count+=hits.length;
 if(file.endsWith("🧱️document-fields/🧪️tests/🦀️.rs"))after+=String.raw`

#[test]
fn brep_binding_clone_compare_patch_and_retirement() {
    use semio_framework_value::{AuthoringWallet,RetainedCloneGrant};
    let mut row=representation(&[],&[]);
    row.source=Some(BlockBrepSource{schema:"s.stdio.semio@v1/brep".into(),source_id:"source-solid-example".into(),unit:"mm".into(),frame:"right-handed-z-up".into(),pack_base64:"AAECf4D/".into()});
    let duplicate=row.clone();assert_eq!(duplicate,row);
    let mut changed=duplicate.clone();changed.source.as_mut().unwrap().source_id="another-source".into();assert_ne!(changed,row);
    let patched=BlockRepresentationPatch{name:Some("renamed".into()),..Default::default()}.patched(&row).unwrap();assert_eq!(patched.source,row.source);
    let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128};let mut wallet=AuthoringWallet::new(grant,1<<20);
    for owned in [row,duplicate,changed,patched]{let mut retirement=semio_framework_value::retirement::controlled::ControlledRetirement::new(owned).unwrap_or_else(|_|panic!("representation retirement"));for _ in 0..100_000{if retirement.terminal_is_empty(){break}let body=retirement.next_demand(0).unwrap().copy_bytes;let(turn,_)=wallet.run_settled(grant,1<<20,|effect|retirement.step(body,effect)).unwrap().unwrap();let receipt=turn.result.unwrap();assert!(receipt.progress().fits(grant));wallet.post(receipt.progress()).unwrap()}assert!(retirement.terminal_is_empty())}
}
`;
 if(file.endsWith("🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs")){
  const n=file.includes("🧊️3d")?3:5,typ=`Block${n}dSnapshot`,width=`"block${n}_representation":8`;
  if(after.split(width).length!==2)throw Error(`SQLite test width changed: ${file}`);
  after=after.replace(width,`"block${n}_representation":13`);
  after+=`
#[test]
fn sqlite_snapshot_block${n}d_brep_source_survives_owned_codecs() {
    use store::{sqlite_snapshot::*, os_store::serialization::ArtifactSqliteSnapshotHost};
    let mut expected = full(0);
    expected.representations[0].source = Some(semio_s_plugin_block::BlockBrepSource { schema: "s.stdio.semio@v1/brep".into(), source_id: "source-solid-example".into(), unit: "mm".into(), frame: "right-handed-z-up".into(), pack_base64: "AAECf4D/".into() });
    let text=expected.print_dsl();assert_eq!(${typ}::parse_dsl(&text).unwrap(),expected);
    let bytes=expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap();assert_eq!(${typ}::decode_pack(&bytes).unwrap(),expected);
    let database=crate::sqlite_snapshot_tests::original_owners::with_sqlite_recipient(SqliteDatabaseLimits::default(),&mut |_| true,|control|expected.to_sqlite_database(control)).unwrap();
    let actual=crate::sqlite_snapshot_tests::original_owners::with_sqlite_recipient(SqliteDatabaseLimits::default(),&mut |_| true,|control|${typ}::from_sqlite_database(&database,control)).unwrap();assert_eq!(actual,expected);
}
`;
 }
 changes.push(createPatch(file,before,after,"live","proposed"));
}
if(count<30||count>55)throw Error(`unexpected representation constructor count ${count}`);
const out=join(dirname(fileURLToPath(import.meta.url)),"🗑️generated/brep-constructors-fragment.patch");mkdirSync(dirname(out),{recursive:true});writeFileSync(out,changes.join(""));console.log(`staged ${count} source-free existing constructors across ${changes.length} files: ${out}`);
