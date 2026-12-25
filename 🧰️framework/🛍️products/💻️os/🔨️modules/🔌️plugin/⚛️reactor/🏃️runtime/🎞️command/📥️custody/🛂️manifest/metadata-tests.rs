use super::*;
use semio_plugin_job_receiving::original_steps::{begin,forgotten};
use semio_framework_job::{OriginalConstructionAdmission,OriginalJobFixtureCaller,OriginalJobDecodeOwner,OperationId,Generation,default_now_us};
const TURN:RetainedCloneGrant=RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:4096};
fn caller()->OriginalJobFixtureCaller{let mut caller=OriginalJobFixtureCaller::admit(OperationId(12871),Generation(42),RetainedCloneGrant{maximum_items:1<<30,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<29,maximum_release_bytes:1<<29,maximum_depth:4096},default_now_us,u64::MAX,1<<30);caller.retain_dispatch().unwrap();caller}
#[track_caller]
fn birth(caller:&mut OriginalJobFixtureCaller,decoder:&mut OriginalJobDecodeOwner,mut admit:impl FnMut(&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>){let wide=RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:1<<20,..TURN};for index in 0..64{if turn(caller,decoder,wide,&mut admit){return}assert!(index<63,"original birth did not settle")}}
#[track_caller]
fn turn<T>(caller:&mut OriginalJobFixtureCaller,decoder:&mut OriginalJobDecodeOwner,g:RetainedCloneGrant,f:impl FnOnce(&mut StepContext<'_>)->Result<T,OriginalTurnFailure>)->T{let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn_with_decoder(g,decoder,f));let p=caller.receipt();assert_eq!((heap.requested_bytes,heap.released_bytes),(p.retained_capacity_bytes,p.released_bytes),"original metadata physical receipts {p:?} {:?}",result.as_ref().err());result.unwrap()}
#[doc(hidden)]
pub fn original_manifest_metadata_retains_native_view_and_every_cancel_prefix(){
 let law:serde_json::Value=serde_json::from_str(include_str!("metadata.json")).unwrap();
 let cuts=law["cancelCuts"].as_array().unwrap().iter().map(|v|Some(v.as_u64().unwrap()as usize))
  .chain(law["cancelAtSourceHandoff"].as_bool().unwrap().then_some(None))
  .chain(std::iter::once(Some(1000000)));
 for cut in cuts{
  let mut value=law["view"].clone();value["panelJson"]=serde_json::Value::String("α🙂".repeat(law["wideRepeat"].as_u64().unwrap()as usize));let original=DslValue::from(&value);let mut bytes=store::pack_rt::encode_wire_value(&original);let pointer=bytes.as_ptr();let actor=law["actor"].as_str().unwrap();let instance=law["instanceId"].as_u64().unwrap()as u32;let mut caller=caller();caller.retain_dispatch().unwrap();let mut decoder=OriginalJobDecodeOwner::empty();let mut slot=None;let mut slot_admission=Default::default();let mut limits=store::os_pack::PackLimits::default();limits.max_total_alloc=1<<24;limits.max_depth=64;
  let d=RetirementDemand{capacity_bytes:size_of::<OriginalManifestMetadata>(),..header::<OriginalManifestMetadata>()};for denied in [RetainedCloneGrant{maximum_items:0,..TURN},RetainedCloneGrant{maximum_copy_bytes:d.copy_bytes-1,..TURN},RetainedCloneGrant{maximum_capacity_bytes:d.capacity_bytes-1,..TURN},RetainedCloneGrant{maximum_depth:0,..TURN}]{assert!(!turn(&mut caller,&mut decoder,denied,|cx|OriginalManifestMetadata::admit(Some(&mut bytes),limits.clone(),cx,&mut slot_admission,&mut slot)));assert!(slot.is_none());assert_eq!(bytes.as_ptr(),pointer)}
  birth(&mut caller,&mut decoder,|cx|OriginalManifestMetadata::admit(Some(&mut bytes),limits.clone(),cx,&mut slot_admission,&mut slot));assert!(bytes.is_empty());assert_eq!(slot.as_ref().unwrap().bytes.as_ref().unwrap().as_ptr(),pointer);
  let mut foreign=OriginalJobDecodeOwner::empty();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn_with_decoder(TURN,&mut foreign,|cx|slot.as_mut().unwrap().advance(actor,instance,cx)));assert!(result.is_err());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
  let mut stalled=0;for step in 0..cut.unwrap_or(1000000){let before=slot.as_ref().unwrap().phase;let ready=turn(&mut caller,&mut decoder,TURN,|cx|slot.as_mut().unwrap().advance(actor,instance,cx));let owner=slot.as_ref().unwrap();let progress=caller.receipt();if before==owner.phase&&progress==RetainedCloneProgress::default(){stalled+=1}else{stalled=0}assert!(stalled<128,"metadata stalled in phase {} with receipt {:?} and grant {:?}",owner.phase,progress,TURN);if step==0{assert_eq!(owner.parser.as_ref().unwrap().input().unwrap().as_ptr(),pointer);}if ready||cut.is_none()&&owner.source.as_ref().is_some_and(RetainedCloneSource::publication_pending){break}}
  if cut.is_none(){let owner=slot.as_ref().unwrap();assert!(owner.source.as_ref().is_some_and(RetainedCloneSource::publication_pending));assert!(owner.admission.as_ref().is_some_and(|admission|!admission.terminal_is_empty()));}
  if cut==Some(1000000){assert!(slot.as_ref().unwrap().ready(),"original metadata did not complete");let meta=slot.as_ref().unwrap().meta.as_ref().unwrap();assert_eq!(meta.actor.as_str(),actor);assert_eq!(meta.instance_id,instance);let view=meta.view_state.as_deref().unwrap();assert_eq!(serde_json::to_value(view).unwrap(),value);assert_eq!(view.active_utility_by_window_id.get("energy-window").and_then(Option::as_deref),Some("inspect"));let pointers=(view.panel_json.as_ref().unwrap().as_ptr(),view.window_instances.as_ptr(),view.active_utility_by_window_id.original_root_identity(),view.tool_run_trace_cursor_by_window_id.original_root_identity());
   let address=semio_framework::manifest::ActionAddress{plugin_id:"energy".into(),app_id:"energy".into(),mode_id:"author".into(),window_kind_id:"energy-main".into(),window_instance_id:"energy-window".into(),action_id:"inspect".into()};let mut projection=None;let mut projection_admission=Default::default();
   birth(&mut caller,&mut decoder,|cx|super::super::window_view::OriginalWindowViewBinding::admit(cx,&mut projection_admission,&mut projection));
   for index in 0..100000{if turn(&mut caller,&mut decoder,TURN,|cx|projection.as_mut().unwrap().advance(slot.as_mut().unwrap().meta.as_mut().unwrap(),&address,cx)){break}assert!(index<99999,"original window view binding stalled")}
   let projected=slot.as_ref().unwrap().meta.as_ref().unwrap().view_state.as_deref().unwrap();let mut expected=value.clone();expected["windowId"]="energy-window".into();expected["activeWindowKindId"]="energy-main".into();expected["activeUtilityId"]="inspect".into();assert_eq!(serde_json::to_value(projected).unwrap(),expected);assert_eq!(projected.active_utility_id.as_deref(),Some("inspect"));assert_eq!(projected.window_id.as_deref(),Some("energy-window"));assert_eq!(projected.active_window_kind_id.as_deref(),Some("energy-main"));assert!(projection.as_ref().unwrap().mode_active);assert_eq!((projected.panel_json.as_ref().unwrap().as_ptr(),projected.window_instances.as_ptr(),projected.active_utility_by_window_id.original_root_identity(),projected.tool_run_trace_cursor_by_window_id.original_root_identity()),pointers);
   while !projection.as_ref().unwrap().terminal_is_empty(){turn(&mut caller,&mut decoder,TURN,|cx|cx.with_original_retirement(|cx|projection.as_mut().unwrap().close_step(cx)));}
   turn(&mut caller,&mut decoder,TURN,|cx|cx.with_original_retirement(|cx|{let d=super::super::window_view::OriginalWindowViewBinding::release_demand();forgotten(cx,d,||{projection.take();})?;Ok(())}));
   let address=semio_framework::manifest::ActionAddress{window_kind_id:law["appActionWindowKind"].as_str().unwrap().into(),..address};
   birth(&mut caller,&mut decoder,|cx|super::super::window_view::OriginalWindowViewBinding::admit(cx,&mut projection_admission,&mut projection));
   for index in 0..100000{if turn(&mut caller,&mut decoder,TURN,|cx|projection.as_mut().unwrap().advance(slot.as_mut().unwrap().meta.as_mut().unwrap(),&address,cx)){break}assert!(index<99999,"app-scope original window view binding stalled")}
   assert_eq!(serde_json::to_value(slot.as_ref().unwrap().meta.as_ref().unwrap().view_state.as_deref().unwrap()).unwrap(),expected);
   while !projection.as_ref().unwrap().terminal_is_empty(){turn(&mut caller,&mut decoder,TURN,|cx|cx.with_original_retirement(|cx|projection.as_mut().unwrap().close_step(cx)));}
   turn(&mut caller,&mut decoder,TURN,|cx|cx.with_original_retirement(|cx|{let d=super::super::window_view::OriginalWindowViewBinding::release_demand();forgotten(cx,d,||{projection.take();})?;Ok(())}));
   let alias=slot.as_ref().unwrap().meta.as_ref().unwrap().view_state.as_ref().unwrap().clone();
   birth(&mut caller,&mut decoder,|cx|super::super::window_view::OriginalWindowViewBinding::admit(cx,&mut projection_admission,&mut projection));
   for index in 0..100000{if turn(&mut caller,&mut decoder,TURN,|cx|projection.as_mut().unwrap().advance(slot.as_mut().unwrap().meta.as_mut().unwrap(),&address,cx)){break}assert!(index<99999,"shared original window view binding stalled")}
   assert!(projection.as_ref().unwrap().mode_active);assert!(std::sync::Arc::ptr_eq(&alias,slot.as_ref().unwrap().meta.as_ref().unwrap().view_state.as_ref().unwrap()));
   while !projection.as_ref().unwrap().terminal_is_empty(){turn(&mut caller,&mut decoder,TURN,|cx|cx.with_original_retirement(|cx|projection.as_mut().unwrap().close_step(cx)));}
   turn(&mut caller,&mut decoder,TURN,|cx|cx.with_original_retirement(|cx|{let d=super::super::window_view::OriginalWindowViewBinding::release_demand();forgotten(cx,d,||{projection.take();})?;Ok(())}));drop(alias);
   for shared in [false,true]{
    let alias=shared.then(||slot.as_ref().unwrap().meta.as_ref().unwrap().view_state.as_ref().unwrap().clone());
    let mut foreign=address.clone();foreign.window_kind_id=law["foreignActionWindowKind"].as_str().unwrap().into();
    birth(&mut caller,&mut decoder,|cx|super::super::window_view::OriginalWindowViewBinding::admit(cx,&mut projection_admission,&mut projection));
    let mut refused=false;for _ in 0..100000{let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn_with_decoder(TURN,&mut decoder,|cx|projection.as_mut().unwrap().advance(slot.as_mut().unwrap().meta.as_mut().unwrap(),&foreign,cx)));let spent=caller.receipt();assert_eq!((heap.requested_bytes,heap.released_bytes),(spent.retained_capacity_bytes,spent.released_bytes));match result{Err(_)=>{refused=true;break},Ok(true)=>panic!("foreign window kind was admitted"),Ok(false)=>{}}}assert!(refused);
    while !projection.as_ref().unwrap().terminal_is_empty(){turn(&mut caller,&mut decoder,TURN,|cx|cx.with_original_retirement(|cx|projection.as_mut().unwrap().close_step(cx)));}
    turn(&mut caller,&mut decoder,TURN,|cx|cx.with_original_retirement(|cx|{let d=super::super::window_view::OriginalWindowViewBinding::release_demand();forgotten(cx,d,||{projection.take();})?;Ok(())}));drop(alias);
   }

  }else{caller.cancel().cancel_now()}
  for index in 0..1000000{if slot.as_ref().unwrap().terminal_is_empty(){break}turn(&mut caller,&mut decoder,TURN,|cx|cx.with_original_retirement(|cx|slot.as_mut().unwrap().close_step(cx)));assert!(index<999999,"original metadata closure stalled at cut {cut:?}")}
  assert!(slot.as_ref().unwrap().terminal_is_empty());turn(&mut caller,&mut decoder,TURN,|cx|cx.with_original_retirement(|cx|{let d=OriginalManifestMetadata::release_demand();forgotten(cx,d,||{slot.take();})?;Ok(())}));
  for decoder in [&mut decoder,&mut foreign]{while !decoder.terminal_is_empty(){caller.turn(TURN,|cx|cx.with_original_retirement(|cx|{let d=decoder.retirement_demands(TURN.maximum_copy_bytes)?;decoder.close_on_source(cx)?;Ok(())})).unwrap()}}caller.retire(TURN);
 }
}

