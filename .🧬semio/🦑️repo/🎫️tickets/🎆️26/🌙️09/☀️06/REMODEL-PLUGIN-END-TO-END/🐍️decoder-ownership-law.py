# 🧾️ Adds the law that a decoder's owned ledger returns to its base after every import-size command (live, or ~/.rb/rm under build.lock). Usage: python3 <this file> <tree root>
import sys,pathlib
base=pathlib.Path(sys.argv[1])/"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime"
manifest=base/"🎞️command/📥️custody/🛂️manifest"
def edit(path,old,new,marker):
    v=path.read_text()
    if marker in v: return
    assert v.count(old)==1,(str(path)[-40:],old[:60],v.count(old))
    path.write_text(v.replace(old,new))
edit(manifest/"metadata.json",'"photos": 36,','"photos": 36,\n    "consecutiveCommands": 100,','consecutiveCommands')
edit(manifest/"metadata-tests.rs",'#[doc(hidden)]\npub fn original_manifest_surface_refresh_law(){','''#[doc(hidden)]
pub fn original_manifest_metadata_returns_its_decoder_ownership_after_every_command(){
 let law:serde_json::Value=serde_json::from_str(include_str!("metadata.json")).unwrap();let imported=&law["importedViews"];
 let number=|v:&serde_json::Value|v.as_u64().unwrap();
 let photos:Vec<serde_json::Value>=(0..number(&imported["photos"])).map(|index|{let mut photo=imported["photo"].clone();photo["id"]=format!("photo-{index:02}").into();photo}).collect();
 let mut value=law["view"].clone();value["panelJson"]=serde_json::Value::String(serde_json::to_string(&photos).unwrap());
 let original=DslValue::from(&value);let actor=law["actor"].as_str().unwrap();let instance=number(&law["instanceId"])as u32;
 let mut caller=caller();let mut decoder=OriginalJobDecodeOwner::empty();let mut ledger=Vec::new();
 for command in 0..number(&imported["consecutiveCommands"]){
  let mut bytes=store::pack_rt::encode_wire_value(&original);let mut slot=None;let mut admission=OriginalConstructionAdmission::default();let limits=store::os_pack::PackLimits::default();
  caller.renew_each_turn(1<<30,u64::MAX);birth(&mut caller,&mut decoder,|cx|OriginalManifestMetadata::admit(Some(&mut bytes),limits.clone(),cx,&mut admission,&mut slot));caller.renew_each_turn(65536,u64::MAX);
  for index in 0..100000{if turn(&mut caller,&mut decoder,TURN,|cx|slot.as_mut().unwrap().advance(actor,instance,cx)){break}assert!(index<99999,"command {command} stalled in phase {}",slot.as_ref().unwrap().phase)}
  for index in 0..100000{if slot.as_ref().unwrap().terminal_is_empty(){break}turn(&mut caller,&mut decoder,TURN,|cx|cx.with_original_retirement(|cx|slot.as_mut().unwrap().close_step(cx)));assert!(index<99999,"command {command} closure stalled")}
  turn(&mut caller,&mut decoder,TURN,|cx|cx.with_original_retirement(|cx|{let d=OriginalManifestMetadata::release_demand();forgotten(cx,d,||{slot.take();})?;Ok(())}));
  let mut owned=None;for _ in 0..64{turn(&mut caller,&mut decoder,TURN,|cx|{let mut scope=None;cx.with_native_receiving(&mut scope,|control,_|{owned=Some(control.owned_bytes());Ok(())})?;Ok(())});if owned.is_some(){break}}
  ledger.push(owned.expect("the decoder lends its ledger after a command"));
  assert_eq!(ledger[ledger.len()-1],ledger[0],"decoder ownership grew across commands: {ledger:?}");
 }
}

#[doc(hidden)]
pub fn original_manifest_surface_refresh_law(){''','returns_its_decoder_ownership')
edit(manifest/"🦀️.rs",'pub fn original_manifest_imported_view_law(){metadata::tests::original_manifest_metadata_receives_imported_views_under_bounded_turns()}\n','''pub fn original_manifest_imported_view_law(){metadata::tests::original_manifest_metadata_receives_imported_views_under_bounded_turns()}

#[doc(hidden)]
#[cfg(feature="original-actor-context-testing")]
/// 🧾️ Runs many import-size commands on one decoder and follows its owned ledger.
pub fn original_manifest_decoder_ownership_law(){metadata::tests::original_manifest_metadata_returns_its_decoder_ownership_after_every_command()}
''','original_manifest_decoder_ownership_law')
edit(base/"🧰️ops/🧪️tests/original-view-read.rs",'#[test]\nfn original_manifest_metadata_receives_an_imported_view_under_bounded_turns(){','''#[test]
fn original_manifest_metadata_returns_its_decoder_ownership_after_every_command(){
 semio_plugin_runtime_ops::ops_ingress::original_manifest_receiving::original_manifest_decoder_ownership_law();
}

#[test]
fn original_manifest_metadata_receives_an_imported_view_under_bounded_turns(){''','original_manifest_decoder_ownership_law')
t=manifest/"metadata-tests.rs"; v=t.read_text()
v=v.replace('let mut caller=caller();let mut decoder=OriginalJobDecodeOwner::empty();caller.renew_each_turn(65536,u64::MAX);let mut ledger=Vec::new();','let mut caller=caller();let mut decoder=OriginalJobDecodeOwner::empty();let mut ledger=Vec::new();')
v=v.replace('birth(&mut caller,&mut decoder,|cx|OriginalManifestMetadata::admit(Some(&mut bytes),limits.clone(),cx,&mut admission,&mut slot));\n  for index in 0..100000{if turn','caller.renew_each_turn(1<<30,u64::MAX);birth(&mut caller,&mut decoder,|cx|OriginalManifestMetadata::admit(Some(&mut bytes),limits.clone(),cx,&mut admission,&mut slot));caller.renew_each_turn(65536,u64::MAX);\n  for index in 0..100000{if turn')
t.write_text(v)
o=base/"🧰️ops/🧪️tests/original-view-read.rs"; v=o.read_text()
old='#[test]\nfn original_manifest_metadata_returns_its_decoder_ownership_after_every_command(){'
new='#[test]\nfn original_manifest_metadata_returns_its_decoder_ownership_after_every_command(){'
if new not in v: assert v.count(old)==1; o.write_text(v.replace(old,new))
