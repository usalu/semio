/** 🧪 Editor publishes document-only layers and a same-owner source table for empty and populated assets. */
#[semio_framework_async_macros::async_test]
async fn mounted_editor_stable_pair_publishes_and_retires() {
 use semio_plugin::ScenePageSource;
 struct Active;impl semio_plugin_actor_host::requests::ActivationOwner for Active{fn activation_is_live(&self)->bool{true}}
 let active=std::sync::Arc::new(Active);
 for has_image in [false,true] {
  let mut row=if has_image {rows().into_iter().find(|row|row["name"]=="affine image selection").unwrap()} else {
   let data:Value=serde_json::from_slice(&std::fs::read(std::env::var("DRAW_ARTBOARD_METERED_CASES").unwrap()).unwrap()).unwrap();let mut row=data["cases"].as_array().unwrap().iter().find(|row|row["name"]=="mixed-positive-max").unwrap().clone();row["document"]["layers"].as_array_mut().unwrap().retain(|layer|layer["kind"]!="image");row["document"]["assets"]=serde_json::json!({});row
  };
  if !has_image {row["name"]="empty-asset".into()}
  let mut source=source(&row).await;let render=render(&source,if has_image{880431}else{880430},1);let read=source.snapshot_read().unwrap();assert!(prepare_editor(render,read.get()));
  let effects=reconcile(Some(render),||Ok((read,Some(semio_plugin::ActivationLease::from_owner(&active)))));let(slot,job)=match effects.last().unwrap(){Effect::SpawnJob{job,input,..}=>(usize::from(u16::from_le_bytes(input[1..3].try_into().unwrap())),*job),_=>panic!("expected mounted job")};
  let mut worker=factory(job,&input(slot,identity(render),job),None).unwrap();worker.caller.renew_each_turn(4096,1<<24);let mut complete=false;let mut pinned=false;let mut early_pair=false;let mut error=None;
  for _ in 0..100_000 {match step_bounded(&mut worker){JobStep::Running(_)=>{},JobStep::Done(_)=>{complete=true;break},JobStep::Failed(e)=>{error=Some(String::from_utf8_lossy(&e).to_string());break}}
   let first=MOUNTED.with(|registry|{let registry=registry.borrow();let owner=registry.shells[slot].borrow();owner.as_ref().is_some_and(|s|s.viewer_layers.is_some()&&s.lane.is_none())});if first{pinned=true;early_pair|=with_editor_visual(Some(render),|_,_,_,pair,_|pair.is_some())}
  }
  let observed=if complete{with_editor_visual(Some(render),|scene,revision,current,pair,frame|pair.and_then(|pair|{let a=pair.layers.lane.page_text(0..pair.layers.lane.len())?;let b=pair.raster_sources.lane.page_text(0..pair.raster_sources.lane.len())?;Some((scene.is_some(),revision,current,a.to_string(),b.to_string(),pair.layers.digest,pair.raster_sources.digest,frame.map(|x|x.dimensions)))}))}else{None};
  if !complete{worker.cancel()}worker.finish();finish(render.app_instance_id,&mut source);
  assert!(complete&&error.is_none(),"{error:?}");assert!(pinned&&!early_pair);let(scene,revision,current,layers,sources,layer_digest,source_digest,frame)=observed.expect("same owner pair");assert!(scene&&revision>0&&current&&layer_digest!=0&&source_digest!=0&&frame.is_some());
  let l:Value=serde_json::from_str(&layers).unwrap();let s:Value=serde_json::from_str(&sources).unwrap();let l=l.as_array().unwrap();assert_eq!(l.len(),1);assert_ne!(l[0]["id"],"artboard:frame");assert_ne!(l[0]["role"],"meta");
  if has_image{assert_eq!(l[0]["image"]["assetId"],"shared");assert_eq!(s[0][0],"shared");assert!(s[0][1].as_str().unwrap().starts_with("data:image/png;base64,"))}else{assert_eq!(sources,"[]");assert_eq!(s.as_array().unwrap().len(),0)}
 }
}

/** 🧪 Editor cancellation after pinning the first lane retires both partial owners. */
#[semio_framework_async_macros::async_test]
async fn mounted_editor_stable_pair_cancel_pinned() {
 struct Active;impl semio_plugin_actor_host::requests::ActivationOwner for Active{fn activation_is_live(&self)->bool{true}}
 let active=std::sync::Arc::new(Active);let row=rows().into_iter().find(|row|row["name"]=="affine image selection").unwrap();let mut source=source(&row).await;let render=render(&source,880432,1);let read=source.snapshot_read().unwrap();assert!(prepare_editor(render,read.get()));
 let effects=reconcile(Some(render),||Ok((read,Some(semio_plugin::ActivationLease::from_owner(&active)))));let(slot,job)=match effects.last().unwrap(){Effect::SpawnJob{job,input,..}=>(usize::from(u16::from_le_bytes(input[1..3].try_into().unwrap())),*job),_=>panic!("expected mounted job")};let mut worker=factory(job,&input(slot,identity(render),job),None).unwrap();worker.caller.renew_each_turn(4096,1<<24);let mut pinned=false;
 for _ in 0..100_000 {if !matches!(step_bounded(&mut worker),JobStep::Running(_)){break}pinned=MOUNTED.with(|registry|{let registry=registry.borrow();let owner=registry.shells[slot].borrow();owner.as_ref().is_some_and(|s|s.viewer_layers.is_some()&&s.lane.is_none())});if pinned{break}}
 let pair=with_editor_visual(Some(render),|_,_,_,pair,_|pair.is_some());worker.cancel();worker.finish();finish(render.app_instance_id,&mut source);assert!(pinned&&!pair);
}