#[doc(hidden)]
pub fn original_manifest_metadata_receives_imported_views_under_bounded_turns(){
 let law:serde_json::Value=serde_json::from_str(include_str!("metadata.json")).unwrap();let imported=&law["importedViews"];
 let number=|v:&serde_json::Value|v.as_u64().unwrap();
 for fuel in imported["turnFuel"].as_array().unwrap().iter().map(number){for capacity in imported["turnCapacityBytes"].as_array().unwrap().iter().map(number){
  let photos:Vec<serde_json::Value>=(0..number(&imported["photos"])).map(|index|{let mut photo=imported["photo"].clone();photo["id"]=format!("photo-{index:02}").into();photo}).collect();
  let mut value=law["view"].clone();value["panelJson"]=serde_json::Value::String(serde_json::to_string(&photos).unwrap());
  let original=DslValue::from(&value);let mut bytes=store::pack_rt::encode_wire_value(&original);let actor=law["actor"].as_str().unwrap();let instance=number(&law["instanceId"])as u32;
  let mut caller=caller();let mut decoder=OriginalJobDecodeOwner::empty();let mut slot=None;let mut admission=OriginalConstructionAdmission::default();let limits=store::os_pack::PackLimits::default();
  birth(&mut caller,&mut decoder,|cx|OriginalManifestMetadata::admit(Some(&mut bytes),limits.clone(),cx,&mut admission,&mut slot));
  caller.renew_each_turn(fuel,u64::MAX);let turns=RetainedCloneGrant{maximum_capacity_bytes:capacity as usize,..TURN};
  for index in 0..200000{if turn(&mut caller,&mut decoder,turns,|cx|slot.as_mut().unwrap().advance(actor,instance,cx)){break}assert!(index<199999,"imported view receiving stalled in phase {} at fuel {fuel} capacity {capacity}",slot.as_ref().unwrap().phase)}
  let view=slot.as_ref().unwrap().meta.as_ref().unwrap().view_state.as_deref().unwrap();assert_eq!(serde_json::from_str::<serde_json::Value>(view.panel_json.as_ref().unwrap()).unwrap(),serde_json::Value::Array(photos));
  caller.renew_each_turn(1<<30,u64::MAX);
  for index in 0..1000000{if slot.as_ref().unwrap().terminal_is_empty(){break}turn(&mut caller,&mut decoder,TURN,|cx|cx.with_original_retirement(|cx|slot.as_mut().unwrap().close_step(cx)));assert!(index<999999,"imported view closure stalled")}
  turn(&mut caller,&mut decoder,TURN,|cx|cx.with_original_retirement(|cx|{let d=OriginalManifestMetadata::release_demand();forgotten(cx,d,||{slot.take();})?;Ok(())}));
  while !decoder.terminal_is_empty(){caller.turn(TURN,|cx|cx.with_original_retirement(|cx|{let d=decoder.retirement_demands(TURN.maximum_copy_bytes)?;decoder.close_on_source(cx)?;Ok(())})).unwrap()}caller.retire(TURN);
 }}
}

