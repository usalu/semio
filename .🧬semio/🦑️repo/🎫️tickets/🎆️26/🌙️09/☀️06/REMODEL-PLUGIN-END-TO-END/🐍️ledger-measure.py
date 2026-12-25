#!/usr/bin/env python3
"""📏️ Adds a temporary measurement of the actor decoder's owned and live heap bytes over 36 imported frames to one tree. Usage: python3 <this file> <tree root>"""
import pathlib,sys
root=pathlib.Path(sys.argv[1]);B='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/';D=B+'🎞️command/📥️custody/🛂️manifest/'
def append(path,marker,text):
    f=root/path;s=f.read_text()
    if marker not in s:f.write_text(s.rstrip('\n')+'\n'+text)
append(D+'metadata-tests.rs','fn ledger_measure','''
#[doc(hidden)]
pub fn ledger_measure(){
 use semio_plugin_plugin_program::surface_context::{SurfaceContexts,OriginalSurfaceRefresh};
 let law:serde_json::Value=serde_json::from_str(include_str!("metadata.json")).unwrap();let imported=&law["importedViews"];
 let actor=law["actor"].as_str().unwrap();let instance=law["instanceId"].as_u64().unwrap()as u32;
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(12873),Generation(42),RetainedCloneGrant{maximum_items:1<<30,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<29,maximum_release_bytes:1<<29,maximum_depth:4096},default_now_us,u64::MAX,1<<30);caller.retain_dispatch().unwrap();let mut decoder=OriginalJobDecodeOwner::empty();let wide=RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:1<<20,..TURN};
 let mut live=0i64;
 for frame in 0..36u32{
  let photos:Vec<serde_json::Value>=(0..=frame).map(|index|{let mut photo=imported["photo"].clone();photo["id"]=format!("photo-{index:02}").into();photo}).collect();
  let mut value=law["view"].clone();value["panelJson"]=serde_json::Value::String(serde_json::to_string(&photos).unwrap());
  let start=decoder.owned_bytes();
  let((payload,metadata,refreshed),heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||{
   let mut bytes=store::pack_rt::encode_wire_value(&DslValue::from(&value));let payload=bytes.len();let mut slot=None;let mut admission=OriginalConstructionAdmission::default();let limits=store::os_pack::PackLimits::default();
   for _ in 0..100000{if turn(&mut caller,&mut decoder,wide,|cx|OriginalManifestMetadata::admit(Some(&mut bytes),limits.clone(),cx,&mut admission,&mut slot)){break}}
   for _ in 0..200000{if turn(&mut caller,&mut decoder,TURN,|cx|slot.as_mut().unwrap().advance(actor,instance,cx)){break}}
   let metadata=decoder.owned_bytes();
   {let input=slot.as_ref().unwrap().meta.as_ref().unwrap().view_state.as_deref().unwrap();let mut registry=SurfaceContexts::original_refresh_fixture(input);let mut refresh=None;let mut refresh_admission=Default::default();
    turn(&mut caller,&mut decoder,TURN,|cx|OriginalSurfaceRefresh::admit(cx,&mut refresh_admission,&mut refresh));
    for _ in 0..1000000{if turn(&mut caller,&mut decoder,TURN,|cx|refresh.as_mut().unwrap().advance(&mut registry,&mut slot.as_mut().unwrap().meta.as_mut().unwrap().view_state,cx)){break}}
    for _ in 0..1000000{if turn(&mut caller,&mut decoder,TURN,|cx|cx.with_original_retirement(|cx|refresh.as_mut().unwrap().close_step(cx))){break}}
    turn(&mut caller,&mut decoder,TURN,|cx|cx.with_original_retirement(|cx|{let d=OriginalSurfaceRefresh::release_demand();forgotten(cx,d,||{refresh.take();})?;Ok(())}));
    for _ in 0..1000000{if registry.original_terminal_is_empty(){break}turn(&mut caller,&mut decoder,TURN,|cx|cx.with_original_retirement(|cx|registry.close_original_step(cx)));}}
   let refreshed=decoder.owned_bytes();
   for _ in 0..200000{if slot.as_ref().unwrap().terminal_is_empty(){break}turn(&mut caller,&mut decoder,TURN,|cx|cx.with_original_retirement(|cx|slot.as_mut().unwrap().close_step(cx)));}
   turn(&mut caller,&mut decoder,TURN,|cx|cx.with_original_retirement(|cx|{let d=OriginalManifestMetadata::release_demand();forgotten(cx,d,||{slot.take();})?;Ok(())}));
   (payload,metadata,refreshed)
  });
  live+=heap.requested_bytes as i64-heap.released_bytes as i64;
  println!("MEASURE frame {frame} payload {payload} owned_before {start} after_metadata {metadata} after_refresh {refreshed} after_close {} requested {} released {} live_total {live}",decoder.owned_bytes(),heap.requested_bytes,heap.released_bytes);
 }
 while !decoder.terminal_is_empty(){caller.turn(TURN,|cx|cx.with_original_retirement(|cx|{decoder.close_on_source(cx)?;Ok(())})).unwrap()}caller.retire(TURN);
}
''')
append(D+'🦀️.rs','original_manifest_ledger_measure','''
#[doc(hidden)]
#[cfg(feature="original-actor-context-testing")]
/// 📏️ Measures the decoder ledger over 36 imported frames.
pub fn original_manifest_ledger_measure(){metadata::tests::ledger_measure()}
''')
f=root/(B+'🧰️ops/🧪️tests/original-view-read.rs');s=f.read_text()
if 'original_manifest_ledger_measure' not in s:
    line=next(l for l in s.split('\n') if 'original_manifest_imported_view_law' in l)
    path=line.split('original_manifest_imported_view_law')[0].strip().split('{')[-1]
    f.write_text(s.rstrip('\n')+'\n\n#[test]\nfn original_manifest_metadata_ledger_measure(){'+path+'original_manifest_ledger_measure()}\n')
