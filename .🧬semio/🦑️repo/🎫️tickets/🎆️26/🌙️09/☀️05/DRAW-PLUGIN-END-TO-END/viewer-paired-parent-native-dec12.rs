/** 🧪 Publishes both Viewer lanes from the same mounted snapshot only after they are complete. */
#[semio_framework_async_macros::async_test]
async fn mounted_viewer_pair_publishes_and_retires_both_lanes() {
 struct Active;
 impl semio_plugin_actor_host::requests::ActivationOwner for Active { fn activation_is_live(&self)->bool { true } }
 let active=std::sync::Arc::new(Active);let lease=semio_plugin::ActivationLease::from_owner(&active);
 let row=rows().into_iter().find(|row|row["name"]=="affine image selection").unwrap();let mut source=source(&row).await;
 let render=render(&source,880101,1);let read=source.snapshot_read().unwrap();assert!(prepare_viewer(render,read.get()));
 let effects=reconcile(Some(render),||Ok((read,Some(lease))));
 let (slot,job)=match effects.last().unwrap(){Effect::SpawnJob{job,input,..}=>(usize::from(u16::from_le_bytes(input[1..3].try_into().unwrap())),*job),_=>panic!("expected mounted job")};
 let mut worker=factory(job,&input(slot,identity(render),job),None).unwrap();worker.caller.renew_each_turn(4096,1<<24);
 let mut pinned=false;let mut completed=false;
 for _ in 0..100_000 {
  match step_bounded(&mut worker){JobStep::Running(_)=>{},JobStep::Done(_)=>{completed=true;break},JobStep::Failed(error)=>panic!("viewer failed: {}",String::from_utf8_lossy(&error))}
  let first_only=MOUNTED.with(|registry|{let registry=registry.borrow();let owner=registry.shells[slot].borrow();owner.as_ref().is_some_and(|s|s.viewer_layers.is_some()&&s.lane.is_none())});
  if first_only { pinned=true;assert!(with_viewer_lanes(render,|_,_,_|()).is_none()); }
 }
 assert!(completed&&pinned,"viewer did not publish after pinning");
 use semio_plugin::ScenePageSource;
 let pair=with_viewer_lanes(render,|layers,sources,_|{
  let a=layers.lane.page_text(0..layers.lane.len()).unwrap();let b=sources.lane.page_text(0..sources.lane.len()).unwrap();
  let layers:serde_json::Value=serde_json::from_str(&a).unwrap();let sources:serde_json::Value=serde_json::from_str(&b).unwrap();
  fn has_asset(value:&serde_json::Value)->bool { match value { serde_json::Value::Object(map)=>map.get("assetId").and_then(|v|v.as_str())==Some("shared")||map.values().any(has_asset),serde_json::Value::Array(items)=>items.iter().any(has_asset),_=>false } }
  if std::env::var_os("DRAW_EXPECT_ASSET_ID").is_some(){assert!(has_asset(&layers),"Viewer layer must reference the shared asset");}
  (layers.is_array(),sources[0][0].as_str()==Some("shared"),sources[0][1].as_str().is_some_and(|value|value.starts_with("data:image/png;base64,")))
 });
 assert_eq!(pair,Some((true,true,true)));assert!(with_viewer_lane(render,|_,_|()).is_some());
 worker.finish();finish(render.app_instance_id,&mut source);
}

/** 🧪 Cancels a pinned Viewer layer before source-lane publication and returns its owners. */
#[semio_framework_async_macros::async_test]
async fn mounted_viewer_pair_cancels_after_first_lane() {
 struct Active;
 impl semio_plugin_actor_host::requests::ActivationOwner for Active { fn activation_is_live(&self)->bool { true } }
 let active=std::sync::Arc::new(Active);let lease=semio_plugin::ActivationLease::from_owner(&active);
 let row=rows().into_iter().find(|row|row["name"]=="affine image selection").unwrap();let mut source=source(&row).await;
 let render=render(&source,880102,2);let read=source.snapshot_read().unwrap();assert!(prepare_viewer(render,read.get()));
 let effects=reconcile(Some(render),||Ok((read,Some(lease))));
 let (slot,job)=match effects.last().unwrap(){Effect::SpawnJob{job,input,..}=>(usize::from(u16::from_le_bytes(input[1..3].try_into().unwrap())),*job),_=>panic!("expected mounted job")};
 let mut worker=factory(job,&input(slot,identity(render),job),None).unwrap();worker.caller.renew_each_turn(4096,1<<24);
 let mut pinned=false;
 for _ in 0..100_000 {
  match step_bounded(&mut worker){JobStep::Running(_)=>{},_=>panic!("must cancel before publication")}
  pinned=MOUNTED.with(|registry|{let registry=registry.borrow();let owner=registry.shells[slot].borrow();owner.as_ref().is_some_and(|s|s.viewer_layers.is_some()&&s.lane.is_none())});if pinned{break}
 }
 assert!(pinned);assert!(with_viewer_lanes(render,|_,_,_|()).is_none());worker.cancel();worker.finish();finish(render.app_instance_id,&mut source);
}