#[doc(hidden)]
pub fn original_manifest_metadata_returns_its_decoder_ownership_after_every_command(){
 let law:serde_json::Value=serde_json::from_str(include_str!("metadata.json")).unwrap();let imported=&law["importedViews"];
 let number=|v:&serde_json::Value|v.as_u64().unwrap();
 let photos:Vec<serde_json::Value>=(0..number(&imported["photos"])).map(|index|{let mut photo=imported["photo"].clone();photo["id"]=format!("photo-{index:02}").into();photo}).collect();
 let mut value=law["view"].clone();value["panelJson"]=serde_json::Value::String(serde_json::to_string(&photos).unwrap());
 let original=DslValue::from(&value);let actor=law["actor"].as_str().unwrap();let instance=number(&law["instanceId"])as u32;
 let mut caller=caller();let mut decoder=OriginalJobDecodeOwner::empty();let mut ledger=Vec::new();let mut live_growth=Vec::new();let base=decoder.owned_bytes();
 for command in 0..number(&imported["consecutiveCommands"]){
  let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||{
  let mut bytes=store::pack_rt::encode_wire_value(&original);let mut slot=None;let mut admission=OriginalConstructionAdmission::default();let limits=store::os_pack::PackLimits::default();
  caller.renew_each_turn(1<<30,u64::MAX);birth(&mut caller,&mut decoder,|cx|OriginalManifestMetadata::admit(Some(&mut bytes),limits.clone(),cx,&mut admission,&mut slot));caller.renew_each_turn(65536,u64::MAX);
  for index in 0..100000{if turn(&mut caller,&mut decoder,TURN,|cx|slot.as_mut().unwrap().advance(actor,instance,cx)){break}assert!(index<99999,"command {command} stalled in phase {}",slot.as_ref().unwrap().phase)}
  for index in 0..100000{if slot.as_ref().unwrap().terminal_is_empty(){break}turn(&mut caller,&mut decoder,TURN,|cx|cx.with_original_retirement(|cx|slot.as_mut().unwrap().close_step(cx)));assert!(index<99999,"command {command} closure stalled")}
  turn(&mut caller,&mut decoder,TURN,|cx|cx.with_original_retirement(|cx|{let d=OriginalManifestMetadata::release_demand();forgotten(cx,d,||{slot.take();})?;Ok(())}));
  });
  ledger.push(decoder.owned_bytes());live_growth.push(heap.requested_bytes as i128-heap.released_bytes as i128);
 }
 assert!(live_growth.iter().skip(1).all(|growth|*growth==0),"live heap grew across commands: {live_growth:?}");
 assert!(ledger.iter().all(|owned|*owned==base),"decoder ownership did not return to {base}: {ledger:?}");
 while !decoder.terminal_is_empty(){caller.turn(TURN,|cx|cx.with_original_retirement(|cx|{decoder.close_on_source(cx)?;Ok(())})).unwrap()}caller.retire(TURN);
}

