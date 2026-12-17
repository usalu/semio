/** 🧪 Emit same-ID Editor lane replacement from the actual mounted owners. */
#[semio_framework_async_macros::async_test]
async fn mounted_editor_pair_emits_same_id_replacement() {
 struct Active;
 impl semio_plugin_actor_host::requests::ActivationOwner for Active { fn activation_is_live(&self)->bool { true } }
 let active=std::sync::Arc::new(Active);
 let row=rows().into_iter().find(|row|row["name"]=="affine image selection").unwrap();let mut changed=row.clone();
 changed["document"]["assets"]["shared"]["samples"][0]=serde_json::json!([0,0,255,255]);
 let mut old_source=source(&row).await;let mut new_source=source(&changed).await;
 let old_render=render(&old_source,880104,1);let old_read=old_source.snapshot_read().unwrap();assert!(prepare_editor(old_render,old_read.get()));
 let effects=reconcile(Some(old_render),||Ok((old_read,Some(semio_plugin::ActivationLease::from_owner(&active)))));
 let (slot,job)=match effects.last().unwrap(){Effect::SpawnJob{job,input,..}=>(usize::from(u16::from_le_bytes(input[1..3].try_into().unwrap())),*job),_=>panic!("expected mounted job")};
 let mut first=factory(job,&input(slot,identity(old_render),job),None).unwrap();first.caller.renew_each_turn(4096,1<<24);assert!(drive(&mut first));first.finish();
 fn pair(render:AppRenderOperationContext)->Option<(String,String,u64,u64,bool,u32)>{
  use semio_plugin::ScenePageSource;
  with_editor_visual(Some(render),|scene,revision,current,pair,_|pair.map(|pair|{assert!(scene.is_some());(pair.layers.lane.page_text(0..pair.layers.lane.len()).unwrap().to_string(),pair.raster_sources.lane.page_text(0..pair.raster_sources.lane.len()).unwrap().to_string(),pair.layers.digest,pair.raster_sources.digest,current,revision)}))
 }

 let original=pair(old_render).expect("first pair");
 let new_render=render(&new_source,880104,2);let new_read=new_source.snapshot_read().unwrap();assert!(prepare_editor(new_render,new_read.get()));
 let effects=reconcile(Some(new_render),||Ok((new_read,Some(semio_plugin::ActivationLease::from_owner(&active)))));
 let (slot,job)=match effects.last().unwrap(){Effect::SpawnJob{job,input,..}=>(usize::from(u16::from_le_bytes(input[1..3].try_into().unwrap())),*job),_=>panic!("expected mounted job")};
 let mut next=factory(job,&input(slot,identity(new_render),job),None).unwrap();next.caller.renew_each_turn(4096,1<<24);
 let mut observed=false;let mut complete=false;
 for _ in 0..100_000 {
  match step_bounded(&mut next){JobStep::Running(_)=>{},JobStep::Done(_)=>{complete=true;break},JobStep::Failed(error)=>panic!("viewer failed: {}",String::from_utf8_lossy(&error))}
  let pinned=MOUNTED.with(|registry|{let registry=registry.borrow();let owner=registry.shells[slot].borrow();owner.as_ref().is_some_and(|s|s.viewer_layers.is_some()&&s.lane.is_none())});
  if pinned { observed=true;let old=pair(new_render).unwrap();assert_eq!((&old.0,&old.1,old.2,old.3),(&original.0,&original.1,original.2,original.3));assert!(!old.4); }
 }
 assert!(observed&&complete);let replaced=pair(new_render).expect("new pair");
 let old_layers:Value=serde_json::from_str(&original.0).unwrap();let new_layers:Value=serde_json::from_str(&replaced.0).unwrap();let old_sources:Value=serde_json::from_str(&original.1).unwrap();let new_sources:Value=serde_json::from_str(&replaced.1).unwrap();
 assert!(original.4&&replaced.4);assert_eq!(old_layers,new_layers);assert_eq!(old_layers[0]["image"]["assetId"],"shared");assert_eq!(old_sources[0][0],"shared");assert_eq!(new_sources[0][0],"shared");assert_ne!(old_sources[0][1],new_sources[0][1]);assert!(original.2!=0&&original.3!=0&&replaced.2!=0&&replaced.3!=0);
 println!("DRAW_EDITOR_PAIR={}",serde_json::json!({"old":{"layers":original.0,"sources":original.1,"layers_digest":original.2,"sources_digest":original.3,"revision":original.5},"new":{"layers":replaced.0,"sources":replaced.1,"layers_digest":replaced.2,"sources_digest":replaced.3,"revision":replaced.5}}));
 next.finish();finish(new_render.app_instance_id,&mut new_source);return_reads(&mut old_source);
 for _ in 0..100_000 {if store::SpaceMember::close_owned_terminal_is_empty(&old_source){break}physical_turn(TEST_GRANT,|effect|store::SpaceMember::close_owned_step(&mut old_source,effect));}
 assert!(store::SpaceMember::close_owned_terminal_is_empty(&old_source));
}
