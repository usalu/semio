/** 🧪 Reads a 1,024-layer mounted Viewer through bounded UTF-8 pages and closes the original owner. */
#[semio_framework_async_macros::async_test]
async fn mounted_viewer_1024_bounded_page_read_and_close() {
 use semio_plugin::ScenePageSource;
 struct Active;
 impl semio_plugin_actor_host::requests::ActivationOwner for Active { fn activation_is_live(&self)->bool { true } }
 let mut row=rows().into_iter().find(|row|row["name"]=="affine image selection").expect("fixture");
 let template=row["document"]["layers"][0].clone();
 row["document"]["layers"]=serde_json::Value::Array((0..1024).map(|i|{let mut layer=template.clone();layer["id"]=format!("image-{i:04}").into();layer["name"]=format!("image-{i:04}").into();layer}).collect());
 let active=std::sync::Arc::new(Active);let lease=semio_plugin::ActivationLease::from_owner(&active);let mut source=source(&row).await;
 let render=render(&source,880210,1);let read=source.snapshot_read().expect("snapshot");assert!(prepare_viewer(render,read.get()));
 let effects=reconcile(Some(render),||Ok((read,Some(lease))));
 let (slot,job)=match effects.last().expect("spawn"){Effect::SpawnJob{job,input,..}=>(usize::from(u16::from_le_bytes(input[1..3].try_into().expect("slot"))),*job),_=>panic!("expected mounted job")};
 let mut worker=factory(job,&input(slot,identity(render),job),None).expect("worker");worker.caller.renew_each_turn(16384,1<<30);
 let mut completed=false;let mut failure=None;let mut turns=0;
 for _ in 0..200_000 {turns+=1;match step_bounded(&mut worker){JobStep::Running(_)=>{},JobStep::Done(_)=>{completed=true;break},JobStep::Failed(error)=>{failure=Some(String::from_utf8_lossy(&error).to_string());break}}}
 fn read_pages(lane:LaneView<'_>)->Result<(String,usize),String>{
  use semio_ui_contract_window_resource::{WindowResource,WindowResourcePage,WindowResourceReader};
  let mut text=String::new();let mut pages=0;
  for segment in lane.segments{
   let length=segment.end.checked_sub(segment.start).ok_or("segment extent")?;
   let resource=WindowResource{owner:1,digest:segment.digest,bytes:u32::try_from(length).map_err(|_|"segment overflow")?};let mut reader=WindowResourceReader::new(resource);let mut next=0;
   for index in 1..=resource.pages(){let page=WindowResourcePage{resource,index};let range=page.text_range(length,|offset|lane.lane.is_text_boundary(segment.start+offset)).ok_or("page range")?;if range.start!=next{return Err("page gap".into())}next=range.end;let part=lane.lane.page_text(segment.start+range.start..segment.start+range.end).ok_or("page unavailable")?;reader.accept(page,&part).map_err(|e|format!("page rejected {e:?}"))?;pages+=1;}
   if next!=length{return Err("short segment".into())}text.push_str(reader.complete().ok_or("segment digest")?);
  }Ok((text,pages))
 }

 let observed=if completed{with_viewer_lanes(render,|layers,sources,bounds|{let (layers,lp)=read_pages(layers)?;let(sources,sp)=read_pages(sources)?;Ok::<_,String>((layers,sources,lp,sp,bounds))})}else{None};
 if !completed {worker.cancel()}worker.finish();finish(render.app_instance_id,&mut source);
 assert!(completed&&failure.is_none(),"turns={turns} failure={failure:?}");
 let (layers,sources,lp,sp,bounds)=observed.expect("published pair").expect("bounded page reading");
 let layer_json:serde_json::Value=serde_json::from_str(&layers).expect("layers json");let source_json:serde_json::Value=serde_json::from_str(&sources).expect("sources json");
 let images:Vec<_>=layer_json.as_array().expect("layer array").iter().filter_map(|row|row.get("image")).collect();assert_eq!(images.len(),1024);assert!(images.iter().all(|image|image["assetId"]=="shared"));assert_eq!(source_json.as_array().expect("sources array").len(),1);assert_eq!(source_json[0][0],"shared");assert!(source_json[0][1].as_str().expect("uri").starts_with("data:image/png;base64,"));assert_eq!(layers.matches("data:image/").count(),0);assert_eq!(sources.matches("data:image/png;base64,").count(),1);assert!(lp>1);assert_eq!(bounds,[5.0,7.0,10.0,10.0]);
 println!("PAGED layers=1024 layer_bytes={} source_bytes={} layer_pages={lp} source_pages={sp} turns={turns} bounds={bounds:?}",layers.len(),sources.len());
}