thread_local!{static BURST_MICROS:std::cell::Cell<u64>=const{std::cell::Cell::new(0)};}
/// ⏱️ A monotonic clock that advances one millisecond per read, so a turn's deadline passes after a seeded number of reads.
fn burst_clock()->Option<u64>{BURST_MICROS.with(|time|{time.set(time.get()+1000);Some(time.get())})}
struct Shrunken{state:u64,turns:u64,full_every:u64,percent:u64,reads:u64,fuel:u64}
impl Shrunken{
 fn draw(&mut self,below:u64)->u64{self.state^=self.state<<13;self.state^=self.state>>7;self.state^=self.state<<17;self.state%below}
 fn next(&mut self,caller:&mut OriginalJobFixtureCaller,full:RetainedCloneGrant)->RetainedCloneGrant{
  self.turns+=1;if self.turns%self.full_every==0{caller.renew_each_turn(1<<30,u64::MAX);caller.slice_each_turn(1<<30);return full}
  let percent=self.percent;let fuel=1+self.draw(self.fuel);caller.renew_each_turn(fuel,u64::MAX);let reads=1+self.draw(self.reads);caller.slice_each_turn(reads*1000);
  let mut part=|whole:usize|(whole as u64*(percent+self.draw(101-percent))/100).max(1)as usize;
  RetainedCloneGrant{maximum_items:part(full.maximum_items),maximum_copy_bytes:part(full.maximum_copy_bytes),maximum_capacity_bytes:part(full.maximum_capacity_bytes),maximum_release_bytes:part(full.maximum_release_bytes),maximum_depth:full.maximum_depth}
 }
}