/** 🧪 Cancels the second Viewer writer while the first lane remains pinned. */
#[semio_framework_async_macros::async_test]
async fn mounted_viewer_pair_cancels_during_source_writer() {
 struct Active;
 impl semio_plugin_actor_host::requests::ActivationOwner for Active { fn activation_is_live(&self)->bool { true } }
 let active=std::sync::Arc::new(Active);let lease=semio_plugin::ActivationLease::from_owner(&active);
 let row=rows().into_iter().find(|row|row["name"]=="affine image selection").unwrap();let mut source=source(&row).await;
 let render=render(&source,880103,3);let read=source.snapshot_read().unwrap();assert!(prepare_viewer(render,read.get()));
 let effects=reconcile(Some(render),||Ok((read,Some(lease))));
 let (slot,job)=match effects.last().unwrap(){Effect::SpawnJob{job,input,..}=>(usize::from(u16::from_le_bytes(input[1..3].try_into().unwrap())),*job),_=>panic!("expected mounted job")};
 let mut worker=factory(job,&input(slot,identity(render),job),None).unwrap();worker.caller.renew_each_turn(4096,1<<24);
 let mut pinned=false;
 for _ in 0..100_000 {
  match step_bounded(&mut worker){JobStep::Running(_)=>{},_=>panic!("must cancel before publication")}
  pinned=MOUNTED.with(|registry|{let registry=registry.borrow();let owner=registry.shells[slot].borrow();owner.as_ref().is_some_and(|s|s.viewer_layers.is_some()&&s.json_stage.is_some()&&s.lane.is_none())});if pinned{break}
 }
 assert!(pinned);assert!(with_viewer_lanes(render,|_,_,_|()).is_none());worker.cancel();worker.finish();finish(render.app_instance_id,&mut source);
}

/** 🧪 Keeps same-ID replacements paired while the next source is prepared. */
#[semio_framework_async_macros::async_test]
async fn mounted_viewer_pair_replaces_same_asset_without_mixing() {
 struct Active;
 impl semio_plugin_actor_host::requests::ActivationOwner for Active { fn activation_is_live(&self)->bool { true } }
 let active=std::sync::Arc::new(Active);
 let row=rows().into_iter().find(|row|row["name"]=="affine image selection").unwrap();let mut changed=row.clone();
 changed["document"]["assets"]["shared"]["samples"][0]=serde_json::json!([0,0,255,255]);
 let mut old_source=source(&row).await;let mut new_source=source(&changed).await;
 let old_render=render(&old_source,880104,1);let old_read=old_source.snapshot_read().unwrap();assert!(prepare_viewer(old_render,old_read.get()));
 let effects=reconcile(Some(old_render),||Ok((old_read,Some(semio_plugin::ActivationLease::from_owner(&active)))));
 let (slot,job)=match effects.last().unwrap(){Effect::SpawnJob{job,input,..}=>(usize::from(u16::from_le_bytes(input[1..3].try_into().unwrap())),*job),_=>panic!("expected mounted job")};
 let mut first=factory(job,&input(slot,identity(old_render),job),None).unwrap();first.caller.renew_each_turn(4096,1<<24);assert!(drive(&mut first));first.finish();
 fn pair(render:AppRenderOperationContext)->Option<(serde_json::Value,serde_json::Value)>{
  use semio_plugin::ScenePageSource;
  with_viewer_lanes(render,|layers,sources,_|{let a=layers.lane.page_text(0..layers.lane.len()).unwrap();let b=sources.lane.page_text(0..sources.lane.len()).unwrap();(serde_json::from_str(&a).unwrap(),serde_json::from_str(&b).unwrap())})
 }
 let original=pair(old_render).expect("first pair");
 let new_render=render(&new_source,880104,2);let new_read=new_source.snapshot_read().unwrap();assert!(prepare_viewer(new_render,new_read.get()));
 let effects=reconcile(Some(new_render),||Ok((new_read,Some(semio_plugin::ActivationLease::from_owner(&active)))));
 let (slot,job)=match effects.last().unwrap(){Effect::SpawnJob{job,input,..}=>(usize::from(u16::from_le_bytes(input[1..3].try_into().unwrap())),*job),_=>panic!("expected mounted job")};
 let mut next=factory(job,&input(slot,identity(new_render),job),None).unwrap();next.caller.renew_each_turn(4096,1<<24);
 let mut observed=false;let mut complete=false;
 for _ in 0..100_000 {
  match step_bounded(&mut next){JobStep::Running(_)=>{},JobStep::Done(_)=>{complete=true;break},JobStep::Failed(error)=>panic!("viewer failed: {}",String::from_utf8_lossy(&error))}
  let pinned=MOUNTED.with(|registry|{let registry=registry.borrow();let owner=registry.shells[slot].borrow();owner.as_ref().is_some_and(|s|s.viewer_layers.is_some()&&s.lane.is_none())});
  if pinned { observed=true;assert_eq!(pair(new_render).as_ref(),Some(&original)); }
 }
 assert!(observed&&complete);let replaced=pair(new_render).expect("new pair");
 assert_eq!(original.0,replaced.0);assert_eq!(original.1[0][0],replaced.1[0][0]);assert_ne!(original.1[0][1],replaced.1[0][1]);
 next.finish();finish(new_render.app_instance_id,&mut new_source);return_reads(&mut old_source);
 for _ in 0..100_000 {if store::SpaceMember::close_owned_terminal_is_empty(&old_source){break}physical_turn(TEST_GRANT,|effect|store::SpaceMember::close_owned_step(&mut old_source,effect));}
 assert!(store::SpaceMember::close_owned_terminal_is_empty(&old_source));
}
