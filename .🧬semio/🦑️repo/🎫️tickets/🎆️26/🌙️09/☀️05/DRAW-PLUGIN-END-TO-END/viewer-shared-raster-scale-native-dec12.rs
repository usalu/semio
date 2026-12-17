/** 🧪 Measures actual paired Viewer lanes for increasingly repeated references to one image. */
#[semio_framework_async_macros::async_test]
async fn mounted_viewer_scale_shared_raster_is_emitted_once() {
 use semio_plugin::ScenePageSource;
 struct Active;
 impl semio_plugin_actor_host::requests::ActivationOwner for Active { fn activation_is_live(&self)->bool { true } }
 let path=std::env::var("DRAW_VIEWER_SCALE_CASES").unwrap();
 let cases:serde_json::Value=serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
 let expected_id=cases["assetId"].as_str().unwrap();let max_per=cases["maxLayerBytesPerImage"].as_u64().unwrap() as usize;let max_fixed=cases["maxFixedLayerBytes"].as_u64().unwrap() as usize;
 let mut source_extent=None;let mut baseline_bounds=None;
 for (ordinal,count) in cases["counts"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as usize).enumerate() {
  let mut row=rows().into_iter().find(|row|row["name"]=="affine image selection").unwrap();
  let template=row["document"]["layers"][0].clone();
  row["document"]["layers"]=serde_json::Value::Array((0..count).map(|i|{let mut layer=template.clone();layer["id"]=format!("image-{i:04}").into();layer["name"]=format!("image-{i:04}").into();layer}).collect());
  let active=std::sync::Arc::new(Active);let lease=semio_plugin::ActivationLease::from_owner(&active);let mut source=source(&row).await;
  let render=render(&source,880200+ordinal as u32,1);let read=source.snapshot_read().unwrap();assert!(prepare_viewer(render,read.get()));
  let effects=reconcile(Some(render),||Ok((read,Some(lease))));
  let (slot,job)=match effects.last().unwrap(){Effect::SpawnJob{job,input,..}=>(usize::from(u16::from_le_bytes(input[1..3].try_into().unwrap())),*job),_=>panic!("expected mounted job")};
  let mut worker=factory(job,&input(slot,identity(render),job),None).unwrap();worker.caller.renew_each_turn(16384,1<<30);
  let started=std::time::Instant::now();let mut turns=0;let mut completed=false;let mut failure=None;
  for _ in 0..100_000 {turns+=1;match step_bounded(&mut worker){JobStep::Running(_)=>{},JobStep::Done(_)=>{completed=true;break},JobStep::Failed(error)=>{failure=Some(String::from_utf8_lossy(&error).to_string());break}}}
  let elapsed=started.elapsed().as_micros();
  fn text(lane:LaneView<'_>)->String {let mut output=String::new();for segment in lane.segments {output.push_str(&lane.lane.page_text(segment.start..segment.end).unwrap());}output}
  fn references(value:&serde_json::Value,id:&str)->(usize,usize){match value{serde_json::Value::Object(map)=>{let own=match map.get("assetId"){Some(v)=>{assert_eq!(v.as_str(),Some(id));1},None=>0};let nested=map.values().map(|v|references(v,id)).fold((0,0),|(a,b),(c,d)|(a+c,b+d));(own+nested.0,usize::from(map.contains_key("src"))+nested.1)},serde_json::Value::Array(items)=>items.iter().map(|v|references(v,id)).fold((0,0),|(a,b),(c,d)|(a+c,b+d)),_=>(0,0)}}
  let observed=with_viewer_lanes(render,|layers,sources,bounds|{let layers=text(layers);let sources=text(sources);assert_eq!(layers.matches("data:image/").count(),0);assert_eq!(sources.matches("data:image/png;base64,").count(),1);let layer_json:serde_json::Value=serde_json::from_str(&layers).unwrap();let source_json:serde_json::Value=serde_json::from_str(&sources).unwrap();(layers.len(),sources.len(),references(&layer_json,expected_id),source_json,bounds)});
  if !completed {worker.cancel()}worker.finish();finish(render.app_instance_id,&mut source);
  assert!(completed&&failure.is_none(),"count={count} failure={failure:?}");
  let (layer_bytes,source_bytes,(refs,inline),table,bounds)=observed.expect("complete paired visual");
  assert_eq!(refs,count);assert_eq!(inline,0);assert_eq!(table.as_array().unwrap().len(),cases["expectedRasterPairs"].as_u64().unwrap() as usize);
  assert_eq!(table[0][0].as_str(),Some(expected_id));assert!(table[0][1].as_str().unwrap().starts_with("data:image/png;base64,"));
  assert!(layer_bytes<=max_fixed+count*max_per);if let Some(previous)=source_extent{assert_eq!(source_bytes,previous)}else{source_extent=Some(source_bytes)}
  assert!(bounds.iter().all(|n|n.is_finite()));if let Some(previous)=baseline_bounds{assert_eq!(bounds,previous)}else{baseline_bounds=Some(bounds)}
  println!("SCALE count={count} layer_bytes={layer_bytes} source_bytes={source_bytes} refs={refs} inline={inline} turns={turns} elapsed_us={elapsed} bounds={bounds:?}");
 }
}