#[doc(hidden)]
pub fn original_manifest_metadata_survives_a_burst_under_shrunken_turns(){
 let law:serde_json::Value=serde_json::from_str(include_str!("metadata.json")).unwrap();let burst=&law["burst"];let imported=&law["importedViews"];let number=|v:&serde_json::Value|v.as_u64().unwrap();
 let actor=law["actor"].as_str().unwrap();let instance=number(&law["instanceId"])as u32;let batches=burst["photoBatches"].as_array().unwrap();
 let mut shrunken=Shrunken{state:number(&burst["seed"]),turns:0,full_every:number(&burst["fullTurnEvery"]),percent:number(&burst["minimumGrantPercent"]),reads:number(&burst["maximumDeadlineReads"]),fuel:number(&burst["maximumTurnFuel"])};
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(12872),Generation(42),RetainedCloneGrant{maximum_items:1<<30,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<29,maximum_release_bytes:1<<29,maximum_depth:4096},burst_clock,u64::MAX,1<<30);caller.retain_dispatch().unwrap();let mut decoder=OriginalJobDecodeOwner::empty();let wide=RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:1<<20,..TURN};
 for command in 0..number(&burst["commands"]){
  let photos:Vec<serde_json::Value>=(0..number(&batches[shrunken.draw(batches.len()as u64)as usize])).map(|index|{let mut photo=imported["photo"].clone();photo["id"]=format!("photo-{index:02}").into();photo}).collect();
  let mut value=law["view"].clone();value["panelJson"]=serde_json::Value::String(serde_json::to_string(&photos).unwrap());
  if shrunken.draw(2)==0{value["windowInstances"].as_array_mut().unwrap().pop();}
  value["toolRunTraceCursorByWindowId"]["energy-window"]["page"]=command.into();
  let mut bytes=store::pack_rt::encode_wire_value(&DslValue::from(&value));let mut slot=None;let mut admission=OriginalConstructionAdmission::default();let limits=store::os_pack::PackLimits::default();
  for index in 0..100000{let grant=shrunken.next(&mut caller,wide);if turn(&mut caller,&mut decoder,grant,|cx|OriginalManifestMetadata::admit(Some(&mut bytes),limits.clone(),cx,&mut admission,&mut slot)){break}assert!(index<99999,"command {command} birth stalled")}
  for index in 0..200000{let grant=shrunken.next(&mut caller,TURN);if turn(&mut caller,&mut decoder,grant,|cx|slot.as_mut().unwrap().advance(actor,instance,cx)){break}assert!(index<199999,"command {command} stalled in phase {}",slot.as_ref().unwrap().phase)}
  let view=slot.as_ref().unwrap().meta.as_ref().unwrap().view_state.as_deref().unwrap();assert_eq!(serde_json::to_value(view).unwrap(),value,"command {command} ended in another state than under full turns");
  for index in 0..200000{if slot.as_ref().unwrap().terminal_is_empty(){break}let grant=shrunken.next(&mut caller,TURN);turn(&mut caller,&mut decoder,grant,|cx|cx.with_original_retirement(|cx|slot.as_mut().unwrap().close_step(cx)));assert!(index<199999,"command {command} closure stalled")}
  caller.renew_each_turn(1<<30,u64::MAX);caller.slice_each_turn(1<<30);
  if command%number(&burst["surfaceRefreshEvery"])==0{original_manifest_surface_refresh_law();}
  turn(&mut caller,&mut decoder,TURN,|cx|cx.with_original_retirement(|cx|{let d=OriginalManifestMetadata::release_demand();forgotten(cx,d,||{slot.take();})?;Ok(())}));
 }
 while !decoder.terminal_is_empty(){caller.turn(TURN,|cx|cx.with_original_retirement(|cx|{decoder.close_on_source(cx)?;Ok(())})).unwrap()}caller.retire(TURN);
}

#[doc(hidden)]
pub fn original_manifest_surface_refresh_law(){
 use semio_plugin_plugin_program::surface_context::{SurfaceContexts,OriginalSurfaceRefresh};
 let law:serde_json::Value=serde_json::from_str(include_str!("metadata.json")).unwrap();
 for cut in [0,1,8,32,128,1024,1000000]{
  let mut value=law["view"].clone();value["panelJson"]=serde_json::Value::String("α🙂".repeat(8197));let original=DslValue::from(&value);let mut bytes=store::pack_rt::encode_wire_value(&original);let mut caller=caller();let mut decoder=OriginalJobDecodeOwner::empty();let mut metadata=None;let mut metadata_admission=Default::default();let mut limits=store::os_pack::PackLimits::default();limits.max_total_alloc=1<<24;limits.max_depth=64;
  turn(&mut caller,&mut decoder,TURN,|cx|OriginalManifestMetadata::admit(Some(&mut bytes),limits,cx,&mut metadata_admission,&mut metadata));
  for index in 0..1000000{if turn(&mut caller,&mut decoder,TURN,|cx|metadata.as_mut().unwrap().advance("actor-71",71,cx)){break}assert!(index<999999)}
  let input=metadata.as_ref().unwrap().meta.as_ref().unwrap().view_state.as_deref().unwrap();let pointer=input.panel_json.as_ref().unwrap().as_ptr();let roster=input.window_instances.as_ptr();let mut registry=SurfaceContexts::original_refresh_fixture(input);let mut refresh=None;let mut refresh_admission=Default::default();
  turn(&mut caller,&mut decoder,TURN,|cx|OriginalSurfaceRefresh::admit(cx,&mut refresh_admission,&mut refresh));
  let mut foreign=OriginalJobDecodeOwner::empty();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn_with_decoder(TURN,&mut foreign,|cx|refresh.as_mut().unwrap().advance(&mut registry,&mut metadata.as_mut().unwrap().meta.as_mut().unwrap().view_state,cx)));assert!(result.is_err());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
  for index in 0..cut{if turn(&mut caller,&mut decoder,TURN,|cx|refresh.as_mut().unwrap().advance(&mut registry,&mut metadata.as_mut().unwrap().meta.as_mut().unwrap().view_state,cx)){break}assert!(index<999999,"native surface refresh stalled at cut {cut}")}
  if cut==1000000{assert!(refresh.as_ref().unwrap().ready());let view=metadata.as_ref().unwrap().meta.as_ref().unwrap().view_state.as_deref().unwrap();assert_eq!(view.panel_json.as_ref().unwrap().as_ptr(),pointer);assert_eq!(view.window_instances.as_ptr(),roster);registry.assert_original_refresh_fixture(view)}else{caller.cancel().cancel_now()}
  for index in 0..1000000{if turn(&mut caller,&mut decoder,TURN,|cx|cx.with_original_retirement(|cx|refresh.as_mut().unwrap().close_step(cx))){break}assert!(index<999999,"surface refresh closure stalled")}
  assert!(refresh.as_ref().unwrap().terminal_is_empty());turn(&mut caller,&mut decoder,TURN,|cx|cx.with_original_retirement(|cx|{let d=OriginalSurfaceRefresh::release_demand();forgotten(cx,d,||{refresh.take();})?;Ok(())}));
  for index in 0..1000000{if registry.original_terminal_is_empty(){break}turn(&mut caller,&mut decoder,TURN,|cx|cx.with_original_retirement(|cx|registry.close_original_step(cx)));assert!(index<999999,"surface registry closure stalled")}
  for index in 0..1000000{if metadata.as_ref().unwrap().terminal_is_empty(){break}turn(&mut caller,&mut decoder,TURN,|cx|cx.with_original_retirement(|cx|metadata.as_mut().unwrap().close_step(cx)));assert!(index<999999,"surface metadata closure stalled")}
  turn(&mut caller,&mut decoder,TURN,|cx|cx.with_original_retirement(|cx|{let d=OriginalManifestMetadata::release_demand();forgotten(cx,d,||{metadata.take();})?;Ok(())}));
  for decoder in [&mut decoder,&mut foreign]{while !decoder.terminal_is_empty(){caller.turn(TURN,|cx|cx.with_original_retirement(|cx|{let d=decoder.retirement_demands(TURN.maximum_copy_bytes)?;decoder.close_on_source(cx)?;Ok(())})).unwrap()}}caller.retire(TURN);
 }
}

#[doc(hidden)]
pub fn original_manifest_surface_read_law(){surface_read_law(false)}
#[doc(hidden)]
pub fn original_manifest_binding_read_law(){surface_read_law(true)}
#[cfg(test)]
#[test]
fn a_surface_view_read_copies_in_one_turn(){surface_read_law(false)}
#[cfg(test)]
#[test]
fn a_bound_view_read_copies_in_one_turn(){surface_read_law(true)}
fn surface_read_law(selected:bool){
 use semio_plugin_plugin_program::surface_context::{SurfaceContexts,OriginalSurfaceViewCapture};
 let read_law:serde_json::Value=serde_json::from_str(include_str!("binding-read.json")).unwrap();let surface=read_law["surface"].as_str().unwrap();
 let law:serde_json::Value=serde_json::from_str(include_str!("metadata.json")).unwrap();
 let mut copy_turns=[0usize;2];
 for (size,rows) in [0usize,300].into_iter().enumerate(){for cut in [0,1,8,32,128,1024,1000000]{
  let mut value=law["view"].clone();value["panelJson"]=serde_json::Value::String("α🙂".repeat(8197));if rows>0{value["treeWindows"]=serde_json::Value::Array((0..rows).map(|row|serde_json::json!({"bodyKey":"library","nodeKey":format!("folder-{row}"),"offset":0,"rows":24})).collect());}let original=DslValue::from(&value);let mut bytes=store::pack_rt::encode_wire_value(&original);let bytes_len=bytes.len();let mut caller=caller();let mut decoder=OriginalJobDecodeOwner::empty();let mut metadata=None;let mut metadata_admission=Default::default();let mut limits=store::os_pack::PackLimits::default();limits.max_total_alloc=1<<24;limits.max_depth=64;
  turn(&mut caller,&mut decoder,TURN,|cx|OriginalManifestMetadata::admit(Some(&mut bytes),limits,cx,&mut metadata_admission,&mut metadata));let decoding=std::time::Instant::now();for index in 0..1000000{if turn(&mut caller,&mut decoder,TURN,|cx|metadata.as_mut().unwrap().advance("actor-71",71,cx)){if cut==1000000{eprintln!("view decode: {rows} tree rows, {} bytes, {index} turns, {:?}",bytes_len,decoding.elapsed())}break}assert!(index<999999)}
  let input=metadata.as_ref().unwrap().meta.as_ref().unwrap().view_state.as_deref().unwrap();let mut registry=if selected{SurfaceContexts::original_surface_read_fixture(surface,input)}else{SurfaceContexts::original_read_fixture(input)};let view=if selected{registry.borrow(surface).unwrap().view_state}else{registry.view().unwrap()};let original=(view.panel_json.as_ref().unwrap().as_ptr(),view.window_instances.as_ptr(),view.active_utility_by_window_id.original_root_identity(),view.tool_run_trace_cursor_by_window_id.original_root_identity());let mut capture=None;let mut capture_admission=Default::default();
  let d=OriginalSurfaceViewCapture::birth_demand();for denied in [RetainedCloneGrant{maximum_items:0,..TURN},RetainedCloneGrant{maximum_copy_bytes:d.copy_bytes-1,..TURN},RetainedCloneGrant{maximum_capacity_bytes:d.capacity_bytes-1,..TURN},RetainedCloneGrant{maximum_depth:0,..TURN}]{assert!(!turn(&mut caller,&mut decoder,denied,|cx|OriginalSurfaceViewCapture::admit(cx,&mut capture_admission,&mut capture)));assert!(capture.is_none());assert_eq!(if selected{registry.borrow(surface).unwrap().view_state}else{registry.view().unwrap()}.panel_json.as_ref().unwrap().as_ptr(),original.0)}
  turn(&mut caller,&mut decoder,TURN,|cx|OriginalSurfaceViewCapture::admit(cx,&mut capture_admission,&mut capture));let mut foreign=OriginalJobDecodeOwner::empty();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn_with_decoder(TURN,&mut foreign,|cx|if selected{capture.as_mut().unwrap().advance_surface(&mut registry,surface,cx)}else{capture.as_mut().unwrap().advance(&mut registry,cx)}));assert!(result.is_err());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));let mut output=None;
  let copying=std::time::Instant::now();for index in 0..cut{if selected&&index==1{let foreign_surface=surface.to_string();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn_with_decoder(TURN,&mut decoder,|cx|capture.as_mut().unwrap().advance_surface(&mut registry,&foreign_surface,cx)));assert!(result.is_err());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));}let view=if selected{registry.borrow(surface).unwrap().view_state}else{registry.view().unwrap()};assert_eq!((view.panel_json.as_ref().unwrap().as_ptr(),view.window_instances.as_ptr(),view.active_utility_by_window_id.original_root_identity(),view.tool_run_trace_cursor_by_window_id.original_root_identity()),original);if turn(&mut caller,&mut decoder,TURN,|cx|if selected{capture.as_mut().unwrap().advance_surface(&mut registry,surface,cx)}else{capture.as_mut().unwrap().advance(&mut registry,cx)}){if cut==1000000{copy_turns[size]=index;eprintln!("view copy: {rows} tree rows, {bytes_len} bytes, {index} turns, {:?}",copying.elapsed())}break}assert!(index<999999,"native cached view read stalled")}
  if cut==1000000{assert!(turn(&mut caller,&mut decoder,TURN,|cx|capture.as_mut().unwrap().take_into(&mut output,cx)));let actual=output.as_ref().unwrap();if selected{assert_eq!(actual.window_id.as_deref(),read_law["expectedWindow"].as_str());}assert_eq!(serde_json::to_value(actual).unwrap(),value);assert_eq!(actual.active_utility_by_window_id.original_root_identity(),original.2);assert_eq!(actual.tool_run_trace_cursor_by_window_id.original_root_identity(),original.3);}else{caller.cancel().cancel_now()}
  for index in 0..1000000{if capture.as_ref().unwrap().terminal_is_empty(){break}let d=capture.as_ref().unwrap().close_demands(&registry).unwrap();for axis in 0..5{let mut denied=TURN;match axis{0=>denied.maximum_items=0,1 if d.copy_bytes>0=>denied.maximum_copy_bytes=d.copy_bytes-1,2 if d.capacity_bytes>0=>denied.maximum_capacity_bytes=d.capacity_bytes-1,3 if d.release_bytes>0=>denied.maximum_release_bytes=d.release_bytes-1,4 if d.depth>0=>denied.maximum_depth=d.depth-1,_=>continue}turn(&mut caller,&mut decoder,denied,|cx|cx.with_original_retirement(|cx|capture.as_mut().unwrap().close_step(&mut registry,cx)));assert_eq!(caller.receipt(),Default::default());assert_eq!(capture.as_ref().unwrap().close_demands(&registry).unwrap(),d);}turn(&mut caller,&mut decoder,TURN,|cx|cx.with_original_retirement(|cx|capture.as_mut().unwrap().close_step(&mut registry,cx)));assert!(index<999999,"cached view read closure stalled")}
  let view=if selected{registry.borrow(surface).unwrap().view_state}else{registry.view().unwrap()};assert_eq!((view.panel_json.as_ref().unwrap().as_ptr(),view.window_instances.as_ptr(),view.active_utility_by_window_id.original_root_identity(),view.tool_run_trace_cursor_by_window_id.original_root_identity()),original);turn(&mut caller,&mut decoder,TURN,|cx|cx.with_original_retirement(|cx|{let d=OriginalSurfaceViewCapture::release_demand();forgotten(cx,d,||{capture.take();})?;Ok(())}));
  let mut output_close=RetainedCloneClose::default();for index in 0..1000000{if output.is_none()&&output_close.is_empty(){break}turn(&mut caller,&mut decoder,TURN,|cx|cx.with_original_retirement(|cx|{let d=output_close.next_owner_demands::<ViewModel>(output.is_some(),&None,32768)?;semio_plugin_job_receiving::original_steps::retired_poll(cx,d,|effect|begin(&mut output_close,&mut output,effect))?;Ok(())}));assert!(index<999999)}
  for index in 0..1000000{if registry.original_terminal_is_empty(){break}turn(&mut caller,&mut decoder,TURN,|cx|cx.with_original_retirement(|cx|registry.close_original_step(cx)));assert!(index<999999)}for index in 0..1000000{if metadata.as_ref().unwrap().terminal_is_empty(){break}turn(&mut caller,&mut decoder,TURN,|cx|cx.with_original_retirement(|cx|metadata.as_mut().unwrap().close_step(cx)));assert!(index<999999)}turn(&mut caller,&mut decoder,TURN,|cx|cx.with_original_retirement(|cx|{let d=OriginalManifestMetadata::release_demand();forgotten(cx,d,||{metadata.take();})?;Ok(())}));for decoder in [&mut decoder,&mut foreign]{while !decoder.terminal_is_empty(){caller.turn(TURN,|cx|cx.with_original_retirement(|cx|{let d=decoder.retirement_demands(32768)?;decoder.close_on_source(cx)?;Ok(())})).unwrap()}}caller.retire(TURN);
 }}
 assert_eq!(copy_turns[0],copy_turns[1],"a view copy takes the same turns at every size");
}
